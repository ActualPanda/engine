#![allow(dead_code)]

use std::any::TypeId;
use std::marker::PhantomData;

use crate::component::Component;

pub trait QueryData {
    fn to_vec() -> Vec<TypeId>;

    fn has_type<A>(&self) -> bool
    where
        A: Component + 'static;
}

impl<T> QueryData for T
where
    T: Component + 'static,
{
    fn to_vec() -> Vec<TypeId> {
        vec![TypeId::of::<T>()]
    }

    fn has_type<A>(&self) -> bool
    where
        A: Component + 'static,
    {
        let t = TypeId::of::<A>();
        t == TypeId::of::<T>()
    }
}

impl<T> QueryData for (T,)
where
    T: Component + 'static,
{
    fn to_vec() -> Vec<TypeId> {
        vec![TypeId::of::<T>()]
    }

    fn has_type<A>(&self) -> bool
    where
        A: Component + 'static,
    {
        let t = TypeId::of::<A>();
        t == TypeId::of::<T>()
    }
}

impl<T, U> QueryData for (T, U)
where
    T: Component + 'static,
    U: Component + 'static,
{
    fn to_vec() -> Vec<TypeId> {
        vec![TypeId::of::<T>(), TypeId::of::<U>()]
    }

    fn has_type<A>(&self) -> bool
    where
        A: Component + 'static,
    {
        let t = TypeId::of::<A>();
        t == TypeId::of::<T>() || t == TypeId::of::<U>()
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

    pub fn get_types(&self) -> Vec<TypeId> {
        T::to_vec()
    }
}
