use crate::EngineeringDiscipline;

pub trait Identified {
    fn id(&self) -> &str;
}

pub trait DomainModule {
    fn discipline(&self) -> EngineeringDiscipline;
}
