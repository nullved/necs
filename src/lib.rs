#[cfg(feature = "archetypes")]
pub mod archetype;
pub mod component;
pub mod entity;
pub mod util;
pub mod world;

#[cfg(test)]
mod tests {
    use crate::component::builtins::Health;
    use crate::world::World;

    #[test]
    fn spawn_despawn_recycle() {
        let mut world = World::new();

        let e1 = world.spawn();

        world.add_component(&e1, Health::at_max(100f64));

        assert_eq!(e1.id, 0);
        assert_eq!(e1.generation, 0);
        assert!(world.get_component::<Health>(e1.id).is_some());

        world.despawn(e1);

        assert!(!world.is_alive(&e1));
        assert!(world.get_component::<Health>(e1.id).is_none());

        let e2 = world.spawn();

        assert_eq!(e2.id, 0, "ID was NOT recycled!");
        assert_eq!(e2.generation, 1, "Generation was NOT incremented!");

        assert!(
            world.get_component::<Health>(e2.id).is_none(),
            "Recycled entity inherited old component!"
        );
        assert!(!world.is_alive(&e1));
    }

    #[test]
    fn despawn_after_recycle_id() {
        let mut world = World::new();

        let e1 = world.spawn();
        world.add_component(&e1, Health::at_max(100f64));

        assert!(world.get_component::<Health>(e1.id).is_some());

        world.despawn(e1);
        assert!(!world.is_alive(&e1));
        assert!(world.get_component::<Health>(e1.id).is_none());

        let e2 = world.spawn();
        world.add_component(&e2, Health::at_max(200f64));

        assert_eq!(e2.id, 0, "ID was NOT recycled!");
        assert_eq!(e2.generation, 1, "Generation was NOT incremented!");

        world.despawn(e1);

        assert_eq!(
            world.get_component::<Health>(e2.id),
            Some(&Health::at_max(200f64)),
            "World removed components from same ID, different generation!"
        );
        assert!(!world.is_alive(&e1));
    }
}
