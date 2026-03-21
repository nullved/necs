pub mod builtins;
pub mod store;

#[cfg(feature = "archetypes")]
pub mod archetype_store;

pub trait Component: 'static {}
impl<T: Sized + 'static> Component for T {}
