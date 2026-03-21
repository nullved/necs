#![allow(non_snake_case)]
//! Defines the query system for querying entities with multiple specific components.
//!
//! Queries allow querying over all entities possessing a specific set of components.

use crate::{Archetype, ArchetypeStore, Component};
use std::any::TypeId;
use std::collections::BTreeSet;
use std::marker::PhantomData;

/// A trait representing a tuple of immutable components to be queried.
///
/// This trait is automatically implemented for tuples of up to 16 [`Component`] types.
pub trait QueryTuple {
    type Item<'a>;

    fn type_ids() -> Vec<TypeId>;
    fn for_each_in_archetype<F>(arch: &Archetype, f: &mut F)
    where
        for<'a> F: FnMut(Self::Item<'a>);
}

/// A trait representing a tuple of mutable components to be queried.
///
/// This trait is automatically implemented for tuples of up to 16 [`Component`] types.
pub trait QueryTupleMut {
    type Item<'a>;

    fn type_ids() -> Vec<TypeId>;
    fn for_each_in_archetype<F>(arch: &mut Archetype, f: &mut F)
    where
        for<'a> F: FnMut(Self::Item<'a>);
}

macro_rules! impl_query_tuple {
    ($($name:ident),+) => {
        impl<$($name: Component),+> QueryTuple for ($($name,)+) {
            type Item<'a> = ($(&'a $name,)+);

            fn type_ids() -> Vec<TypeId> {
                vec![$(TypeId::of::<$name>()),+]
            }

            fn for_each_in_archetype<Fun>(arch: &Archetype, f: &mut Fun)
            where for<'a> Fun: FnMut(Self::Item<'a>) {
                unsafe {
                    // 1. Get raw pointers to all requested columns
                    #[allow(unused_parens)]
                    if let ($(Some($name)),+) = ($(arch.get_column_raw(TypeId::of::<$name>())),+) {
                        // 2. Downcast the raw pointers to Vec references
                        #[allow(unused_parens)]
                        $(let $name = (&*$name).downcast_ref::<Vec<$name>>().unwrap();)+

                        // 3. Iterate via index, as all columns in an archetype share the same length
                        let len = arch.len();
                        for i in 0..len {
                            f(($(&$name[i],)+));
                        }
                    }
                }
            }
        }

        impl<$($name: Component),+> QueryTupleMut for ($($name,)+) {
            type Item<'a> = ($(&'a mut $name,)+);

            fn type_ids() -> Vec<TypeId> {
                vec![$(TypeId::of::<$name>()),+]
            }

            fn for_each_in_archetype<Fun>(arch: &mut Archetype, f: &mut Fun)
            where for<'a> Fun: FnMut(Self::Item<'a>) {
                unsafe {
                    // 1. Get mutable raw pointers to all requested columns
                    #[allow(unused_parens)]
                    if let ($(Some($name)),+) = ($(arch.get_column_mut_raw(TypeId::of::<$name>())),+) {
                        // 2. Downcast the raw pointers to mutable Vec references
                        #[allow(unused_parens)]
                        $(let $name = (&mut *$name).downcast_mut::<Vec<$name>>().unwrap();)+

                        // 3. Iterate via index
                        let len = arch.len();
                        for i in 0..len {
                            f(($(&mut $name[i],)+));
                        }
                    }
                }
            }
        }
    };
}

// Implement query tuple for up to 16 entries
impl_query_tuple!(A);
impl_query_tuple!(A, B);
impl_query_tuple!(A, B, C);
impl_query_tuple!(A, B, C, D);
impl_query_tuple!(A, B, C, D, E);
impl_query_tuple!(A, B, C, D, E, F);
impl_query_tuple!(A, B, C, D, E, F, G);
impl_query_tuple!(A, B, C, D, E, F, G, H);
impl_query_tuple!(A, B, C, D, E, F, G, H, I);
impl_query_tuple!(A, B, C, D, E, F, G, H, I, J);
impl_query_tuple!(A, B, C, D, E, F, G, H, I, J, K);
impl_query_tuple!(A, B, C, D, E, F, G, H, I, J, K, L);
impl_query_tuple!(A, B, C, D, E, F, G, H, I, J, K, L, M);
impl_query_tuple!(A, B, C, D, E, F, G, H, I, J, K, L, M, N);
impl_query_tuple!(A, B, C, D, E, F, G, H, I, J, K, L, M, N, O);
impl_query_tuple!(A, B, C, D, E, F, G, H, I, J, K, L, M, N, O, P);

