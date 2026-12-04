use std::write;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct XYCoor {
    pub x: i64,
    pub y: i64,
}

impl std::fmt::Display for XYCoor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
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

    pub fn rotate_counterclockwise(&self) -> XYCoor {
        Self {
            x: -self.y,
            y: self.x,
        }
    }

    pub fn rotate(&self) -> XYCoor {
        Self {
            x: self.y,
            y: -self.x,
        }
    }

    pub fn add(&self, b: &XYCoor) -> XYCoor {
        Self {
            x: self.x + b.x,
            y: self.y + b.y,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn can_calculate_distance() {
        assert_eq!(XYCoor::ORIGIN.distance_to(&XYCoor { x: 3, y: 4 }), 5.0)
    }

    #[test]
    fn can_rotate_by_i() {
        let original = XYCoor::new(2, 4);

        assert_eq!(
            original.clone().rotate_counterclockwise(),
            XYCoor::new(-4, 2)
        );
        assert_eq!(
            original
                .clone()
                .rotate_counterclockwise()
                .rotate_counterclockwise(),
            XYCoor::new(-2, -4)
        );
        assert_eq!(
            original
                .clone()
                .rotate_counterclockwise()
                .rotate_counterclockwise()
                .rotate_counterclockwise(),
            XYCoor::new(4, -2)
        );
        assert_eq!(
            original
                .clone()
                .rotate_counterclockwise()
                .rotate_counterclockwise()
                .rotate_counterclockwise()
                .rotate_counterclockwise(),
            XYCoor::new(2, 4)
        );
    }

    #[test]
    fn can_rotate_normally() {
        let original = XYCoor::new(2, 4);

        assert_eq!(original.clone().rotate(), XYCoor::new(4, -2));
        assert_eq!(original.clone().rotate().rotate(), XYCoor::new(-2, -4));
        assert_eq!(
            original.clone().rotate().rotate().rotate(),
            XYCoor::new(-4, 2)
        );
        assert_eq!(
            original.clone().rotate().rotate().rotate().rotate(),
            XYCoor::new(2, 4)
        );
    }
}
