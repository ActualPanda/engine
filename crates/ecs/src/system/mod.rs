use async_trait::async_trait;

use crate::entity::Entity;
use crate::world::Multiverse;

#[async_trait]
pub trait System {
    fn filter(&self, entity: &Entity) -> bool;
    async fn update(&self, multiverse: Multiverse) -> Multiverse;
}
