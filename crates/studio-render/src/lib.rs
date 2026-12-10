//! Platform-independent scene data shared by desktop and web renderers.

use anyhow::bail;
use studio_core::Result;
use studio_geometry::Geometry2;

mod viewport;
pub use viewport::{RenderPrimitive, ScreenPoint, ScreenStyle, Viewport, YAxisDirection};

/// An RGBA color with normalized channels in the inclusive range 0.0..=1.0.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Color {
    red: f32,
    green: f32,
    blue: f32,
    alpha: f32,
}

impl Color {
    pub fn new(red: f32, green: f32, blue: f32, alpha: f32) -> Result<Self> {
        let channels = [red, green, blue, alpha];
        if channels
            .iter()
            .any(|channel| !channel.is_finite() || !(0.0..=1.0).contains(channel))
        {
            bail!("color channels must be finite and between zero and one");
        }

        Ok(Self {
            red,
            green,
            blue,
            alpha,
        })
    }

    pub fn red(self) -> f32 {
        self.red
    }

    pub fn green(self) -> f32 {
        self.green
    }

    pub fn blue(self) -> f32 {
        self.blue
    }

    pub fn alpha(self) -> f32 {
        self.alpha
    }
}

/// Presentation style for a geometry item. Stroke width is measured in millimeters.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RenderStyle {
    stroke: Color,
    fill: Option<Color>,
    stroke_width: f64,
}

impl RenderStyle {
    pub fn new(stroke: Color, fill: Option<Color>, stroke_width: f64) -> Result<Self> {
        if !stroke_width.is_finite() || stroke_width <= 0.0 {
            bail!("stroke width must be finite and positive");
        }

        Ok(Self {
            stroke,
            fill,
            stroke_width,
        })
    }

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

/// A geometry value paired with the style used to display it.
#[derive(Debug, Clone, PartialEq)]
pub struct RenderItem {
    geometry: Geometry2,
    style: RenderStyle,
}

impl RenderItem {
    pub fn new(geometry: Geometry2, style: RenderStyle) -> Self {
        Self { geometry, style }
    }

    pub fn geometry(&self) -> &Geometry2 {
        &self.geometry
    }

    pub fn style(&self) -> RenderStyle {
        self.style
    }
}

/// Ordered collection of items ready for a platform-specific renderer.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RenderScene {
    items: Vec<RenderItem>,
}

impl RenderScene {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add(&mut self, item: RenderItem) {
        self.items.push(item);
    }

    pub fn items(&self) -> &[RenderItem] {
        &self.items
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    pub fn len(&self) -> usize {
        self.items.len()
    }
}

#[cfg(test)]
mod tests {
    use super::{Color, RenderItem, RenderScene, RenderStyle};
    use studio_geometry::{Geometry2, Point2, Segment2};

    fn color() -> anyhow::Result<Color> {
        Color::new(0.1, 0.2, 0.3, 1.0)
    }

    fn style() -> anyhow::Result<RenderStyle> {
        RenderStyle::new(color()?, None, 0.25)
    }

    fn line() -> anyhow::Result<Geometry2> {
        Ok(Geometry2::Segment(Segment2::new(
            Point2::new(0.0, 0.0)?,
            Point2::new(10.0, 10.0)?,
        )?))
    }

    #[test]
    fn accepts_normalized_rgba_channels() -> anyhow::Result<()> {
        let value = Color::new(0.0, 0.5, 1.0, 1.0)?;

        assert_eq!(value.red(), 0.0);
        assert_eq!(value.green(), 0.5);
        assert_eq!(value.blue(), 1.0);
        assert_eq!(value.alpha(), 1.0);
        Ok(())
    }

    #[test]
    fn rejects_invalid_color_channels() {
        assert!(Color::new(-0.1, 0.0, 0.0, 1.0).is_err());
        assert!(Color::new(0.0, 1.1, 0.0, 1.0).is_err());
        assert!(Color::new(f32::NAN, 0.0, 0.0, 1.0).is_err());
        assert!(Color::new(0.0, 0.0, f32::INFINITY, 1.0).is_err());
    }

    #[test]
    fn accepts_positive_finite_stroke_width() -> anyhow::Result<()> {
        let value = RenderStyle::new(color()?, Some(color()?), 0.5)?;

        assert_eq!(value.stroke_width(), 0.5);
        assert_eq!(value.fill(), Some(color()?));
        Ok(())
    }

    #[test]
    fn rejects_invalid_stroke_widths() -> anyhow::Result<()> {
        let stroke = color()?;

        assert!(RenderStyle::new(stroke, None, 0.0).is_err());
        assert!(RenderStyle::new(stroke, None, -1.0).is_err());
        assert!(RenderStyle::new(stroke, None, f64::INFINITY).is_err());
        assert!(RenderStyle::new(stroke, None, f64::NAN).is_err());
        Ok(())
    }

    #[test]
    fn stores_geometry_and_style_in_render_items() -> anyhow::Result<()> {
        let geometry = line()?;
        let style = style()?;
        let item = RenderItem::new(geometry.clone(), style);

        assert_eq!(item.geometry(), &geometry);
        assert_eq!(item.style(), style);
        Ok(())
    }

    #[test]
    fn scene_preserves_item_order_and_contents() -> anyhow::Result<()> {
        let first = RenderItem::new(line()?, style()?);
        let second = RenderItem::new(
            Geometry2::Segment(Segment2::new(
                Point2::new(2.0, 3.0)?,
                Point2::new(4.0, 5.0)?,
            )?),
            style()?,
        );
        let mut scene = RenderScene::new();

        assert!(scene.is_empty());
        scene.add(first.clone());
        scene.add(second.clone());

        assert_eq!(scene.len(), 2);
        assert_eq!(scene.items(), &[first, second]);
        assert!(!scene.is_empty());
        Ok(())
    }
}
