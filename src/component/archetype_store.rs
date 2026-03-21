//! Internal storage implementation for an archetype-based ECS
//!
//! This module is only available when the `archetypes` feature is enabled

use crate::archetype::{Archetype, ArchetypeComponentOperations, EntitySignature, Signature};
use crate::bundle::Bundle;
use crate::component::Component;
use crate::entity::{Entity, EntityId};
use std::any::TypeId;
use std::collections::HashMap;

#[derive(Default)]
/// The internal store that manages archetypes and entity signatures
///
/// It maps entities to their specific [`Archetype`] and row index, and manages
/// the registry of component operations (moving/removing components dynamically)
///
/// # Examples
///
/// Creating an archetype store and adding the built-in [`Health`] component to an entity:
/// ```rust
/// # use necs::{ArchetypeStore, EntityStore, builtins::Health};
/// # let mut entity_store = EntityStore::new();
/// # let entity = entity_store.spawn();
///
/// let mut archetype_store = ArchetypeStore::new();
/// archetype_store.spawn_entity(entity);
/// archetype_store.set(&entity, Health::at_max(100f64));
///
/// assert_eq!(archetype_store.query::<Health>().len(), 1);
/// ```
///
/// Removing a component from an entity
/// ```rust
/// # use necs::{ArchetypeStore, EntityStore, builtins::{Health, Position}};
/// # let mut archetype_store = ArchetypeStore::new();
/// # let mut entity_store = EntityStore::new();
/// # let entity = entity_store.spawn();
/// # archetype_store.spawn_entity(entity);
///
/// archetype_store.set(&entity, Health::at_max(100f64));
/// archetype_store.set(&entity, Position::origin());
///
/// assert_eq!(archetype_store.query::<Health>().len(), 1);
/// assert_eq!(archetype_store.query::<Position>().len(), 1);
///
/// archetype_store.remove::<Health>(&entity);
///
/// assert_eq!(archetype_store.query::<Health>().len(), 0);
/// assert_eq!(archetype_store.query::<Position>().len(), 1);
/// ```
///
/// Querying components and mutating them:
/// ```rust
/// # use necs::{ArchetypeStore, EntityStore, builtins::{Health, Position}};
/// # let mut archetype_store = ArchetypeStore::new();
/// # let mut entity_store = EntityStore::new();
/// # let entity = entity_store.spawn();
/// # archetype_store.spawn_entity(entity);
///
/// archetype_store.set(&entity, Health::at_max(100f64));
///
/// for _ in 0..5 {
///     archetype_store.query_mut::<Health>()
///         .iter_mut()
///         .for_each(|c| { c.damage(10f64); });
/// }
///
/// assert_eq!(archetype_store.get::<Health>(&entity).unwrap().health(), 50f64)
/// ```
pub struct ArchetypeStore {
    archetypes: HashMap<Signature, Archetype>,
    registry: HashMap<TypeId, ArchetypeComponentOperations>,
    entity_signatures: HashMap<EntityId, EntitySignature>,
}

impl ArchetypeStore {
    /// Creates a new, empty `ArchetypeStore`.
    pub fn new() -> Self {
        Self::default()
    }

    /// Returns the [`EntitySignature`] of the given [`Entity`], if it exists.
    pub fn get_entity_signature(&self, entity: &Entity) -> Option<&EntitySignature> {
        self.entity_signatures.get(&entity.id)
    }

    /// Registers type-erased operations for a component type [`T`].
    ///
    /// This ensures that the store knows how to move or remove [`T`] even when
    /// working with type-erased [`Any`] columns.
    ///
    /// [`Any`]: std::any::Any
    pub fn register<T: Component>(&mut self) {
        let type_id = TypeId::of::<T>();
        self.registry
            .entry(type_id)
            .or_insert(ArchetypeComponentOperations {
                create_vec_fn: || Box::new(Vec::<T>::new()),
                move_fn: |src, dst, idx| {
                    let src_vec = src.downcast_mut::<Vec<T>>().expect("Source type mismatch!");
                    let dst_vec = dst
                        .downcast_mut::<Vec<T>>()
                        .expect("Destination type mismatch!");
                    let element = src_vec.swap_remove(idx);
                    dst_vec.push(element);
                },
                remove_fn: |any, idx| {
                    let vec = any.downcast_mut::<Vec<T>>().expect("Remove type mismatch!");
                    vec.swap_remove(idx);
                },
                register_fn: |store| store.register::<T>(),
            });
    }

