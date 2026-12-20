use std::any::Any;

pub trait ComponentToAny: 'static {
    fn as_any(&self) -> &dyn Any;
}

impl<T: 'static> ComponentToAny for T {
    fn as_any(&self) -> &dyn Any {
        self
    }
}

pub trait Component: ComponentToAny {}
