use std::{
    any::{Any, TypeId},
    collections::HashMap,
};

pub type RawMap = HashMap<TypeId, Box<dyn Any>>;

#[derive(Default)]
pub struct Anything {
    map: RawMap,
}

impl Anything {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert<T>(&mut self, value: T)
    where
        T: 'static,
    {
        self.map.insert(value.type_id(), Box::new(value));
    }

    pub fn get<T>(&self) -> Option<&T>
    where
        T: Sized + Any,
    {
        if let Some(v) = self.map.get(&TypeId::of::<T>()) {
            v.downcast_ref::<T>()
        } else {
            None
        }
    }

    pub fn get_mut<T>(&mut self) -> Option<&mut T>
    where
        T: Sized + Any,
    {
        if let Some(v) = self.map.get_mut(&TypeId::of::<T>()) {
            v.downcast_mut::<T>()
        } else {
            None
        }
    }
}
