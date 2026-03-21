//! Provides an archetype-based storage model for the ECS.
//!
//! This module is only available when the `archetypes` feature is enabled.
//!
//! An archetype is a collection of entities that all have the same set of component types.
//! This storage model can provide better performance for iteration due to data locality,
//! at the cost of slower entity creation/destruction and component addition/removal,
//! as entities may need to be moved between archetypes.
//!
//! To get started, create a new [`ArchetypedWorld`].
use crate::bundle::Bundle;
use crate::component::{Component, archetype_store::ArchetypeStore};
use crate::entity::{Entity, EntityId, EntityStore};
use crate::query::{QueryTuple, QueryTupleMut};
use crate::{Query, QueryMut};
use std::any::{Any, TypeId};
use std::collections::{BTreeSet, HashMap};

#[macro_export]
macro_rules! types {
    ($($t:ty),*) => {
        &[$(TypeId::of::<$t>()),*]
    };
}

#[macro_export]
macro_rules! typeid {
    ($($t:ty)*) => {
        $(TypeId::of::<$t>()),*
    };
}

#[derive(Debug, Default)]
/// Represents a collection of entities that all share the same set of component types.
///
/// An `Archetype` stores components of the same type contiguously in memory,
/// which allows for highly efficient, cache-friendly iteration.
pub struct Archetype {
    columns: HashMap<TypeId, Box<dyn Any>>,
    entities: Vec<Entity>,
}

impl Archetype {
    /// Creates a new `Archetype` for a given component signature, using a registry to construct the columns.
    pub fn new(
        types: &Signature,
        registry: &HashMap<TypeId, ArchetypeComponentOperations>,
    ) -> Self {
        let mut columns = HashMap::new();

        for tid in types {
            // Use the registry to create a column of the correct type for each component
            if let Some(info) = registry.get(tid) {
                columns.insert(*tid, (info.create_vec_fn)());
            }
        }

        Self {
            columns,
            entities: Vec::new(),
        }
    }

    /// Adds an [`Entity`] to this archetype's entity list.
    pub fn push_entity(&mut self, entity: Entity) {
        self.entities.push(entity);
    }

    /// Retrieves the [`Entity`] handle at a specific row index within the archetype.
    pub fn get_entity(&self, idx: EntityId) -> &Entity {
        &self.entities[idx]
    }

    /// Removes an [`Entity`] from the archetype by swapping it with the last one.
    /// This is a O(1) operation.
    pub fn swap_remove_entity(&mut self, idx: usize) {
        self.entities.swap_remove(idx);
    }

    /// Internal helper: Bypasses the borrow checker to get a raw pointer to a column.
    /// Safety is enforced by the Query System ensuring unique [`TypeId`]s.
    pub unsafe fn get_column_raw(&self, id: TypeId) -> Option<*const dyn Any> {
        self.columns
            .get(&id)
            .map(|col| col.as_ref() as *const dyn Any)
    }

    /// Internal helper: Bypasses the borrow checker to get a raw pointer to a column.
    /// Safety is enforced by the Query System ensuring unique [`TypeId`]s
    pub unsafe fn get_column_mut_raw(&mut self, id: TypeId) -> Option<*mut dyn Any> {
        self.columns
            .get_mut(&id)
            .map(|col| col.as_mut() as *mut dyn Any)
    }

    /// Gets an immutable, type-erased reference to a component column by its [`TypeId`].
    pub fn get_column_by_typeid(&self, type_id: &TypeId) -> Option<&dyn Any> {
        self.columns.get(type_id).map(|col| col.as_ref())
    }

    /// Gets a immutable, type-erased reference to a component column by its type [`T`].
    pub fn get_column<T: Component>(&self) -> Option<&Vec<T>> {
        self.columns
            .get(&typeid!(T))
            .and_then(|col| col.downcast_ref::<Vec<T>>())
    }

    /// Gets a mutable, type-erased reference to a component column by its [`TypeId`].
    pub fn get_column_mut_by_typeid(&mut self, type_id: &TypeId) -> Option<&mut dyn Any> {
        self.columns.get_mut(type_id).map(|col| col.as_mut())
    }

    /// Gets a mutable, type-erased reference to a component column by its type [`T`].
    pub fn get_mut<T: Component>(&mut self) -> Option<&mut Vec<T>> {
        self.columns
            .get_mut(&typeid!(T))
            .and_then(|col| col.downcast_mut::<Vec<T>>())
    }

    /// Returns the number of entities in this archetype.
    pub fn len(&self) -> usize {
        self.entities.len()
    }
}

