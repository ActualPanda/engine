use std::{any::TypeId, collections::HashMap};

use crate::{component::Component, entity::Entity, world::World};

pub struct EntityBuilder<'a> {
    components: HashMap<TypeId, Box<dyn Component>>,
    world: &'a mut World,
}

impl<'a> EntityBuilder<'a> {
    pub(crate) fn new(world: &'a mut World) -> Self {
        Self {
            components: HashMap::new(),
            world,
        }
    }

    pub fn add_component<T>(mut self, component: T) -> EntityBuilder<'a>
    where
        T: Component + 'static,
    {
        self.world.register_component::<T>();
        self.components
            .insert(TypeId::of::<T>(), Box::new(component));

        self
    }

    pub fn build(self) -> Entity {
        Entity {
            id: self.world.entities.iter().len() as i32,
            components: self.components,
            dirty: false,
        }
    }
}
