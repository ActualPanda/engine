use std::{
    any::TypeId,
    collections::HashMap,
    ops::{Deref, DerefMut},
};

use crate::{
    component::Component,
    entity::{Entity, EntityBuilder},
};

#[derive(Default)]
pub struct World {
    pub entites: Vec<Entity>,
    pub components: HashMap<TypeId, i32>,
    component_number: i32,
}

impl World {
    pub fn create_entity(&mut self) -> EntityBuilder<'_> {
        EntityBuilder::new(self)
    }

    pub fn add_entity(&mut self, entity: Entity) {
        self.entites.push(entity);
    }

    pub fn register_component<T>(&mut self)
    where
        T: Component + 'static,
    {
        self.components
            .insert(TypeId::of::<T>(), self.component_number);
        self.component_number += 1;
    }

    pub fn get_component<T>(&self) -> Option<&i32>
    where
        T: Component + 'static,
    {
        self.components.get(&TypeId::of::<T>())
    }

    pub fn get_entity_component<'a, T>(&self, e: &'a Entity) -> Option<&'a T>
    where
        T: Component + 'static,
    {
        let id = self.get_component::<T>().unwrap();
        if let Some(index) = e.component_ids.iter().position(|i| i == id) {
            Some(
                e.components[index]
                    .deref()
                    .as_any()
                    .downcast_ref::<T>()
                    .unwrap(),
            )
        } else {
            None
        }
    }

    pub fn get_entity_component_mut<'a, T>(&self, e: &'a mut Entity) -> Option<&'a mut T>
    where
        T: Component + 'static,
    {
        let id = self.get_component::<T>().unwrap();
        if let Some(index) = e.component_ids.iter().position(|i| i == id) {
            e.components
                .get_mut(index)
                .unwrap()
                .as_any_mut()
                .downcast_mut::<T>()
        } else {
            None
        }
    }
}
