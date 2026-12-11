use gpui::{
    App, IntoElement, ListState, ParentElement as _, SharedString, Styled as _, Window, div, px,
};

use std::{
    collections::HashMap,
    ops::{Range, RangeInclusive},
    sync::Arc,
};

use crate::text::{
    SelectionFormat,
    node::{
        BlockNode, NodeContext, SelectionStyles, SourceRangeSelection, Span, estimated_block_height,
    },
};

/// Past this many blocks, laying every one out on the first frame (what
/// `ListState::measure_all` does) costs more than it is worth. Blocks near
/// the viewport are measured for real; the rest keep [`lazy_live_range`]'s
/// height estimate so the scrollbar still spans the document.
const LAZY_BLOCK_THRESHOLD: usize = 40;
/// Real layout this far beyond the viewport, so a short estimate cannot
/// leave a blank where a block is actually on screen. The list's own
/// overdraw is 1000px and only reuses a stored height, so this margin has
/// to cover the visible area when estimates run taller than the real blocks.
const LAZY_MARGIN_PX: f32 = 1_600.;
/// Always lay out this many blocks around the anchor, even when the pixel
/// window is narrow because the estimates are tall.
const LAZY_BLOCKS_BEFORE: usize = 48;
const LAZY_BLOCKS_AFTER: usize = 160;

/// The blocks worth laying out for real around `anchor`.
///
/// `estimates[i]` is block `i`'s height. `offset` is how far into the anchor
/// block the viewport starts, and `viewport` is the visible height.
pub(crate) fn lazy_live_range(
    estimates: &[f32],
    anchor: usize,
    offset: f32,
    viewport: f32,
    margin: f32,
) -> Range<usize> {
    let n = estimates.len();
    if n == 0 {
        return 0..0;
    }
    let anchor = anchor.min(n - 1);
    let mut prefix = Vec::with_capacity(n + 1);
    prefix.push(0.);
    let mut y = 0.;
    for height in estimates {
        y += height.max(0.);
        prefix.push(y);
    }
    let top = prefix[anchor] + offset.max(0.);
    let start_y = (top - margin).max(0.);
    let end_y = top + viewport.max(0.) + margin;
    let mut start = prefix.partition_point(|at| *at <= start_y).saturating_sub(1);
    let mut end = prefix.partition_point(|at| *at < end_y).clamp(start + 1, n);
    start = start.min(anchor.saturating_sub(LAZY_BLOCKS_BEFORE));
    end = end.max((anchor + LAZY_BLOCKS_AFTER).min(n));
    // `min` above can pull `start` past `end` when the anchor is the last block.
    if start >= end {
        start = end.saturating_sub(1);
    }
    start..end
}

/// The parsed document AST.
#[derive(Debug, Clone, PartialEq, Default)]
pub(crate) struct ParsedDocument {
    pub(crate) source: SharedString,
    pub(crate) blocks: Arc<Vec<BlockNode>>,
    /// Where the target of each footnote link was written in the source, by
    /// the fragment the link names (`fn-1`, `fnref-1`, `fnref-1-2`).
    ///
    /// `None` when the source defines no footnote. A Markdown source that
    /// defines one is numbered and paired as a whole, so text appended to it
    /// is parsed together with the rest rather than from the last block.
    pub(crate) footnotes: Option<Arc<HashMap<SharedString, Span>>>,
}

#[derive(Default, Clone, Copy)]
pub(crate) struct NodeRenderOptions {
    pub(crate) ix: usize,
    pub(crate) in_list: bool,
    pub(crate) todo: bool,
    pub(crate) ordered: bool,
    pub(crate) list_start: Option<u32>,
    pub(crate) depth: usize,
    pub(crate) is_last: bool,
    /// Whether this block opens its flow -- the document or a blockquote --
    /// and so takes no gap above it. An HTML block container passes it on to
    /// its own first child.
    pub(crate) is_first: bool,
    /// The previous sibling block, whose own bottom gap counts toward the
    /// gap above a heading or a rule.
    pub(crate) prev: PrevBlock,
}

/// The kind of block before the one being rendered, as far as the gaps of
/// headings and rules care.
#[derive(Default, Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum PrevBlock {
    #[default]
    Other,
    /// A heading of the given level.
    Heading(u8),
    Rule,
}