    /// Adds a new [`Entity`] to the store.
    ///
    /// Newly spawned entities begin in the default archetype (empty signature)
    pub fn spawn_entity(&mut self, entity: Entity) {
        let sig = Signature::default();
        let arch = self
            .archetypes
            .entry(sig.clone())
            .or_insert_with(|| Archetype::new(&sig, &self.registry));

        self.entity_signatures.insert(entity.id, (sig, arch.len()));
        arch.push_entity(entity);
    }

    /// Removes an [`Entity`] from the store.
    ///
    /// This removes the entity from its current [`Archetype`], executes cleanup
    /// for its [`Component`]s, and updates the internal index of any entity that
    /// was swapped into its place
    pub fn despawn_entity(&mut self, entity: &Entity) -> bool {
        if let Some((sig, idx)) = self.entity_signatures.remove(&entity.id) {
            let arch = self.archetypes.get_mut(&sig).expect("Archetype missing!");

            // 1. Remove components from all columns
            for type_id in &sig {
                let col = arch
                    .get_column_mut_by_typeid(type_id)
                    .expect("Column missing!");
                let info = self.registry.get(type_id).expect("Component info missing!");
                (info.remove_fn)(col, idx);
            }

            // 2. Remove entity handle and handle update
            arch.swap_remove_entity(idx);
            if idx < arch.len() {
                let moved_entity = arch.get_entity(idx);
                if let Some(esig) = self.entity_signatures.get_mut(&moved_entity.id) {
                    esig.1 = idx;
                }
            }

            return true;
        }

        false
    }

    /// Adds a [`Component`] to an [`Entity`], potentially migrating it to a new [`Archetype`].
    ///
    /// If the entity already has the component, it is updated in place.
    /// If not, the entity is moved to an archetype that includes the new component type
    pub fn set<T: Component>(&mut self, entity: &Entity, component: T) {
        self.register::<T>();

        let (old_sig, old_idx) = self
            .entity_signatures
            .get(&entity.id)
            .cloned()
            .expect("Entity not found!");

        let mut new_sig = old_sig.clone();
        let t_type_id = TypeId::of::<T>();
        new_sig.insert(t_type_id);

        // Case 1: Entity already has the component, just update it
        if new_sig == old_sig {
            let arch = self.archetypes.get_mut(&old_sig).unwrap();
            let col = arch
                .get_column_mut_by_typeid(&t_type_id)
                .unwrap()
                .downcast_mut::<Vec<T>>()
                .unwrap();
            col[old_idx] = component;
            return;
        }

        // Case 2: Migration needed.
        self.migrate::<T>(entity, old_sig, old_idx, new_sig, Some(Box::new(component)));
    }

    /// Adds a [`Bundle`] of [`Component`]s to an [`Entity`], potentially migrating it to a new [`Archetype`].
    ///
    /// If the entity has a component, it is updated in place.
    /// If not, the entity is moved to an archetype that includes the new component type.
    pub fn set_bundle<B: Bundle>(&mut self, entity: &Entity, bundle: B) {
        bundle.register(self);

        let (old_sig, old_idx) = self
            .entity_signatures
            .get(&entity.id)
            .cloned()
            .expect("Entity not found!");

        let mut new_sig = old_sig.clone();
        for t in B::type_ids() {
            new_sig.insert(t);
        }

        // Case 1: Entity already has all components, just update them
        if new_sig == old_sig {
            let arch = self.archetypes.get_mut(&old_sig).unwrap();
            bundle.apply_to_archetype(arch, &old_sig);
            return;
        }

        self.migrate_bundle::<B>(entity, old_sig, old_idx, new_sig, Some(bundle));
    }

