//! A dense 2D grid, typically parsed from a block of characters.

use crate::Point;
use std::fmt;
use std::ops::{Index, IndexMut};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Grid<T> {
    pub width: usize,
    pub height: usize,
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

    pub fn contains(&self, p: Point) -> bool {
        p.x >= 0 && p.y >= 0 && (p.x as usize) < self.width && (p.y as usize) < self.height
    }

    pub fn get(&self, p: Point) -> Option<&T> {
        self.contains(p).then(|| &self.cells[self.idx(p)])
    }

    pub fn get_mut(&mut self, p: Point) -> Option<&mut T> {
        if self.contains(p) {
            let i = self.idx(p);
            Some(&mut self.cells[i])
        } else {
            None
        }
    }

    /// Every point in the grid, row by row.
    pub fn points(&self) -> impl Iterator<Item = Point> + use<T> {
        let (w, h) = (self.width as i64, self.height as i64);
        (0..h).flat_map(move |y| (0..w).map(move |x| Point::new(x, y)))
    }

    /// Every point paired with its cell.
    pub fn iter(&self) -> impl Iterator<Item = (Point, &T)> {
        self.points().zip(self.cells.iter())
    }

    /// First point whose cell matches `pred`.
    pub fn find(&self, pred: impl Fn(&T) -> bool) -> Option<Point> {
        self.iter().find(|(_, v)| pred(v)).map(|(p, _)| p)
    }

    /// In-bounds orthogonal neighbours.
    pub fn neighbors4(&self, p: Point) -> impl Iterator<Item = Point> + '_ {
        p.neighbors4().filter(|&n| self.contains(n))
    }

    /// In-bounds neighbours including diagonals.
    pub fn neighbors8(&self, p: Point) -> impl Iterator<Item = Point> + '_ {
        p.neighbors8().filter(|&n| self.contains(n))
    }

    fn idx(&self, p: Point) -> usize {
        p.y as usize * self.width + p.x as usize
    }
}

impl<T> Index<Point> for Grid<T> {
    type Output = T;
    fn index(&self, p: Point) -> &T {
        assert!(self.contains(p), "{p:?} is outside the grid");
        &self.cells[self.idx(p)]
    }
}

impl<T> IndexMut<Point> for Grid<T> {
    fn index_mut(&mut self, p: Point) -> &mut T {
        assert!(self.contains(p), "{p:?} is outside the grid");
        let i = self.idx(p);
        &mut self.cells[i]
    }
}

impl fmt::Display for Grid<u8> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for row in self.cells.chunks(self.width) {
            writeln!(f, "{}", String::from_utf8_lossy(row))?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "#.#\n..S\n";

    #[test]
    fn parses_and_indexes() {
        let g = Grid::parse(SAMPLE);
        assert_eq!((g.width, g.height), (3, 2));
        assert_eq!(g[Point::new(2, 1)], b'S');
        assert_eq!(g.find(|&c| c == b'S'), Some(Point::new(2, 1)));
        assert_eq!(g.get(Point::new(3, 0)), None);
    }

    #[test]
    fn neighbors_stay_in_bounds() {
        let g = Grid::parse(SAMPLE);
        assert_eq!(g.neighbors4(Point::new(0, 0)).count(), 2);
        assert_eq!(g.neighbors8(Point::new(0, 0)).count(), 3);
    }

    #[test]
    fn displays_as_text() {
        assert_eq!(Grid::parse(SAMPLE).to_string(), SAMPLE);
    }
}
