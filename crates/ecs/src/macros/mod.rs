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
            $world.create_entity().build();
        }
    }
}
