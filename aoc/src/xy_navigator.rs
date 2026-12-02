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
pub struct XYNavigator {
    pub x: i64,
    pub y: i64,
}

impl XYNavigator {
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

    // pub fn step(&self, direction: Direction) -> Self {
    //   match direction {
    //     Direction::N => Self { x: self.x, y: self.y - 1 },
    //     Direction::NE => Self { x: self.x + 1, y: self.y - 1 },
    //     Direction::E => Self { x: self.x + 1, y: self.y },
    //     Direction::SE => Self { x: self.x + 1 , y: self.y + 1 },
    //     Direction::S => Self { x: self.x, y: self.y + 1 },
    //     Direction::SW => Self { x: self.x - 1, y: self.y + 1 },
    //     Direction::W => Self { x: self.x - 1, y: self.y },
    //     Direction::NW => Self { x: self.x - 1, y: self.y - 1 }
    //   }
    // }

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

#[cfg(test)]
mod tests {
    // use super::*;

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
