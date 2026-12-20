use ecs::{component::Component, world::World};

#[derive(Default)]
struct Tag(i32);
impl Component for Tag {}

fn main() {
    let mut world = World::default();
    let entity = world.create_entity().add_component(Tag(69)).build();
    let comp = world.get_entity_component::<Tag>(&entity).unwrap();
}
