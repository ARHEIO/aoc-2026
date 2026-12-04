use crate::{Grid, xy_coor::XYCoor};

pub enum Direction {
    N,
    NE,
    E,
    SE,
    S,
    SW,
    W,
    NW,
}

#[derive(Debug, PartialEq)]
pub struct XYNavigator<'a, T> {
    pub x: usize,
    pub y: usize,
    grid: &'a Grid<T>,
}

impl<'a, T> XYNavigator<'a, T> {
    pub const fn new(grid: &'a Grid<T>) -> Self {
        Self { x: 0, y: 0, grid }
    }

    pub fn position(&self) -> XYCoor {
        XYCoor {
            x: self.x as i64,
            y: self.y as i64,
        }
    }
    // pub const ORIGIN: XYCoor = XYCoor::new(0,0);
    // pub const fn new(x: i64, y: i64) -> Self {
    //   Self { x, y }
    // }

    // pub fn distance_to(&self, target: &XYCoor) -> f64 {
    //   let run = (target.x - self.x).abs();
    //   let rise = (target.y - self.y).abs();
    //   ((rise.pow(2) + run.pow(2)) as f64).sqrt()
    // }

    // pub fn orthogonal(&self) -> impl Iterator<Item = XYCoor> {
    //   [ self.n(), self.e(), self.s(), self.w() ].into_iter()
    // }

    pub fn step(&self, direction: Direction) -> Self {
        let (x, y) = match direction {
            Direction::N => (self.x, self.y - 1),
            Direction::NE => (self.x + 1, self.y - 1),
            Direction::E => (self.x + 1, self.y),
            Direction::SE => (self.x + 1, self.y + 1),
            Direction::S => (self.x, self.y + 1),
            Direction::SW => (self.x - 1, self.y + 1),
            Direction::W => (self.x - 1, self.y),
            Direction::NW => (self.x - 1, self.y - 1),
        };
        // Copy the reference, not the grid: the new navigator borrows the same grid for the same 'a
        Self {
            x,
            y,
            grid: self.grid,
        }
    }

    // /**
    //  * Paces to walk in each direction
    //  */
    // pub fn walk(self, x: i64, y: i64) -> Self {
    //   Self { x: self.x + x, y: self.y + y }
    // }

    // pub fn n(&self) -> Self {
    //   self.step(Direction::N)
    // }

    // pub fn ne(&self) -> Self {
    //   self.step(Direction::NE)
    // }

    // pub fn e(&self) -> Self {
    //   self.step(Direction::E)
    // }

    // pub fn se(&self) -> Self {
    //   self.step(Direction::SE)
    // }

    // pub fn s(&self) -> Self {
    //   self.step(Direction::S)
    // }

    // pub fn sw(&self) -> Self {
    //   self.step(Direction::SW)
    // }

    // pub fn w(&self) -> Self {
    //   self.step(Direction::W)
    // }

    // pub fn nw(&self) -> Self {
    //   self.step(Direction::NW)
    // }
}

impl<'a, T> Iterator for XYNavigator<'a, T> {
    type Item = XYCoor;

    fn next(&mut self) -> Option<Self::Item> {
        // (self.x, self.y) is the next cell to hand out, so the first call returns (0, 0)
        let current = XYNavigator::position(self);
        if !self.grid.contains(&current) {
            return None;
        }

        // Advance along the row, wrapping to the start of the next row
        self.x += 1;
        if self.x == self.grid.width {
            self.x = 0;
            self.y += 1;
        }

        Some(current)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "#.#\n..S\n";

    #[test]
    fn can_traverse_grid() {
        let grid = Grid::parse(SAMPLE);
        eprintln!("{}", grid);
        let visited: Vec<XYCoor> = XYNavigator::new(&grid).collect();
        assert_eq!(
            visited,
            vec![
                XYCoor::new(0, 0),
                XYCoor::new(1, 0),
                XYCoor::new(2, 0),
                XYCoor::new(0, 1),
                XYCoor::new(1, 1),
                XYCoor::new(2, 1),
            ]
        );
    }

    #[test]
    fn displays_as_text() {
        const EXPECTED: &str = "┌───┐\n│#.#│\n│..S│\n└───┘\n";
        assert_eq!(Grid::parse(SAMPLE).to_string(), EXPECTED);
    }

    // #[test]
    // fn can_calculate_distance() {
    //   assert_eq!(XYCoor::ORIGIN.distance_to(&XYCoor { x: 3, y: 4 }), 5.0)
    // }

    // #[test]
    // fn can_step_each_direction() {
    //     assert_eq!(XYCoor::new(1, 1).step(Direction::N), XYCoor::new(1, 0));
    //     assert_eq!(XYCoor::new(1, 1).step(Direction::NE), XYCoor::new(2, 0));
    //     assert_eq!(XYCoor::new(1, 1).step(Direction::E), XYCoor::new(2, 1));
    //     assert_eq!(XYCoor::new(1, 1).step(Direction::SE), XYCoor::new(2, 2));
    //     assert_eq!(XYCoor::new(1, 1).step(Direction::S), XYCoor::new(1, 2));
    //     assert_eq!(XYCoor::new(1, 1).step(Direction::SW), XYCoor::new(0, 2));
    //     assert_eq!(XYCoor::new(1, 1).step(Direction::W), XYCoor::new(0, 1));
    //     assert_eq!(XYCoor::new(1, 1).step(Direction::NW), XYCoor::new(0, 0));
    // }

    // #[test]
    // fn can_walk() {
    //     assert_eq!(XYCoor::ORIGIN.walk(3, -3), XYCoor::new(3, -3));
    // }
}
