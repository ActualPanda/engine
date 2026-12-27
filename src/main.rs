use async_trait::async_trait;
use engine::ecs::{
    Component,
    entity::Entity,
    query::Query,
    system::System,
    systems,
    world::{Multiverse, World},
};

pub struct TagAlterSystem;

#[async_trait]
impl System for TagAlterSystem {
    fn filter(&self, entity: &Entity) -> bool {
        entity.has_component::<Tag<i32>>()
    }
    async fn update(&self, multiverse: Multiverse) -> Multiverse {
        let mut world = multiverse.lock().unwrap();
        let entities = world
            .entities
            .iter_mut()
            .filter(|entity| self.filter(entity));
        for entity in entities {
            if let Some(value) = entity.get_component_mut::<Tag<i32>>() {
                value.0 += 32;
                entity.dirty = true;
            }
        }

        multiverse.clone()
    }
}

pub struct TagReadSystem;

#[async_trait]
impl System for TagReadSystem {
    fn filter(&self, entity: &Entity) -> bool {
        entity.has_component::<Tag<i32>>() && entity.has_component::<Tag<f32>>()
    }

    async fn update(&self, multiverse: Multiverse) -> Multiverse {
        let world = multiverse.lock().unwrap();
        let entities = world.entities.iter().filter(|e| self.filter(e));
        for entity in entities {
            println!(
                "{} {}",
                entity.get_component::<Tag<i32>>().unwrap().0,
                entity.get_component::<Tag<f32>>().unwrap().0
            )
        }
        multiverse.clone()
    }
}

#[derive(Clone, Component)]
pub struct Tag<T>(T);

fn main() {
    let q: Query<(Tag<i32>, Tag<f32>)> = Query::new();

    q.get_type();

    let mut world = World::default();
    let e = world
        .create_entity()
        .add_component(Tag(32))
        .add_component(Tag(32.32f32))
        .build();
    world.add_entity(e);
    let e = world.create_entity().add_component(Tag(43)).build();
    world.add_entity(e);
    let e = world.create_entity().add_component(Tag(69)).build();
    world.add_entity(e);

    let systems = systems!(TagAlterSystem, TagReadSystem);

    let multiverses = async_util::block_on(async {
        systems
            .iter()
            .map(|system| system.update(world.clone().into()))
            .map(async_util::block_on)
            .collect::<Vec<_>>()
    });

    for m in multiverses {
        world.collect_multiverse(m);
    }

    let read_systems = systems!(TagReadSystem);
    let multiverses = async_util::block_on(async {
        read_systems
            .iter()
            .map(|system| system.update(world.clone().into()))
            .map(async_util::block_on)
            .collect::<Vec<_>>()
    });

    for m in multiverses {
        world.collect_multiverse(m);
    }
}
