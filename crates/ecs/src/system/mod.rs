use async_trait::async_trait;

use crate::entity::Entity;
use crate::world::Multiverse;

#[async_trait]
pub trait System {
    fn filter(&self, entity: &Entity) -> bool;
    async fn update(&self, multiverse: Multiverse) -> Multiverse;
}

#[macro_export]
macro_rules! systems {
    ( $( $x:expr ),* ) => {
        {
            let value: Vec<Box<dyn System>> = vec![
                $(Box::new($x),)*
            ];
            value
        }
    };
}
