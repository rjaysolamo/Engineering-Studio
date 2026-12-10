//! Platform-independent creation and selection tools for 2D drawing geometry.

use anyhow::bail;
use studio_core::Result;
use studio_geometry::{Circle, Geometry2, Point2, Polyline2, Rect, Segment2};
use studio_render::{ScreenPoint, Viewport};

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

/// Returns the index of the nearest geometry within a world-space tolerance.
///
/// Geometry is evaluated in input order. When distances are equal, the later
/// item wins, matching the usual drafting convention that later items render
/// above earlier ones. Tolerance is measured in the document's model units.
pub fn hit_test(geometries: &[Geometry2], point: Point2, tolerance: f64) -> Result<Option<usize>> {
    point.validate()?;
    if !tolerance.is_finite() || tolerance < 0.0 {
        bail!("hit-test tolerance must be finite and non-negative");
    }

    let mut nearest = None;
    let mut nearest_distance = tolerance;

    for (index, geometry) in geometries.iter().enumerate() {
        geometry.validate()?;
        let distance = distance_to_geometry(point, geometry);
        if distance.is_finite() && distance <= nearest_distance {
            nearest = Some(index);
            nearest_distance = distance;
        }
    }

    Ok(nearest)
}

/// Hit-tests a screen-space pointer using a tolerance measured in pixels.
///
/// The pointer is converted to world-space millimeters and the pixel tolerance
/// is scaled by the viewport zoom before delegating to [`hit_test`].
pub fn hit_test_screen(
    geometries: &[Geometry2],
    point: ScreenPoint,
    viewport: Viewport,
    tolerance_pixels: f64,
) -> Result<Option<usize>> {
    if !tolerance_pixels.is_finite() || tolerance_pixels < 0.0 {
        bail!("screen hit-test tolerance must be finite and non-negative");
    }

    let world_point = viewport.inverse_transform_point(point)?;
    let world_tolerance = tolerance_pixels / viewport.pixels_per_mm();
    hit_test(geometries, world_point, world_tolerance)
}

/// Determines whether marquee selection requires full containment or any overlap.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SelectionMode {
    /// Select only geometries fully contained by the marquee.
    Window,
    /// Select geometries that touch or cross the marquee.
    Crossing,
}

/// Selects geometry indices inside a world-space rectangular marquee.
///
/// The two corners may be supplied in either order. Boundary contact counts
/// as a match in both modes. Results retain the input geometry order.
pub fn select_in_rectangle(
    geometries: &[Geometry2],
    first_corner: Point2,
    opposite_corner: Point2,
    mode: SelectionMode,
) -> Result<Vec<usize>> {
    first_corner.validate()?;
    opposite_corner.validate()?;
    let min_x = first_corner.x.min(opposite_corner.x);
    let min_y = first_corner.y.min(opposite_corner.y);
    let width = first_corner.x.max(opposite_corner.x) - min_x;
    let height = first_corner.y.max(opposite_corner.y) - min_y;
    if width <= 0.0 || height <= 0.0 {
        bail!("selection rectangle must have positive width and height");
    }
    let selection = Rect::new(Point2::new(min_x, min_y)?, width, height)?;
    let mut selected = Vec::new();

    for (index, geometry) in geometries.iter().enumerate() {
        geometry.validate()?;
        let matches = match mode {
            SelectionMode::Window => geometry_inside_rect(geometry, selection),
            SelectionMode::Crossing => geometry_intersects_rect(geometry, selection),
        };
        if matches {
            selected.push(index);
        }
    }

    Ok(selected)
}

fn rect_contains_point(rect: Rect, point: Point2) -> bool {
    point.x >= rect.origin.x
        && point.x <= rect.origin.x + rect.width
        && point.y >= rect.origin.y
        && point.y <= rect.origin.y + rect.height
}

fn rects_intersect(first: Rect, second: Rect) -> bool {
    first.origin.x <= second.origin.x + second.width
        && first.origin.x + first.width >= second.origin.x
        && first.origin.y <= second.origin.y + second.height
        && first.origin.y + first.height >= second.origin.y
}

fn rect_corners(rect: Rect) -> [Point2; 4] {
    [
        rect.origin,
        Point2 {
            x: rect.origin.x + rect.width,
            y: rect.origin.y,
        },
        Point2 {
            x: rect.origin.x + rect.width,
            y: rect.origin.y + rect.height,
        },
        Point2 {
            x: rect.origin.x,
            y: rect.origin.y + rect.height,
        },
    ]
}

