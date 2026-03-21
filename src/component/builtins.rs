//! Built-in component types

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Position {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Velocity {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Health {
    value: f64,
    max: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Name {
    name: String,
}

/* Implementations */

impl Position {
    pub fn new(x: f64, y: f64, z: f64) -> Self {
        Self { x, y, z }
    }

    pub fn origin() -> Self {
        Self::new(0f64, 0f64, 0f64)
    }

    pub fn move_to(&mut self, x: f64, y: f64, z: f64) -> &mut Self {
        self.x = x;
        self.y = y;
        self.z = z;

        self
    }

    pub fn offset(&mut self, dx: f64, dy: f64, dz: f64) -> &mut Self {
        self.x += dx;
        self.y += dy;
        self.z += dz;

        self
    }
}

impl Velocity {
    pub fn new(x: f64, y: f64, z: f64) -> Self {
        Self { x, y, z }
    }

    pub fn stationary() -> Self {
        Self::new(0f64, 0f64, 0f64)
    }

    pub fn accelerate(&mut self, x: f64, y: f64, z: f64) -> &mut Self {
        self.x += x;
        self.y += y;
        self.z += z;

        self
    }
}

impl Health {
    pub fn new(value: f64, max: f64) -> Self {
        Self { value, max }
    }

    pub fn at_max(max: f64) -> Self {
        Self::new(max, max)
    }

    pub fn health(&self) -> f64 {
        self.value
    }

    pub fn max_health(&self) -> f64 {
        self.max
    }

    pub fn dead(&self) -> bool {
        self.value <= 0f64
    }

    pub fn heal(&mut self, heal: f64) -> &mut Self {
        self.value = (self.value + heal).clamp(0f64, self.max);

        self
    }

    pub fn damage(&mut self, damage: f64) -> &mut Self {
        self.value = (self.value - damage).clamp(0f64, self.max);

        self
    }
}

impl Name {
    pub fn new(name: String) -> Self {
        Self { name }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn update(&mut self, new: String) -> &mut Self {
        self.name = new;

        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn position_move() {
        let mut pos = Position::origin();
        assert_eq!(pos, Position::new(0.0, 0.0, 0.0));

        pos.move_to(1.0, 2.0, 3.0);
        assert_eq!(pos, Position::new(1.0, 2.0, 3.0));

        pos.offset(1.0, 1.0, 1.0);
        assert_eq!(pos, Position::new(2.0, 3.0, 4.0));
    }

    #[test]
    fn velocity_accelerate() {
        let mut vel = Velocity::stationary();
        assert_eq!(vel, Velocity::new(0.0, 0.0, 0.0));

        vel.accelerate(1.0, -1.0, 0.5);
        assert_eq!(vel, Velocity::new(1.0, -1.0, 0.5));
    }

    #[test]
    fn health_damage() {
        let mut hp = Health::at_max(100.0);
        assert_eq!(hp.health(), 100.0);
        assert!(!hp.dead());

        hp.damage(100.0);
        assert_eq!(hp.health(), 0.0f64);
        assert!(hp.dead());

        hp.damage(10.0);
        assert_eq!(hp.health(), 0f64);
        assert!(hp.dead());
    }

    #[test]
    fn health_heal() {
        let mut hp = Health::new(5f64, 100f64);
        assert_eq!(hp.health(), 5f64);
        assert!(!hp.dead());

        hp.heal(95f64);
        assert_eq!(hp.health(), 100f64);
        assert!(!hp.dead());

        hp.heal(10f64);
        assert_eq!(hp.health(), 100f64);
    }

    #[test]
    fn name_create() {
        let n = Name::new(String::from("TestName"));
        assert_eq!(n.name(), "TestName");
    }
}
