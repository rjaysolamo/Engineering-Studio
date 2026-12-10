use studio_core::{DomainModule, EngineeringDiscipline};

pub struct CivilModule;

impl DomainModule for CivilModule {
    fn discipline(&self) -> EngineeringDiscipline {
        EngineeringDiscipline::Civil
    }
}
