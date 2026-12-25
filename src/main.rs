use std::thread;

use engine::ecs::{Component, entity, world::World};

#[derive(Clone, Component)]
pub struct Tag<T>(T);

fn main() {
    let mut world = World::default();
    let mut entites = Vec::new();
    {
        let arc_world = world.create_arc_world();
        let mut handles = Vec::new();
        for i in 1..5 {
            let arc_world = arc_world.clone();
            handles.push(thread::spawn(move || entity!(arc_world, Tag(i))));
        }

        for handle in handles {
            entites.push(handle.join().unwrap());
        }
        world.collect_arc_world(arc_world);
    }

    for entity in entites {
        println!(
            "{}",
            world.get_entity_component::<Tag<i32>>(&entity).unwrap().0
        );
    }
}
