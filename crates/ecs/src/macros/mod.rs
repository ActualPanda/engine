#[macro_export]
macro_rules! entity {
    ($world:expr, $( $component:expr ),* ) => {
        {
            $world.create_entity()
                $(
                    .add_component($component)
                )*
                .build()
        }
    };
    ($world:expr) => {
        {
            $world.create_entity().build()
        }
    }
}

#[macro_export]
macro_rules! entity_arc {
    ($world:expr, $( $component:expr ),* ) => {
        {
            let mut world = $world.lock().unwrap();
            world.create_entity()
                $(
                    .add_component($component)
                )*
                .build()
        }
    };
    ($world:expr) => {
        {
            let world = $world.lock().unwrap();
            world.create_entity().build()
        }
    }
}
