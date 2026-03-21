//! Default Struct of Arrays (SoA) component storage.
//!
//! For storage using archetypes, use the `archetypes` feature and see the [`archetype`] module
//!
//! [`archetype`]: crate::archetype

use crate::component::Component;
use crate::entity::EntityId;
use crate::util::AnyMap;
use std::fmt::Debug;

/// A list of components of type [`T`], indexed by [`EntityId`].
///
/// `None` indicates that the entity at that index does not have the component.
pub type ComponentList<T> = Vec<Option<T>>;

#[derive(Default)]
/// A Struct of Arrays (SoA) component storage implementation.
///
/// For storage using archetypes, use the `archetypes` feature and see the [`archetype`] module.
///
/// # Examples
///
/// Creating a component store and adding the built-in [`Health`] component to an entity:
/// ```rust
/// # use necs::{ComponentStore, EntityStore, builtins::Health};
/// # let mut entity_store = EntityStore::new();
/// # let entity = entity_store.spawn();
///
/// let mut component_store = ComponentStore::new();
/// component_store.add(entity.id, Health::at_max(100f64));
///
/// assert_eq!(component_store.query::<Health>().len(), 1);
/// ```
///
/// Removing a component from an entity
/// ```rust
/// # use necs::{ComponentStore, EntityStore, builtins::{Health, Position}};
/// # let mut component_store = ComponentStore::new();
/// # let mut entity_store = EntityStore::new();
/// # let entity = entity_store.spawn();
///
/// component_store.add(entity.id, Health::at_max(100f64));
/// component_store.add(entity.id, Position::origin());
///
/// assert_eq!(component_store.query::<Health>().len(), 1);
/// assert_eq!(component_store.query::<Position>().len(), 1);
///
/// component_store.remove::<Health>(entity.id);
///
/// assert_eq!(component_store.query::<Health>().len(), 0);
/// assert_eq!(component_store.query::<Position>().len(), 1);
/// ```
///
/// Querying components and mutating them:
/// ```rust
/// # use necs::{ComponentStore, EntityStore, builtins::{Health, Position}};
/// # let mut component_store = ComponentStore::new();
/// # let mut entity_store = EntityStore::new();
/// # let entity = entity_store.spawn();
///
/// component_store.add(entity.id, Health::at_max(100f64));
///
/// for _ in 0..5 {
///     component_store.query_mut::<Health>()
///         .iter_mut()
///         .for_each(|c| { c.damage(10f64); });
/// }
///
/// assert_eq!(component_store.get::<Health>(entity.id).unwrap().health(), 50f64)
/// ```
///
/// [`Health`]: crate::builtins::Health
/// [`archetype`]: crate::archetype
pub struct ComponentStore {
    map: AnyMap,
    // Erasers are functions to remove a component at a specific index from a map.
    // Used when removing an entity when it is despawned
    erasers: Vec<Box<dyn Fn(&mut AnyMap, usize)>>,
}

impl Debug for ComponentStore {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ComponentStore")
            .field("map", &self.map)
            .finish()
    }
}

impl ComponentStore {
    /// Creates a new, empty `ComponentStore`.
    pub fn new() -> Self {
        Self::default()
    }

    /// Returns a reference to the underlying [`AnyMap`] storing the component lists.
    pub fn backing(&self) -> &AnyMap {
        &self.map
    }

    /// Returns a [`Vec`] of references to all components of type [`T`].
    ///
    /// This collects all [`Some(T)`] values from the component list for [`T`].
    /// Note that indices in the returned vector do not correspond to Entity IDs.
    pub fn query<T: Component>(&self) -> Vec<&T> {
        self.map
            .get::<ComponentList<T>>()
            .map(|list| list.iter().flatten().collect())
            .unwrap_or_default()
    }

    /// Returns a [`Vec`] of mutable references to all components of type [`T`].
    ///
    /// This collects all [`Some(T)`] values from the component list for [`T`].
    /// Note that indices in the returned vector do not correspond to Entity IDs.
    pub fn query_mut<T: Component>(&mut self) -> Vec<&mut T> {
        self.map
            .get_mut::<ComponentList<T>>()
            .map(|list| list.iter_mut().flatten().collect())
            .unwrap_or_default()
    }

