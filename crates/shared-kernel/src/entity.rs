pub type EntityId = uuid::Uuid;

pub trait Entity {
    fn id(&self) -> &EntityId;
}
