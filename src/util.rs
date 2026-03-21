//! Utility functions and structures
//!
//! Contains a simple implementation of an [`AnyMap`]

use std::any::{Any, TypeId};
use std::collections::HashMap;

/// A simple implementation of a map that can store any type of value.
///
/// If you need an anymap, consider using the [`anymap`] crate over this implementation
///
/// # Examples
///
/// ```rust
/// # use necs::AnyMap;
///
/// let mut anymap = AnyMap::new();
/// anymap.insert(1u32);
/// anymap.insert("hello");
///
/// assert_eq!(anymap.get::<u32>().unwrap(), &1u32);
/// assert_eq!(anymap.get::<&str>().unwrap(), &"hello");
/// ```
///
/// For more advanced usage, use [`AnyMap::backing`] or [`AnyMap::backing_mut`]
///
/// ```rust
/// # use necs::AnyMap;
/// # use std::any::TypeId;
///
/// let mut anymap = AnyMap::new();
/// anymap.insert(1u32);
///
/// let mut count = 0;
/// for (k, v) in anymap.backing() {
///    if k == &TypeId::of::<u32>() {
///        count += 1;
///    }
/// }
///
/// assert_eq!(count, 1);
/// ```
///
/// [`anymap`]: https://crates.io/crates/anymap
#[derive(Debug, Default)]
pub struct AnyMap {
    map: HashMap<TypeId, Box<dyn Any>>,
}

impl AnyMap {
    /// Create an empty [`AnyMap`]
    pub fn new() -> Self {
        Self {
            map: HashMap::new(),
        }
    }

    /// Returns a reference to the [`HashMap`] backing this [`AnyMap`]
    pub fn backing(&self) -> &HashMap<TypeId, Box<dyn Any>> {
        &self.map
    }

    /// Returns a mutable reference to the [`HashMap`] backing this [`AnyMap`]
    pub fn backing_mut(&mut self) -> &mut HashMap<TypeId, Box<dyn Any>> {
        &mut self.map
    }

    /// Sets the value stored for the type [`T`].
    /// If there already was a value for type [`T`], that value is overwritten
    pub fn insert<T: Any + 'static>(&mut self, value: T) {
        self.map.insert(TypeId::of::<T>(), Box::new(value));
    }

    /// Returns a reference to the value stored in the collection for type [`T`], if it exists.
    pub fn get<T: Any + 'static>(&self) -> Option<&T> {
        self.map
            .get(&TypeId::of::<T>())
            .and_then(|any| any.downcast_ref::<T>())
    }

    /// Returns a mutable reference to the value stored in the collection for type [`T`], if it exists.
    pub fn get_mut<T: Any + 'static>(&mut self) -> Option<&mut T> {
        self.map
            .get_mut(&TypeId::of::<T>())
            .and_then(|any| any.downcast_mut::<T>())
    }

    /// Returns the number of items stored in the collection.
    pub fn len(&self) -> usize {
        self.map.keys().count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn any_map_unique_keys() {
        let mut anymap = AnyMap::new();
        anymap.insert(1u32);
        anymap.insert("hello");
        anymap.insert(true);

        assert_eq!(anymap.len(), 3);
    }

    #[test]
    fn any_map_get() {
        let mut anymap = AnyMap::new();
        anymap.insert(1u32);
        anymap.insert("hello");

        assert_eq!(anymap.get::<u32>(), Some(&1u32));
        assert_eq!(anymap.get::<&str>(), Some(&"hello"));
        assert_eq!(anymap.get::<bool>(), None);
    }

    #[test]
    fn any_map_get_mut() {
        let mut anymap = AnyMap::new();
        anymap.insert(1u32);
        anymap.insert("hello");

        if let Some(val) = anymap.get_mut::<u32>() {
            *val += 1;
        }

        assert_eq!(anymap.get::<u32>(), Some(&2u32));
    }

    #[test]
    fn any_map_overwrite() {
        let mut anymap = AnyMap::new();
        anymap.insert(1u32);
        assert_eq!(anymap.get::<u32>(), Some(&1u32));

        anymap.insert(2u32);
        assert_eq!(anymap.get::<u32>(), Some(&2u32));
    }

    #[test]
    fn any_map_in_block() {
        let mut anymap = AnyMap::new();

        anymap.insert(1u32);

        {
            anymap.insert("hello");
        }

        assert_eq!(anymap.get::<&str>(), Some(&"hello"));
    }

    #[test]
    fn any_map_struct() {
        #[derive(Clone, Debug, PartialEq, Eq, Hash)]
        struct TestStruct {
            a: u32,
            b: String,
        }

        let mut anymap = AnyMap::new();
        let test = TestStruct {
            a: 1u32,
            b: "hello".to_string(),
        };

        anymap.insert(test.clone());

        assert_eq!(anymap.get::<TestStruct>(), Some(&test));
    }

    #[test]
    fn any_map_backing() {
        let mut anymap = AnyMap::new();
        anymap.insert(1u32);
        anymap.insert("hello");

        let map = anymap.backing();
        assert!(map.contains_key(&TypeId::of::<u32>()));
        assert!(map.contains_key(&TypeId::of::<&str>()));
    }

    #[test]
    #[should_panic]
    fn any_map_panic() {
        let mut anymap = AnyMap::new();
        anymap.insert(1u32);

        // This should panic because i32 is not in the map
        let _ = anymap.get::<i32>().unwrap();
    }
}
