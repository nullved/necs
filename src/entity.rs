pub type EntityId = usize;
pub type EntityGeneration = u32;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Entity {
    pub(crate) id: EntityId,
    pub(crate) generation: EntityGeneration,
}

#[derive(Debug, Default)]
pub struct EntityStore {
    generations: Vec<EntityGeneration>,
    free_list: Vec<EntityId>,
}

impl EntityStore {
    pub fn new() -> Self {
        Self::default()
    }

    /// Should only be called using the [world's spawn](World::spawn) method!
    ///
    /// Creates a new entity in this entity store, reusing IDs if needed.
    /// Entities have a "generation" property which shows how many times that ID has been reallocated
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

    pub fn despawn(&mut self, entity: Entity) -> bool {
        if self.is_alive(entity) {
            self.generations[entity.id] += 1;
            self.free_list.push(entity.id);
            true
        } else {
            false
        }
    }

    pub fn is_alive(&self, entity: Entity) -> bool {
        self.generations
            .get(entity.id)
            .map(|&egen| egen == entity.generation)
            .unwrap_or(false)
    }
}
