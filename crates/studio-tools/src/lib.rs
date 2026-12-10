//! Platform-independent creation tools for 2D drawing geometry.

use anyhow::bail;
use studio_core::Result;
use studio_geometry::{Circle, Geometry2, Point2, Polyline2, Rect, Segment2};

/// Creates a line segment from two distinct world-space points.
pub fn create_line(start: Point2, end: Point2) -> Result<Geometry2> {
    let segment = Segment2::new(start, end)?;
    if start == end {
        bail!("line endpoints must be distinct");
    }

    Ok(Geometry2::Segment(segment))
}

/// Creates an axis-aligned rectangle from any two opposite corners.
pub fn create_rectangle(first: Point2, opposite: Point2) -> Result<Geometry2> {
    let first = Point2::new(first.x, first.y)?;
    let opposite = Point2::new(opposite.x, opposite.y)?;
    let origin = Point2::new(first.x.min(opposite.x), first.y.min(opposite.y))?;
    let width = first.x.max(opposite.x) - origin.x;
    let height = first.y.max(opposite.y) - origin.y;

    if width == 0.0 || height == 0.0 {
        bail!("rectangle corners must define positive width and height");
    }

    Ok(Geometry2::Rectangle(Rect::new(origin, width, height)?))
}

/// Creates a circle from its center and a point on its circumference.
pub fn create_circle(center: Point2, edge: Point2) -> Result<Geometry2> {
    let center = Point2::new(center.x, center.y)?;
    let edge = Point2::new(edge.x, edge.y)?;
    let radius = (edge.x - center.x).hypot(edge.y - center.y);

    Ok(Geometry2::Circle(Circle::new(center, radius)?))
}

/// Creates a polyline from two or more points, rejecting zero-length edges.
pub fn create_polyline(points: Vec<Point2>) -> Result<Geometry2> {
    for point in &points {
        Point2::new(point.x, point.y)?;
    }

    if points.windows(2).any(|pair| pair[0] == pair[1]) {
        bail!("polyline points must not contain consecutive duplicates");
    }

    Ok(Geometry2::Polyline(Polyline2::new(points)?))
}

#[cfg(test)]
mod tests {
    use super::{create_circle, create_line, create_polyline, create_rectangle};
    use studio_geometry::{Geometry2, Point2};

    fn point(x: f64, y: f64) -> Point2 {
        Point2 { x, y }
    }

    #[test]
    fn creates_line_from_distinct_points() -> anyhow::Result<()> {
        let geometry = create_line(point(1.0, 2.0), point(4.0, 6.0))?;

        assert!(matches!(geometry, Geometry2::Segment(_)));
        Ok(())
    }

    #[test]
    fn rejects_degenerate_or_non_finite_lines() {
        assert!(create_line(point(1.0, 2.0), point(1.0, 2.0)).is_err());
        assert!(create_line(point(f64::NAN, 0.0), point(1.0, 1.0)).is_err());
    }

    #[test]
    fn creates_rectangle_in_either_corner_order() -> anyhow::Result<()> {
        let forward = create_rectangle(point(1.0, 2.0), point(5.0, 8.0))?;
        let reverse = create_rectangle(point(5.0, 8.0), point(1.0, 2.0))?;

        assert_eq!(forward, reverse);
        assert_eq!(
            forward,
            Geometry2::Rectangle(studio_geometry::Rect::new(point(1.0, 2.0), 4.0, 6.0)?)
        );
        Ok(())
    }

    #[test]
    fn rejects_degenerate_or_non_finite_rectangles() {
        assert!(create_rectangle(point(1.0, 1.0), point(1.0, 5.0)).is_err());
        assert!(create_rectangle(point(0.0, 0.0), point(f64::INFINITY, 2.0)).is_err());
    }

    #[test]
    fn creates_circle_from_center_and_edge() -> anyhow::Result<()> {
        let geometry = create_circle(point(2.0, 3.0), point(5.0, 7.0))?;

        assert_eq!(
            geometry,
            Geometry2::Circle(studio_geometry::Circle::new(point(2.0, 3.0), 5.0)?)
        );
        Ok(())
    }

    #[test]
    fn rejects_degenerate_or_non_finite_circles() {
        assert!(create_circle(point(1.0, 1.0), point(1.0, 1.0)).is_err());
        assert!(create_circle(point(f64::NAN, 0.0), point(1.0, 1.0)).is_err());
    }

    #[test]
    fn creates_polyline_from_multiple_points() -> anyhow::Result<()> {
        let geometry = create_polyline(vec![point(0.0, 0.0), point(2.0, 1.0), point(3.0, 4.0)])?;

        assert!(matches!(geometry, Geometry2::Polyline(_)));
        Ok(())
    }

    #[test]
    fn rejects_invalid_polylines() {
        assert!(create_polyline(Vec::new()).is_err());
        assert!(create_polyline(vec![point(0.0, 0.0)]).is_err());
        assert!(create_polyline(vec![point(0.0, 0.0), point(0.0, 0.0)]).is_err());
        assert!(create_polyline(vec![point(0.0, 0.0), point(f64::INFINITY, 1.0)]).is_err());
    }
}