fn geometry_inside_rect(geometry: &Geometry2, rect: Rect) -> bool {
    match geometry {
        Geometry2::Point(point) => rect_contains_point(rect, *point),
        Geometry2::Segment(segment) => {
            rect_contains_point(rect, segment.start) && rect_contains_point(rect, segment.end)
        }
        Geometry2::Rectangle(rectangle) => rect_corners(*rectangle)
            .into_iter()
            .all(|point| rect_contains_point(rect, point)),
        Geometry2::Circle(circle) => {
            circle.center.x - circle.radius >= rect.origin.x
                && circle.center.x + circle.radius <= rect.origin.x + rect.width
                && circle.center.y - circle.radius >= rect.origin.y
                && circle.center.y + circle.radius <= rect.origin.y + rect.height
        }
        Geometry2::Polyline(polyline) => polyline
            .points
            .iter()
            .all(|point| rect_contains_point(rect, *point)),
    }
}

fn geometry_intersects_rect(geometry: &Geometry2, rect: Rect) -> bool {
    match geometry {
        Geometry2::Point(point) => rect_contains_point(rect, *point),
        Geometry2::Segment(segment) => segment_intersects_rect(segment.start, segment.end, rect),
        Geometry2::Rectangle(rectangle) => rects_intersect(*rectangle, rect),
        Geometry2::Circle(circle) => {
            let closest_x = circle
                .center
                .x
                .clamp(rect.origin.x, rect.origin.x + rect.width);
            let closest_y = circle
                .center
                .y
                .clamp(rect.origin.y, rect.origin.y + rect.height);
            (circle.center.x - closest_x).hypot(circle.center.y - closest_y) <= circle.radius
        }
        Geometry2::Polyline(polyline) => polyline
            .points
            .windows(2)
            .any(|pair| segment_intersects_rect(pair[0], pair[1], rect)),
    }
}

fn segment_intersects_rect(start: Point2, end: Point2, rect: Rect) -> bool {
    let dx = end.x - start.x;
    let dy = end.y - start.y;
    let mut minimum = 0.0_f64;
    let mut maximum = 1.0_f64;
    let bounds = [
        (-dx, start.x - rect.origin.x),
        (dx, rect.origin.x + rect.width - start.x),
        (-dy, start.y - rect.origin.y),
        (dy, rect.origin.y + rect.height - start.y),
    ];

    for (p, q) in bounds {
        if p == 0.0 {
            if q < 0.0 {
                return false;
            }
            continue;
        }
        let ratio = q / p;
        if p < 0.0 {
            minimum = minimum.max(ratio);
        } else {
            maximum = maximum.min(ratio);
        }
        if minimum > maximum {
            return false;
        }
    }
    true
}

fn distance_to_geometry(point: Point2, geometry: &Geometry2) -> f64 {
    match geometry {
        Geometry2::Point(target) => point_distance(point, *target),
        Geometry2::Segment(segment) => point_segment_distance(point, segment.start, segment.end),
        Geometry2::Rectangle(rectangle) => {
            let first = rectangle.origin;
            let second = Point2 {
                x: first.x + rectangle.width,
                y: first.y,
            };
            let third = Point2 {
                x: first.x + rectangle.width,
                y: first.y + rectangle.height,
            };
            let fourth = Point2 {
                x: first.x,
                y: first.y + rectangle.height,
            };
            [
                point_segment_distance(point, first, second),
                point_segment_distance(point, second, third),
                point_segment_distance(point, third, fourth),
                point_segment_distance(point, fourth, first),
            ]
            .into_iter()
            .fold(f64::INFINITY, f64::min)
        }
        Geometry2::Circle(circle) => (point_distance(point, circle.center) - circle.radius).abs(),
        Geometry2::Polyline(polyline) => polyline
            .points
            .windows(2)
            .map(|pair| point_segment_distance(point, pair[0], pair[1]))
            .fold(f64::INFINITY, f64::min),
    }
}

fn point_distance(first: Point2, second: Point2) -> f64 {
    (first.x - second.x).hypot(first.y - second.y)
}

fn point_segment_distance(point: Point2, start: Point2, end: Point2) -> f64 {
    let dx = end.x - start.x;
    let dy = end.y - start.y;
    let length = dx.hypot(dy);
    if !length.is_finite() {
        return f64::INFINITY;
    }
    if length == 0.0 {
        return point_distance(point, start);
    }

    let unit_x = dx / length;
    let unit_y = dy / length;
    let offset_x = point.x - start.x;
    let offset_y = point.y - start.y;
    let projection = (offset_x * unit_x + offset_y * unit_y).clamp(0.0, length);
    let closest = Point2 {
        x: start.x + projection * unit_x,
        y: start.y + projection * unit_y,
    };
    point_distance(point, closest)
}

