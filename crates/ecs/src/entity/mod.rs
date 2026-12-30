use std::{any::TypeId, collections::HashMap};

use crate::component::Component;

mod builder;

pub use crate::entity::builder::*;

#[derive(Clone)]
pub struct Entity {
    pub id: i32,
    pub components: HashMap<TypeId, Box<dyn Component>>,
    pub dirty: bool,
}

impl Entity {
    pub fn has_type_id(&self, type_id: TypeId) -> bool {
        self.components.contains_key(&type_id)
    }

    pub fn has_component<T>(&self) -> bool
    where
        T: Component + 'static,
    {
        self.components.contains_key(&TypeId::of::<T>())
    }

    pub fn get_component<T>(&self) -> Option<&T>
    where
        T: Component + 'static,
    {
        self.components
            .get(&TypeId::of::<T>())
            .unwrap()
            .as_any()
            .downcast_ref()
    }

    pub fn get_component_mut<T>(&mut self) -> Option<&mut T>
    where
        T: Component + 'static,
    {
        self.components
            .get_mut(&TypeId::of::<T>())
            .unwrap()
            .as_any_mut()
            .downcast_mut()
    }
}

impl PartialEq for Entity {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}

impl Eq for Entity {}

#[macro_export]
macro_rules! entity {
    ($world:expr, $( $component:expr ),* ) => {
        {
            let mut world = $world.lock().unwrap();
            world.create_entity()
                $(
                    .add_component($component)
                )*.build()
        }
    };
    ($world:expr) => {
        {
            let world = $world.lock().unwrap();
            world.create_entity().build()
        }
    }
}
