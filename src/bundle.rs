#![allow(unused_parens, non_snake_case)]
//! Defines the [`Bundle`] trait for working with sets of [`Component`]s.
//!
//! Bundles allow spawning entities with multiple components, or adding/removing
//! multiple components from existing entities in a single operation.
//!
//! This trait is only available when the `archetypes` feature is enabled.

use crate::{Archetype, ArchetypeStore, Component, Signature};
use std::any::TypeId;

/// A collection of [`Component`]s that can be added to an entity together.
///
/// This trait is automatically implemented for tuples of components (up to 16).
pub trait Bundle {
    /// Returns the unique [`TypeId`] of all components in this bundle.
    fn type_ids() -> Vec<TypeId>;
    /// Registers all [`Component`] types in the bundle with the [`ArchetypeStore`].
    fn register(&self, store: &mut ArchetypeStore);
    /// Internal method to write the bundle's data into a specific archetype.
    ///
    /// This handles both new components (pushing to columns) and overwriting
    /// existing components (updating the last element) during migration.
    fn apply_to_archetype(self, arch: &mut Archetype, old_sig: &Signature);
}

macro_rules! impl_bundle {
    ($($name:ident),+) => {
        impl<$($name: Component),+> Bundle for ($($name,)+) {
            fn type_ids() -> Vec<TypeId> {
                vec![$(TypeId::of::<$name>()),+]
            }

            fn register(&self, store: &mut ArchetypeStore) {
                $(
                    store.register::<$name>();
                )+
            }

            fn apply_to_archetype(self, arch: &mut Archetype, old_sig: &Signature) {
                let ($($name,)+) = self;
                $(
                    let tid = TypeId::of::<$name>();
                    let col = arch.get_mut::<$name>().unwrap();
                    if old_sig.contains(&tid) {
                        // Moved from old archetype
                        let last_idx = col.len() - 1;
                        col[last_idx] = $name;
                    } else {
                        // Brand new component
                        col.push($name);
                    }
                )+
            }
        }
    };
}

// Implement bundle tuple for up to 16 entries
impl_bundle!(A);
impl_bundle!(A, B);
impl_bundle!(A, B, C);
impl_bundle!(A, B, C, D);
impl_bundle!(A, B, C, D, E);
impl_bundle!(A, B, C, D, E, F);
impl_bundle!(A, B, C, D, E, F, G);
impl_bundle!(A, B, C, D, E, F, G, H);
impl_bundle!(A, B, C, D, E, F, G, H, I);
impl_bundle!(A, B, C, D, E, F, G, H, I, J);
impl_bundle!(A, B, C, D, E, F, G, H, I, J, K);
impl_bundle!(A, B, C, D, E, F, G, H, I, J, K, L);
impl_bundle!(A, B, C, D, E, F, G, H, I, J, K, L, M);
impl_bundle!(A, B, C, D, E, F, G, H, I, J, K, L, M, N);
impl_bundle!(A, B, C, D, E, F, G, H, I, J, K, L, M, N, O);
impl_bundle!(A, B, C, D, E, F, G, H, I, J, K, L, M, N, O, P);

#[cfg(test)]
mod tests {
    use crate::{ArchetypedWorld, builtins::*};

    #[test]
    fn spawn_with_bundle() {
        let mut world = ArchetypedWorld::new();
        let entity = world.spawn_with((Health::at_max(100.0), Name::new(String::from("Hero"))));

        assert!(world.get_component::<Health>(&entity).is_some());
        assert_eq!(world.get_component::<Name>(&entity).unwrap().name(), "Hero");
        // Check signature size (Health + Name)
        assert_eq!(world.get_entity_signature(&entity).unwrap().0.len(), 2);
    }

    #[test]
    fn add_one_component() {
        let mut world = ArchetypedWorld::new();
        let entity = world.spawn();

        world.add_components(&entity, (Health::at_max(100f64),));

        assert_eq!(world.query_component::<Health>().len(), 1);
        assert_eq!(world.query_component::<Position>().len(), 0);
        assert!(world.get_component::<Health>(&entity).is_some());
    }

    #[test]
    fn add_multiple_components() {
        let mut world = ArchetypedWorld::new();
        let entity = world.spawn();

        world.add_components(
            &entity,
            (
                Health::at_max(100f64),
                Position::origin(),
                Velocity::stationary(),
            ),
        );

        assert_eq!(world.query_component::<Health>().len(), 1);
        assert_eq!(world.query_component::<Position>().len(), 1);
        assert_eq!(world.query_component::<Velocity>().len(), 1);
        assert_eq!(world.query_component::<Name>().len(), 0);
        assert!(world.get_component::<Health>(&entity).is_some());
        assert!(world.get_component::<Position>(&entity).is_some());
        assert!(world.get_component::<Velocity>(&entity).is_some());
        assert!(world.get_component::<Name>(&entity).is_none());
    }

    #[test]
    fn bundle_overwrites_existing() {
        let mut world = ArchetypedWorld::new();
        let entity = world.spawn();

        world.add_component(&entity, Health::at_max(50.0));

        assert_eq!(
            world.get_component::<Health>(&entity).unwrap().health(),
            50.0
        );
        assert!(world.get_component::<Position>(&entity).is_none());

        // Add bundle containing Health, which should overwrite the 50.0
        world.add_components(&entity, (Health::at_max(100.0), Position::origin()));

        assert_eq!(
            world.get_component::<Health>(&entity).unwrap().health(),
            100.0
        );
        assert!(world.get_component::<Position>(&entity).is_some());
    }
}