/// Where the block at `ix` stands in its flow: whether it is the first block
/// that shows anything, and the visible block before it. Link definitions
/// and other blocks that render nothing are skipped, so a document opening
/// with `[ref]: url` still starts flush.
pub(crate) fn flow_position<B: std::borrow::Borrow<BlockNode>>(
    blocks: &[B],
    ix: usize,
) -> (bool, PrevBlock) {
    let prev = blocks[..ix].iter().rev().map(B::borrow).find(|block| {
        !matches!(
            block,
            BlockNode::Definition { .. } | BlockNode::Break { .. } | BlockNode::Unknown
        )
    });
    match prev {
        None => (true, PrevBlock::Other),
        Some(BlockNode::Heading { level, .. }) => (false, PrevBlock::Heading(*level)),
        Some(BlockNode::HorizontalRule { .. }) => (false, PrevBlock::Rule),
        Some(_) => (false, PrevBlock::Other),
    }
}

impl NodeRenderOptions {
    pub(crate) fn is_last(mut self, is_last: bool) -> Self {
        self.is_last = is_last;
        self
    }
}

impl ParsedDocument {
    /// Whether text appended to this document has to be parsed together
    /// with all of it rather than from its last block: its footnotes are
    /// paired with their references and numbered across the whole source.
    pub(crate) fn parses_whole(&self) -> bool {
        self.footnotes.is_some()
    }

    /// The source a footnote link's target was drawn from, for a link to
    /// `#fragment`.
    pub(crate) fn footnote_target(&self, url: &str) -> Option<Range<usize>> {
        let span = self.footnotes.as_ref()?.get(url.strip_prefix('#')?)?;
        Some(span.start..span.end)
    }

    pub(super) fn text(&self) -> String {
        let mut text = String::new();
        for block in self.blocks.iter() {
            text.push_str(&block.text());
        }
        text
    }

    /// The selected text across all blocks, in `format`.
    ///
    /// In [`SelectionFormat::Source`] each block reconstructs its own Markdown
    /// source (inline markup, and block prefixes for headings and lists), and
    /// top-level blocks are joined with a blank line so the result re-renders
    /// with the same block structure.
    ///
    /// Paint and synchronous Copy project the current gesture onto retained
    /// native layouts. In a scrollable (virtualized) view some covered blocks
    /// have never been laid out and report nothing. The selection is continuous,
    /// so its interior blocks are emitted whole rather than dropped. `blocks`
    /// bounds that span; it comes from the selection endpoints, which hold on
    /// to their block index even after scrolling out of view. Without it, fall
    /// back to the blocks with projected selections.
    ///
    /// A standalone image (a paragraph that is only an image) has no selectable
    /// text run, so it never carries a selection of its own. It is therefore
    /// included when it is *enclosed* by the selection — some block before and
    /// some block after it are selected — mirroring how an inline image is
    /// emitted when the selection runs into it. (Select-all returns the source
    /// verbatim, so a leading or trailing image is still copied there.)
    pub(super) fn selected_text(
        &self,
        format: SelectionFormat,
        blocks: Option<RangeInclusive<usize>>,
    ) -> String {
        let requested_blocks = blocks.clone();
        let painted = self
            .blocks
            .iter()
            .map(|block| block.has_selection())
            .collect::<Vec<_>>();
        let (Some(painted_first), Some(painted_last)) = (
            painted.iter().position(|painted| *painted),
            painted.iter().rposition(|painted| *painted),
        ) else {
            return String::new();
        };

        let last_ix = self.blocks.len().saturating_sub(1);
        let (first, last) = match blocks {
            Some(blocks) => (*blocks.start().min(&last_ix), *blocks.end().min(&last_ix)),
            None => (painted_first, painted_last),
        };

        // A selection within one style copies as the text it renders; one
        // that is only partly painted cannot tell, and keeps its source.
        let format = match format {
            SelectionFormat::SourceAcrossStyles
                if first == last
                    && painted[first]
                    && self.blocks[first].selection_styles() != SelectionStyles::Mixed =>
            {
                SelectionFormat::Plain
            }
            SelectionFormat::SourceAcrossStyles => SelectionFormat::Source,
            format => format,
        };

        if format == SelectionFormat::Plain {
            let mut text = String::new();
            for (ix, block) in self.blocks.iter().enumerate().take(last + 1).skip(first) {
                let selected = block.selected_text(format);
                let is_virtual_endpoint = requested_blocks
                    .as_ref()
                    .is_some_and(|blocks| ix == *blocks.start() || ix == *blocks.end());
                if requested_blocks.is_some() && !is_virtual_endpoint {
                    text.push_str(&block.text());
                } else if !selected.is_empty() {
                    text.push_str(&selected);
                } else if !painted[ix] {
                    // Never painted, so it cannot report a selection of its own
                    // even though the span covers it. A painted block that came
                    // up empty really has nothing selected, and stays empty.
                    text.push_str(&block.text());
                }
            }
            return text;
        }

        let mut out: Vec<String> = Vec::new();
        for (ix, block) in self.blocks.iter().enumerate().take(last + 1).skip(first) {
            // The selection is one continuous range, so only the block it
            // starts in and the block it ends in can be partly selected.
            // Everything between them is covered whole, and so is any block
            // that reports nothing — it either scrolled past without painting,
            // or renders no selectable text run at all (a rule, a break, a
            // custom node, a standalone image).
            let source = if (ix == first || ix == last) && painted[ix] {
                block.selected_text(format)
            } else {
                self.whole_source(block)
            };

            let trimmed = source.trim_end_matches('\n');
            if !trimmed.is_empty() {
                out.push(trimmed.to_string());
            }
        }
        out.join("\n\n")
    }