    /// Removes a [`Component`] from an [`Entity`], potentially migrating it to a new [`Archetype`]
    ///
    /// If the entity does not have the component, this operation does nothing.
    pub fn remove<T: Component>(&mut self, entity: &Entity) {
        self.register::<T>();

        let (old_sig, old_idx) = self
            .entity_signatures
            .get(&entity.id)
            .cloned()
            .expect("Entity not found!");
        let t_type_id = TypeId::of::<T>();

        // Case 1: A component that does not exist on the entity is being removed, do nothing
        if !old_sig.contains(&t_type_id) {
            return;
        }

        let mut new_sig = old_sig.clone();
        new_sig.remove(&t_type_id);

        // Case 2: Migration needed.
        self.migrate::<T>(entity, old_sig, old_idx, new_sig, None::<Box<T>>);
    }

    /// Removes a [`Bundle`] of [`Component`]s from an [`Entity`], potentially migrating it to a new [`Archetype`].
    ///
    /// If the entity does not have any of the components, this operation does nothing.
    pub fn remove_bundle<B: Bundle>(&mut self, entity: &Entity) {
        let (old_sig, old_idx) = self
            .entity_signatures
            .get(&entity.id)
            .cloned()
            .expect("Entity not found!");

        let mut new_sig = old_sig.clone();
        let mut changed = false;

        for tid in B::type_ids() {
            changed |= new_sig.remove(&tid);
        }

        // No components changed, do nothing
        if !changed {
            return;
        }

        self.migrate_bundle::<B>(entity, old_sig, old_idx, new_sig, None);
    }

    /// Internal helper to migrate an entity between archetypes
    fn migrate<T: Component>(
        &mut self,
        entity: &Entity,
        old_sig: Signature,
        old_idx: EntityId,
        new_sig: Signature,
        component: Option<Box<T>>,
    ) {
        // Ensure the target archetype exists
        if !self.archetypes.contains_key(&new_sig) {
            let new_arch = Archetype::new(&new_sig, &self.registry);
            self.archetypes.insert(new_sig.clone(), new_arch);
        }

        // Use raw pointers to avoid double mutable borrowing from the same HashMap
        //
        // This is safe because:
        // 1. We know old_sig != new_sig
        // 2. We are not modifying the HashMap while iterating over it
        let old_arch_ptr: *mut Archetype = self
            .archetypes
            .get_mut(&old_sig)
            .expect("Old archetype missing!");
        let new_arch_ptr: *mut Archetype = self
            .archetypes
            .get_mut(&new_sig)
            .expect("New archetype missing!");

        unsafe {
            let old_arch = &mut *old_arch_ptr;
            let new_arch = &mut *new_arch_ptr;

            // 1. Move components in the new archetype from the old archetype to the new one
            for type_id in old_sig.intersection(&new_sig) {
                let src_col = old_arch.get_column_mut_by_typeid(type_id).unwrap();
                let dst_col = new_arch.get_column_mut_by_typeid(type_id).unwrap();

                let info = self.registry.get(type_id).unwrap();
                (info.move_fn)(src_col, dst_col, old_idx);
            }

            // 2. Add or remove the component from the new archetype
            if let Some(component) = component {
                // Add component
                let col = new_arch
                    .get_column_mut_by_typeid(&TypeId::of::<T>())
                    .unwrap()
                    .downcast_mut::<Vec<T>>()
                    .unwrap();
                col.push(*component);
            } else {
                // Remove component
                let col = old_arch
                    .get_column_mut_by_typeid(&TypeId::of::<T>())
                    .unwrap();
                let info = self.registry.get(&TypeId::of::<T>()).unwrap();
                (info.remove_fn)(col, old_idx);
            }

            // 3. Move the entity from the old archetype to the new one
            new_arch.push_entity(*entity);
            old_arch.swap_remove_entity(old_idx);

            // 4. Update index for the entity swapped in the old archetype
            if old_idx < old_arch.len() {
                let moved_entity = old_arch.get_entity(old_idx);
                if let Some(esig) = self.entity_signatures.get_mut(&moved_entity.id) {
                    esig.1 = old_idx;
                }
            }

            // 5. Update the entity's signature and its new index
            self.entity_signatures
                .insert(entity.id, (new_sig, new_arch.len() - 1));
        }
    }

