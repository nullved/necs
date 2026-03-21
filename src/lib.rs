//! A simple entity component system (ECS), primarily for learning purposes.
//!
//! necs provides two storage backends:
//! 1. A default sparse-set based [`World`]
//! 2. An archetype-based [`ArchetypedWorld`] (requires `archetypes` feature)
//!
//! necs is not an ECS framework. While there are no built-in systems,
//! you can implement your own systems by querying the world.

#[cfg(feature = "archetypes")]
mod archetype;
#[cfg(feature = "archetypes")]
mod bundle;
mod component;
mod entity;
#[cfg(feature = "archetypes")]
mod query;
mod util;
mod world;

#[cfg(feature = "archetypes")]
pub use archetype::{
    Archetype, ArchetypeComponentOperations, ArchetypedWorld, EntitySignature, Signature,
};
#[cfg(feature = "archetypes")]
pub use bundle::Bundle;
#[cfg(feature = "archetypes")]
pub use component::archetype_store::ArchetypeStore;
#[cfg(feature = "archetypes")]
pub use query::{Query, QueryMut, QueryTuple, QueryTupleMut};

pub use component::{Component, builtins, store::ComponentStore};
pub use entity::{Entity, EntityGeneration, EntityId, EntityStore};
pub use util::AnyMap;
pub use world::World;