    /// The whole source of a block the selection covers.
    ///
    /// Copied straight out of the original text, which the Markdown parser
    /// locates per block. That keeps whatever the author wrote — `_italic_`
    /// stays `_italic_`, a reference link keeps its `[ref]` form, a table keeps
    /// its column padding — and it needs no rule of its own per block type.
    /// Blocks the parser could not locate fall back to reconstruction.
    fn whole_source(&self, block: &BlockNode) -> String {
        if let Some(span) = block.span()
            && let Some(source) = self.source.get(span.start..span.end)
        {
            return source.to_string();
        }

        block.selected_text(SelectionFormat::Source)
    }

    pub(super) fn selected_source_range(&self) -> Option<Range<usize>> {
        let mut selected = SourceRangeSelection::Unselected;
        for block in self.blocks.iter() {
            selected.merge(block.selected_source_range());
        }
        selected.into_range()
    }

    /// Synchronously clear the selection stored in every inline state.
    ///
    /// This mirrors the [`selected_text`](Self::selected_text) traversal so the
    /// stored selection can be cleared without relying on a repaint. Offscreen
    /// (virtualized) views do not repaint, so their `InlineState.selection`
    /// would otherwise retain stale values from the last painted frame.
    pub(super) fn clear_selection(&self) {
        for block in self.blocks.iter() {
            block.clear_selection();
        }
    }

    /// Converts the node to markdown format.
    ///
    /// This is used to generate markdown for test.
    #[allow(dead_code)]
    pub(crate) fn to_markdown(&self) -> String {
        self.blocks
            .iter()
            .map(|child| child.to_markdown())
            .collect::<Vec<_>>()
            .join("\n\n")
    }

