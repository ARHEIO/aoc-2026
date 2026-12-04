//! A dense 2D grid, typically parsed from a block of characters.

use crate::xy_coor::XYCoor;
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Grid<T> {
    pub width: usize,
    pub height: usize,
    // more performant than `Vec<Vec<T>>` but requires some extra work
    cells: Vec<T>,
}

impl Grid<u8> {
    /// Parses a rectangular block of ASCII text, one byte per cell.
    pub fn parse(s: &str) -> Self {
        Self::parse_with(s, |b| b)
    }
}

impl<T> Grid<T> {
    /// Parses a rectangular block of ASCII text, mapping each byte to a cell.
    pub fn parse_with(s: &str, f: impl Fn(u8) -> T) -> Self {
        let rows: Vec<&str> = s
            .lines()
            .map(str::trim_end)
            .filter(|l| !l.is_empty())
            .collect();
        let height = rows.len();
        let width = rows.first().map_or(0, |r| r.len());
        assert!(
            rows.iter().all(|r| r.len() == width),
            "grid rows have different lengths"
        );
        let cells = rows.iter().flat_map(|r| r.bytes()).map(f).collect();
        Self {
            width,
            height,
            cells,
        }
    }

    pub fn new(width: usize, height: usize, fill: T) -> Self
    where
        T: Clone,
    {
        Self {
            width,
            height,
            cells: vec![fill; width * height],
        }
    }

    pub fn contains(&self, p: &XYCoor) -> bool {
        p.x >= 0 && p.y >= 0 && (p.x as usize) < self.width && (p.y as usize) < self.height
    }

    pub fn get(&self, p: &XYCoor) -> Option<&T> {
        self.contains(p).then(|| &self.cells[self.idx(p)])
    }

    pub fn get_and(&self, p: &XYCoor, f: impl FnOnce(&T) -> bool) -> bool {
        self.get(p).is_some_and(f)
    }

    /**
     * Get a 2d point from a 1d vector
     */
    fn idx(&self, p: &XYCoor) -> usize {
        p.y as usize * self.width + p.x as usize
    }
}

impl fmt::Display for Grid<u8> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let border = "─".repeat(self.width);
        writeln!(f, "┌{}┐", border)?;
        for row in self.cells.chunks(self.width) {
            writeln!(f, "│{}│", String::from_utf8_lossy(row))?;
        }
        writeln!(f, "└{}┘", border)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::eprintln;

    use super::*;

    const SAMPLE: &str = "#.#\n..S\n";

    #[test]
    fn displays_as_text() {
        const EXPECTED: &str = "┌───┐\n│#.#│\n│..S│\n└───┘\n";
        eprintln!("{}", Grid::parse(SAMPLE));
        assert_eq!(Grid::parse(SAMPLE).to_string(), EXPECTED);
    }
}
