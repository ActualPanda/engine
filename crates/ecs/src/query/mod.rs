#![allow(dead_code)]

use std::marker::PhantomData;

use crate::component::Component;

pub trait QueryData {
    fn hello();
}

impl<T> QueryData for T
where
    T: Component,
{
    fn hello() {
        println!("Hello");
    }
}

impl<T> QueryData for (T,)
where
    T: Component,
{
    fn hello() {
        println!("Hello");
    }
}

impl<T, U> QueryData for (T, U)
where
    T: Component,
    U: Component,
{
    fn hello() {
        println!("Hello 2");
    }
}

#[derive(Debug)]
pub struct Query<T> {
    _t: PhantomData<T>,
}

impl<T> Query<T>
where
    T: QueryData,
{
    pub fn new() -> Self {
        Self {
            _t: PhantomData::default(),
        }
    }

    pub fn get_type(&self) {
        T::hello();
    }
}
