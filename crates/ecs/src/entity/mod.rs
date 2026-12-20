use std::{any::TypeId, collections::HashMap};

use crate::component::Component;

mod builder;

pub use crate::entity::builder::*;

#[derive(Clone)]
pub struct Entity {
    pub id: i32,
    pub components: HashMap<TypeId, Box<dyn Component>>,
}
