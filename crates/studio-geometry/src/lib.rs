use studio_core::Result;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point2 {
    pub x: f64,
    pub y: f64,
}

impl Point2 {
    pub fn new(x: f64, y: f64) -> Result<Self> {
        if !x.is_finite() || !y.is_finite() {
            anyhow::bail!("point coordinates must be finite");
        }

        Ok(Self { x, y })
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    pub origin: Point2,
    pub width: f64,
    pub height: f64,
}

impl Rect {
    pub fn new(origin: Point2, width: f64, height: f64) -> Result<Self> {
        if !width.is_finite() || !height.is_finite() || width < 0.0 || height < 0.0 {
            anyhow::bail!("rectangle dimensions must be finite and non-negative");
        }

        Ok(Self {
            origin,
            width,
            height,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{Point2, Rect};

    #[test]
    fn rejects_non_finite_points() {
        assert!(Point2::new(f64::NAN, 0.0).is_err());
    }

    #[test]
    fn rejects_negative_rectangle_dimensions() {
        let origin = Point2::new(0.0, 0.0);
        assert!(origin.is_ok_and(|point| Rect::new(point, -1.0, 2.0).is_err()));
    }
}
