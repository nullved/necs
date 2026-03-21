//! The main container for the Entity Component System (ECS).
//!
//! The [`World`] manages entities and components

use crate::component::{Component, store::ComponentStore};
use crate::entity::{Entity, EntityStore};

#[derive(Debug, Default)]
/// The `World` struct manages all entities and their associated components.
/// It is responsible for creating, destroying, and querying entities and components.
///
/// After an entity is despawned, any queries for components will return [`None`]
///
/// To create a new world, use [`World::new`]
///
/// # Examples
///
/// Spawning an entity and adding the built-in [`Health`] component
///
/// ```rust
/// # use necs::{World, builtins::Health};
///
/// let mut world = World::new();
/// let entity = world.spawn();
///
/// world.add_component(&entity, Health::at_max(100f64));
///
/// assert!(world.get_component::<Health>(&entity).is_some());
/// assert_eq!(world.query_component::<Health>().len(), 1);
/// ```
///
/// Removing a component:
/// ```rust
/// # use necs::{World, builtins::Health};
/// # let mut world = World::new();
/// # let entity = world.spawn();
/// # world.add_component(&entity, Health::at_max(100f64));
///
/// world.remove_component::<Health>(&entity);
///
/// assert!(world.get_component::<Health>(&entity).is_none());
/// assert_eq!(world.query_component::<Health>().len(), 0);
/// ```
///
/// Despawning an entity:
/// ```rust
/// # use necs::{World, builtins::Health};
/// # let mut world = World::new();
/// # let entity = world.spawn();
///
/// world.add_component(&entity, Health::at_max(100f64));
/// world.despawn(&entity);
///
/// assert!(!world.is_alive(&entity));
/// assert!(world.get_component::<Health>(&entity).is_none());
/// assert_eq!(world.query_component::<Health>().len(), 0);
///
/// ```
///
/// Querying components and mutating them:
/// ```rust
/// # use necs::{World, builtins::Health};
/// # let mut world = World::new();
/// # let entity = world.spawn();
///
/// world.add_component(&entity, Health::at_max(100f64));
///
/// for _ in 0..5 {
///     world.query_component_mut::<Health>()
///         .iter_mut()
///         .for_each(|c| { c.damage(10f64); });
/// }
///
/// assert_eq!(world.get_component::<Health>(&entity).unwrap().health(), 50f64)
/// ```
///
/// [`Health`]: crate::component::builtins::Health
pub struct World {
    entities: EntityStore,
    components: ComponentStore,
}

impl World {
    /// Creates a new, empty [`World`].
    pub fn new() -> Self {
        Self::default()
    }

    /// Spawns a new [`Entity`] in the world.
    ///
    /// Returns the newly created entity.
    pub fn spawn(&mut self) -> Entity {
        self.entities.spawn()
    }

    /// Despawns an [`Entity`], removing it and all its associated components from the world.
    ///
    /// Returns `true` if the entity was successfully despawned, or `false` if the entity
    /// did not exist or was already dead.
    pub fn despawn(&mut self, entity: &Entity) -> bool {
        if self.entities.despawn(entity) {
            self.components.remove_all_for_entity(entity.id);
            true
        } else {
            false
        }
    }

    /// Checks if a given [`Entity`] is currently alive in the world.
    pub fn is_alive(&self, entity: &Entity) -> bool {
        self.entities.is_alive(entity)
    }

    /// Adds a component to a specific [`Entity`].
    ///
    /// If the entity is not alive, the component is not added.
    pub fn add_component<T: Component>(&mut self, entity: &Entity, component: T) {
        if self.entities.is_alive(entity) {
            self.components.add(entity.id, component);
        }
    }

    /// Removes a component of type [`T`] from the specified entity.
    pub fn remove_component<T: Component>(&mut self, entity: &Entity) {
        self.components.remove::<T>(entity.id);
    }

    /// Returns a list of references to all components of type [`T`] currently in the world.
    pub fn query_component<T: Component>(&self) -> Vec<&T> {
        self.components.query::<T>()
    }

    /// Returns a list of mutable references to all components of type [`T`] currently in the world.
    pub fn query_component_mut<T: Component>(&mut self) -> Vec<&mut T> {
        self.components.query_mut::<T>()
    }

