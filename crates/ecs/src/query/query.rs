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
