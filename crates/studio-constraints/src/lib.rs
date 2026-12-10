use studio_core::Result;
use studio_geometry::{Geometry2, Point2, Rect, Segment2};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SnapMode {
    Grid,
    Endpoint,
    Midpoint,
    Center,
    Intersection,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SnapSettings {
    pub tolerance: f64,
    pub modes: Vec<SnapMode>,
    pub grid_spacing: Option<f64>,
}

impl SnapSettings {
    pub fn new(tolerance: f64, modes: Vec<SnapMode>, grid_spacing: Option<f64>) -> Result<Self> {
        if !tolerance.is_finite() || tolerance <= 0.0 {
            return Err("snap tolerance must be finite and positive".to_owned().into());
        }
        if modes.is_empty() {
            return Err("at least one snap mode must be enabled".to_owned().into());
        }
        for (index, mode) in modes.iter().enumerate() {
            if modes[..index].contains(mode) {
                return Err("snap modes must not contain duplicates".to_owned().into());
            }
        }
        if let Some(spacing) = grid_spacing {
            if !spacing.is_finite() || spacing <= 0.0 {
                return Err("grid spacing must be finite and positive".to_owned().into());
            }
        }
        if modes.contains(&SnapMode::Grid) && grid_spacing.is_none() {
            return Err("grid snapping requires a grid spacing".to_owned().into());
        }
        Ok(Self {
            tolerance,
            modes,
            grid_spacing,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SnapResult {
    pub point: Point2,
    pub mode: SnapMode,
    pub distance: f64,
}

/// Returns the nearest enabled snap candidate within world-space tolerance.
/// Equal-distance candidates retain the order in settings.modes.
pub fn snap_point(
    cursor: Point2,
    geometries: &[Geometry2],
    settings: &SnapSettings,
) -> Result<Option<SnapResult>> {
    validate_settings(settings)?;
    validate_point(cursor)?;
    for geometry in geometries {
        validate_geometry(geometry)?;
    }

    let mut best: Option<SnapResult> = None;
    for mode in &settings.modes {
        for candidate in candidates(*mode, cursor, geometries, settings)? {
            validate_point(candidate)?;
            let distance = (candidate.x - cursor.x).hypot(candidate.y - cursor.y);
            if !distance.is_finite() || distance > settings.tolerance {
                continue;
            }
            if best.is_none_or(|current| distance < current.distance) {
                best = Some(SnapResult {
                    point: candidate,
                    mode: *mode,
                    distance,
                });
            }
        }
    }
    Ok(best)
}

fn candidates(
    mode: SnapMode,
    cursor: Point2,
    geometries: &[Geometry2],
    settings: &SnapSettings,
) -> Result<Vec<Point2>> {
    let mut points = Vec::new();
    match mode {
        SnapMode::Grid => {
            let spacing = settings
                .grid_spacing
                .ok_or_else(|| "grid snapping requires a grid spacing".to_owned())?;
            let point = Point2 {
                x: (cursor.x / spacing).round() * spacing,
                y: (cursor.y / spacing).round() * spacing,
            };
            validate_point(point)?;
            points.push(point);
        }
        SnapMode::Endpoint => {
            for geometry in geometries {
                match geometry {
                    Geometry2::Point(point) => points.push(*point),
                    Geometry2::Segment(segment) => {
                        points.extend([segment.start, segment.end]);
                    }
                    Geometry2::Rectangle(rect) => points.extend(rect_corners(*rect)),
                    Geometry2::Polyline(polyline) => points.extend(polyline.points.iter().copied()),
                    Geometry2::Circle(_) => {}
                }
            }
        }
        SnapMode::Midpoint => {
            for geometry in geometries {
                match geometry {
                    Geometry2::Segment(segment) => {
                        points.push(midpoint(segment.start, segment.end))
                    }
                    Geometry2::Rectangle(rect) => {
                        let corners = rect_corners(*rect);
                        for (index, start) in corners.iter().copied().enumerate() {
                            points.push(midpoint(start, corners[(index + 1) % 4]));
                        }
                    }
                    Geometry2::Polyline(polyline) => {
                        for pair in polyline.points.windows(2) {
                            points.push(midpoint(pair[0], pair[1]));
                        }
                    }
                    Geometry2::Point(_) | Geometry2::Circle(_) => {}
                }
            }
        }
        SnapMode::Center => {
            for geometry in geometries {
                match geometry {
                    Geometry2::Rectangle(rect) => points.push(rect_center(*rect)),
                    Geometry2::Circle(circle) => points.push(circle.center),
                    Geometry2::Point(_) | Geometry2::Segment(_) | Geometry2::Polyline(_) => {}
                }
            }
        }
        SnapMode::Intersection => {
            let segments = geometry_segments(geometries);
            for first in 0..segments.len() {
                for second in first + 1..segments.len() {
                    if let Some(point) = segment_intersection(segments[first], segments[second])? {
                        points.push(point);
                    }
                }
            }
        }
    }
    Ok(points)
}

fn validate_settings(settings: &SnapSettings) -> Result<()> {
    if !settings.tolerance.is_finite() || settings.tolerance <= 0.0 {
        return Err("snap tolerance must be finite and positive".to_owned().into());
    }
    if settings.modes.is_empty() {
        return Err("at least one snap mode must be enabled".to_owned().into());
    }
    for (index, mode) in settings.modes.iter().enumerate() {
        if settings.modes[..index].contains(mode) {
            return Err("snap modes must not contain duplicates".to_owned().into());
        }
    }
    if let Some(spacing) = settings.grid_spacing {
        if !spacing.is_finite() || spacing <= 0.0 {
            return Err("grid spacing must be finite and positive".to_owned().into());
        }
    }
    if settings.modes.contains(&SnapMode::Grid) && settings.grid_spacing.is_none() {
        return Err("grid snapping requires a grid spacing".to_owned().into());
    }
    Ok(())
}

fn validate_point(point: Point2) -> Result<()> {
    if !point.x.is_finite() || !point.y.is_finite() {
        return Err("snap coordinates must be finite".to_owned().into());
    }
    Ok(())
}

fn validate_geometry(geometry: &Geometry2) -> Result<()> {
    match geometry {
        Geometry2::Point(point) => validate_point(*point),
        Geometry2::Segment(segment) => {
            validate_point(segment.start)?;
            validate_point(segment.end)
        }
        Geometry2::Rectangle(rect) => {
            validate_point(rect.origin)?;
            if !rect.width.is_finite()
                || !rect.height.is_finite()
                || rect.width < 0.0
                || rect.height < 0.0
                || !(rect.origin.x + rect.width).is_finite()
                || !(rect.origin.y + rect.height).is_finite()
            {
                return Err(
                    "rectangle dimensions and bounds must be finite and non-negative".into(),
                );
            }
            Ok(())
        }
        Geometry2::Circle(circle) => {
            validate_point(circle.center)?;
            if !circle.radius.is_finite()
                || circle.radius <= 0.0
                || !(circle.center.x - circle.radius).is_finite()
                || !(circle.center.x + circle.radius).is_finite()
                || !(circle.center.y - circle.radius).is_finite()
                || !(circle.center.y + circle.radius).is_finite()
            {
                return Err("circle radius and bounds must be finite and valid".to_owned().into());
            }
            Ok(())
        }
        Geometry2::Polyline(polyline) => {
            if polyline.points.len() < 2 {
                return Err("a polyline must contain at least two points".to_owned().into());
            }
            for point in &polyline.points {
                validate_point(*point)?;
            }
            Ok(())
        }
    }
}

fn rect_corners(rect: Rect) -> [Point2; 4] {
    let right = rect.origin.x + rect.width;
    let top = rect.origin.y + rect.height;
    [
        rect.origin,
        Point2 {
            x: right,
            y: rect.origin.y,
        },
        Point2 { x: right, y: top },
        Point2 {
            x: rect.origin.x,
            y: top,
        },
    ]
}

fn rect_center(rect: Rect) -> Point2 {
    Point2 {
        x: rect.origin.x + rect.width / 2.0,
        y: rect.origin.y + rect.height / 2.0,
    }
}

fn midpoint(a: Point2, b: Point2) -> Point2 {
    Point2 {
        x: a.x / 2.0 + b.x / 2.0,
        y: a.y / 2.0 + b.y / 2.0,
    }
}

fn geometry_segments(geometries: &[Geometry2]) -> Vec<Segment2> {
    let mut segments = Vec::new();
    for geometry in geometries {
        match geometry {
            Geometry2::Segment(segment) => segments.push(*segment),
            Geometry2::Rectangle(rect) => {
                let corners = rect_corners(*rect);
                for (index, start) in corners.iter().copied().enumerate() {
                    segments.push(Segment2 {
                        start,
                        end: corners[(index + 1) % 4],
                    });
                }
            }
            Geometry2::Polyline(polyline) => {
                for pair in polyline.points.windows(2) {
                    segments.push(Segment2 {
                        start: pair[0],
                        end: pair[1],
                    });
                }
            }
            Geometry2::Point(_) | Geometry2::Circle(_) => {}
        }
    }
    segments
}

fn cross(ax: f64, ay: f64, bx: f64, by: f64) -> f64 {
    ax * by - ay * bx
}

fn segment_intersection(a: Segment2, b: Segment2) -> Result<Option<Point2>> {
    let (rx, ry) = (a.end.x - a.start.x, a.end.y - a.start.y);
    let (sx, sy) = (b.end.x - b.start.x, b.end.y - b.start.y);
    let denominator = cross(rx, ry, sx, sy);
    if !denominator.is_finite() {
        return Err("segment intersection calculation overflowed".to_owned().into());
    }
    if denominator == 0.0 {
        return Ok(None);
    }

    let (qpx, qpy) = (b.start.x - a.start.x, b.start.y - a.start.y);
    let t = cross(qpx, qpy, sx, sy) / denominator;
    let u = cross(qpx, qpy, rx, ry) / denominator;
    if !t.is_finite() || !u.is_finite() {
        return Err("segment intersection calculation overflowed".to_owned().into());
    }
    if !(0.0..=1.0).contains(&t) || !(0.0..=1.0).contains(&u) {
        return Ok(None);
    }

    let point = Point2 {
        x: a.start.x + t * rx,
        y: a.start.y + t * ry,
    };
    validate_point(point)?;
    Ok(Some(point))
}

#[cfg(test)]
mod tests {
    use super::{snap_point, SnapMode, SnapSettings};
    use studio_geometry::{Circle, Geometry2, Point2, Polyline2, Rect, Segment2};

    fn p(x: f64, y: f64) -> Point2 {
        Point2 { x, y }
    }

    fn config(tolerance: f64, mode: SnapMode) -> studio_core::Result<SnapSettings> {
        SnapSettings::new(
            tolerance,
            vec![mode],
            (mode == SnapMode::Grid).then_some(10.0),
        )
    }

    #[test]
    fn grid_snap_respects_world_tolerance() -> studio_core::Result<()> {
        let settings = config(1.0, SnapMode::Grid)?;
        let result = snap_point(p(10.4, 9.8), &[], &settings)?;
        assert_eq!(
            result.ok_or_else(|| "missing snap".to_owned())?.point,
            p(10.0, 10.0)
        );
        assert!(snap_point(p(10.5, 9.8), &[], &config(0.2, SnapMode::Grid)?)?.is_none());
        Ok(())
    }

    #[test]
    fn endpoint_snap_supports_points_segments_rectangles_and_polylines() -> studio_core::Result<()>
    {
        let segment = Geometry2::Segment(Segment2::new(p(2.0, 3.0), p(8.0, 3.0))?);
        let polyline = Geometry2::Polyline(Polyline2::new(vec![p(1.0, 1.0), p(4.0, 1.0)])?);
        let settings = config(0.2, SnapMode::Endpoint)?;
        let result = snap_point(p(2.1, 3.0), &[segment, polyline], &settings)?;
        assert_eq!(
            result.ok_or_else(|| "missing endpoint".to_owned())?.point,
            p(2.0, 3.0)
        );
        Ok(())
    }

    #[test]
    fn midpoint_snap_supports_segments_rectangles_and_polylines() -> studio_core::Result<()> {
        let segment = Geometry2::Segment(Segment2::new(p(0.0, 0.0), p(4.0, 2.0))?);
        let settings = config(0.2, SnapMode::Midpoint)?;
        let result = snap_point(p(2.1, 1.0), &[segment], &settings)?;
        assert_eq!(
            result.ok_or_else(|| "missing midpoint".to_owned())?.point,
            p(2.0, 1.0)
        );
        Ok(())
    }

    #[test]
    fn center_snap_supports_rectangles_and_circles() -> studio_core::Result<()> {
        let rect = Geometry2::Rectangle(Rect::new(p(0.0, 0.0), 8.0, 4.0)?);
        let circle = Geometry2::Circle(Circle::new(p(20.0, 10.0), 3.0)?);
        let settings = config(0.2, SnapMode::Center)?;
        let rect_result = snap_point(p(4.1, 2.0), &[rect], &settings)?;
        let circle_result = snap_point(p(20.1, 10.0), &[circle], &settings)?;
        assert_eq!(
            rect_result
                .ok_or_else(|| "missing rectangle center".to_owned())?
                .point,
            p(4.0, 2.0)
        );
        assert_eq!(
            circle_result
                .ok_or_else(|| "missing circle center".to_owned())?
                .point,
            p(20.0, 10.0)
        );
        Ok(())
    }

    #[test]
    fn intersection_snap_finds_crossing_segments() -> studio_core::Result<()> {
        let horizontal = Geometry2::Segment(Segment2::new(p(0.0, 5.0), p(10.0, 5.0))?);
        let vertical = Geometry2::Segment(Segment2::new(p(4.0, 0.0), p(4.0, 10.0))?);
        let settings = config(0.2, SnapMode::Intersection)?;
        let result = snap_point(p(4.1, 5.0), &[horizontal, vertical], &settings)?;
        assert_eq!(
            result
                .ok_or_else(|| "missing intersection".to_owned())?
                .point,
            p(4.0, 5.0)
        );
        Ok(())
    }

    #[test]
    fn intersection_snap_supports_rectangle_edges() -> studio_core::Result<()> {
        let rect = Geometry2::Rectangle(Rect::new(p(0.0, 0.0), 6.0, 6.0)?);
        let line = Geometry2::Segment(Segment2::new(p(3.0, -2.0), p(3.0, 2.0))?);
        let settings = config(0.1, SnapMode::Intersection)?;
        let result = snap_point(p(3.0, 0.1), &[rect, line], &settings)?;
        assert_eq!(
            result
                .ok_or_else(|| "missing rectangle intersection".to_owned())?
                .point,
            p(3.0, 0.0)
        );
        Ok(())
    }

    #[test]
    fn chooses_nearest_candidate_and_reports_distance() -> studio_core::Result<()> {
        let geometries = [Geometry2::Point(p(1.0, 0.0)), Geometry2::Point(p(1.5, 0.0))];
        let result = snap_point(p(1.4, 0.0), &geometries, &config(1.0, SnapMode::Endpoint)?)?;
        let result = result.ok_or_else(|| "missing point snap".to_owned())?;
        assert_eq!(result.point, p(1.5, 0.0));
        assert!((result.distance - 0.1).abs() < 1e-12);
        Ok(())
    }

    #[test]
    fn validates_settings_and_input_geometry() -> studio_core::Result<()> {
        assert!(SnapSettings::new(0.0, vec![SnapMode::Endpoint], None).is_err());
        assert!(SnapSettings::new(f64::NAN, vec![SnapMode::Endpoint], None).is_err());
        assert!(SnapSettings::new(1.0, Vec::new(), None).is_err());
        assert!(SnapSettings::new(1.0, vec![SnapMode::Grid], None).is_err());
        assert!(SnapSettings::new(1.0, vec![SnapMode::Grid], Some(0.0)).is_err());
        assert!(
            SnapSettings::new(1.0, vec![SnapMode::Endpoint, SnapMode::Endpoint], None).is_err()
        );
        let invalid = Geometry2::Point(p(f64::INFINITY, 0.0));
        assert!(snap_point(p(0.0, 0.0), &[invalid], &config(1.0, SnapMode::Endpoint)?).is_err());
        Ok(())
    }
}
