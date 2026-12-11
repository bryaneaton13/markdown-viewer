//! The ⌃Tab switcher, in the shape of the macOS application switcher and
//! Arc's recent-tab switcher.
//!
//! Control stays down. Tab moves forward through the recent tabs, Shift-Tab
//! moves back, and releasing Control opens the highlighted one. Nothing
//! changes underneath until then, so a long document is not laid out just to
//! reject it on the next Tab.

/// One session of ⌃Tab. `order` is most-recent first; `selected` is the
/// highlight, not the tab that is still on screen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Switcher {
    order: Vec<u64>,
    selected: usize,
}

impl Switcher {
    pub fn open(order: Vec<u64>) -> Self {
        Self { order, selected: 0 }
    }

    pub fn selected(&self) -> usize {
        self.selected
    }

    pub fn order(&self) -> &[u64] {
        &self.order
    }

    pub fn selected_id(&self) -> Option<u64> {
        self.order.get(self.selected).copied()
    }

    /// Move the highlight. `delta` is +1 for Tab and -1 for Shift-Tab.
    /// The list wraps, the way holding Command and tapping Tab does.
    pub fn move_by(&mut self, delta: isize) {
        let n = self.order.len() as isize;
        if n == 0 || delta == 0 {
            return;
        }
        self.selected = (self.selected as isize + delta).rem_euclid(n) as usize;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tab_walks_forward_and_shift_tab_walks_back() {
        let mut switcher = Switcher::open(vec![10, 20, 30]);
        switcher.move_by(1);
        assert_eq!(switcher.selected_id(), Some(20));
        switcher.move_by(1);
        assert_eq!(switcher.selected_id(), Some(30));
        switcher.move_by(1);
        assert_eq!(switcher.selected_id(), Some(10), "the list wraps");
        switcher.move_by(-1);
        assert_eq!(switcher.selected_id(), Some(30));
    }

    #[test]
    fn the_first_step_leaves_the_current_tab() {
        // Opening lands on the current tab. The key that opened the switcher
        // is the first step, so one ⌃Tab highlights the previous tab.
        let mut switcher = Switcher::open(vec![1, 2]);
        assert_eq!(switcher.selected_id(), Some(1));
        switcher.move_by(1);
        assert_eq!(switcher.selected_id(), Some(2));
    }
}