/// A collection of type-erased function pointers for managing a specific component type.
///
/// This is used by the archetype store to move components between archetypes and perform
/// other operations without knowing the concrete component type at compile time.
pub struct ArchetypeComponentOperations {
    /// A function pointer to move a component from one archetype's column to another.
    pub move_fn: fn(&mut dyn Any, &mut dyn Any, EntityId),
    /// A function pointer to create a new, empty [`Vec<T>`] for a component column.
    pub create_vec_fn: fn() -> Box<dyn Any>,
    /// A function pointer to remove a component from a column.
    pub remove_fn: fn(&mut dyn Any, EntityId),
    pub register_fn: fn(&mut ArchetypeStore),
}

/// A set of [`TypeId`]s representing the unique combination of components for an archetype.
///
/// A [`BTreeSet`] is used to ensure that signatures are canonical and comparable.
pub type Signature = BTreeSet<TypeId>;
/// A tuple containing an entity's component [`Signature`] and its row index within the archetype.
pub type EntitySignature = (Signature, EntityId);

#[derive(Default)]
/// An alternative [`World`] implementation that uses an archetype-based storage model.
///
/// This world organizes entities into [`Archetype`]s based on the components they have.
/// This approach is often more performant for systems that iterate over entities with
/// a specific set of components, as it improves data locality.
///
/// This struct is only available when the `archetypes` feature is enabled.
///
/// # Examples
///
/// Spawning an entity and adding the built-in [`Health`] component
///
/// ```rust
/// # use necs::{ArchetypedWorld, builtins::Health};
///
/// let mut world = ArchetypedWorld::new();
/// let entity = world.spawn();
///
/// world.add_component(&entity, Health::at_max(100f64));
///
/// assert!(world.get_component::<Health>(&entity).is_some());
/// assert_eq!(world.query_component::<Health>().len(), 1);
/// ```
///
/// Adding multiple components at a time:
/// ```rust
/// # use necs::{ArchetypedWorld, builtins::{Health, Position, Velocity}};
/// # let mut world = ArchetypedWorld::new();
/// # let entity = world.spawn();
///
/// world.add_components(&entity, (
///     Health::at_max(100f64),
///     Position::origin(),
///     Velocity::stationary()
/// ));
///
/// assert_eq!(world.get_entity_signature(&entity).unwrap().0.len(), 3);
/// assert!(world.get_component::<Health>(&entity).is_some());
/// assert!(world.get_component::<Position>(&entity).is_some());
/// assert!(world.get_component::<Velocity>(&entity).is_some());
/// ```
///
/// Removing a component:
/// ```rust
/// # use necs::{ArchetypedWorld, builtins::Health};
/// # let mut world = ArchetypedWorld::new();
/// # let entity = world.spawn();
/// # world.add_component(&entity, Health::at_max(100f64));
///
/// world.remove_component::<Health>(&entity);
///
/// assert!(world.get_component::<Health>(&entity).is_none());
/// assert_eq!(world.query_component::<Health>().len(), 0);
/// ```
///
/// Removing multiple components:
/// ```rust
/// # use necs::{ArchetypedWorld, builtins::{Health, Position, Velocity, Name}};
/// # let mut world = ArchetypedWorld::new();
/// # let entity = world.spawn();
///
/// world.add_components(&entity, (
///     Health::at_max(100f64),
///     Position::origin(),
///     Velocity::stationary()
/// ));
///
/// world.remove_components::<(Health, Position, Name)>(&entity);
///
/// assert_eq!(world.get_entity_signature(&entity).unwrap().0.len(), 1);
/// assert!(world.get_component::<Velocity>(&entity).is_some());
///
/// assert!(world.get_component::<Health>(&entity).is_none());
/// assert!(world.get_component::<Position>(&entity).is_none());
/// assert!(world.get_component::<Name>(&entity).is_none());
/// ```
///
/// Despawning an entity:
/// ```rust
/// # use necs::{ArchetypedWorld, builtins::Health};
/// # let mut world = ArchetypedWorld::new();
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
/// # use necs::{ArchetypedWorld, builtins::Health};
/// # let mut world = ArchetypedWorld::new();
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
/// [`World`]: crate::World
pub struct ArchetypedWorld {
    entities: EntityStore,
    archetype_store: ArchetypeStore,
}

impl ArchetypedWorld {
    /// Creates a new, empty `ArchetypedWorld`.
    pub fn new() -> Self {
        Self::default()
    }

    /// Spawns a new [`Entity`] in the world.
    ///
    /// The new entity will initially have no components and reside in the empty archetype.
    pub fn spawn(&mut self) -> Entity {
        let entity = self.entities.spawn();
        self.archetype_store.spawn_entity(entity);

        entity
    }

    pub fn spawn_with<B: Bundle>(&mut self, bundle: B) -> Entity {
        let entity = self.spawn();
        self.archetype_store.set_bundle(&entity, bundle);
        entity
    }

