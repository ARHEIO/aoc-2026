//! 2D integer points and directions.

use std::ops::{Add, AddAssign, Mul, Sub};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct Point {
    pub x: i64,
    pub y: i64,
}

impl Point {
    /// y grows downward, matching row order in puzzle input.
    pub const UP: Point = Point::new(0, -1);
    pub const DOWN: Point = Point::new(0, 1);
    pub const LEFT: Point = Point::new(-1, 0);
    pub const RIGHT: Point = Point::new(1, 0);
    pub const ORTHOGONAL: [Point; 4] = [Self::UP, Self::RIGHT, Self::DOWN, Self::LEFT];
    pub const ALL_DIRECTIONS: [Point; 8] = [
        Point::new(-1, -1),
        Point::new(0, -1),
        Point::new(1, -1),
        Point::new(-1, 0),
        Point::new(1, 0),
        Point::new(-1, 1),
        Point::new(0, 1),
        Point::new(1, 1),
    ];

    pub const fn new(x: i64, y: i64) -> Self {
        Self { x, y }
    }

    pub fn manhattan(self, other: Point) -> i64 {
        (self.x - other.x).abs() + (self.y - other.y).abs()
    }

    pub fn turn_right(self) -> Self {
        Self::new(-self.y, self.x)
    }

    pub fn turn_left(self) -> Self {
        Self::new(self.y, -self.x)
    }

    pub fn neighbors4(self) -> impl Iterator<Item = Point> {
        Self::ORTHOGONAL.into_iter().map(move |d| self + d)
    }

    pub fn neighbors8(self) -> impl Iterator<Item = Point> {
        Self::ALL_DIRECTIONS.into_iter().map(move |d| self + d)
    }
}

impl Add for Point {
    type Output = Point;
    fn add(self, o: Point) -> Point {
        Point::new(self.x + o.x, self.y + o.y)
    }
}

impl AddAssign for Point {
    fn add_assign(&mut self, o: Point) {
        *self = *self + o;
    }
}

impl Sub for Point {
    type Output = Point;
    fn sub(self, o: Point) -> Point {
        Point::new(self.x - o.x, self.y - o.y)
    }
}

impl Mul<i64> for Point {
    type Output = Point;
    fn mul(self, k: i64) -> Point {
        Point::new(self.x * k, self.y * k)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn turning_right_four_times_returns_to_start() {
        let d = Point::UP;
        assert_eq!(d.turn_right(), Point::RIGHT);
        assert_eq!(d.turn_right().turn_right().turn_right().turn_right(), d);
        assert_eq!(d.turn_left(), Point::LEFT);
    }
}
