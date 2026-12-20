use std::any::Any;

pub trait ComponentToAny: 'static {
    fn as_any(&self) -> &dyn Any;
    fn as_any_mut(&mut self) -> &mut dyn Any;
}

impl<T: 'static> ComponentToAny for T {
    fn as_any(&self) -> &dyn Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}

pub trait CloneComponent {
    fn clone_component(&self) -> Box<dyn Component>;
}

impl<T> CloneComponent for T
where
    T: Component + Clone + 'static,
{
    fn clone_component(&self) -> Box<dyn Component> {
        Box::new(self.clone())
    }
}

impl Clone for Box<dyn Component> {
    fn clone(&self) -> Self {
        self.clone_component()
    }
}

pub trait Component: CloneComponent + ComponentToAny + Send + Sync {}
