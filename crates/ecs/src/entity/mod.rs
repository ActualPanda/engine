use crate::component::Component;

mod builder;

pub use crate::entity::builder::*;

pub struct Entity {
    pub id: i32,
    pub components: Vec<Box<dyn Component>>,
    pub component_ids: Vec<i32>,
}
