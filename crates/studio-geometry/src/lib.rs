use serde::{Deserialize, Serialize};
use studio_core::Result;

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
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

    pub fn validate(self) -> Result<()> {
        if !self.x.is_finite() || !self.y.is_finite() {
            anyhow::bail!("point coordinates must be finite");
        }

        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Segment2 {
    pub start: Point2,
    pub end: Point2,
}

impl Segment2 {
    pub fn new(start: Point2, end: Point2) -> Result<Self> {
        start.validate()?;
        end.validate()?;

        Ok(Self { start, end })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Rect {
    pub origin: Point2,
    pub width: f64,
    pub height: f64,
}

impl Rect {
    pub fn new(origin: Point2, width: f64, height: f64) -> Result<Self> {
        origin.validate()?;

        if !width.is_finite() || !height.is_finite() || width < 0.0 || height < 0.0 {
            anyhow::bail!("rectangle dimensions must be finite and non-negative");
        }

        if !(origin.x + width).is_finite() || !(origin.y + height).is_finite() {
            anyhow::bail!("rectangle bounds must be finite");
        }

        Ok(Self {
            origin,
            width,
            height,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Circle {
    pub center: Point2,
    pub radius: f64,
}

impl Circle {
    pub fn new(center: Point2, radius: f64) -> Result<Self> {
        center.validate()?;

        if !radius.is_finite() || radius <= 0.0 {
            anyhow::bail!("circle radius must be finite and positive");
        }

        if !(center.x - radius).is_finite()
            || !(center.x + radius).is_finite()
            || !(center.y - radius).is_finite()
            || !(center.y + radius).is_finite()
        {
            anyhow::bail!("circle bounds must be finite");
        }

        Ok(Self { center, radius })
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Polyline2 {
    pub points: Vec<Point2>,
}

impl Polyline2 {
    pub fn new(points: Vec<Point2>) -> Result<Self> {
        if points.len() < 2 {
            anyhow::bail!("a polyline must contain at least two points");
        }

        for point in &points {
            point.validate()?;
        }

        Ok(Self { points })
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Geometry2 {
    Point(Point2),
    Segment(Segment2),
    Rectangle(Rect),
    Circle(Circle),
    Polyline(Polyline2),
}

impl Geometry2 {
    /// Revalidates geometry after deserialization or external construction.
    pub fn validate(&self) -> Result<()> {
        match self {
            Self::Point(point) => Point2::new(point.x, point.y).map(|_| ()),
            Self::Segment(segment) => Segment2::new(segment.start, segment.end).map(|_| ()),
            Self::Rectangle(rectangle) => {
                Rect::new(rectangle.origin, rectangle.width, rectangle.height).map(|_| ())
            }
            Self::Circle(circle) => {
                Circle::new(circle.center, circle.radius).map(|_| ())
            }
            Self::Polyline(polyline) => Polyline2::new(polyline.points.clone()).map(|_| ()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Circle, Geometry2, Point2, Polyline2, Rect, Segment2};

    fn point(x: f64, y: f64) -> anyhow::Result<Point2> {
        Point2::new(x, y)
    }

    #[test]
    fn rejects_non_finite_points() {
        assert!(Point2::new(f64::NAN, 0.0).is_err());
        assert!(Point2::new(0.0, f64::INFINITY).is_err());
    }

    #[test]
    fn rejects_negative_rectangle_dimensions() -> anyhow::Result<()> {
        let origin = point(0.0, 0.0)?;

        assert!(Rect::new(origin, -1.0, 2.0).is_err());
        assert!(Rect::new(origin, 1.0, f64::INFINITY).is_err());
        Ok(())
    }

    #[test]
    fn rejects_rectangle_bounds_that_overflow() -> anyhow::Result<()> {
        let origin = point(f64::MAX, 0.0)?;

        assert!(Rect::new(origin, f64::MAX, 1.0).is_err());
        Ok(())
    }

    #[test]
    fn creates_segments_from_finite_points() -> anyhow::Result<()> {
        let segment = Segment2::new(point(0.0, 0.0)?, point(3.0, 4.0)?)?;

        assert_eq!(segment.start.x, 0.0);
        assert_eq!(segment.end.y, 4.0);
        Ok(())
    }

    #[test]
    fn rejects_non_finite_segment_points() -> anyhow::Result<()> {
        let invalid = Point2 {
            x: f64::NAN,
            y: 0.0,
        };

        assert!(Segment2::new(invalid, point(1.0, 1.0)?).is_err());
        Ok(())
    }

    #[test]
    fn validates_circle_radius_and_bounds() -> anyhow::Result<()> {
        let center = point(0.0, 0.0)?;

        assert!(Circle::new(center, 0.0).is_err());
        assert!(Circle::new(center, -1.0).is_err());
        assert!(Circle::new(center, f64::INFINITY).is_err());
        assert!(Circle::new(point(f64::MAX, 0.0)?, f64::MAX).is_err());
        assert!(Circle::new(center, 2.0).is_ok());
        Ok(())
    }

    #[test]
    fn requires_at_least_two_polyline_points() -> anyhow::Result<()> {
        assert!(Polyline2::new(Vec::new()).is_err());
        assert!(Polyline2::new(vec![point(0.0, 0.0)?]).is_err());
        assert!(Polyline2::new(vec![point(0.0, 0.0)?, point(1.0, 1.0)?]).is_ok());
        Ok(())
    }

    #[test]
    fn rejects_non_finite_polyline_points() -> anyhow::Result<()> {
        let invalid = Point2 {
            x: 0.0,
            y: f64::NEG_INFINITY,
        };

        assert!(Polyline2::new(vec![point(0.0, 0.0)?, invalid]).is_err());
        Ok(())
    }

    #[test]
    fn geometry_enum_holds_supported_entities() -> anyhow::Result<()> {
        let geometry = Geometry2::Circle(Circle::new(point(0.0, 0.0)?, 5.0)?);

        assert!(matches!(geometry, Geometry2::Circle(_)));
        Ok(())
    }
}
