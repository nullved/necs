//! Example of advanced querying with mutable components and multiple archetypes
//!
//! This example requires the "archetypes" feature.

#[cfg(feature = "archetypes")]
fn main() {
    use necs::{ArchetypedWorld, builtins::*};

    let mut world = ArchetypedWorld::new();

    // 1. Setup entities in different archetypes
    // - Entity 1: Health, Position, Name
    // - Entity 2: Health, Position
    // - Entity 3: Position, Name
    let e1 = world.spawn_with((
        Health::at_max(100f64),
        Position::origin(),
        Name::new(String::from("Player")),
    ));

    let e2 = world.spawn_with((Health::at_max(50.0), Position::new(10f64, 10f64, 10f64)));

    let e3 = world.spawn_with((
        Position::new(20f64, 20f64, 20f64),
        Name::new(String::from("NPC")),
    ));

    println!("Initial state:");
    println!("  {:?}: {:?}", e1, world.get_component::<Health>(&e1));
    println!("  {:?}: {:?}", e2, world.get_component::<Health>(&e2));
    println!("  {:?}: {:?}", e3, world.get_component::<Health>(&e3)); // None

    // 2. Querying a subset of components
    // This query finds all entities that have at least Health and Position.
    // It will match e1 and e2, but not e3 (missing Health).
    // Note that e1 also has Name, but the query doesn't care.
    println!("\nDamaging entities with Health and Position:");
    let mut heal_query = world.query_mut::<(Health, Position)>();
    heal_query.for_each(|(health, pos)| {
        health.damage(10f64);
        println!("  Damaged entity at {:?} to {}", pos, health.health());
    });

    // 3. Querying disjoint components
    // This query finds all entities that have Name but NOT Health.
    // This isn't directly supported by a single query type yet (Without<T>),
    // but we can query for Name and manually check.
    // Or just query for Name and see what happens.
    println!("\nRenaming entities:");
    let mut name_query = world.query_mut::<(Name,)>();
    name_query.for_each(|(name,)| {
        name.update(format!("{} (Modified)", name.name()));
        println!("  Renamed to: {}", name.name());
    });

    // 4. Verification
    println!("\nFinal state:");
    println!(
        "  e1 Health: {}",
        world.get_component::<Health>(&e1).unwrap().health()
    ); // Should be 90.0
    println!(
        "  e2 Health: {}",
        world.get_component::<Health>(&e2).unwrap().health()
    ); // Should be 40.0
    println!(
        "  e1 Name: {}",
        world.get_component::<Name>(&e1).unwrap().name()
    ); // Should be "Player (Modified)"
    println!(
        "  e3 Name: {}",
        world.get_component::<Name>(&e3).unwrap().name()
    ); // Should be "NPC (Modified)"
}

#[cfg(not(feature = "archetypes"))]
fn main() {
    println!("This example requires the 'archetypes' feature.");
}
