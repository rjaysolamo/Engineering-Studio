use studio_core::{DomainModule, EngineeringDiscipline};

pub struct ElectricalModule;

impl DomainModule for ElectricalModule {
    fn discipline(&self) -> EngineeringDiscipline {
        EngineeringDiscipline::Electrical
    }
}
