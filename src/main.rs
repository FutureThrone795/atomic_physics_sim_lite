extern crate image;

mod root_finder;
mod vec2d;
mod obj_generic;
mod obj_collision;
mod stage_collision;
mod collision_ticket;
mod collision_handler;
mod acceleration_handler;
mod stage;

use std::rc::Rc;

use acceleration_handler::AccelerationHandler;
use obj_generic::Obj;
use stage::Stage;

pub type Scalar = f64;
pub type Vec2d = vec2d::Vec2d;

const GRAV: Scalar = -9.81_f64;
const GRAV_VEC2D: Vec2d = Vec2d { x: 0.0, y: GRAV };

const TICKS_PER_SEC: usize = 2;
/// Secs.
/// Despite this variable coming up sometimes, the length of ticks will never affect how the simulation carries out.
/// The default value, 1/60, is for 60 fps.
const TICK_STEP: Scalar = 1.0 / TICKS_PER_SEC as Scalar;

fn main() {
    let SIMPLE_GRAVITY = Rc::new(AccelerationHandler::new(
        Box::new(|_obj, _t| GRAV_VEC2D),
        Box::new(|_obj, _t| Vec2d::ZERO),
        Box::new(|_obj, t_a, t_b| Vec2d { x: 0.0, y: GRAV * (t_b - t_a) }),
        Box::new(|_obj, t_a, t_b| Vec2d { x: 0.0, y: 0.5 * GRAV * (t_b - t_a).powi(2) })
    ));

    let NO_ACCELERATION = Rc::new(AccelerationHandler::new(
        Box::new(|_obj, _t| Vec2d::ZERO),
        Box::new(|_obj, _t| Vec2d::ZERO),
        Box::new(|_obj, _t_a, _t_b| Vec2d::ZERO),
        Box::new(|_obj, _t_a, _t_b| Vec2d::ZERO)
    ));

    let mut stage = Stage::new(10.0, 10.0);

    let red_circle = Obj::new_circle(1.0, NO_ACCELERATION.clone(), false, true, Vec2d::new(2.5, 5.0), Vec2d::new(1.0, 0.0), (255, 150, 150));
    stage.add_obj(red_circle);
    let blue_circle = Obj::new_circle(1.0, NO_ACCELERATION.clone(), false, true, Vec2d::new(7.5, 5.0), Vec2d::new(-1.0, 0.0), (150, 150, 255));
    stage.add_obj(blue_circle);

    for tick in 0..10 {
        stage.run_for(TICK_STEP);
        let snapshot = stage.snapshot();
        snapshot.save(format!("snapshots/snapshot{}.png", tick)).expect("Snapshot save failed");
    }


}
