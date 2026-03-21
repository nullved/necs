use necs::World;
use std::cmp::PartialEq;

pub struct Controllable {}
pub struct Animal {}
pub struct Human {}
pub struct Adult {}
pub struct Child {}
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Gender {
    Male,
    Female,
    Neither,
}

impl Gender {
    fn is_male(&self) -> bool {
        self == &Gender::Male
    }

    fn is_female(&self) -> bool {
        self == &Gender::Female
    }
}

fn main() {
    let mut world = World::new();

    let you = world.spawn();
    let dad = world.spawn();
    let mom = world.spawn();
    let brother = world.spawn();
    let sister = world.spawn();
    let cat = world.spawn();
    let dog = world.spawn();

    world.add_component(&you, Human {});
    world.add_component(&you, Child {});
    world.add_component(&you, Controllable {});
    world.add_component(&you, Gender::Neither);

    world.add_component(&dad, Human {});
    world.add_component(&dad, Adult {});
    world.add_component(&dad, Gender::Male);

    world.add_component(&mom, Human {});
    world.add_component(&mom, Adult {});
    world.add_component(&mom, Gender::Female);

    world.add_component(&brother, Human {});
    world.add_component(&brother, Child {});
    world.add_component(&brother, Gender::Male);

    world.add_component(&sister, Human {});
    world.add_component(&sister, Child {});
    world.add_component(&sister, Gender::Female);

    world.add_component(&cat, Animal {});
    world.add_component(&cat, Gender::Male);

    world.add_component(&dog, Animal {});
    world.add_component(&dog, Gender::Female);

    println!(
        "Welcome to my house! There are {} humans and {} animals! \nThere are {} males and {} females here! (I am non-binary) \nI can only control {} object here!",
        world.query_component::<Human>().len(),
        world.query_component::<Animal>().len(),
        world
            .query_component::<Gender>()
            .iter()
            .filter(|g| g.is_male())
            .count(),
        world
            .query_component::<Gender>()
            .iter()
            .filter(|g| g.is_female())
            .count(),
        world.query_component::<Controllable>().len()
    )
}
