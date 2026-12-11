# Changelog

All notable changes to Markdown Viewer are documented here. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow [Semantic Versioning](https://semver.org/) (`0.MINOR.PATCH` until 1.0).

## [Unreleased]

Planned for 0.2.0.

### Added
- **Recent tabs (⌃Tab).** Hold Control and tap Tab to move through the tabs you used most recently, the way Command-Tab moves through applications (and the way Arc switches tabs). Shift-Tab moves back up the list. The page stays put until you release Control, so a long document is not opened just to skip past it. Escape cancels. ⇧⌘] and ⇧⌘[ still move to the next and previous tab in the strip immediately.
- **Long documents.** A long Markdown file lays out the blocks on screen (and a margin around them) instead of measuring every block before the first scroll. The scrollbar still covers the whole file; blocks you have not reached yet keep an estimated height until you get there.
- **Mermaid diagrams.** ```` ```mermaid ```` blocks are drawn as diagrams, natively and offline (pure Rust, via rusty-mermaid), in colors taken from the page and the theme's accent. Flowcharts, sequence, state, class, ER, Gantt, pie, mind maps, Git graphs and more are supported. Diagrams scale with the text size, shrink to fit a narrow page and then scroll sideways. Hover one to copy its source or flip it to the code. A block that can't be drawn stays as code.
- **Math.** LaTeX between `$…$` in a sentence, and `$$ … $$` or ```` ```math ```` blocks, is typeset natively (pure Rust, STIX Two Math) in the text color. Anything that doesn't typeset stays exactly as written, and dollar amounts like "$5 and $10" are left alone.
- **Search in Files.** ⇧⌘F searches the text of every Markdown file in your open folders. Each result shows the line with the match highlighted, its file, the heading above it and the line number. ↵ opens the file with Find already on that match; ⌘↵ and ⌥↵ open it in a new tab or beside the current one.
- **Update check.** Now and then the app asks GitHub for the latest release, and a button in the status bar says when a newer one is out (it opens the release page). Nothing is downloaded or sent. "Check for Updates…" and "Check for Updates Automatically" are in the Markdown Viewer menu.
- **What's new.** After an update, a card at the foot of the sidebar lists the highlights of the new version once, with a link to its notes. "What's New" in the Markdown Viewer menu shows them any time. The notes are built into the app.
- **Launch log.** Each launch writes a log to `~/Library/Logs/Markdown Viewer` (the previous one is kept), including crashes, to help diagnose problems.
- **Workspaces.** Each added folder becomes a workspace with its own file tree. The sidebar lists every workspace as a folder you can open and close, so several projects can be browsed at once. Opening a folder never switches workspaces. The active workspace (marked with a dot) follows the focused document and its files come first in Quick Open, which lists every workspace's files and the open files outside them; when closed it still shows the current file name and its number of open tabs. Switch with ⌃1–9 (in sidebar order) or ⌃⌘[ / ⌃⌘], which also brings forward one of its tabs. Files outside every folder are listed under "Open Files". Close Workspace closes the tabs showing its files (⇧⌘T brings them back).
- **Organizing the sidebar.** Drag folders to reorder them, or sort by name or recent use. Collapse All closes every workspace but the active one (press it again to close that too). Each folder's ⋯ / right-click menu has Reveal in Finder, Collapse Subfolders and Close Workspace. The arrow keys move across all open workspaces: ← closes a folder or goes to its parent, → opens it, ↵ opens a file in its workspace.
- **Tabs.** Tabs belong to the window and can mix files from any workspace; once they do, each tab shows its folder name. ⌘T opens a new tab, ⌘W closes a pane or tab, ⇧⌘T reopens the last closed one, and ⇧⌘] / ⇧⌘[ switch tabs. ⌃Tab opens the recent-tab switcher. Tabs can be pinned, reordered by dragging, and closed from a context menu. The tab strip only shows with more than one tab.
- **Side-by-side split.** ⌘\ shows a document twice, or separates a split back into two tabs. Drag a tab, or a file from the sidebar tree, to the left or right edge of the page to read it beside the current one, and drag a pane header to the tab bar to separate it again. Splits stop at two panes. In narrow windows a split shows one pane at a time with a switcher.
- **Drag from Finder or the sidebar.** Drop a Markdown file near the left or right edge of the page to split (the edge is a quarter of the width, 72–240 pt), or in the middle to open it in place; on a split, it replaces the pane it lands on. Sidebar files dropped on the tab strip open as new tabs. Drop two files on an empty tab to read them side by side. Files dropped on the tab strip open as new tabs, and folders dropped on the sidebar (or anywhere else) become workspaces.
- ⌘-click a file in the tree, or press ⌘↵ in Quick Open, to open it in a new tab. ⌥-click or ⌥↵ opens it in the other pane.
- **Preview tabs.** As in VS Code, a single click in the sidebar opens a file in a preview tab with an italic title, and the next click reuses that tab rather than piling up new ones. Double-click the file or the tab (or press ↵, use Quick Open, pin, split, or drag the tab) to keep it open. Arrowing through the tree previews each file.
- **Telling same-named files apart.** Tabs and split headers with the same file name show the nearest folder that differs (`README.md  notes`, `README.md  tools`). Files under "Open Files" show their folder. The toolbar shows the path from the workspace down to the file as a breadcrumb, and hovering a tab or the breadcrumb shows the full path.
- **Themes.** The palette button in the toolbar picks Light, Dark or Match System, and a theme for the chrome around the page, each with light and dark variants. Editor themes: Classic, Paper (warm sepia) and Fjord (cool blue-gray). Fun themes add more colors (folder and file icons, a line on the active tab, and a colored status bar): Synthwave, Campfire, Lagoon and Bubblegum. Themes never recolor the page itself. The picker is a panel that stays open while you try themes; click outside or press Esc to close it.
- Tab context menu: Keep Open, Close Tabs to the Right, Reveal in Finder and Copy Path. Middle-click closes a tab. Right-click a file in the sidebar to open it, open it in a new tab or to the side, reveal it in Finder, or copy its path.
- **Open Files order.** Files under "Open Files" are listed newest first, so the one you just opened is on top. Right-click one to Close Tab or Close Files Below (pinned tabs stay).
- Workspaces, tabs, splits and Source mode are restored at launch. Restored tabs read their file the first time they are shown.

### Changed
- GPUI Kit 0.13 (from 0.10), including its controls, text view, and GPUI 0.3.16. Rust 1.100.1. notify 9. The rest of the lockfile is at the newest compatible releases.
- ⌃Tab no longer jumps straight to the next tab in the strip. It opens the recent-tab switcher. ⇧⌘] / ⇧⌘[ are unchanged.
- ⌘W now closes the focused pane or tab. Close Window moved to ⇧⌘W.
- A plain click in the sidebar no longer replaces the focused document. It opens the preview tab instead.
- With no saved choice, light or dark now follows the system appearance.
- The tab strip also shows when the only tab is a preview.
- "Open Folder…" is now "Add Folder Workspace…". Settings saved by 0.1 (one folder and one file) are migrated into a single workspace.
- The folders of the active workspace and of every workspace open in the sidebar are watched for changes. Closed workspaces rescan when they are opened again.

## [0.1.0] - 2026-10-27

First release: a native, read-only GPUI Markdown reader with a Finder Quick Look extension.

### Added
- Folder tree, Quick Open (⌘P), find in rendered text, source view, frontmatter Properties panel, heading outline, back/forward history, light/dark mode, adjustable text size, live reload and Finder "open with" support.
- Finder Quick Look extension for an offline rendered preview.
- A Copy button in Source view, with copied feedback.
- A simple website in `docs/` and this changelog.
- A downloadable Apple Silicon ZIP on GitHub Releases (`scripts/package.sh`). It is ad-hoc signed, not notarized.

### Changed
- Quick Open is an auto-height card with a contextual empty state, and clicking outside closes it.
- The Open folder and Properties buttons are left-aligned.

[Unreleased]: https://github.com/bryaneaton13/markdown-viewer/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/bryaneaton13/markdown-viewer/releases/tag/v0.1.0
