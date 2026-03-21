use crate::component::Component;
use crate::entity::{Entity, EntityId, EntityStore};
use std::any::{Any, TypeId};
use std::collections::{BTreeSet, HashMap};

#[derive(Debug, Default)]
pub struct Archetype {
    columns: HashMap<TypeId, Box<dyn Any>>,
    entities: Vec<Entity>,
}

impl Archetype {
    pub fn new(types: &Signature, registry: &HashMap<TypeId, ComponentInfo>) -> Self {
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

    pub fn len(&self) -> usize {
        self.entities.len()
    }
}

pub struct ComponentInfo {
    pub move_fn: fn(&mut dyn Any, &mut dyn Any, usize),
    pub create_vec_fn: fn() -> Box<dyn Any>,
    pub remove_fn: fn(&mut dyn Any, usize),
}

type Signature = BTreeSet<TypeId>;
type EntitySignature = (Signature, usize);

#[derive(Default)]
pub struct ArchetypeStore {
    pub archetypes: HashMap<Signature, Archetype>,
    pub registry: HashMap<TypeId, ComponentInfo>,
    pub entity_signatures: HashMap<EntityId, EntitySignature>,
}

impl ArchetypeStore {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register_component<T: Component>(&mut self) {
        let type_id = TypeId::of::<T>();
        self.registry.entry(type_id).or_insert(ComponentInfo {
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
        });
    }

    pub fn spawn_entity(&mut self, entity: Entity) {
        let sig = Signature::default();
        let arch = self
            .archetypes
            .entry(sig.clone())
            .or_insert_with(|| Archetype::new(&sig, &self.registry));

        self.entity_signatures
            .insert(entity.id, (sig, arch.entities.len()));
        arch.entities.push(entity);
    }

    pub fn despawn_entity(&mut self, entity: &Entity) -> bool {
        if let Some((sig, idx)) = self.entity_signatures.remove(&entity.id) {
            let arch = self.archetypes.get_mut(&sig).expect("Archetype missing!");

            // 1. Remove components from all columns
            for type_id in &sig {
                let col = arch.columns.get_mut(type_id).expect("Column missing!");
                let info = self.registry.get(type_id).expect("Component info missing!");
                (info.remove_fn)(col.as_mut(), idx);
            }

            // 2. Remove entity handle and handle update
            arch.entities.swap_remove(idx);
            if idx < arch.len() {
                let moved_entity = arch.entities[idx];
                if let Some(esig) = self.entity_signatures.get_mut(&moved_entity.id) {
                    esig.1 = idx;
                }
            }

            return true;
        }

        false
    }

    pub fn add_component<T: Component>(&mut self, entity: &Entity, component: T) {
        self.register_component::<T>();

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
                .columns
                .get_mut(&t_type_id)
                .unwrap()
                .downcast_mut::<Vec<T>>()
                .unwrap();
            col[old_idx] = component;
            return;
        }

        // Case 2: Migration needed.
        self.migrate_components::<T>(entity, old_sig, old_idx, new_sig, Some(Box::new(component)));
    }

    pub fn remove_component<T: Component>(&mut self, entity: &Entity) {
        self.register_component::<T>();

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
        self.migrate_components::<T>(entity, old_sig, old_idx, new_sig, None::<Box<T>>);
    }

    /// Internal helper to migrate an entity between archetypes
    fn migrate_components<T: Component>(
        &mut self,
        entity: &Entity,
        old_sig: Signature,
        old_idx: usize,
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
                let src_col = old_arch.columns.get_mut(type_id).unwrap();
                let dst_col = new_arch.columns.get_mut(type_id).unwrap();

                let info = self.registry.get(type_id).unwrap();
                (info.move_fn)(src_col.as_mut(), dst_col.as_mut(), old_idx);
            }

