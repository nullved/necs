use necs::ArchetypedWorld;
use necs::builtins::{Health, Name, Position, Velocity};

struct Player;

fn main() {
    let mut world = ArchetypedWorld::new();

    let entity1 = world.spawn();
    world.add_components(
        &entity1,
        (
            Position::origin(),
            Velocity::new(1f64, 0f64, 1f64),
            Name::new(String::from("Entity 1")),
            Health::at_max(100f64),
            Player,
        ),
    );

    {
        println!("--- Position ---");
        let query = world.query::<(Position, Player)>();
        query.for_each(|(pos, _player)| {
            println!("Player at ({}, {}, {})", pos.x, pos.y, pos.z);
        })
    }

    {
        println!("--- Move ---");
        let mut move_query = world.query_mut::<(Position, Velocity)>();
        move_query.for_each(|(pos, vel)| {
            pos.x += vel.x;
            pos.y += vel.y;
            pos.z += vel.z;
            println!("Moved to ({}, {}, {})", pos.x, pos.y, pos.z);
        });
    }

    {
        println!("--- Status ---");
        let mut complex_query = world.query_mut::<(Position, Health, Name, Player)>();
        complex_query.for_each(|(pos, health, name, _player)| {
            println!(
                "Player with name '{}' and health {} moved to ({}, {}, {})!",
                name.name(),
                health.health(),
                pos.x,
                pos.y,
                pos.z
            );
        });
    }
}
