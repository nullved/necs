use crate::component::{Component, ComponentList, ComponentStore};
use crate::entity::{Entity, EntityId, EntityStore};

#[derive(Debug, Default)]
pub struct World {
    entities: EntityStore,
    components: ComponentStore,
}

impl World {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn spawn(&mut self) -> Entity {
        self.entities.spawn()
    }

    pub fn despawn(&mut self, entity: Entity) -> bool {
        if self.entities.despawn(entity) {
            self.components.remove_all_for_entity(entity.id);
            true
        } else {
            false
        }
    }

    pub fn is_alive(&self, entity: &Entity) -> bool {
        self.entities.is_alive(*entity)
    }

    pub fn add_component<T: Component>(&mut self, entity: &Entity, component: T) {
        if self.entities.is_alive(*entity) {
            self.components.add(entity.id, component);
        }
    }

    pub fn remove_component<T: Component>(&mut self, entity: &Entity) {
        self.components.remove::<T>(entity.id);
    }

    pub fn query_component<T: Component>(&self) -> Vec<&T> {
        self.components.query::<T>()
    }

    pub fn query_component_mut<T: Component>(&mut self) -> Vec<&mut T> {
        self.components.query_mut::<T>()
    }

    pub fn get_component<T: Component>(&self, entity_id: EntityId) -> Option<&T> {
        self.components
            .backing()
            .get::<ComponentList<T>>()?
            .get(entity_id)?
            .as_ref()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::component::builtins::{Health, Position, Velocity};

    #[test]
    fn add_component() {
        let mut world = World::new();
        let entity = world.spawn();

        world.add_component(&entity, Health::at_max(100f64));
    }

    #[test]
    fn query_component() {
        let mut world = World::new();
        let entity = world.spawn();

        world.add_component(&entity, Health::at_max(100f64));
        world.add_component(&entity, Position::origin());
        world.add_component(&entity, Velocity::stationary());

        assert_eq!(
            world.query_component::<Health>(),
            vec![&Health::at_max(100f64)]
        );
        assert_eq!(
            world.query_component::<Position>(),
            vec![&Position::origin()]
        );
        assert_eq!(
            world.query_component::<Velocity>(),
            vec![&Velocity::stationary()]
        );
    }

    #[test]
    fn remove_component() {
        let mut world = World::new();
        let entity = world.spawn();

        world.add_component(&entity, Health::at_max(100f64));
        world.add_component(&entity, Position::origin());

        assert_eq!(
            world.query_component::<Position>(),
            vec![&Position::origin()]
        );

        world.remove_component::<Position>(&entity);

        assert_eq!(world.query_component::<Position>(), Vec::<&Position>::new());
    }
}
