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

/* Implementations */

impl Position {
    pub fn new(x: f64, y: f64, z: f64) -> Self {
        Self { x, y, z }
    }

    pub fn origin() -> Self {
        Self::new(0f64, 0f64, 0f64)
    }
}

impl Velocity {
    pub fn new(x: f64, y: f64, z: f64) -> Self {
        Self { x, y, z }
    }

    pub fn stationary() -> Self {
        Self::new(0f64, 0f64, 0f64)
    }
}

impl Health {
    pub fn new(value: f64, max: f64) -> Self {
        Self { value, max }
    }

    pub fn at_max(max: f64) -> Self {
        Self::new(max, max)
    }
}