    pub(super) fn render_root(
        &self,
        list_state: Option<ListState>,
        node_cx: &NodeContext,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        let Some(list_state) = list_state else {
            let blocks_len = self.blocks.len();
            return div().children(self.blocks.iter().enumerate().map(move |(ix, node)| {
                let is_last = ix + 1 == blocks_len;
                let (is_first, prev) = flow_position(&self.blocks, ix);
                node.render_block(
                    NodeRenderOptions {
                        ix,
                        is_last,
                        is_first,
                        prev,
                        ..Default::default()
                    },
                    node_cx,
                    window,
                    cx,
                )
            }));
        };

        let options = NodeRenderOptions {
            is_last: true,
            ..Default::default()
        };

        let blocks = &self.blocks;
        if list_state.item_count() != blocks.len() {
            list_state.reset(blocks.len());
        }

        // A long document would otherwise lay out every block on this frame,
        // including the ones a screen or two away. Estimates keep the
        // scrollbar honest; the blocks in `live` are the ones actually drawn.
        let lazy = blocks.len() >= LAZY_BLOCK_THRESHOLD;
        let (estimates, live) = if lazy {
            let scale = f32::from(window.rem_size()) / 16.;
            let mut estimates: Vec<f32> = blocks
                .iter()
                .map(|block| (estimated_block_height(block) * scale).max(0.))
                .collect();
            if let Some(last) = estimates.last_mut() {
                // The trailing gap after the document, matched below.
                *last += 2.5 * f32::from(window.rem_size());
            }
            let scroll = list_state.logical_scroll_top();
            let viewport = f32::from(list_state.viewport_bounds().size.height);
            let viewport = if viewport > 1. { viewport } else { 900. };
            let live = lazy_live_range(
                &estimates,
                scroll.item_ix,
                f32::from(scroll.offset_in_item),
                viewport,
                LAZY_MARGIN_PX,
            );
            (estimates, live)
        } else {
            (Vec::new(), 0..blocks.len())
        };

        div().size_full().child(
            gpui::list(list_state, {
                let node_cx = node_cx.clone();
                let blocks = blocks.clone();
                move |ix, window, cx| {
                    if lazy && !live.contains(&ix) {
                        return div()
                            .w_full()
                            .h(px(estimates[ix]))
                            .into_any_element();
                    }
                    let is_last = ix + 1 == blocks.len();
                    let (is_first, prev) = flow_position(&blocks, ix);
                    let block = blocks[ix].render_block(
                        NodeRenderOptions {
                            ix,
                            is_last,
                            is_first,
                            prev,
                            ..options
                        },
                        &node_cx,
                        window,
                        cx,
                    );
                    // Include trailing space in the list's measured content,
                    // so the last line can scroll up off the bottom of the page.
                    if is_last {
                        div().pb(gpui::rems(2.5)).child(block).into_any_element()
                    } else {
                        block.into_any_element()
                    }
                }
            })
            .size_full(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::{PrevBlock, flow_position};
    use crate::text::{format::markdown, node::NodeContext};

    fn positions(source: &str) -> Vec<(bool, PrevBlock)> {
        let document = markdown::parse(source, &mut NodeContext::default()).unwrap();
        (0..document.blocks.len())
            .map(|ix| flow_position(&document.blocks, ix))
            .collect()
    }

    #[test]
    fn flow_position_skips_blocks_that_render_nothing() {
        // The definition renders nothing, so the heading still opens the flow.
        let flow = positions("[ref]: https://example.com\n\n# Title\n\ntext");
        assert_eq!(flow[1], (true, PrevBlock::Other));
        assert_eq!(flow[2], (false, PrevBlock::Heading(1)));
    }

    #[test]
    fn flow_position_reports_the_previous_heading_or_rule() {
        let flow = positions("text\n\n## A\n\n---\n\n### B");
        assert_eq!(
            flow,
            [
                (true, PrevBlock::Other),
                (false, PrevBlock::Other),
                (false, PrevBlock::Heading(2)),
                (false, PrevBlock::Rule),
            ]
        );
    }

    #[test]
    fn a_long_document_lays_out_a_window_around_the_anchor() {
        let estimates = vec![40.; 400];
        let live = super::lazy_live_range(&estimates, 200, 0., 800., super::LAZY_MARGIN_PX);
        assert!(live.contains(&200));
        assert!(live.start > 0, "blocks above the window stay estimated");
        assert!(live.end < estimates.len(), "blocks below the window stay estimated");
        // The forced index window still covers a tall viewport of short blocks.
        assert!(live.end - live.start >= super::LAZY_BLOCKS_BEFORE + 1);
    }

    #[test]
    fn the_live_window_reaches_both_ends() {
        let estimates = vec![30.; 80];
        let top = super::lazy_live_range(&estimates, 0, 0., 600., super::LAZY_MARGIN_PX);
        assert_eq!(top.start, 0);
        let bottom = super::lazy_live_range(&estimates, 79, 0., 600., super::LAZY_MARGIN_PX);
        assert_eq!(bottom.end, estimates.len());
        assert!(bottom.start < 79);
    }
}
