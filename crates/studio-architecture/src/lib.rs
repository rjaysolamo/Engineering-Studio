use studio_core::{DomainModule, EngineeringDiscipline};

pub struct ArchitectureModule;

impl DomainModule for ArchitectureModule {
    fn discipline(&self) -> EngineeringDiscipline {
        EngineeringDiscipline::Architecture
    }
}
