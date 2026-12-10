use serde::{Deserialize, Serialize};
use studio_core::{EngineeringDiscipline, Result};
use studio_geometry::Geometry2;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum UnitSystem {
    #[default]
    Metric,
    Imperial,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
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

/// A validated geometry item owned by a document layer.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DrawingEntity {
    id: String,
    layer_id: String,
    geometry: Geometry2,
}

impl DrawingEntity {
    pub fn new(
        id: impl Into<String>,
        layer_id: impl Into<String>,
        geometry: Geometry2,
    ) -> Result<Self> {
        let id = id.into();
        let layer_id = layer_id.into();

        if id.trim().is_empty() || layer_id.trim().is_empty() {
            anyhow::bail!("entity ID and layer ID must not be empty");
        }

        Ok(Self {
            id,
            layer_id,
            geometry,
        })
    }

    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn layer_id(&self) -> &str {
        &self.layer_id
    }

    pub fn geometry(&self) -> &Geometry2 {
        &self.geometry
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Document {
    pub id: String,
    pub name: String,
    pub discipline: EngineeringDiscipline,
    pub units: UnitSystem,
    pub layers: Vec<Layer>,
    entities: Vec<DrawingEntity>,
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
            entities: Vec::new(),
        }
    }

    pub fn add_layer(&mut self, layer: Layer) -> Result<()> {
        if self.layers.iter().any(|existing| existing.id == layer.id) {
            anyhow::bail!("layer ID must be unique within a document");
        }

        self.layers.push(layer);
        Ok(())
    }

    /// Removes a layer only when no entities reference it.
    pub fn remove_layer(&mut self, id: &str) -> Option<Layer> {
        if self.entities.iter().any(|entity| entity.layer_id == id) {
            return None;
        }

        let index = self.layers.iter().position(|layer| layer.id == id)?;
        Some(self.layers.remove(index))
    }

    pub fn layer(&self, id: &str) -> Option<&Layer> {
        self.layers.iter().find(|layer| layer.id == id)
    }

    pub fn add_entity(&mut self, entity: DrawingEntity) -> Result<()> {
        if self
            .entities
            .iter()
            .any(|existing| existing.id == entity.id)
        {
            anyhow::bail!("entity ID must be unique within a document");
        }

        if self.layer(&entity.layer_id).is_none() {
            anyhow::bail!("entity layer must exist in the document");
        }

        self.entities.push(entity);
        Ok(())
    }

    pub fn entities(&self) -> &[DrawingEntity] {
        &self.entities
    }

    pub fn entity(&self, id: &str) -> Option<&DrawingEntity> {
        self.entities.iter().find(|entity| entity.id == id)
    }

    pub fn remove_entity(&mut self, id: &str) -> Option<DrawingEntity> {
        let index = self.entities.iter().position(|entity| entity.id == id)?;
        Some(self.entities.remove(index))
    }

    /// Validates document metadata, layer ownership, identifiers, and geometry.
    pub fn validate(&self) -> Result<()> {
        if self.id.trim().is_empty() || self.name.trim().is_empty() {
            anyhow::bail!("document ID and name must not be empty");
        }

        for (index, layer) in self.layers.iter().enumerate() {
            if layer.id.trim().is_empty() || layer.name.trim().is_empty() {
                anyhow::bail!("layer ID and name must not be empty");
            }
            if self.layers[..index]
                .iter()
                .any(|existing| existing.id == layer.id)
            {
                anyhow::bail!("layer ID must be unique within a document");
            }
        }

        for (index, entity) in self.entities.iter().enumerate() {
            if entity.id.trim().is_empty() || entity.layer_id.trim().is_empty() {
                anyhow::bail!("entity ID and layer ID must not be empty");
            }
            if self.entities[..index]
                .iter()
                .any(|existing| existing.id == entity.id)
            {
                anyhow::bail!("entity ID must be unique within a document");
            }
            if self.layer(&entity.layer_id).is_none() {
                anyhow::bail!("entity layer must exist in the document");
            }
            entity.geometry.validate()?;
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::{Document, DrawingEntity, Layer, UnitSystem};
    use studio_core::EngineeringDiscipline;
    use studio_geometry::{Geometry2, Point2, Segment2};

    fn document() -> Document {
        Document::new(
            "project-1",
            "House plan",
            EngineeringDiscipline::Architecture,
        )
    }

    fn line() -> anyhow::Result<Geometry2> {
        Ok(Geometry2::Segment(Segment2::new(
            Point2::new(0.0, 0.0)?,
            Point2::new(10.0, 10.0)?,
        )?))
    }

    fn entity(id: &str, layer_id: &str) -> anyhow::Result<DrawingEntity> {
        DrawingEntity::new(id, layer_id, line()?)
    }

    #[test]
    fn new_documents_use_metric_units() {
        let document = document();

        assert_eq!(document.units, UnitSystem::Metric);
        assert_eq!(document.discipline, EngineeringDiscipline::Architecture);
        assert!(document.layers.is_empty());
        assert!(document.entities().is_empty());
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

    #[test]
    fn creates_and_adds_entities_to_existing_layers() -> anyhow::Result<()> {
        let mut document = document();
        document.add_layer(Layer::new("walls", "Walls")?)?;
        let entity = entity("wall-1", "walls")?;

        document.add_entity(entity.clone())?;

        assert_eq!(document.entities(), &[entity]);
        assert_eq!(
            document.entity("wall-1").map(DrawingEntity::layer_id),
            Some("walls")
        );
        Ok(())
    }

    #[test]
    fn rejects_empty_entity_identifiers() -> anyhow::Result<()> {
        assert!(DrawingEntity::new("", "walls", line()?).is_err());
        assert!(DrawingEntity::new("wall-1", " ", line()?).is_err());
        Ok(())
    }

    #[test]
    fn rejects_entities_for_missing_layers_without_mutation() -> anyhow::Result<()> {
        let mut document = document();

        assert!(document.add_entity(entity("wall-1", "missing")?).is_err());
        assert!(document.entities().is_empty());
        Ok(())
    }

    #[test]
    fn rejects_duplicate_entity_ids_without_mutation() -> anyhow::Result<()> {
        let mut document = document();
        document.add_layer(Layer::new("walls", "Walls")?)?;
        document.add_entity(entity("wall-1", "walls")?)?;

        assert!(document.add_entity(entity("wall-1", "walls")?).is_err());
        assert_eq!(document.entities().len(), 1);
        Ok(())
    }

    #[test]
    fn cannot_remove_a_layer_that_owns_entities() -> anyhow::Result<()> {
        let mut document = document();
        document.add_layer(Layer::new("walls", "Walls")?)?;
        document.add_entity(entity("wall-1", "walls")?)?;

        assert!(document.remove_layer("walls").is_none());
        assert!(document.layer("walls").is_some());
        assert_eq!(document.entities().len(), 1);
        Ok(())
    }

    #[test]
    fn finds_and_removes_entities_by_id() -> anyhow::Result<()> {
        let mut document = document();
        document.add_layer(Layer::new("walls", "Walls")?)?;
        document.add_entity(entity("wall-1", "walls")?)?;

        assert!(document.entity("wall-1").is_some());
        assert_eq!(
            document
                .remove_entity("wall-1")
                .map(|item| item.id().to_owned()),
            Some("wall-1".into())
        );
        assert!(document.entity("wall-1").is_none());
        assert!(document.remove_entity("missing").is_none());
        assert!(document.remove_layer("walls").is_some());
        Ok(())
    }
}
