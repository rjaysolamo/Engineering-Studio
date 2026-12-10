//! Validated world-to-screen transforms and platform-neutral render primitives.

use anyhow::bail;
use studio_core::Result;
use studio_geometry::{Geometry2, Point2};

use crate::{Color, RenderScene, RenderStyle};

/// Direction in which positive world-space Y is displayed on screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum YAxisDirection {
    /// Positive Y moves down the screen, as in most raster coordinate systems.
    Down,
    /// Positive Y moves up the screen, as in Cartesian coordinates.
    Up,
}

impl YAxisDirection {
    fn factor(self) -> f64 {
        match self {
            Self::Down => 1.0,
            Self::Up => -1.0,
        }
    }
}

/// A finite point in screen-space pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ScreenPoint {
    x: f64,
    y: f64,
}

impl ScreenPoint {
    pub fn new(x: f64, y: f64) -> Result<Self> {
        if !x.is_finite() || !y.is_finite() {
            bail!("screen coordinates must be finite");
        }

        Ok(Self { x, y })
    }

    pub fn x(self) -> f64 {
        self.x
    }

    pub fn y(self) -> f64 {
        self.y
    }
}

/// Style converted from millimeters to screen-space pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ScreenStyle {
    stroke: Color,
    fill: Option<Color>,
    stroke_width: f64,
}

impl ScreenStyle {
    pub fn stroke(self) -> Color {
        self.stroke
    }

    pub fn fill(self) -> Option<Color> {
        self.fill
    }

    pub fn stroke_width(self) -> f64 {
        self.stroke_width
    }
}

impl ScreenStyle {
    fn from_style(style: RenderStyle, scale: f64) -> Result<Self> {
        let stroke_width = style.stroke_width() * scale;
        if !stroke_width.is_finite() || stroke_width <= 0.0 {
            bail!("transformed stroke width must be finite and positive");
        }

        Ok(Self {
            stroke: style.stroke(),
            fill: style.fill(),
            stroke_width,
        })
    }
}

/// Screen-space geometry emitted in scene order for a platform renderer.
#[derive(Debug, Clone, PartialEq)]
pub enum RenderPrimitive {
    Point {
        center: ScreenPoint,
        style: ScreenStyle,
    },
    Segment {
        start: ScreenPoint,
        end: ScreenPoint,
        style: ScreenStyle,
    },
    Rectangle {
        origin: ScreenPoint,
        width: f64,
        height: f64,
        style: ScreenStyle,
    },
    Circle {
        center: ScreenPoint,
        radius: f64,
        style: ScreenStyle,
    },
    Polyline {
        points: Vec<ScreenPoint>,
        style: ScreenStyle,
    },
}

/// Maps world-space millimeters into screen-space pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Viewport {
    origin: ScreenPoint,
    pixels_per_mm: f64,
    y_axis: YAxisDirection,
}

impl Viewport {
    pub fn new(origin: ScreenPoint, pixels_per_mm: f64, y_axis: YAxisDirection) -> Result<Self> {
        if !pixels_per_mm.is_finite() || pixels_per_mm <= 0.0 {
            bail!("viewport scale must be finite and positive");
        }

        Ok(Self {
            origin,
            pixels_per_mm,
            y_axis,
        })
    }

    pub fn origin(self) -> ScreenPoint {
        self.origin
    }

    pub fn pixels_per_mm(self) -> f64 {
        self.pixels_per_mm
    }

    pub fn y_axis(self) -> YAxisDirection {
        self.y_axis
    }

    pub fn transform_point(self, point: Point2) -> Result<ScreenPoint> {
        let x = self.origin.x + point.x * self.pixels_per_mm;
        let y = self.origin.y + point.y * self.pixels_per_mm * self.y_axis.factor();
        ScreenPoint::new(x, y)
    }

    /// Maps a screen-space pixel position back into world-space millimeters.
    pub fn inverse_transform_point(self, point: ScreenPoint) -> Result<Point2> {
        let x = (point.x - self.origin.x) / self.pixels_per_mm;
        let y = (point.y - self.origin.y) / (self.pixels_per_mm * self.y_axis.factor());
        Point2::new(x, y)
    }

