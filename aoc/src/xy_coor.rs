#[derive(Debug, PartialEq)]
pub struct XYCoor {
    pub x: i64,
    pub y: i64,
}

impl XYCoor {
    pub const ORIGIN: XYCoor = XYCoor::new(0, 0);
    pub const REAL_ORIGIN: XYCoor = XYCoor::new(0, 0);

    pub const fn new(x: i64, y: i64) -> Self {
        Self { x, y }
    }

    pub fn distance_to(&self, target: &XYCoor) -> f64 {
        let run = (target.x - self.x).abs();
        let rise = (target.y - self.y).abs();
        ((rise.pow(2) + run.pow(2)) as f64).sqrt()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn can_calculate_distance() {
        assert_eq!(XYCoor::ORIGIN.distance_to(&XYCoor { x: 3, y: 4 }), 5.0)
    }
}
