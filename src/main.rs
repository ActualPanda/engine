use ecs::{component::Component, entity, world::World};

#[derive(Default)]
struct Tag(i32);
impl Component for Tag {}

fn main() {
    let mut world = World::default();
    let mut entity = entity!(world, Tag(69));
    let comp = world.get_entity_component_mut::<Tag>(&mut entity).unwrap();
    comp.0 = 67;
    let comp = world.get_entity_component::<Tag>(&entity).unwrap();
    println!("{}", comp.0);
}