    /// Despawns an [`Entity`], removing it and all its associated components from the world.
    ///
    /// Returns `true` if the entity was successfully despawned, or `false` if the entity
    /// did not exist or was already dead.
    pub fn despawn(&mut self, entity: &Entity) -> bool {
        if self.entities.despawn(entity) {
            self.archetype_store.despawn_entity(entity);
            true
        } else {
            false
        }
    }

    /// Retrieves the [`EntitySignature`] (the archetype signature and the entity's row index)
    /// for a given entity, if it exists.
    pub fn get_entity_signature(&self, entity: &Entity) -> Option<&EntitySignature> {
        self.archetype_store.get_entity_signature(entity)
    }

    /// Checks if a given [`Entity`] is currently alive in the world.
    pub fn is_alive(&self, entity: &Entity) -> bool {
        self.entities.is_alive(entity)
    }

    /// Adds a [`Component`] to a specific [`Entity`].
    ///
    /// This may cause the entity to migrate to a different [`Archetype`].
    /// If the entity is not alive, the component is not added.
    pub fn add_component<T: Component>(&mut self, entity: &Entity, component: T) {
        if self.is_alive(entity) {
            self.archetype_store.set(entity, component);
        }
    }

    /// Adds a [`Bundle`] of [`Component`]s to a specific [`Entity`].
    ///
    /// This may cause the entity to migrate to a different [`Archetype`].
    /// If the entity is not alive, the components are not added
    pub fn add_components<B: Bundle>(&mut self, entity: &Entity, bundle: B) {
        if self.is_alive(entity) {
            self.archetype_store.set_bundle(entity, bundle);
        }
    }

    /// Removes a [`Component`] from a specific [`Entity`].
    ///
    /// This may cause the entity to migrate to a different [`Archetype`].
    /// If the entity is not alive, this operation has no effect.
    pub fn remove_component<T: Component>(&mut self, entity: &Entity) {
        if self.is_alive(entity) {
            self.archetype_store.remove::<T>(entity);
        }
    }

    /// Removes a [`Bundle`] of [`Component`]s from a specific [`Entity`].
    ///
    /// This may cause the entity to migrate to a different [`Archetype`].
    /// If the entity is not alive, this operation has no effect.
    pub fn remove_components<B: Bundle>(&mut self, entity: &Entity) {
        if self.is_alive(entity) {
            self.archetype_store.remove_bundle::<B>(entity);
        }
    }

