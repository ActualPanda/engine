use std::{
    any::{Any, TypeId},
    collections::HashMap,
};

type RawMap = HashMap<TypeId, Box<dyn Any>>;

struct Anything {
    map: RawMap,
}

impl Anything {
    fn new() -> Self {
        Self { map: RawMap::new() }
    }

    fn insert<T>(&mut self, value: T)
    where
        T: 'static,
    {
        self.map.insert(value.type_id(), Box::new(value));
    }

    fn get<T>(&self) -> Option<&T>
    where
        T: Sized + Any,
    {
        if let Some(v) = self.map.get(&TypeId::of::<T>()) {
            v.downcast_ref::<T>()
        } else {
            None
        }
    }

    fn get_mut<T>(&mut self) -> Option<&mut T>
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

struct Tag;

fn main() {
    let mut anything = Anything::new();
    anything.insert(1i32);
    anything.insert("Hello World".to_string());
    anything.insert(Tag);
    if let Some(value) = anything.get_mut::<i32>() {
        *value = 69i32;
    }
    if let Some(value) = anything.get::<i32>() {
        println!("{}", value);
    }
    if let Some(value) = anything.get::<String>() {
        println!("{}", value);
    }
    if anything.get::<Tag>().is_some() {
        println!("Found Tag");
    } else {
        println!("No f32");
    }
}
