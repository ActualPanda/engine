#[macro_export]
macro_rules! entity {
    ($world:expr, $( $component:expr ),* ) => {
        {
            let mut world = $world.lock().unwrap();
            world.create_entity()
                $(
                    .add_component($component)
                )*.build()
        }
    };
    ($world:expr) => {
        {
            let world = $world.lock().unwrap();
            world.create_entity().build()
        }
    }
}

#[macro_export]
macro_rules! systems {
    ( $( $x:expr ),* ) => {
        {
            let value: Vec<Box<dyn System>> = vec![
                $(Box::new($x),)*
            ];
            value
        }
    };
}
