use std::cell::Ref;

use crate::obj_generic::{Obj, ObjType};

use crate::{Scalar, TICK_STEP};

pub enum ObjCollisionError {
    NoCollision,
    CloseToZero,
    DualLocked
}

/// Returns NoCollision if no collision will occur within a single TICK_STEP
pub fn obj_collision(obj_a: Ref<Obj>, obj_b: Ref<Obj>, current_time: Scalar) -> Result<Scalar, ObjCollisionError>
{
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
                (obj_a.pos_integrated(current_time, intersection_time) - obj_b.pos_integrated(current_time, intersection_time)).magnitude() - (circ_a.radius + circ_b.radius)
            };
        }
    }

    // Solve for the first root of solving_func
    const TOLERANCE: Scalar = 0.0000001;
    const MAX_ITERATIONS: usize = 256;
    const MAX_SUBINTERVALS: usize = 80;

    if solving_func(current_time) < TOLERANCE {
        return Err(ObjCollisionError::CloseToZero);
    }

    let mut subinterval_count: usize = 10;
    let mut interval_start = current_time;
    let mut interval_size = TICK_STEP;
    let mut iteration: usize = 0;
    while iteration < MAX_ITERATIONS {
        iteration += 1;

        let mut subinterval_values = vec![0.0; subinterval_count + 1];
        let mut function_values = vec![0.0; subinterval_count + 1];

        for i in 0..subinterval_count + 2 {
            subinterval_values[i] = interval_start + interval_size * (i as f64 / subinterval_count as f64);
            function_values[i] = solving_func(subinterval_values[i]);

            if function_values[i].abs() < TOLERANCE {
                return Ok(subinterval_values[i]);
            }
        }

        for i in 0..subinterval_count + 2 {
            if function_values[i].is_sign_positive() != function_values[i].is_sign_positive() {
                // Interval passes over a root
                if (function_values[i] - function_values[i]).abs() < TOLERANCE {
                    return Ok(function_values[i]);
                }

                subinterval_count = 10;
                interval_start = subinterval_values[i];
                interval_size = interval_size / subinterval_count as f64;
                continue;
            }
        }

        // Couldn't find an interval where a root exists
        // This could mean we passed over a very small dip below or above f(x) == 0
        if subinterval_count > MAX_SUBINTERVALS {
            break;
        }
        subinterval_count *= 2;
    }

    return Err(ObjCollisionError::NoCollision);
}