    /// Adds a component of type [`T`] to the entity with the given `entity_id`.
    ///
    /// If the `entity_id` is larger than the current storage size, the storage
    /// is automatically resized (filled with `None`).
    /// If this is the first time [`T`] is added, a type eraser is registered for cleanup.
    pub fn add<T: Component>(&mut self, entity_id: EntityId, component: T) {
        if let Some(component_list) = self.map.get_mut::<ComponentList<T>>() {
            if entity_id as usize >= component_list.len() {
                // Need to ensure vector is long enough
                component_list.resize_with(entity_id + 1, || None);
            }

            component_list[entity_id] = Some(component);
        } else {
            // No list for the given component, so we create one
            let mut component_list: ComponentList<T> = ComponentList::new();
            component_list.resize_with(entity_id + 1, || None);
            component_list[entity_id] = Some(component);

            self.map.insert(component_list);

            // Register eraser for this type
            self.erasers.push(Box::new(|map, id| {
                if let Some(list) = map.get_mut::<ComponentList<T>>() {
                    if id < list.len() {
                        list[id] = None;
                    }
                }
            }))
        }
    }

    /// Removes the component of type [`T`] from the entity with the given `entity_id`.
    pub fn remove<T: Component>(&mut self, entity_id: EntityId) {
        if let Some(component_list) = self.map.get_mut::<ComponentList<T>>() {
            // Only remove if the entity id is smaller than the length of the list.
            //
            // This is to maintain the lazy growth, since always setting an element to None
            // means that the list will need to be resized occasionally.
            if entity_id < component_list.len() {
                component_list[entity_id] = None;
            }
        }
    }

    /// Removes all components for the specified entity across all component types.
    ///
    /// This invokes the type-erased cleanup functions registered when components were added.
    pub fn remove_all_for_entity(&mut self, entity_id: EntityId) {
        for eraser in &self.erasers {
            eraser(&mut self.map, entity_id);
        }
    }

    /// Retrieves a reference to a specific component for a specific entity ID, if it exists.
    pub fn get<T: Component>(&self, entity_id: EntityId) -> Option<&T> {
        self.map.get::<ComponentList<T>>()?.get(entity_id)?.as_ref()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::component::builtins::{Health, Position};

    #[test]
    fn store_add_get_remove() {
        let mut store = ComponentStore::new();
        let entity_id = 0;

        store.add(entity_id, Health::at_max(100.0));
        assert!(store.get::<Health>(entity_id).is_some());
        assert_eq!(store.get::<Health>(entity_id).unwrap().health(), 100.0);

        store.remove::<Health>(entity_id);
        assert!(store.get::<Health>(entity_id).is_none());
    }

    #[test]
    fn store_add_overwrite() {
        let mut store = ComponentStore::new();
        let entity_id = 1;

        store.add(entity_id, Health::at_max(100.0));
        store.add(entity_id, Health::at_max(50.0));

        assert_eq!(store.get::<Health>(entity_id).unwrap().health(), 50.0);
    }

    #[test]
    fn store_query() {
        let mut store = ComponentStore::new();

        store.add(0, Health::at_max(100.0));
        store.add(1, Health::at_max(50.0));
        // Entity 2 has no health

        let healths = store.query::<Health>();
        assert_eq!(healths.len(), 2);
    }

    #[test]
    fn store_remove_all() {
        let mut store = ComponentStore::new();
        let entity_id = 5;

        store.add(entity_id, Health::at_max(100.0));
        store.add(entity_id, Position::origin());

        assert!(store.get::<Health>(entity_id).is_some());
        assert!(store.get::<Position>(entity_id).is_some());

        store.remove_all_for_entity(entity_id);

        assert!(store.get::<Health>(entity_id).is_none());
        assert!(store.get::<Position>(entity_id).is_none());
    }

    #[test]
    fn store_lazy_growth() {
        let mut store = ComponentStore::new();
        let big_id = 1000;

        store.add(big_id, Health::at_max(100.0));
        assert!(store.get::<Health>(big_id).is_some());

        // Ensure that intermediate IDs are None
        assert!(store.get::<Health>(0).is_none());
        assert!(store.get::<Health>(999).is_none());
    }
}
