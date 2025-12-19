use std::fmt::Debug;
use std::ops::Add;
use std::ops::AddAssign;
use std::ops::Mul;

use crate::Scalar;

#[derive(Clone)]
pub struct Vec2d {
    pub x: Scalar,
    pub y: Scalar
}

impl Vec2d {
    fn magnitude(&self) -> Scalar {
        return (self.x.powi(2) + self.y.powi(2)).sqrt();
    }
    fn dot(&self, rhs: Vec2d) -> Scalar {
        let mut a = self.x.clone();
        let mut b = self.y.clone();
        a *= rhs.x;
        b *= rhs.y;

        a += b;
        return a;
    }
}

impl Debug for Vec2d {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        return write!(f, "Vec2d({:.2}, {:.2})", self.x, self.y);
    }
}

impl AddAssign<&Vec2d> for Vec2d { 
    fn add_assign(&mut self, rhs: &Vec2d) {
        self.x += rhs.x;
        self.y += rhs.y;
    }
}

impl Add for Vec2d {
    type Output = Vec2d;

    fn add(self, rhs: Vec2d) -> Vec2d {
        let mut a = self.clone();
        a += &rhs;
        return a;
    }
}

impl Mul<Scalar> for Vec2d {
    type Output = Vec2d;
    fn mul(self, rhs: Scalar) -> Vec2d {
        return Vec2d { 
            x: self.x * rhs, 
            y: self.y * rhs 
        }
    }
}