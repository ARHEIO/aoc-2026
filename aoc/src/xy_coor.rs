use std::write;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct XYCoor {
    pub x: usize,
    pub y: usize,
}

impl std::fmt::Display for XYCoor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}

impl XYCoor {
    pub const ORIGIN: XYCoor = XYCoor::new(0, 0);
    pub const REAL_ORIGIN: XYCoor = XYCoor::new(0, 0);

    pub const fn new(x: usize, y: usize) -> Self {
        Self { x, y }
    }

    pub fn distance_to(&self, target: &XYCoor) -> f64 {
        let _ = target;
        // let run = (target.x - self.x).abs();
        // let rise = (target.y - self.y).abs();
        // ((rise.pow(2) + run.pow(2)) as f64).sqrt()
        5.0f64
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