    /// Internal helper to migrate a bundle between archetypes
    pub fn migrate_bundle<B: Bundle>(
        &mut self,
        entity: &Entity,
        old_sig: Signature,
        old_idx: EntityId,
        new_sig: Signature,
        bundle: Option<B>,
    ) {
        // Ensure the target archetype exists
        if !self.archetypes.contains_key(&new_sig) {
            let new_arch = Archetype::new(&new_sig, &self.registry);
            self.archetypes.insert(new_sig.clone(), new_arch);
        }

        // Use raw pointers to avoid double mutable borrowing from the same HashMap
        //
        // This is safe because:
        // 1. We know old_sig != new_sig
        // 2. We are not modifying the HashMap while iterating over it
        let old_arch_ptr: *mut Archetype = self
            .archetypes
            .get_mut(&old_sig)
            .expect("Old archetype missing!");
        let new_arch_ptr: *mut Archetype = self
            .archetypes
            .get_mut(&new_sig)
            .expect("New archetype missing!");

        unsafe {
            let old_arch = &mut *old_arch_ptr;
            let new_arch = &mut *new_arch_ptr;

            // 1. Move shared components
            // Effectively a push into the new columns for these types.
            for tid in old_sig.intersection(&new_sig) {
                let src_col = old_arch.get_column_mut_by_typeid(tid).unwrap();
                let dst_col = new_arch.get_column_mut_by_typeid(tid).unwrap();

                let info = self.registry.get(tid).unwrap();
                (info.move_fn)(src_col, dst_col, old_idx);
            }

            // 2. Handle data migration
            if let Some(bundle) = bundle {
                bundle.apply_to_archetype(new_arch, &old_sig)
            }

            // 3. Remove components that are being removed
            // Applies for both adding or removing a bundle
            for tid in old_sig.difference(&new_sig) {
                let col = old_arch.get_column_mut_by_typeid(tid).unwrap();
                let info = self.registry.get(tid).unwrap();
                (info.remove_fn)(col, old_idx);
            }

            // 4. Move entity to new archetype
            new_arch.push_entity(*entity);
            let new_idx = new_arch.len() - 1;
            old_arch.swap_remove_entity(old_idx);

            // 5. Update index for the entity swapped in the old archetype
            if old_idx < old_arch.len() {
                let moved_entity = old_arch.get_entity(old_idx);
                if let Some(esig) = self.entity_signatures.get_mut(&moved_entity.id) {
                    esig.1 = old_idx;
                }
            }

            // 6. Update the entity's signature
            self.entity_signatures.insert(entity.id, (new_sig, new_idx));
        }
    }

    /// Retrieves a reference to a component for a specific entity.
    pub fn get<T: Component>(&self, entity: &Entity) -> Option<&T> {
        let (sig, idx) = self.entity_signatures.get(&entity.id)?;
        let arch = self.archetypes.get(sig)?;
        let col = arch.get_column_by_typeid(&TypeId::of::<T>())?;
        let vec = col.downcast_ref::<Vec<T>>()?;

        vec.get(*idx)
    }

    /// Returns a list of references to all [`Component`]s of type [`T`] across all [`Archetype`]s
    pub fn query<T: Component>(&self) -> Vec<&T> {
        let type_id = TypeId::of::<T>();
        let mut components = Vec::new();

        for (sig, arch) in &self.archetypes {
            if sig.contains(&type_id) {
                if let Some(col) = arch.get_column_by_typeid(&type_id) {
                    let vec = col.downcast_ref::<Vec<T>>().unwrap();
                    components.extend(vec.iter());
                }
            }
        }

        components
    }

    /// Returns a list of mutable references to all [`Component`]s of type [`T`] across all [`Archetype`]s
    pub fn query_mut<T: Component>(&mut self) -> Vec<&mut T> {
        let type_id = TypeId::of::<T>();
        let mut components = Vec::new();

        for (sig, arch) in &mut self.archetypes {
            if sig.contains(&type_id) {
                if let Some(col) = arch.get_column_mut_by_typeid(&type_id) {
                    let vec = col.downcast_mut::<Vec<T>>().unwrap();
                    components.extend(vec.iter_mut());
                }
            }
        }

        components
    }