#[cfg(test)]
mod tests {
    use super::{
        create_circle, create_line, create_polyline, create_rectangle, hit_test, hit_test_screen,
        select_in_rectangle, SelectionMode,
    };
    use studio_geometry::{Circle, Geometry2, Point2, Polyline2, Rect, Segment2};
    use studio_render::{ScreenPoint, Viewport, YAxisDirection};

    fn point(x: f64, y: f64) -> Point2 {
        Point2 { x, y }
    }

    fn rectangle() -> anyhow::Result<Geometry2> {
        Ok(Geometry2::Rectangle(Rect::new(point(0.0, 0.0), 10.0, 8.0)?))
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
            Geometry2::Rectangle(Rect::new(point(1.0, 2.0), 4.0, 6.0)?)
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
            Geometry2::Circle(Circle::new(point(2.0, 3.0), 5.0)?)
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

    #[test]
    fn hit_tests_each_geometry_type() -> anyhow::Result<()> {
        let geometries = vec![
            Geometry2::Point(point(2.0, 2.0)),
            Geometry2::Segment(Segment2::new(point(0.0, 0.0), point(10.0, 0.0))?),
            Geometry2::Rectangle(Rect::new(point(100.0, 100.0), 10.0, 8.0)?),
            Geometry2::Circle(Circle::new(point(20.0, 0.0), 5.0)?),
            Geometry2::Polyline(Polyline2::new(vec![point(30.0, 0.0), point(40.0, 0.0)])?),
        ];

        assert_eq!(hit_test(&geometries, point(2.0, 2.0), 0.1)?, Some(0));
        assert_eq!(hit_test(&geometries, point(5.0, 0.5), 0.5)?, Some(1));
        assert_eq!(hit_test(&geometries, point(5.0, 0.0), 0.1)?, Some(1));
        assert_eq!(hit_test(&geometries, point(105.0, 100.0), 0.1)?, Some(2));
        assert_eq!(hit_test(&geometries, point(25.0, 0.0), 0.1)?, Some(3));
        assert_eq!(hit_test(&geometries, point(35.0, 0.5), 0.5)?, Some(4));
        Ok(())
    }

    #[test]
    fn chooses_nearest_geometry_and_latest_on_ties() -> anyhow::Result<()> {
        let geometries = vec![
            Geometry2::Point(point(0.0, 0.0)),
            Geometry2::Point(point(2.0, 0.0)),
            Geometry2::Point(point(0.0, 0.0)),
        ];

        assert_eq!(hit_test(&geometries, point(1.8, 0.0), 2.0)?, Some(1));
        assert_eq!(hit_test(&geometries, point(0.0, 0.0), 0.0)?, Some(2));
        Ok(())
    }

    #[test]
    fn respects_tolerance_and_empty_input() -> anyhow::Result<()> {
        let geometries = vec![Geometry2::Point(point(1.0, 1.0))];

        assert_eq!(hit_test(&geometries, point(1.0, 2.0), 1.0)?, Some(0));
        assert_eq!(hit_test(&geometries, point(1.0, 2.01), 1.0)?, None);
        assert_eq!(hit_test(&[], point(0.0, 0.0), 1.0)?, None);
        Ok(())
    }

    #[test]
    fn rejects_invalid_query_and_tolerance() {
        assert!(hit_test(&[], point(f64::NAN, 0.0), 1.0).is_err());
        assert!(hit_test(&[], point(0.0, 0.0), -1.0).is_err());
        assert!(hit_test(&[], point(0.0, 0.0), f64::INFINITY).is_err());
    }

    fn viewport(scale: f64, direction: YAxisDirection) -> anyhow::Result<Viewport> {
        Viewport::new(ScreenPoint::new(100.0, 200.0)?, scale, direction)
    }

    #[test]
    fn screen_hit_testing_is_consistent_across_zoom_levels() -> anyhow::Result<()> {
        let geometries = vec![Geometry2::Segment(Segment2::new(
            point(0.0, 0.0),
            point(20.0, 0.0),
        )?)];

        for scale in [0.5, 1.0, 2.0, 8.0] {
            let viewport = viewport(scale, YAxisDirection::Down)?;
            let pointer = ScreenPoint::new(110.0, 200.0 + 3.0)?;
            assert_eq!(hit_test_screen(&geometries, pointer, viewport, 2.0)?, None);

            let pointer = ScreenPoint::new(110.0, 200.0 + 1.0)?;
            assert_eq!(
                hit_test_screen(&geometries, pointer, viewport, 2.0)?,
                Some(0)
            );
        }
        Ok(())
    }

    #[test]
    fn screen_hit_testing_supports_both_y_axis_directions() -> anyhow::Result<()> {
        let geometries = vec![Geometry2::Point(point(5.0, 4.0))];

        for direction in [YAxisDirection::Down, YAxisDirection::Up] {
            let viewport = viewport(2.0, direction)?;
            let pointer = viewport.transform_point(point(5.0, 4.0))?;
            assert_eq!(
                hit_test_screen(&geometries, pointer, viewport, 0.0)?,
                Some(0)
            );
        }
        Ok(())
    }

    #[test]
    fn screen_hit_testing_rejects_invalid_tolerance() -> anyhow::Result<()> {
        let viewport = viewport(1.0, YAxisDirection::Down)?;
        let pointer = ScreenPoint::new(100.0, 200.0)?;

        assert!(hit_test_screen(&[], pointer, viewport, -1.0).is_err());
        assert!(hit_test_screen(&[], pointer, viewport, f64::NAN).is_err());
        assert!(hit_test_screen(&[], pointer, viewport, f64::INFINITY).is_err());
        Ok(())
    }

    #[test]
    fn rectangle_hit_testing_targets_the_outline() -> anyhow::Result<()> {
        let geometries = vec![rectangle()?];

        assert_eq!(hit_test(&geometries, point(5.0, 4.0), 0.1)?, None);
        assert_eq!(hit_test(&geometries, point(5.0, 0.0), 0.1)?, Some(0));
        Ok(())
    }

    #[test]
    fn window_and_crossing_selection_distinguish_containment_from_overlap() -> anyhow::Result<()> {
        let geometries = vec![
            Geometry2::Point(point(5.0, 5.0)),
            Geometry2::Segment(Segment2::new(point(-2.0, 5.0), point(12.0, 5.0))?),
            Geometry2::Rectangle(Rect::new(point(2.0, 2.0), 2.0, 2.0)?),
            Geometry2::Circle(Circle::new(point(9.0, 5.0), 2.0)?),
            Geometry2::Polyline(Polyline2::new(vec![point(1.0, 1.0), point(3.0, 3.0)])?),
            Geometry2::Point(point(20.0, 20.0)),
        ];

        assert_eq!(
            select_in_rectangle(
                &geometries,
                point(0.0, 0.0),
                point(10.0, 10.0),
                SelectionMode::Window
            )?,
            vec![0, 2, 4]
        );
        assert_eq!(
            select_in_rectangle(
                &geometries,
                point(10.0, 10.0),
                point(0.0, 0.0),
                SelectionMode::Crossing
            )?,
            vec![0, 1, 2, 3, 4]
        );
        Ok(())
    }

    #[test]
    fn crossing_selection_includes_boundary_contact() -> anyhow::Result<()> {
        let geometries = vec![
            Geometry2::Segment(Segment2::new(point(-2.0, 0.0), point(12.0, 0.0))?),
            Geometry2::Circle(Circle::new(point(12.0, 5.0), 2.0)?),
            Geometry2::Point(point(11.0, 5.0)),
        ];

        assert_eq!(
            select_in_rectangle(
                &geometries,
                point(0.0, 0.0),
                point(10.0, 10.0),
                SelectionMode::Crossing
            )?,
            vec![0, 1]
        );
        Ok(())
    }

    #[test]
    fn marquee_selection_rejects_invalid_rectangles_and_geometry() {
        assert!(select_in_rectangle(
            &[],
            point(0.0, 0.0),
            point(0.0, 10.0),
            SelectionMode::Window
        )
        .is_err());
        assert!(select_in_rectangle(
            &[],
            point(0.0, 0.0),
            point(f64::INFINITY, 10.0),
            SelectionMode::Window
        )
        .is_err());
        assert!(select_in_rectangle(
            &[Geometry2::Point(point(f64::NAN, 0.0))],
            point(0.0, 0.0),
            point(10.0, 10.0),
            SelectionMode::Crossing
        )
        .is_err());
        assert!(select_in_rectangle(
            &[],
            point(0.0, -f64::MAX),
            point(10.0, f64::MAX),
            SelectionMode::Crossing
        )
        .is_err());
    }
}
