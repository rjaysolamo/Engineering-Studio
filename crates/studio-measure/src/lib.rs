use studio_core::Result;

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

#[cfg(test)]
mod tests {
    use super::{Length, LengthUnit};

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
}