/// An iterator-like object for querying immutable components.
///
/// This struct is created via [`ArchetypedWorld::query`].
///
/// [`ArchetypedWorld::query`]: crate::ArchetypedWorld::query
pub struct Query<'a, Q: QueryTuple> {
    matching_archetypes: Vec<&'a Archetype>,
    _marker: PhantomData<Q>,
}

impl<'a, Q: QueryTuple> Query<'a, Q> {
    /// Creates a new query against the given [`ArchetypeStore`].
    ///
    /// It identifies all [`Archetype`]s that contain the components specified in [`Q`].
    pub fn new(store: &'a ArchetypeStore) -> Self {
        Self {
            matching_archetypes: store.get_archetypes_with(&Q::type_ids()),
            _marker: PhantomData,
        }
    }

    /// Returns the number of [`Archetype`]s that match this query.
    pub fn arch_matches(&self) -> usize {
        self.matching_archetypes.len()
    }

    /// Executes the closure `f` for every [`Component`] in every matching archetype.
    ///
    /// The closure receives a tuple of references corresponding to [`Q`].
    pub fn for_each<F>(&self, mut f: F)
    where
        for<'b> F: FnMut(Q::Item<'b>),
    {
        for arch in &self.matching_archetypes {
            Q::for_each_in_archetype(arch, &mut f);
        }
    }
}

/// An iterator-like object for querying mutable components.
///
/// This struct is created via [`ArchetypedWorld::query_mut`].
///
/// [`ArchetypedWorld::query_mut`]: ArchetypedWorld::query_mut
pub struct QueryMut<'a, Q: QueryTupleMut> {
    matching_archetypes: Vec<&'a mut Archetype>,
    _marker: PhantomData<Q>,
}

impl<'a, Q: QueryTupleMut> QueryMut<'a, Q> {
    /// Creates a new mutable query against the given [`ArchetypeStore`].
    ///
    /// # Panics
    ///
    /// Panics if the query tuple contains duplicate [`Component`] types (e.g., `(Health, Health)`).
    pub fn new(store: &'a mut ArchetypeStore) -> Self {
        let type_ids = Q::type_ids();

        let unique_count = type_ids.iter().collect::<BTreeSet<_>>().len();
        if unique_count != type_ids.len() {
            panic!("Duplicate component types in mutable query!")
        }

        Self {
            matching_archetypes: store.get_archetypes_with_mut(&type_ids),
            _marker: PhantomData,
        }
    }

    /// Returns the number of [`Archetype`]s that match this query.
    pub fn matches(&self) -> usize {
        self.matching_archetypes.len()
    }

