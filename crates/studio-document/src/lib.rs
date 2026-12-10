use studio_core::EngineeringDiscipline;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum UnitSystem {
    #[default]
    Metric,
    Imperial,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Document {
    pub id: String,
    pub name: String,
    pub discipline: EngineeringDiscipline,
    pub units: UnitSystem,
}

impl Document {
    pub fn new(
        id: impl Into<String>,
        name: impl Into<String>,
        discipline: EngineeringDiscipline,
    ) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            discipline,
            units: UnitSystem::Metric,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Document, UnitSystem};
    use studio_core::EngineeringDiscipline;

    #[test]
    fn new_documents_use_metric_units() {
        let document = Document::new(
            "project-1",
            "House plan",
            EngineeringDiscipline::Architecture,
        );

        assert_eq!(document.units, UnitSystem::Metric);
        assert_eq!(document.discipline, EngineeringDiscipline::Architecture);
    }
}
