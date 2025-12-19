mod obj_generic;
mod obj_collision;
mod collision_ticket;
mod collision_handler;
mod vec2d;

pub type Scalar = f64;
pub type Vec2d = vec2d::Vec2d;

const GRAV: Scalar = -9.81_f64;
const GRAV_VEC2D: Vec2d = Vec2d { x: 0.0, y: -GRAV };

fn main() {
    println!("Hello, world!");
}
