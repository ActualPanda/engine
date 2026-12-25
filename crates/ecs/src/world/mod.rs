use std::{
    any::TypeId,
    collections::HashMap,
    convert::Into,
    ops::Index,
    sync::{Arc, Mutex},
};

use crate::{
    component::Component,
    entity::{Entity, EntityBuilder},
};

#[derive(Default, Clone)]
pub struct World {
    pub entities: Vec<Entity>,
    pub components: HashMap<TypeId, i32>,
    component_number: i32,
}

unsafe impl Send for World {}
unsafe impl Sync for World {}

pub type Multiverse = Arc<Mutex<World>>;

impl Into<Multiverse> for World {
    fn into(self) -> Multiverse {
        Arc::new(Mutex::new(self.clone()))
    }
}

impl World {
    pub fn create_entity(&mut self) -> EntityBuilder<'_> {
        EntityBuilder::new(self)
    }

    pub fn add_entity(&mut self, entity: Entity) {
        self.entities.push(entity);
    }

    pub fn register_component<T>(&mut self)
    where
        T: Component + 'static,
    {
        if self.components.contains_key(&TypeId::of::<T>()) {
            self.components
                .insert(TypeId::of::<T>(), self.component_number);
            self.component_number += 1;
        }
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
        if let Some(component) = e.components.get(&TypeId::of::<T>()) {
            component.as_any().downcast_ref::<T>()
        } else {
            None
        }
    }

    pub fn get_entity_component_mut<'a, T>(&mut self, e: &'a mut Entity) -> Option<&'a mut T>
    where
        T: Component + 'static,
    {
        if let Some(component) = e.components.get_mut(&TypeId::of::<T>()) {
            component.as_any_mut().downcast_mut::<T>()
        } else {
            None
        }
    }

    pub fn collect_multiverse(&mut self, multiverse: Multiverse) {
        let mut world = multiverse.lock().unwrap();
        let mut data: Vec<_> = world.components.iter().collect();
        data.sort_by(|a, b| b.1.cmp(a.1));
        for (t, id) in data {
            if !self.components.contains_key(t) {
                self.components.insert(*t, self.component_number + id);
            }
        }
        for e in &mut world.entities.iter_mut().filter(|e| e.dirty) {
            if self.entities.contains(&e) {
                let index = self.entities.iter().position(|ent| *ent == *e).unwrap();
                self.entities[index] = e.clone();
            } else {
                self.entities.push(e.clone());
            }
            e.dirty = false;
        }
    }
}
