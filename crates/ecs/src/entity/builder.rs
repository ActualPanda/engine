use std::any::Any;

use crate::{component::Component, entity::Entity, world::World};

pub struct EntityBuilder<'a> {
    components: Vec<Box<dyn Component>>,
    component_ids: Vec<i32>,
    world: &'a mut World,
}

impl<'a> EntityBuilder<'a> {
    pub(crate) fn new(world: &'a mut World) -> Self {
        Self {
            components: Vec::new(),
            component_ids: Vec::new(),
            world,
        }
    }

    pub fn add_component<T>(mut self, component: T) -> EntityBuilder<'a>
    where
        T: Component + Any + 'static,
    {
        self.world.register_component::<T>();
        self.components.push(Box::new(component));
        self.component_ids
            .push(*self.world.get_component::<T>().unwrap());

        self
    }

    pub fn build(self) -> Entity {
        Entity {
            id: 0,
            components: self.components,
            component_ids: self.component_ids,
        }
    }
}
