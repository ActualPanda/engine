use std::thread;

use ecs::{component::Component, entity_arc, world::World};

#[derive(Default, Clone)]
struct Tag(i32);
impl Component for Tag {}

fn main() {
    let mut world = World::default();
    let mut entites = Vec::new();
    {
        let arc_world = world.create_arc_world();
        let mut handles = Vec::new();
        for i in 1..5 {
            let arc_world = arc_world.clone();
            handles.push(thread::spawn(move || entity_arc!(arc_world, Tag(i))));
        }

        for handle in handles {
            entites.push(handle.join().unwrap());
        }
        world.collect_arc_world(arc_world);
    }

    for entity in entites {
        println!("{}", world.get_entity_component::<Tag>(&entity).unwrap().0);
    }
}
