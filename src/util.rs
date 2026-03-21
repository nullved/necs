use std::any::{Any, TypeId};
use std::collections::HashMap;

#[derive(Debug, Default)]
pub struct AnyMap {
    map: HashMap<TypeId, Box<dyn Any>>,
}

impl AnyMap {
    pub fn new() -> Self {
        Self {
            map: HashMap::new(),
        }
    }

    pub fn backing(&self) -> &HashMap<TypeId, Box<dyn Any>> {
        &self.map
    }

    pub fn backing_mut(&mut self) -> &mut HashMap<TypeId, Box<dyn Any>> {
        &mut self.map
    }

    pub fn put<T: Any + 'static>(&mut self, value: T) {
        self.map.insert(TypeId::of::<T>(), Box::new(value));
    }

    pub fn get<T: Any + 'static>(&self) -> Option<&T> {
        self.map
            .get(&TypeId::of::<T>())
            .and_then(|any| any.downcast_ref::<T>())
    }

    pub fn get_mut<T: Any + 'static>(&mut self) -> Option<&mut T> {
        self.map
            .get_mut(&TypeId::of::<T>())
            .and_then(|any| any.downcast_mut::<T>())
    }

    pub fn unique_keys(&self) -> usize {
        self.map.keys().count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn any_map_unique_keys() {
        let mut anymap = AnyMap::new();
        anymap.put(1u32);
        anymap.put("hello");
        anymap.put(true);

        assert_eq!(anymap.unique_keys(), 3);
    }

    #[test]
    fn any_map_get() {
        let mut anymap = AnyMap::new();
        anymap.put(1u32);
        anymap.put("hello");

        assert_eq!(anymap.get::<u32>(), Some(&1u32));
        assert_eq!(anymap.get::<&str>(), Some(&"hello"));
        assert_eq!(anymap.get::<bool>(), None);
    }

    #[test]
    fn any_map_get_mut() {
        let mut anymap = AnyMap::new();
        anymap.put(1u32);
        anymap.put("hello");

        assert_eq!(anymap.get_mut::<u32>(), Some(&mut 1u32));
        assert_eq!(anymap.get_mut::<&str>(), Some(&mut "hello"));
    }

    #[test]
    fn any_map_in_block() {
        let mut anymap = AnyMap::new();

        anymap.put(1u32);

        {
            anymap.put("hello");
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

        anymap.put(test.clone());

        assert_eq!(anymap.get::<TestStruct>(), Some(&test));
    }

    #[test]
    fn any_map_struct_in_block() {
        #[derive(Clone, Debug, PartialEq, Eq, Hash)]
        struct TestStruct {
            a: u32,
            b: String,
        }

        let mut anymap = AnyMap::new();

        {
            let test = TestStruct {
                a: 1u32,
                b: "hello".to_string(),
            };

            anymap.put(test);
        }

        assert_eq!(
            anymap.get::<TestStruct>(),
            Some(&TestStruct {
                a: 1u32,
                b: "hello".to_string()
            })
        )
    }

    #[test]
    fn any_map_backing() {
        let mut anymap = AnyMap::new();
        anymap.put(1u32);
        anymap.put("hello");

        let mut map: HashMap<TypeId, Box<dyn Any>> = HashMap::new();
        map.insert(TypeId::of::<u32>(), Box::new(1u32));
        map.insert(TypeId::of::<&str>(), Box::new("hello"));

        for (key, value) in map {
            if key == TypeId::of::<u32>() {
                assert_eq!(
                    anymap.get::<u32>(),
                    Some(value.downcast_ref::<u32>().unwrap())
                );
            } else if key == TypeId::of::<&str>() {
                assert_eq!(
                    anymap.get::<&str>(),
                    Some(value.downcast_ref::<&str>().unwrap())
                );
            } else {
                panic!("Unexpected key type");
            }
        }
    }

    #[test]
    #[should_panic]
    fn any_map_panic() {
        let mut anymap = AnyMap::new();
        anymap.put(1u32);
        anymap.put("hello");
        anymap.put(true);

        anymap.get::<i32>().unwrap();
    }
}
