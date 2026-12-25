//! Horizontal home shelves with an explicit terminal action per nonempty row.
pub const ROWS: usize = 4;
pub const COLUMNS: usize = 5;
pub const TITLES: [&str; ROWS] = [
    "Angefangene Filme",
    "Neu auf dem Server",
    "Favoriten",
    "Zufällig entdecken",
];
#[derive(Default)]
pub struct Home {
    pub lengths: [usize; ROWS],
    pub first: [usize; ROWS],
    pub row: usize,
    pub top: usize,
    pub focus: usize,
}
impl Home {
    pub fn start(&self, row: usize) -> usize {
        self.lengths[..row].iter().sum()
    }
    pub fn total(&self) -> usize {
        self.lengths.iter().sum()
    }
    pub fn more_index(&self, row: usize) -> usize {
        self.total() + row
    }
    pub fn selected_row(&self, selected: usize) -> Option<usize> {
        if selected >= self.total() {
            let row = selected - self.total();
            return (row < ROWS && self.lengths[row] > 0).then_some(row);
        }
        (0..ROWS).find(|&r| selected >= self.start(r) && selected < self.start(r) + self.lengths[r])
    }
    pub fn is_more(&self, selected: usize) -> bool {
        selected >= self.total() && self.selected_row(selected).is_some()
    }
    pub fn reveal(&mut self, selected: usize) {
        if let Some(row) = self.selected_row(selected) {
            let column = if self.is_more(selected) {
                self.lengths[row]
            } else {
                selected - self.start(row)
            };
            let last = if column + 1 == self.lengths[row] {
                column + 1
            } else {
                column
            };
            self.row = row;
            self.focus = selected;
            self.top = self.top.min(row).max(row.saturating_sub(1));
            self.first[row] = self.first[row]
                .min(column)
                .max(last.saturating_sub(COLUMNS - 1));
        }
    }
    pub fn vertical(&mut self, selected: usize, down: bool) -> Option<usize> {
        let row = self.selected_row(selected)?;
        let next = if down {
            ((row + 1)..ROWS).find(|&r| self.lengths[r] > 0)
        } else {
            (0..row).rev().find(|&r| self.lengths[r] > 0)
        }?;
        Some(if self.is_more(selected) {
            self.more_index(next)
        } else {
            self.start(next) + (selected - self.start(row)).min(self.lengths[next] - 1)
        })
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn focus_skips_empty_rows_and_reveals_terminal_action() {
        let mut h = Home {
            lengths: [8, 0, 2, 0],
            ..Default::default()
        };
        h.reveal(7);
        assert_eq!(h.first, [4, 0, 0, 0]);
        assert_eq!(h.vertical(7, true), Some(9));
        h.reveal(9);
        assert_eq!((h.row, h.top), (2, 1));
        assert_eq!(h.vertical(9, false), Some(1));
        assert_eq!(h.vertical(0, false), None);
        assert_eq!(h.selected_row(14), None);
    }
    #[test]
    fn terminal_actions_are_not_media_or_empty_shelf_targets() {
        let mut h = Home {
            lengths: [8, 0, 2, 1],
            ..Default::default()
        };
        assert!(h.is_more(11));
        assert_eq!(h.selected_row(12), None);
        assert_eq!(h.selected_row(13), Some(2));
        assert_eq!(h.vertical(11, true), Some(13));
        h.reveal(13);
        assert_eq!(h.focus, 13);
        assert!(!Home::default().is_more(0));
    }
}