    /// Gets a list of references to [`Archetypes`] that have the specific [`TypeId`]s.
    pub fn get_archetypes_with(&self, types: &[TypeId]) -> Vec<&Archetype> {
        self.archetypes
            .iter()
            .filter(|(sig, _)| types.iter().all(|t| sig.contains(t)))
            .map(|(_, arch)| arch)
            .collect()
    }

    /// Gets a reference to the [`Archetype`] that has only the specified [`TypeId`]s, if it exists.
    pub fn get_archetype_with_only(&self, types: &[TypeId]) -> Option<&Archetype> {
        let target_sig: Signature = types.iter().cloned().collect();
        self.archetypes.get(&target_sig)
    }

    /// Gets a list of mutable references to [`Archetypes`] that have the specific [`TypeId`]s.
    pub fn get_archetypes_with_mut(&mut self, types: &[TypeId]) -> Vec<&mut Archetype> {
        self.archetypes
            .iter_mut()
            .filter(|(sig, _)| types.iter().all(|t| sig.contains(t)))
            .map(|(_, arch)| arch)
            .collect()
    }

    /// Gets a mutable reference to the [`Archetype`] that has only the specified [`TypeId`]s, if it exists.
    pub fn get_archetype_with_only_mut(&mut self, types: &[TypeId]) -> Option<&mut Archetype> {
        let target_sig: Signature = types.iter().cloned().collect();
        self.archetypes.get_mut(&target_sig)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        EntityStore,
        builtins::{Health, Name, Position},
    };

    #[test]
    fn archetype_store_set_get() {
        let mut store = ArchetypeStore::new();
        let mut entity_store = EntityStore::new();
        let entity = entity_store.spawn();
        store.spawn_entity(entity);

        store.set(&entity, Health::at_max(100.0));
        assert_eq!(store.get::<Health>(&entity).unwrap().health(), 100.0);
    }

    #[test]
    fn archetype_store_remove() {
        let mut store = ArchetypeStore::new();
        let mut entity_store = EntityStore::new();
        let entity = entity_store.spawn();
        store.spawn_entity(entity);

        store.set(&entity, Health::at_max(100.0));
        assert!(store.get::<Health>(&entity).is_some());

        store.remove::<Health>(&entity);
        assert!(store.get::<Health>(&entity).is_none());
    }

    #[test]
    fn archetype_store_migrate_preserves_data() {
        let mut store = ArchetypeStore::new();
        let mut entity_store = EntityStore::new();
        let entity = entity_store.spawn();
        store.spawn_entity(entity);

        store.set(&entity, Health::at_max(100.0));
        store.set(&entity, Position::new(1.0, 2.0, 3.0));

        assert_eq!(store.get::<Health>(&entity).unwrap().health(), 100.0);
        assert_eq!(store.get::<Position>(&entity).unwrap().x, 1.0);
    }

    #[test]
    fn archetype_store_query() {
        let mut store = ArchetypeStore::new();
        let mut entity_store = EntityStore::new();
        let e1 = entity_store.spawn();
        let e2 = entity_store.spawn();
        store.spawn_entity(e1);
        store.spawn_entity(e2);

        store.set(&e1, Health::at_max(100.0));
        store.set(&e2, Health::at_max(50.0));
        store.set(&e2, Name::new(String::from("Entity2")));

        let healths = store.query::<Health>();
        assert_eq!(healths.len(), 2);
    }

    #[test]
    fn archetype_store_bundle_migration() {
        let mut store = ArchetypeStore::new();
        let mut entity_store = EntityStore::new();
        let entity = entity_store.spawn();
        store.spawn_entity(entity);

        store.set_bundle(
            &entity,
            (Health::at_max(100.0), Name::new(String::from("Bundle"))),
        );

        assert!(store.get::<Health>(&entity).is_some());
        assert!(store.get::<Name>(&entity).is_some());
    }

    #[test]
    fn archetype_store_despawn() {
        let mut store = ArchetypeStore::new();
        let mut entity_store = EntityStore::new();
        let entity = entity_store.spawn();
        store.spawn_entity(entity);

        store.set(&entity, Health::at_max(100.0));
        assert!(store.despawn_entity(&entity));

        // Entity shouldn't exist in store anymore
        assert!(store.get::<Health>(&entity).is_none());
    }
}
