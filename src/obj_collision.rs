use std::cell::Ref;

use crate::obj_generic::{Obj, ObjType};

use crate::stage::Stage;
use crate::{Scalar, TICK_STEP, root_finder};

pub enum ObjCollisionError {
    NoCollision,
    CloseToZero,
    DualLocked
}

/// Returns NoCollision if no collision will occur within a single TICK_STEP
pub fn obj_collision(stage: &Stage, obj_a: Ref<Obj>, obj_b: Ref<Obj>) -> Result<Scalar, ObjCollisionError> {
    if obj_a.is_locked && obj_b.is_locked {
        return Err(ObjCollisionError::DualLocked);
    }

    let solving_func;
    match (&obj_a.obj_type, &obj_b.obj_type) {
        (ObjType::Circle(circ_a), ObjType::Circle(circ_b)) => {
            // Two circles interlap when the distance between them is smaller than the sum of their radii 
            // (a.x - b.x)**2 + (a.y - b.y)**2 == (a.r + b.r)**2
            // (a.x - b.x)**2 + (a.y - b.y)**2 - (a.r + b.r)**2 == 0

            solving_func = |intersection_time: Scalar| {
                (obj_a.pos_integrated(stage.current_time, intersection_time) - obj_b.pos_integrated(stage.current_time, intersection_time)).magnitude() - (circ_a.radius + circ_b.radius)
            };
        }
    }

    if solving_func(stage.current_time) < root_finder::TOLERANCE {
        return Err(ObjCollisionError::CloseToZero);
    }

    match root_finder::find_smallest_root(solving_func, stage.current_time, stage.current_time + TICK_STEP) {
        Ok(t) => {
            return Ok(t);
        },
        Err(_) => {
            return Err(ObjCollisionError::NoCollision);
        }
    }
}

