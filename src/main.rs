use ecs::{component::Component, world::World};

#[derive(Default)]
struct Tag(i32);
impl Component for Tag {}

fn main() {
    let mut world = World::default();
    let mut entity = world.create_entity().add_component(Tag(69)).build();
    let comp = world.get_entity_component_mut::<Tag>(&mut entity).unwrap();
    comp.0 = 67;
    let comp = world.get_entity_component::<Tag>(&entity).unwrap();
    println!("{}", comp.0);
}
