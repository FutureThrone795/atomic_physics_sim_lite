use std::f64::consts::PI;

use crate::{Scalar, Vec2d};

pub enum ObjType {
    Circle(CircleSpec)
}

pub struct Obj {
    pub obj_type: ObjType,
    pub is_locked: bool,

    pub pos: Vec2d,
    pub velocity: Vec2d,

    pub angle: Scalar,
    pub angular_velocity: Scalar
}

impl Obj {
    pub fn get_weight(&self) -> Scalar {
        match &self.obj_type {
            ObjType::Circle(circle) => {
                return circle.radius.powi(2) * PI;
            }
        }
    }
}

pub struct CircleSpec {
    pub radius: Scalar
}