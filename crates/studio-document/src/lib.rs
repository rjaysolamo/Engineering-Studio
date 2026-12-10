use studio_core::{EngineeringDiscipline, Result};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum UnitSystem {
    #[default]
    Metric,
    Imperial,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Layer {
    pub id: String,
    pub name: String,
    pub visible: bool,
    pub locked: bool,
}

impl Layer {
    pub fn new(id: impl Into<String>, name: impl Into<String>) -> Result<Self> {
        let id = id.into();
        let name = name.into();

        if id.trim().is_empty() || name.trim().is_empty() {
            anyhow::bail!("layer ID and name must not be empty");
        }

        Ok(Self {
            id,
            name,
            visible: true,
            locked: false,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Document {
    pub id: String,
    pub name: String,
    pub discipline: EngineeringDiscipline,
    pub units: UnitSystem,
    pub layers: Vec<Layer>,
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
            layers: Vec::new(),
        }
    }

    pub fn add_layer(&mut self, layer: Layer) -> Result<()> {
        if self.layers.iter().any(|existing| existing.id == layer.id) {
            anyhow::bail!("layer ID must be unique within a document");
        }

        self.layers.push(layer);
        Ok(())
    }

    pub fn remove_layer(&mut self, id: &str) -> Option<Layer> {
        let index = self.layers.iter().position(|layer| layer.id == id)?;
        Some(self.layers.remove(index))
    }

    pub fn layer(&self, id: &str) -> Option<&Layer> {
        self.layers.iter().find(|layer| layer.id == id)
    }
}

#[cfg(test)]
mod tests {
    use super::{Document, Layer, UnitSystem};
    use studio_core::EngineeringDiscipline;

    fn document() -> Document {
        Document::new(
            "project-1",
            "House plan",
            EngineeringDiscipline::Architecture,
        )
    }

    #[test]
    fn new_documents_use_metric_units() {
        let document = document();

        assert_eq!(document.units, UnitSystem::Metric);
        assert_eq!(document.discipline, EngineeringDiscipline::Architecture);
        assert!(document.layers.is_empty());
    }

    #[test]
    fn new_layers_are_visible_and_unlocked() -> anyhow::Result<()> {
        let layer = Layer::new("walls", "Walls")?;

        assert!(layer.visible);
        assert!(!layer.locked);
        Ok(())
    }

    #[test]
    fn rejects_empty_layer_identifiers_and_names() {
        assert!(Layer::new(" ", "Walls").is_err());
        assert!(Layer::new("walls", "").is_err());
    }

    #[test]
    fn rejects_duplicate_layer_ids() -> anyhow::Result<()> {
        let mut document = document();
        document.add_layer(Layer::new("walls", "Walls")?)?;

        assert!(document
            .add_layer(Layer::new("walls", "Interior walls")?)
            .is_err());
        assert_eq!(document.layers.len(), 1);
        Ok(())
    }

    #[test]
    fn finds_and_removes_layers_by_id() -> anyhow::Result<()> {
        let mut document = document();
        document.add_layer(Layer::new("walls", "Walls")?)?;

        assert_eq!(
            document.layer("walls").map(|layer| layer.name.as_str()),
            Some("Walls")
        );
        assert_eq!(
            document.remove_layer("walls").map(|layer| layer.id),
            Some("walls".into())
        );
        assert!(document.layer("walls").is_none());
        assert!(document.remove_layer("missing").is_none());
        Ok(())
    }
}
