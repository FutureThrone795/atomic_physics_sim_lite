use std::cell::Ref;

use crate::obj_generic::{Obj, ObjType};

use crate::stage::Stage;
use crate::{Scalar, TICK_STEP, root_finder};

pub enum StageCollisionError {
    NoCollision,
    CloseToZero,
    PreventedStageCollision
}

pub fn stage_collision(stage: &Stage, obj: Ref<Obj>) -> Result<Scalar, StageCollisionError> {
    if !obj.should_collide_with_stage {
        return Err(StageCollisionError::PreventedStageCollision);
    }

    let solving_func;
    match &obj.obj_type {
        ObjType::Circle(circ) => {
            // A circle intercepts the stage when the distance to the edge is less than its radius

            solving_func = |intersection_time: Scalar| {
                let pos = obj.pos_integrated(stage.current_time, intersection_time);
                Scalar::min(stage.size.x / 2.0 - (pos.x - stage.size.x / 2.0).abs(), stage.size.y / 2.0 - (pos.y - stage.size.y / 2.0).abs()) - circ.radius
            };
        }
    }

    if solving_func(stage.current_time) < root_finder::TOLERANCE {
        return Err(StageCollisionError::CloseToZero);
    }

    match root_finder::find_smallest_root(solving_func, stage.current_time, stage.current_time + TICK_STEP) {
        Ok(t) => {
            return Ok(t);
        },
        Err(_) => {
            return Err(StageCollisionError::NoCollision);
        }
    }
}