    /// Executes the closure `f` for every entity in every matching [`Archetype`].
    ///
    /// The closure receives a tuple of mutable references corresponding to [`Q`].
    pub fn for_each<F>(&mut self, mut f: F)
    where
        for<'b> F: FnMut(Q::Item<'b>),
    {
        for arch in &mut self.matching_archetypes {
            Q::for_each_in_archetype(arch, &mut f);
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::{
        ArchetypedWorld,
        builtins::{Health, Name, Position, Velocity},
    };

    #[test]
    fn query_one_component() {
        let mut world = ArchetypedWorld::new();
        let entity = world.spawn();

        world.add_component(&entity, Health::at_max(100f64));
        world.add_component(&entity, Name::new(String::from("Test")));

        let query1 = world.query_component::<Health>();
        assert_eq!(query1.len(), 1, "Incorrect query result size!");
        assert_eq!(
            query1,
            vec![&Health::at_max(100f64)],
            "Incorrect query results!"
        );

        let query2 = world.query::<(Health,)>();
        assert!(
            query2.arch_matches() >= 1,
            "Did not find matching archetype!"
        );
    }

    #[test]
    fn query_multiple_components() {
        let mut world = ArchetypedWorld::new();
        let entity = world.spawn();

        world.add_component(&entity, Health::at_max(100f64));
        world.add_component(&entity, Name::new(String::from("Test")));

        let query1 = world.query::<(Health, Name)>();
        assert!(
            query1.arch_matches() >= 1,
            "Did not find matching archetype!"
        );

        let query2 = world.query::<(Position, Velocity)>();
        assert_eq!(
            query2.arch_matches(),
            0,
            "Matching archetypes found when there should be none!"
        );
    }

    #[test]
    fn query_mutate() {
        let mut world = ArchetypedWorld::new();
        let entity = world.spawn();

        world.add_component(&entity, Health::at_max(100f64));

        let mut query = world.query_mut::<(Health,)>();

        assert!(query.matches() >= 1, "No matching archetypes found");

        query.for_each(|(h,)| {
            h.damage(10f64);
        });

        assert_eq!(
            world.get_component::<Health>(&entity).unwrap().health(),
            90f64,
            "Query did not mutate!"
        );
    }

    #[test]
    #[should_panic(expected = "Duplicate component types in mutable query!")]
    fn query_multiple_mutate_same() {
        let mut world = ArchetypedWorld::new();
        let _ = world.query_mut::<(Health, Health)>();
    }

    #[test]
    fn query_subset_matches() {
        let mut world = ArchetypedWorld::new();

        let e1 = world.spawn();
        world.add_component(&e1, Health::at_max(100.0));
        world.add_component(&e1, Name::new(String::from("E1")));

        let e2 = world.spawn();
        world.add_component(&e2, Health::at_max(50.0));
        world.add_component(&e2, Name::new(String::from("E2")));
        world.add_component(&e2, Position::origin());

        let mut count = 0;
        world.query::<(Health, Name)>().for_each(|(_h, _n)| {
            count += 1;
        });

        assert_eq!(
            count, 2,
            "Query should match entities across different archetypes"
        );
    }

    #[test]
    fn query_mut_multiple_archetypes() {
        let mut world = ArchetypedWorld::new();

        let e1 = world.spawn();
        world.add_component(&e1, Health::at_max(100.0));

        let e2 = world.spawn();
        world.add_component(&e2, Health::at_max(50.0));
        world.add_component(&e2, Position::origin());

        world.query_mut::<(Health,)>().for_each(|(h,)| {
            h.damage(10.0);
        });

        assert_eq!(world.get_component::<Health>(&e1).unwrap().health(), 90.0);
        assert_eq!(world.get_component::<Health>(&e2).unwrap().health(), 40.0);
    }

    #[test]
    fn query_disjoint_components() {
        let mut world = ArchetypedWorld::new();
        let entity = world.spawn();
        world.add_component(&entity, Health::at_max(100f64));

        let query = world.query::<(Position,)>();
        assert_eq!(query.arch_matches(), 0);

        let mut count = 0;
        query.for_each(|_| count += 1);
        assert_eq!(count, 0);
    }

    #[test]
    fn query_empty_world() {
        let world = ArchetypedWorld::new();
        let query = world.query::<(Health,)>();
        assert_eq!(query.arch_matches(), 0);

        let mut count = 0;
        query.for_each(|_| count += 1);
        assert_eq!(count, 0);
    }

    #[test]
    fn query_matches_super_set() {
        let mut world = ArchetypedWorld::new();
        let e1 = world.spawn();
        world.add_component(&e1, Health::at_max(100.0));
        world.add_component(&e1, Name::new(String::from("E1")));
        world.add_component(&e1, Position::origin());

        let mut count = 0;
        // Query for Health and Name, should match entity with Health, Name AND Position
        world.query::<(Health, Name)>().for_each(|(_h, _n)| {
            count += 1;
        });

        assert_eq!(
            count, 1,
            "Query should match archetype that has more components than queried"
        );
    }
}
