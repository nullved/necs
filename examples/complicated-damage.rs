use necs::{Archetype, ArchetypedWorld, types};
use std::any::TypeId;

#[derive(Debug, Clone, Copy, PartialEq)]
struct Player {
    health: f32,
}

impl Player {
    pub fn new(health: f32) -> Self {
        Self { health }
    }

    pub fn damage(&mut self, damage: f32) {
        self.health -= damage;
    }

    pub fn dead(&self) -> bool {
        self.health <= 0f32
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Damager {
    damage_per_tick: f32,
}

impl Damager {
    pub fn new(dpt: f32) -> Self {
        Self {
            damage_per_tick: dpt,
        }
    }
}

struct Monster {
    unlimited_range: bool,
}

impl Monster {
    pub fn new(unlimited_range: bool) -> Self {
        Self { unlimited_range }
    }

    pub fn is_in_range_of_player(&self) -> bool {
        self.unlimited_range
    }
}

fn main() {
    let mut world = ArchetypedWorld::new();

    let player = world.spawn();
    world.add_component(&player, Player::new(100f32));

    let static_damager = world.spawn();
    world.add_component(&static_damager, Damager::new(5f32));

    let monster1 = world.spawn();
    world.add_component(&monster1, Damager::new(5f32));
    world.add_component(&monster1, Monster::new(true));

    let monster2 = world.spawn();
    world.add_component(&monster2, Damager::new(10f32));
    world.add_component(&monster2, Monster::new(false));

    loop {
        println!(
            "Player has {} health",
            world.get_component::<Player>(&player).unwrap().health
        );
        let mut damage_to_player = 0f32;

        world
            .get_archetype_with_only(types!(Damager))
            .map(|a: &Archetype| {
                damage_to_player += a
                    .get_column::<Damager>()
                    .unwrap()
                    .iter()
                    .map(|d| d.damage_per_tick)
                    .sum::<f32>();
            });

        world
            .get_archetypes_with(types!(Monster, Damager))
            .iter()
            .for_each(|a: &&Archetype| {
                let monsters = a.get_column::<Monster>().unwrap();
                let damager = a.get_column::<Damager>().unwrap();

                for (monster, damager) in monsters.iter().zip(damager.iter()) {
                    if monster.is_in_range_of_player() {
                        damage_to_player += damager.damage_per_tick;
                    }
                }
            });

        world
            .query_component_mut::<Player>()
            .iter_mut()
            .for_each(|player: &mut &mut Player| player.damage(damage_to_player));

        if world.query_component::<Player>().first().unwrap().dead() {
            break;
        }
    }

    println!("Player has died!")
}
