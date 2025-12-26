use std::f64::consts::PI;
use std::rc::Rc;

use crate::{Scalar, Vec2d, acceleration_handler::AccelerationHandler};

pub enum ObjType {
    Circle(CircleSpec)
}

pub struct Obj {
    pub obj_type: ObjType,
    pub accel: Rc<AccelerationHandler>,
    pub is_locked: bool,
    pub should_collide_with_stage: bool,

    pub pos: Vec2d,
    pub velocity: Vec2d,

    pub angle: Scalar,
    pub angular_velocity: Scalar,

    pub color: (u8, u8, u8)
}

impl Obj {
    pub fn get_mass(&self) -> Scalar {
        match &self.obj_type {
            ObjType::Circle(circle) => {
                return circle.radius.powi(2) * PI;
            }
        }
    }

    pub fn get_momentum(&self) -> Vec2d {
        return self.velocity * self.get_mass();
    }

    pub fn pos_integrated(&self, start_time: Scalar, end_time: Scalar) -> Vec2d {
        return self.pos + self.velocity * (end_time - start_time) + (self.accel.integrated_acceleration)(self, start_time, end_time);
    }

    pub fn apply_simple_movement(&mut self, start_time: Scalar, end_time: Scalar) {
        self.pos = self.pos_integrated(start_time, end_time);
        self.velocity += (self.accel.integrated_acceleration)(&self, start_time, end_time);
        self.angle += self.angular_velocity * (end_time - start_time);
    }

    pub fn new_circle(radius: Scalar, accel: Rc<AccelerationHandler>, is_locked: bool, should_collide_with_stage: bool, pos: Vec2d, velocity: Vec2d, color: (u8, u8, u8)) -> Obj {
        return Obj { 
            obj_type: ObjType::Circle(CircleSpec { radius }), 
            accel, 
            is_locked, 
            should_collide_with_stage,

            pos, 
            velocity, 

            angle: 0.0, 
            angular_velocity: 0.0,

            color
        }
    }
}

pub struct CircleSpec {
    pub radius: Scalar
}