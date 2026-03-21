//! Defines the core [`Entity`] type and the [`EntityStore`] for managing entity IDs and generations.

/// A unique identifier for an entity within a generation.
pub type EntityId = usize;
/// A generation counter to distinguish between entities re-using the same ID.
pub type EntityGeneration = u32;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
/// An identifier representing an object (or "entity") in a [`World`].
///
/// Entities are lightweight handles consisting of an ID and a generation.
/// The generation is used to solve the "ABA problem" where an ID is reused
/// but refers to a different logical entity.
///
/// [`World`]: crate::World
pub struct Entity {
    pub id: EntityId,
    pub generation: EntityGeneration,
}

#[derive(Debug, Default)]
/// Manages the allocation and recycling of Entity IDs.
///
/// It keeps track of active generations for each ID to ensure that [`Entity`] handles
/// remain valid only as long as the specific entity version is alive.
///
/// # Examples
///
/// To create an entity:
/// ```rust
/// # use necs::{EntityStore};
///
/// let mut entity_store = EntityStore::new();
/// let entity = entity_store.spawn();
///
/// assert!(entity_store.is_alive(&entity));
/// ```
///
/// To remove an entity:
///
/// ```rust
/// # use necs::{EntityStore};
/// # let mut entity_store = EntityStore::new();
/// # let entity = entity_store.spawn();
///
/// entity_store.despawn(&entity);
///
/// assert!(!entity_store.is_alive(&entity));
/// ```
///
/// Same ID, different Generation:
/// ```rust
/// # use necs::{EntityStore};
/// # let mut entity_store = EntityStore::new();
///
/// let e1 = entity_store.spawn();
///
/// assert!(entity_store.is_alive(&e1));
///
/// entity_store.despawn(&e1);
/// let e2 = entity_store.spawn();
///
/// assert!(!entity_store.is_alive(&e1));
/// assert!(entity_store.is_alive(&e2));
/// assert_eq!(e1.id, e2.id);
/// assert_ne!(e1.generation, e2.generation);
///
pub struct EntityStore {
    generations: Vec<EntityGeneration>,
    free_list: Vec<EntityId>,
}

impl EntityStore {
    /// Creates a new, empty `EntityStore`.
    pub fn new() -> Self {
        Self::default()
    }

    /// Should only be called using the [`World::spawn`] method!
    ///
    /// Creates a new entity in this entity store, reusing IDs if needed.
    /// Entities have a "generation" property which shows how many times that ID has been reallocated.
    pub fn spawn(&mut self) -> Entity {
        if let Some(recycled_id) = self.free_list.pop() {
            // Recycle an ID from a previously deleted entity
            Entity {
                id: recycled_id,
                generation: self.generations[recycled_id],
            }
        } else {
            // No free ID
            let new_id = self.generations.len();
            let initial_gen = 0;
            self.generations.push(initial_gen);

            Entity {
                id: new_id,
                generation: initial_gen,
            }
        }
    }

    /// Marks an entity as dead and makes its ID available for reuse.
    ///
    /// Returns `true` if the entity was alive and successfully despawned.
    /// Returns `false` if the entity was already dead or invalid.
    ///
    /// When despawned, the generation for this ID is incremented in the store.
    pub fn despawn(&mut self, entity: &Entity) -> bool {
        if self.is_alive(entity) {
            self.generations[entity.id] += 1;
            self.free_list.push(entity.id);
            true
        } else {
            false
        }
    }

    /// Checks if the given entity handle points to a currently living entity.
    ///
    /// This compares the generation in the handle with the current generation
    /// stored for that ID.
    pub fn is_alive(&self, entity: &Entity) -> bool {
        self.generations
            .get(entity.id)
            .map(|&egen| egen == entity.generation)
            .unwrap_or(false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spawn_entity() {
        let mut store = EntityStore::new();

        let e1 = store.spawn();

        assert_eq!(e1.id, 0);
        assert_eq!(e1.generation, 0);
    }

    #[test]
    fn despawn_entity() {
        let mut store = EntityStore::new();

        let e1 = store.spawn();

        assert_eq!(e1.id, 0);
        assert_eq!(e1.generation, 0);

        store.despawn(&e1);

        assert!(!store.is_alive(&e1));
        assert_eq!(store.generations[e1.id], 1);
    }

    #[test]
    fn id_recycled() {
        let mut store = EntityStore::new();

        let e1 = store.spawn();

        assert_eq!(e1.id, 0);
        assert_eq!(e1.generation, 0);

        store.despawn(&e1);

        assert!(!store.is_alive(&e1));

        let e2 = store.spawn();

        assert_eq!(e2.id, 0, "ID was not recycled!");
        assert_eq!(
            e2.generation, 1,
            "Generation was not incremented for recycled ID!"
        );

        assert!(!store.is_alive(&e1), "Dead entity marked as alive");
    }

    #[test]
    fn despawn_idempotent_or_invalid() {
        let mut store = EntityStore::new();
        let e1 = store.spawn();

        // First despawn should succeed
        assert!(store.despawn(&e1));
        assert!(!store.is_alive(&e1));

        // Second despawn should fail
        assert!(!store.despawn(&e1));
    }

    #[test]
    fn invalid_generation_check() {
        let mut store = EntityStore::new();
        let mut e1 = store.spawn();

        // Artificially change generation
        e1.generation += 1;

        assert!(!store.is_alive(&e1));
    }

    #[test]
    fn invalid_id_check() {
        let store = EntityStore::new();
        let e1 = Entity {
            id: 999,
            generation: 0,
        };
        assert!(!store.is_alive(&e1));
    }
}
