//! Example of using bundles to spawn and modify entities efficiently
//!
//! This example requires the "archetypes" feature.

#[cfg(feature = "archetypes")]
fn main() {
    use necs::{ArchetypedWorld, builtins::*};

    let mut world = ArchetypedWorld::new();

    // 1. Spawn an entity with multiple components at once using a tuple (Bundle)
    // This is more efficient than adding components one by one, as it directly
    // places the entity into the target archetype.
    let player = world.spawn_with((
        Position {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
        Velocity {
            x: 1.0,
            y: 0.0,
            z: 0.0,
        },
        Name::new(String::from("Player 1")),
    ));

    println!(
        "Spawned player: {:?}",
        world.get_component::<Name>(&player).unwrap()
    );

    // 2. Add multiple components
    // Components already present on an entity get updated
    world.add_components(
        &player,
        (
            Health::at_max(100f64),           // Health
            Position::new(10f64, 0f64, 5f64), // Update Position
        ),
    );

    println!(
        "Player Health: {:?}",
        world.get_component::<Health>(&player).map(|h| h.health())
    );

    // 3. Query entities with specific components
    // The query system automatically finds all archetypes that have Position and Velocity
    println!("\nMoving entities:");
    let mut query = world.query_mut::<(Position, Velocity)>();
    query.for_each(|(pos, vel)| {
        pos.x += vel.x;
        pos.y += vel.y;
        println!("  Entity at {:?} with velocity {:?}", pos, vel);
    });

    // 4. Remove multiple components at once
    // Again, a single migration.
    world.remove_components::<(Velocity, u32)>(&player);

    println!("\nAfter removing Velocity and Health:");
    println!("  Position: {:?}", world.get_component::<Position>(&player)); // Still there
    println!("  Velocity: {:?}", world.get_component::<Velocity>(&player)); // Gone
    println!("  Health: {:?}", world.get_component::<u32>(&player)); // Gone
}

#[cfg(not(feature = "archetypes"))]
fn main() {
    println!("This example requires the 'archetypes' feature.");
}
