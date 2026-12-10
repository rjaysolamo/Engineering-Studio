use studio_core::Result;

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

    pub fn from_meters(value: f64) -> Result<Self> {
        Self::from_millimeters(value * 1_000.0)
    }

    pub const fn as_millimeters(self) -> f64 {
        self.millimeters
    }

    pub fn as_meters(self) -> f64 {
        self.millimeters / 1_000.0
    }
}

#[cfg(test)]
mod tests {
    use super::Length;

    #[test]
    fn converts_between_millimeters_and_meters() -> anyhow::Result<()> {
        let length = Length::from_meters(2.5)?;

        assert_eq!(length.as_millimeters(), 2_500.0);
        assert_eq!(length.as_meters(), 2.5);
        Ok(())
    }

    #[test]
    fn rejects_non_finite_lengths() {
        assert!(Length::from_millimeters(f64::INFINITY).is_err());
    }
}
