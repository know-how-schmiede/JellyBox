//! Four independent horizontal movie rows; focus and viewport remain bounded.
pub const ROWS: usize = 4;
pub const TITLES: [&str; ROWS] = [
    "Angefangene Filme",
    "Neu auf dem Server",
    "Favoriten",
    "Zufällig entdecken",
];
pub const COLUMNS: usize = 5;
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
    pub fn selected_row(&self, selected: usize) -> Option<usize> {
        (0..ROWS).find(|&r| selected >= self.start(r) && selected < self.start(r) + self.lengths[r])
    }
    pub fn reveal(&mut self, selected: usize) {
        if let Some(row) = self.selected_row(selected) {
            self.row = row;
            self.focus = selected;
            self.top = self.top.min(row).max(row.saturating_sub(1));
            let column = selected - self.start(row);
            self.first[row] = self.first[row]
                .min(column)
                .max(column.saturating_sub(COLUMNS - 1));
        }
    }
    pub fn vertical(&mut self, selected: usize, down: bool) -> Option<usize> {
        let row = self.selected_row(selected)?;
        let column = selected - self.start(row);
        let next = if down {
            ((row + 1)..ROWS).find(|&r| self.lengths[r] > 0)
        } else {
            (0..row).rev().find(|&r| self.lengths[r] > 0)
        }?;
        Some(self.start(next) + column.min(self.lengths[next] - 1))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn focus_skips_empty_rows_and_reveals_far_cards() {
        let mut h = Home {
            lengths: [8, 0, 2, 0],
            ..Default::default()
        };
        h.reveal(7);
        assert_eq!(h.first, [3, 0, 0, 0]);
        assert_eq!(h.vertical(7, true), Some(9));
        h.reveal(9);
        assert_eq!((h.row, h.top), (2, 1));
        assert_eq!(h.vertical(9, false), Some(1));
        assert_eq!(h.vertical(0, false), None);
        assert_eq!(h.selected_row(10), None);
    }
}