    /// Retrieves a reference to a specific component for a specific entity ID, if it exists.
    pub fn get_component<T: Component>(&self, entity: &Entity) -> Option<&T> {
        self.components.get::<T>(entity.id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::component::builtins::{Health, Position, Velocity};

    #[test]
    fn spawn_despawn_recycle() {
        let mut world = World::new();

        let e1 = world.spawn();

        world.add_component(&e1, Health::at_max(100f64));

        assert_eq!(e1.id, 0);
        assert_eq!(e1.generation, 0);
        assert!(world.get_component::<Health>(&e1).is_some());

        world.despawn(&e1);

        assert!(!world.is_alive(&e1));
        assert!(world.get_component::<Health>(&e1).is_none());

        let e2 = world.spawn();

        assert_eq!(e2.id, 0, "ID was NOT recycled!");
        assert_eq!(e2.generation, 1, "Generation was NOT incremented!");

        assert!(
            world.get_component::<Health>(&e2).is_none(),
            "Recycled entity inherited old component!"
        );
        assert!(!world.is_alive(&e1));
    }

    #[test]
    fn despawn_after_recycle_id() {
        let mut world = World::new();

        let e1 = world.spawn();
        world.add_component(&e1, Health::at_max(100f64));

        assert!(world.get_component::<Health>(&e1).is_some());

        world.despawn(&e1);
        assert!(!world.is_alive(&e1));
        assert!(world.get_component::<Health>(&e1).is_none());

        let e2 = world.spawn();
        world.add_component(&e2, Health::at_max(200f64));

        assert_eq!(e2.id, 0, "ID was not recycled!");
        assert_eq!(e2.generation, 1, "Generation was not incremented!");

        world.despawn(&e1);

        assert_eq!(
            world.get_component::<Health>(&e2),
            Some(&Health::at_max(200f64)),
            "World removed components from same ID, different generation!"
        );
        assert!(!world.is_alive(&e1));
    }

    #[test]
    fn add_component() {
        let mut world = World::new();
        let entity = world.spawn();

        world.add_component(&entity, Health::at_max(100f64));
    }

    #[test]
    fn query_component() {
        let mut world = World::new();
        let entity = world.spawn();

        world.add_component(&entity, Health::at_max(100f64));
        world.add_component(&entity, Position::origin());
        world.add_component(&entity, Velocity::stationary());

        assert_eq!(
            world.query_component::<Health>(),
            vec![&Health::at_max(100f64)]
        );
        assert_eq!(
            world.query_component::<Position>(),
            vec![&Position::origin()]
        );
        assert_eq!(
            world.query_component::<Velocity>(),
            vec![&Velocity::stationary()]
        );
    }

    #[test]
    fn remove_component() {
        let mut world = World::new();
        let entity = world.spawn();

        world.add_component(&entity, Health::at_max(100f64));
        world.add_component(&entity, Position::origin());

        assert_eq!(
            world.query_component::<Position>(),
            vec![&Position::origin()]
        );

        world.remove_component::<Position>(&entity);

        assert_eq!(world.query_component::<Position>(), Vec::<&Position>::new());
    }

    #[test]
    fn add_component_to_dead_entity() {
        let mut world = World::new();
        let entity = world.spawn();
        world.despawn(&entity);

        world.add_component(&entity, Health::at_max(100.0));
        assert!(world.get_component::<Health>(&entity).is_none());
    }

    #[test]
    fn component_persistence_multi_entity() {
        let mut world = World::new();
        let e1 = world.spawn();
        let e2 = world.spawn();

        world.add_component(&e1, Health::at_max(100.0));
        world.add_component(&e2, Health::at_max(50.0));

        assert_eq!(world.get_component::<Health>(&e1).unwrap().health(), 100.0);
        assert_eq!(world.get_component::<Health>(&e2).unwrap().health(), 50.0);

        world.despawn(&e1);

        assert!(world.get_component::<Health>(&e1).is_none());
        assert_eq!(world.get_component::<Health>(&e2).unwrap().health(), 50.0);
    }
}
