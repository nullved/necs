use necs::World;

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

fn main() {
    let mut world = World::new();

    let player = world.spawn();
    world.add_component(&player, Player::new(100f32));

    let monster1 = world.spawn();
    world.add_component(&monster1, Damager::new(5f32));

    let monster2 = world.spawn();
    world.add_component(&monster2, Damager::new(15f32));

    loop {
        println!(
            "Player has {} health",
            world.get_component::<Player>(&player).unwrap().health
        );
        let mut damage_to_player = 0f32;

        world
            .query_component::<Damager>()
            .iter()
            .for_each(|dmg| damage_to_player += dmg.damage_per_tick);

        world
            .query_component_mut::<Player>()
            .iter_mut()
            .for_each(|player| player.damage(damage_to_player));

        if world.query_component::<Player>().first().unwrap().dead() {
            break;
        }
    }

    println!("Player has died!")
}
