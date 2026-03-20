use crate::entity::EntityId;
use crate::util::AnyMap;
use std::fmt::Debug;

pub mod builtins;
pub mod maps;

pub trait Component: 'static {}
impl<T: Sized + 'static> Component for T {}

pub type ComponentList<T> = Vec<Option<T>>;

#[derive(Default)]
pub struct ComponentStore {
    map: AnyMap,
    /// Erasers are functions to remove a component at a specific index from a map.
    /// Used when removing an entity when it is despawned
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
    pub fn new() -> Self {
        Self::default()
    }

    pub fn backing(&self) -> &AnyMap {
        &self.map
    }

    pub fn query<T: Component>(&self) -> Vec<&T> {
        self.map
            .get::<ComponentList<T>>()
            .map(|list| list.iter().flatten().collect())
            .unwrap_or_default()
    }

    pub fn query_mut<T: Component>(&mut self) -> Vec<&mut T> {
        self.map
            .get_mut::<ComponentList<T>>()
            .map(|list| list.iter_mut().flatten().collect())
            .unwrap_or_default()
    }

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

            self.map.put(component_list);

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

    pub fn remove_all_for_entity(&mut self, entity_id: EntityId) {
        for eraser in &self.erasers {
            eraser(&mut self.map, entity_id);
        }
    }
}