            // 2. Add or remove the component from the new archetype
            if let Some(component) = component {
                // Add component
                let col = new_arch
                    .columns
                    .get_mut(&TypeId::of::<T>())
                    .unwrap()
                    .downcast_mut::<Vec<T>>()
                    .unwrap();
                col.push(*component);
            } else {
                // Remove component
                let col = old_arch.columns.get_mut(&TypeId::of::<T>()).unwrap();
                let info = self.registry.get(&TypeId::of::<T>()).unwrap();
                (info.remove_fn)(col.as_mut(), old_idx);
            }

            // 3. Move the entity from the old archetype to the new one
            new_arch.entities.push(*entity);
            old_arch.entities.swap_remove(old_idx);

            // 4. Update index for the entity swapped in the old archetype
            if old_idx < old_arch.entities.len() {
                let moved_entity = old_arch.entities[old_idx];
                if let Some(esig) = self.entity_signatures.get_mut(&moved_entity.id) {
                    esig.1 = old_idx;
                }
            }

            // 5. Update the entity's signature and its new index
            self.entity_signatures
                .insert(entity.id, (new_sig, new_arch.len() - 1));
        }
    }

    pub fn get_component<T: Component>(&self, entity: &Entity) -> Option<&T> {
        let (sig, idx) = self.entity_signatures.get(&entity.id)?;
        let arch = self.archetypes.get(sig)?;
        let col = arch.columns.get(&TypeId::of::<T>())?;
        let vec = col.downcast_ref::<Vec<T>>()?;

        vec.get(*idx)
    }

    pub fn query_component<T: Component>(&self) -> Vec<&T> {
        let type_id = TypeId::of::<T>();
        let mut components = Vec::new();

        for (sig, arch) in &self.archetypes {
            if sig.contains(&type_id) {
                if let Some(col) = arch.columns.get(&type_id) {
                    let vec = col.downcast_ref::<Vec<T>>().unwrap();
                    components.extend(vec.iter());
                }
            }
        }

        components
    }

    pub fn query_component_mut<T: Component>(&mut self) -> Vec<&mut T> {
        let type_id = TypeId::of::<T>();
        let mut components = Vec::new();

        for (sig, arch) in &mut self.archetypes {
            if sig.contains(&type_id) {
                if let Some(col) = arch.columns.get_mut(&type_id) {
                    let vec = col.downcast_mut::<Vec<T>>().unwrap();
                    components.extend(vec.iter_mut());
                }
            }
        }

        components
    }
}

#[derive(Default)]
pub struct ArchetypedWorld {
    entities: EntityStore,
    archetype_store: ArchetypeStore,
}

impl ArchetypedWorld {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn spawn(&mut self) -> Entity {
        let entity = self.entities.spawn();
        self.archetype_store.spawn_entity(entity);

        entity
    }

    pub fn despawn(&mut self, entity: &Entity) -> bool {
        if self.entities.despawn(*entity) {
            self.archetype_store.despawn_entity(entity);
            true
        } else {
            false
        }
    }

    pub fn get_entity_signature(&self, entity: &Entity) -> Option<&EntitySignature> {
        self.archetype_store.entity_signatures.get(&entity.id)
    }

    pub fn is_alive(&self, entity: &Entity) -> bool {
        self.entities.is_alive(*entity)
    }

    pub fn add_component<T: Component>(&mut self, entity: &Entity, component: T) {
        if self.is_alive(entity) {
            self.archetype_store.add_component(entity, component);
        }
    }

    pub fn remove_component<T: Component>(&mut self, entity: &Entity) {
        if self.is_alive(entity) {
            self.archetype_store.remove_component::<T>(entity);
        }
    }

    pub fn query_component<T: Component>(&self) -> Vec<&T> {
        self.archetype_store.query_component::<T>()
    }

    pub fn get_component<T: Component>(&self, entity: &Entity) -> Option<&T> {
        if self.is_alive(entity) {
            self.archetype_store.get_component(entity)
        } else {
            None
        }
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
}