    pub fn query<Q: QueryTuple>(&'_ self) -> Query<'_, Q> {
        Query::<Q>::new(&self.archetype_store)
    }

    pub fn query_mut<Q: QueryTupleMut>(&'_ mut self) -> QueryMut<'_, Q> {
        QueryMut::<Q>::new(&mut self.archetype_store)
    }

    /// Returns a list of references to all components of type [`T`] currently in the world.
    /// This involves iterating through all relevant archetypes.
    pub fn query_component<T: Component>(&self) -> Vec<&T> {
        self.archetype_store.query::<T>()
    }

    /// Returns a list of mutable references to all components of type [`T`] currently in the world.
    /// This involves iterating through all relevant archetypes.
    pub fn query_component_mut<T: Component>(&mut self) -> Vec<&mut T> {
        self.archetype_store.query_mut::<T>()
    }

    /// Retrieves a reference to a specific component for a specific entity, if it exists.
    pub fn get_component<T: Component>(&self, entity: &Entity) -> Option<&T> {
        if self.is_alive(entity) {
            self.archetype_store.get(entity)
        } else {
            None
        }
    }

    pub fn get_archetype_with_only(&self, typeid: &[TypeId]) -> Option<&Archetype> {
        self.archetype_store.get_archetype_with_only(typeid)
    }

    pub fn get_archetypes_with(&self, types: &[TypeId]) -> Vec<&Archetype> {
        self.archetype_store.get_archetypes_with(types)
    }

    pub fn get_archetype_with_only_mut(&mut self, typeid: &[TypeId]) -> Option<&mut Archetype> {
        self.archetype_store.get_archetype_with_only_mut(typeid)
    }

    pub fn get_archetypes_with_mut(&mut self, types: &[TypeId]) -> Vec<&mut Archetype> {
        self.archetype_store.get_archetypes_with_mut(types)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::component::builtins::*;

    #[test]
    fn world_spawn_and_add_component() {
        let mut aworld = ArchetypedWorld::new();
        let entity = aworld.spawn();

        aworld.add_component(&entity, Health::at_max(100f64));

        assert_eq!(
            aworld.get_component::<Health>(&entity),
            Some(&Health::at_max(100f64))
        );
    }

    #[test]
    fn world_spawn_and_remove_component() {
        let mut aworld = ArchetypedWorld::new();
        let entity = aworld.spawn();

        aworld.add_component(&entity, Health::at_max(100f64));

        assert_eq!(
            aworld.get_component::<Health>(&entity),
            Some(&Health::at_max(100f64))
        );

        aworld.remove_component::<Health>(&entity);

        assert_eq!(aworld.get_component::<Health>(&entity), None);
    }

    #[test]
    fn world_migrate_multiple_components() {
        let mut aworld = ArchetypedWorld::new();
        let entity = aworld.spawn();

        aworld.add_component(&entity, Health::at_max(100f64));
        aworld.add_component(&entity, Position::origin());
        aworld.add_component(&entity, Velocity::stationary());

        assert_eq!(
            aworld.get_component::<Health>(&entity),
            Some(&Health::at_max(100f64))
        );
        assert_eq!(
            aworld.get_component::<Position>(&entity),
            Some(&Position::origin())
        );
        assert_eq!(
            aworld.get_component::<Velocity>(&entity),
            Some(&Velocity::stationary())
        );

        let (sig, _) = aworld.get_entity_signature(&entity).unwrap();
        assert_eq!(sig.len(), 3);
    }

    #[test]
    fn world_swap_remove_integrity() {
        let mut aworld = ArchetypedWorld::new();
        let e1 = aworld.spawn();
        let e2 = aworld.spawn();

        aworld.add_component(&e1, Health::at_max(100f64));
        aworld.add_component(&e2, Health::at_max(200f64));

        let (sig1, idx1) = aworld.get_entity_signature(&e1).unwrap().clone();
        let (sig2, idx2) = aworld.get_entity_signature(&e2).unwrap().clone();

        assert_eq!(sig1, sig2);
        assert_eq!(idx1, 0);
        assert_eq!(idx2, 1);

        // Move e1 to a new archetype, this triggers a swap_remove
        // e2 should remain in the same archetype but move to index 0
        aworld.add_component(&e1, Position::origin());

        assert_eq!(
            aworld.get_component::<Health>(&e1),
            Some(&Health::at_max(100f64))
        );

        let (_, new_idx2) = aworld.get_entity_signature(&e2).unwrap().clone();
        assert_eq!(
            new_idx2, 0,
            "e2 index should have been updated to 0 after e1 migrated out!"
        );
        assert_eq!(
            aworld.get_component::<Health>(&e2),
            Some(&Health::at_max(200f64))
        );
    }

    #[test]
    fn world_query_component() {
        let mut aworld = ArchetypedWorld::new();
        let e1 = aworld.spawn();
        let e2 = aworld.spawn();

        aworld.add_component(&e1, Health::at_max(100f64));
        aworld.add_component(&e2, Health::at_max(200f64));
        aworld.add_component(&e2, Position::origin());
        aworld.add_component(&e2, Velocity::stationary());

        // e1 and e2 health component
        let health_cmps = aworld.query_component::<Health>();
        assert_eq!(health_cmps.len(), 2);

        // e2 position component
        let position_cmps = aworld.query_component::<Position>();
        assert_eq!(position_cmps.len(), 1);

        // e2 velocity component
        let velocity_cmps = aworld.query_component::<Velocity>();
        assert_eq!(velocity_cmps.len(), 1);
    }

    #[test]
    fn world_despawn_and_remove() {
        let mut aworld = ArchetypedWorld::new();
        let e1 = aworld.spawn();
        let e2 = aworld.spawn();

        aworld.add_component(&e1, Health::at_max(100f64));
        aworld.add_component(&e2, Health::at_max(200f64));

        aworld.remove_component::<Health>(&e1);
        assert!(aworld.get_component::<Health>(&e1).is_none());
        assert!(aworld.get_component::<Health>(&e2).is_some());

        aworld.despawn(&e2);
        assert!(aworld.get_component::<Health>(&e2).is_none());
        assert_eq!(aworld.query_component::<Health>().len(), 0);
    }

    #[test]
    fn world_spawn_with_bundle() {
        let mut aworld = ArchetypedWorld::new();
        let e1 = aworld.spawn_with((Health::at_max(100.0), Position::origin()));

        assert!(aworld.get_component::<Health>(&e1).is_some());
        assert!(aworld.get_component::<Position>(&e1).is_some());
    }

    #[test]
    fn world_remove_components_bundle() {
        let mut aworld = ArchetypedWorld::new();
        let e1 = aworld.spawn_with((
            Health::at_max(100.0),
            Position::origin(),
            Velocity::stationary(),
        ));

        aworld.remove_components::<(Health, Position)>(&e1);

        assert!(aworld.get_component::<Health>(&e1).is_none());
        assert!(aworld.get_component::<Position>(&e1).is_none());
        assert!(aworld.get_component::<Velocity>(&e1).is_some());
    }
}
