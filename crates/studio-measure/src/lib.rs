use std::f64::consts::PI;

use studio_core::Result;
use studio_geometry::{Circle, Point2, Polyline2, Rect, Segment2};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LengthUnit {
    Millimeters,
    Centimeters,
    Meters,
    Inches,
    Feet,
}

impl LengthUnit {
    const fn millimeters_per_unit(self) -> f64 {
        match self {
            Self::Millimeters => 1.0,
            Self::Centimeters => 10.0,
            Self::Meters => 1_000.0,
            Self::Inches => 25.4,
            Self::Feet => 304.8,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AreaUnit {
    SquareMillimeters,
    SquareCentimeters,
    SquareMeters,
    SquareInches,
    SquareFeet,
}

impl AreaUnit {
    const fn square_millimeters_per_unit(self) -> f64 {
        let factor = match self {
            Self::SquareMillimeters => 1.0,
            Self::SquareCentimeters => 10.0,
            Self::SquareMeters => 1_000.0,
            Self::SquareInches => 25.4,
            Self::SquareFeet => 304.8,
        };

        factor * factor
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Length {
    millimeters: f64,
}

impl Length {
    pub fn from_millimeters(value: f64) -> Result<Self> {
        if !value.is_finite() {
            anyhow::bail!("length must be finite");
        }

        Ok(Self { millimeters: value })
    }

    pub fn from_unit(value: f64, unit: LengthUnit) -> Result<Self> {
        Self::from_millimeters(value * unit.millimeters_per_unit())
    }

    pub fn from_centimeters(value: f64) -> Result<Self> {
        Self::from_unit(value, LengthUnit::Centimeters)
    }

    pub fn from_meters(value: f64) -> Result<Self> {
        Self::from_unit(value, LengthUnit::Meters)
    }

    pub fn from_inches(value: f64) -> Result<Self> {
        Self::from_unit(value, LengthUnit::Inches)
    }

    pub fn from_feet(value: f64) -> Result<Self> {
        Self::from_unit(value, LengthUnit::Feet)
    }

    pub const fn as_millimeters(self) -> f64 {
        self.millimeters
    }

    pub fn as_unit(self, unit: LengthUnit) -> f64 {
        self.millimeters / unit.millimeters_per_unit()
    }

    pub fn as_centimeters(self) -> f64 {
        self.as_unit(LengthUnit::Centimeters)
    }

    pub fn as_meters(self) -> f64 {
        self.as_unit(LengthUnit::Meters)
    }

    pub fn as_inches(self) -> f64 {
        self.as_unit(LengthUnit::Inches)
    }

    pub fn as_feet(self) -> f64 {
        self.as_unit(LengthUnit::Feet)
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Area {
    square_millimeters: f64,
}

impl Area {
    pub fn from_square_millimeters(value: f64) -> Result<Self> {
        if !value.is_finite() || value < 0.0 {
            anyhow::bail!("area must be finite and non-negative");
        }

        Ok(Self {
            square_millimeters: value,
        })
    }

    pub fn from_unit(value: f64, unit: AreaUnit) -> Result<Self> {
        Self::from_square_millimeters(value * unit.square_millimeters_per_unit())
    }

    pub const fn as_square_millimeters(self) -> f64 {
        self.square_millimeters
    }

    pub fn as_unit(self, unit: AreaUnit) -> f64 {
        self.square_millimeters / unit.square_millimeters_per_unit()
    }
}

pub fn distance(start: Point2, end: Point2) -> Result<Length> {
    let dx = end.x - start.x;
    let dy = end.y - start.y;

    Length::from_millimeters(dx.hypot(dy))
}

pub fn segment_length(segment: Segment2) -> Result<Length> {
    distance(segment.start, segment.end)
}

pub fn polyline_length(polyline: &Polyline2) -> Result<Length> {
    if polyline.points.len() < 2 {
        anyhow::bail!("a polyline must contain at least two points");
    }

    let mut total = 0.0;
    for pair in polyline.points.windows(2) {
        total += distance(pair[0], pair[1])?.as_millimeters();
        if !total.is_finite() {
            anyhow::bail!("polyline length must be finite");
        }
    }

    Length::from_millimeters(total)
}

pub fn rectangle_perimeter(rectangle: Rect) -> Result<Length> {
    validate_rectangle(rectangle)?;
    Length::from_millimeters(2.0 * (rectangle.width + rectangle.height))
}

pub fn rectangle_area(rectangle: Rect) -> Result<Area> {
    validate_rectangle(rectangle)?;
    Area::from_square_millimeters(rectangle.width * rectangle.height)
}

pub fn circle_circumference(circle: Circle) -> Result<Length> {
    validate_circle(circle)?;
    Length::from_millimeters(2.0 * PI * circle.radius)
}

pub fn circle_area(circle: Circle) -> Result<Area> {
    validate_circle(circle)?;
    Area::from_square_millimeters(PI * circle.radius * circle.radius)
}

fn validate_rectangle(rectangle: Rect) -> Result<()> {
    if !rectangle.width.is_finite()
        || !rectangle.height.is_finite()
        || rectangle.width < 0.0
        || rectangle.height < 0.0
    {
        anyhow::bail!("rectangle dimensions must be finite and non-negative");
    }

    Ok(())
}

fn validate_circle(circle: Circle) -> Result<()> {
    if !circle.radius.is_finite() || circle.radius <= 0.0 {
        anyhow::bail!("circle radius must be finite and positive");
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use std::f64::consts::PI;

    use super::{
        circle_area, circle_circumference, distance, polyline_length, rectangle_area,
        rectangle_perimeter, segment_length, Area, AreaUnit, Length, LengthUnit,
    };
    use studio_geometry::{Circle, Point2, Polyline2, Rect, Segment2};

    fn point(x: f64, y: f64) -> anyhow::Result<Point2> {
        Point2::new(x, y)
    }

    #[test]
    fn converts_between_millimeters_and_meters() -> anyhow::Result<()> {
        let length = Length::from_meters(2.5)?;

        assert_eq!(length.as_millimeters(), 2_500.0);
        assert_eq!(length.as_meters(), 2.5);
        Ok(())
    }

    #[test]
    fn converts_metric_units() -> anyhow::Result<()> {
        let length = Length::from_centimeters(125.0)?;

        assert_eq!(length.as_millimeters(), 1_250.0);
        assert_eq!(length.as_unit(LengthUnit::Meters), 1.25);
        assert_eq!(length.as_centimeters(), 125.0);
        Ok(())
    }

    #[test]
    fn converts_imperial_units() -> anyhow::Result<()> {
        let length = Length::from_feet(1.0)?;

        assert_eq!(length.as_millimeters(), 304.8);
        assert!((length.as_inches() - 12.0).abs() < 1e-12);
        assert_eq!(length.as_feet(), 1.0);
        assert_eq!(Length::from_inches(1.0)?.as_millimeters(), 25.4);
        Ok(())
    }

    #[test]
    fn converts_between_arbitrary_units() -> anyhow::Result<()> {
        let length = Length::from_unit(1.0, LengthUnit::Meters)?;

        assert_eq!(length.as_unit(LengthUnit::Feet), 1_000.0 / 304.8);
        Ok(())
    }

    #[test]
    fn rejects_non_finite_lengths() {
        assert!(Length::from_millimeters(f64::INFINITY).is_err());
        assert!(Length::from_unit(f64::NAN, LengthUnit::Meters).is_err());
    }

    #[test]
    fn rejects_conversions_that_overflow_millimeters() {
        assert!(Length::from_feet(f64::MAX).is_err());
    }

    #[test]
    fn converts_square_area_units() -> anyhow::Result<()> {
        let area = Area::from_unit(1.0, AreaUnit::SquareMeters)?;

        assert_eq!(area.as_square_millimeters(), 1_000_000.0);
        assert_eq!(area.as_unit(AreaUnit::SquareCentimeters), 10_000.0);
        Ok(())
    }

    #[test]
    fn rejects_invalid_area_values() {
        assert!(Area::from_square_millimeters(-1.0).is_err());
        assert!(Area::from_square_millimeters(f64::INFINITY).is_err());
        assert!(Area::from_unit(f64::MAX, AreaUnit::SquareFeet).is_err());
    }

    #[test]
    fn measures_point_and_segment_distance() -> anyhow::Result<()> {
        let start = point(0.0, 0.0)?;
        let end = point(3.0, 4.0)?;

        assert_eq!(distance(start, end)?.as_millimeters(), 5.0);
        assert_eq!(
            segment_length(Segment2::new(start, end)?)?.as_millimeters(),
            5.0
        );
        Ok(())
    }

    #[test]
    fn measures_polyline_length() -> anyhow::Result<()> {
        let polyline = Polyline2::new(vec![
            point(0.0, 0.0)?,
            point(3.0, 0.0)?,
            point(3.0, 4.0)?,
        ])?;

        assert_eq!(polyline_length(&polyline)?.as_millimeters(), 7.0);
        Ok(())
    }

    #[test]
    fn measures_rectangle_perimeter_and_area() -> anyhow::Result<()> {
        let rectangle = Rect::new(point(0.0, 0.0)?, 3.0, 4.0)?;

        assert_eq!(rectangle_perimeter(rectangle)?.as_millimeters(), 14.0);
        assert_eq!(rectangle_area(rectangle)?.as_square_millimeters(), 12.0);
        Ok(())
    }

    #[test]
    fn measures_circle_circumference_and_area() -> anyhow::Result<()> {
        let circle = Circle::new(point(0.0, 0.0)?, 2.0)?;

        assert!((circle_circumference(circle)?.as_millimeters() - 4.0 * PI).abs() < 1e-12);
        assert!((circle_area(circle)?.as_square_millimeters() - 4.0 * PI).abs() < 1e-12);
        Ok(())
    }

    #[test]
    fn rejects_measurements_that_overflow() -> anyhow::Result<()> {
        let rectangle = Rect::new(point(0.0, 0.0)?, f64::MAX, f64::MAX)?;
        assert!(rectangle_area(rectangle).is_err());

        let circle = Circle::new(point(0.0, 0.0)?, f64::MAX)?;
        assert!(circle_area(circle).is_err());
        Ok(())
    }
}