    pub fn render_scene(self, scene: &RenderScene) -> Result<Vec<RenderPrimitive>> {
        scene
            .items()
            .iter()
            .map(|item| {
                let style = ScreenStyle::from_style(item.style(), self.pixels_per_mm)?;
                let primitive = match item.geometry() {
                    Geometry2::Point(point) => RenderPrimitive::Point {
                        center: self.transform_point(*point)?,
                        style,
                    },
                    Geometry2::Segment(segment) => RenderPrimitive::Segment {
                        start: self.transform_point(segment.start)?,
                        end: self.transform_point(segment.end)?,
                        style,
                    },
                    Geometry2::Rectangle(rectangle) => {
                        let first = self.transform_point(rectangle.origin)?;
                        let opposite = self.transform_point(Point2 {
                            x: rectangle.origin.x + rectangle.width,
                            y: rectangle.origin.y + rectangle.height,
                        })?;
                        let width = (opposite.x - first.x).abs();
                        let height = (opposite.y - first.y).abs();
                        if !width.is_finite() || !height.is_finite() {
                            bail!("transformed rectangle dimensions must be finite");
                        }

                        RenderPrimitive::Rectangle {
                            origin: ScreenPoint::new(
                                first.x.min(opposite.x),
                                first.y.min(opposite.y),
                            )?,
                            width,
                            height,
                            style,
                        }
                    }
                    Geometry2::Circle(circle) => {
                        let radius = circle.radius * self.pixels_per_mm;
                        if !radius.is_finite() || radius <= 0.0 {
                            bail!("transformed circle radius must be finite and positive");
                        }

                        RenderPrimitive::Circle {
                            center: self.transform_point(circle.center)?,
                            radius,
                            style,
                        }
                    }
                    Geometry2::Polyline(polyline) => RenderPrimitive::Polyline {
                        points: polyline
                            .points
                            .iter()
                            .map(|point| self.transform_point(*point))
                            .collect::<Result<Vec<_>>>()?,
                        style,
                    },
                };

                Ok(primitive)
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::{RenderPrimitive, ScreenPoint, Viewport, YAxisDirection};
    use crate::{Color, RenderItem, RenderScene, RenderStyle};
    use studio_geometry::{Circle, Geometry2, Point2, Polyline2, Rect, Segment2};

    fn point(x: f64, y: f64) -> anyhow::Result<Point2> {
        Point2::new(x, y)
    }

    fn style() -> anyhow::Result<RenderStyle> {
        RenderStyle::new(Color::new(0.1, 0.2, 0.3, 1.0)?, None, 0.5)
    }

    fn viewport(direction: YAxisDirection) -> anyhow::Result<Viewport> {
        Viewport::new(ScreenPoint::new(100.0, 200.0)?, 2.0, direction)
    }

    #[test]
    fn transforms_world_points_with_downward_y() -> anyhow::Result<()> {
        let screen = viewport(YAxisDirection::Down)?.transform_point(point(3.0, 4.0)?)?;

        assert_eq!(screen, ScreenPoint::new(106.0, 208.0)?);
        Ok(())
    }

    #[test]
    fn transforms_world_points_with_upward_y() -> anyhow::Result<()> {
        let screen = viewport(YAxisDirection::Up)?.transform_point(point(3.0, 4.0)?)?;

        assert_eq!(screen, ScreenPoint::new(106.0, 192.0)?);
        Ok(())
    }

    #[test]
    fn inverse_transforms_world_points_with_downward_y() -> anyhow::Result<()> {
        let screen = ScreenPoint::new(106.0, 208.0)?;
        let world = viewport(YAxisDirection::Down)?.inverse_transform_point(screen)?;

        assert_eq!(world, point(3.0, 4.0)?);
        Ok(())
    }

    #[test]
    fn inverse_transforms_world_points_with_upward_y() -> anyhow::Result<()> {
        let screen = ScreenPoint::new(106.0, 192.0)?;
        let world = viewport(YAxisDirection::Up)?.inverse_transform_point(screen)?;

        assert_eq!(world, point(3.0, 4.0)?);
        Ok(())
    }

    #[test]
    fn world_screen_transform_round_trips() -> anyhow::Result<()> {
        for direction in [YAxisDirection::Down, YAxisDirection::Up] {
            let viewport = viewport(direction)?;
            let world = point(-12.5, 87.25)?;
            let screen = viewport.transform_point(world)?;

            assert_eq!(viewport.inverse_transform_point(screen)?, world);
        }
        Ok(())
    }

    #[test]
    fn rejects_inverse_transform_overflow() -> anyhow::Result<()> {
        let viewport = Viewport::new(
            ScreenPoint::new(0.0, 0.0)?,
            0.5,
            YAxisDirection::Down,
        )?;
        let screen = ScreenPoint::new(f64::MAX, f64::MAX)?;

        assert!(viewport.inverse_transform_point(screen).is_err());
        Ok(())
    }

    #[test]
    fn rejects_invalid_viewport_values() -> anyhow::Result<()> {
        let origin = ScreenPoint::new(0.0, 0.0)?;

        assert!(Viewport::new(origin, 0.0, YAxisDirection::Down).is_err());
        assert!(Viewport::new(origin, -1.0, YAxisDirection::Down).is_err());
        assert!(Viewport::new(origin, f64::INFINITY, YAxisDirection::Down).is_err());
        assert!(ScreenPoint::new(f64::NAN, 0.0).is_err());
        Ok(())
    }

    #[test]
    fn rejects_non_finite_transformed_coordinates() -> anyhow::Result<()> {
        let viewport = Viewport::new(ScreenPoint::new(0.0, 0.0)?, f64::MAX, YAxisDirection::Down)?;

        assert!(viewport.transform_point(point(2.0, 0.0)?).is_err());
        Ok(())
    }

    #[test]
    fn converts_geometry_and_scales_stroke_width() -> anyhow::Result<()> {
        let mut scene = RenderScene::new();
        scene.add(RenderItem::new(
            Geometry2::Segment(Segment2::new(point(1.0, 2.0)?, point(3.0, 4.0)?)?),
            style()?,
        ));

        let primitives = viewport(YAxisDirection::Down)?.render_scene(&scene)?;
        let [RenderPrimitive::Segment { start, end, style }] = primitives.as_slice() else {
            anyhow::bail!("expected one segment primitive");
        };

        assert_eq!(*start, ScreenPoint::new(102.0, 204.0)?);
        assert_eq!(*end, ScreenPoint::new(106.0, 208.0)?);
        assert_eq!(style.stroke_width(), 1.0);
        Ok(())
    }

    #[test]
    fn converts_all_supported_geometry_types() -> anyhow::Result<()> {
        let mut scene = RenderScene::new();
        let style = style()?;
        scene.add(RenderItem::new(Geometry2::Point(point(1.0, 1.0)?), style));
        scene.add(RenderItem::new(
            Geometry2::Rectangle(Rect::new(point(1.0, 2.0)?, 4.0, 6.0)?),
            style,
        ));
        scene.add(RenderItem::new(
            Geometry2::Circle(Circle::new(point(2.0, 3.0)?, 5.0)?),
            style,
        ));
        scene.add(RenderItem::new(
            Geometry2::Polyline(Polyline2::new(vec![point(0.0, 0.0)?, point(2.0, 1.0)?])?),
            style,
        ));

        let primitives = viewport(YAxisDirection::Up)?.render_scene(&scene)?;

        assert!(matches!(primitives[0], RenderPrimitive::Point { .. }));
        assert!(matches!(primitives[1], RenderPrimitive::Rectangle { .. }));
        assert!(matches!(primitives[2], RenderPrimitive::Circle { .. }));
        assert!(matches!(primitives[3], RenderPrimitive::Polyline { .. }));
        Ok(())
    }

    #[test]
    fn preserves_scene_order() -> anyhow::Result<()> {
        let style = style()?;
        let mut scene = RenderScene::new();
        scene.add(RenderItem::new(Geometry2::Point(point(1.0, 1.0)?), style));
        scene.add(RenderItem::new(Geometry2::Point(point(2.0, 2.0)?), style));

        let primitives = viewport(YAxisDirection::Down)?.render_scene(&scene)?;

        let [RenderPrimitive::Point { center: first, .. }, RenderPrimitive::Point { center: second, .. }] =
            primitives.as_slice()
        else {
            anyhow::bail!("expected two point primitives");
        };
        assert!(first.x() < second.x());
        assert!(first.y() < second.y());
        Ok(())
    }

    #[test]
    fn rejects_transformed_stroke_width_overflow() -> anyhow::Result<()> {
        let mut scene = RenderScene::new();
        scene.add(RenderItem::new(
            Geometry2::Point(point(0.0, 0.0)?),
            RenderStyle::new(Color::new(0.0, 0.0, 0.0, 1.0)?, None, f64::MAX)?,
        ));
        let viewport = Viewport::new(ScreenPoint::new(0.0, 0.0)?, 2.0, YAxisDirection::Down)?;

        assert!(viewport.render_scene(&scene).is_err());
        Ok(())
    }
}
