use std::fmt::Debug;
use std::ops::AddAssign;
use std::ops::{Add, Sub, Mul, Div};
use std::ops::SubAssign;

use crate::Scalar;

#[derive(Clone, Copy)]
pub struct Vec2d {
    pub x: Scalar,
    pub y: Scalar
}

impl Vec2d {
    pub fn magnitude(&self) -> Scalar {
        return (self.x.powi(2) + self.y.powi(2)).sqrt();
    }
    pub fn dot(&self, rhs: Vec2d) -> Scalar {
        let mut a = self.x.clone();
        let mut b = self.y.clone();
        a *= rhs.x;
        b *= rhs.y;

        a += b;
        return a;
    }
    pub fn new(x: Scalar, y: Scalar) -> Vec2d {
        return Vec2d { x, y }
    }
    pub const ZERO: Vec2d = Vec2d { x: 0.0, y: 0.0 };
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

impl AddAssign for Vec2d {
    fn add_assign(&mut self, rhs: Vec2d) {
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

impl SubAssign<&Vec2d> for Vec2d {
    fn sub_assign(&mut self, rhs: &Vec2d) {
        self.x -= rhs.x;
        self.y -= rhs.y;
    }
}

impl SubAssign for Vec2d {
    fn sub_assign(&mut self, rhs: Vec2d) {
        self.x -= rhs.x;
        self.y -= rhs.y;
    }
}

impl Sub for Vec2d {
    type Output = Vec2d;

    fn sub(self, rhs: Self) -> Vec2d {
        let mut a = self.clone();
        a -= &rhs;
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

impl Div<Scalar> for Vec2d {
    type Output = Vec2d;
    fn div(self, rhs: Scalar) -> Vec2d {
        return Vec2d { 
            x: self.x / rhs, 
            y: self.y / rhs 
        }
    }
}