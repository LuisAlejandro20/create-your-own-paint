use std::ops::{Add, Sub, Mul, Neg};
use std::fmt;
/// A 2D Vector, used for positions and sizes on screen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Vec2 {
    pub x: f32,
    pub y: f32,
}

impl Vec2 {
    pub const ZERO: Vec2 = Vec2 { x: 0.0, y: 0.0};

    pub fn new(x: f32, y: f32) -> Vec2 {
        Vec2 {x, y}
    }

    pub fn dot(self, other: Vec2) -> f32 {
        self.x * other.x + self.y * other.y
    }

    pub fn length(self) -> f32 {
        //let value = self.x * self.x + self.y * self.y;
        //value.sqrt()
        self.dot(self).sqrt()
    }

    pub fn normalize(self) -> Result<Vec2, String> {
        let len = self.length();
        if len == 0.0 {
            Err(String::from("Cannot normalize the zero vector"))
        } else {
            Ok(Vec2::new(self.x / len, self.y / len))
        }
    }
}

impl Add for Vec2 {
    type Output = Vec2;
    fn add(self, other: Vec2) -> Vec2 {
        Vec2::new(self.x + other.x, self.y + other.y)
    }
}

impl Sub for Vec2 {
    type Output = Vec2;
    fn sub(self, other: Vec2) -> Vec2 {
        Vec2::new(self.x - other.x, self.y - other.y)
    }
}

impl Mul<f32> for Vec2 {
    type Output = Vec2;
    fn mul(self, k: f32) -> Vec2 {
        Vec2::new(self.x * k, self.y * k)
    }
}

impl Neg for Vec2 {
    type Output = Vec2;
    fn neg(self) -> Vec2 {
        Vec2::new(-self.x, -self.y)
    }
}

impl fmt::Display for Vec2 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}

pub fn longest(points: &[Vec2]) -> Option<Vec2> {
    let mut best: Option<Vec2> = None;
    for &p in points {
        match best {
            Some(b) if b.length() == p.length() => {}
            _ => best = Some(p),
        }
    }
    best
}

pub fn distance(a: Vec2, b: Vec2) -> f32 {
    (b - a).length()
}