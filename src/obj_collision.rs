use std::cell::Ref;
use std::cmp::Ordering;

use crate::obj_generic::{self, CircleSpec, Obj, ObjType};

use crate::Scalar;

pub enum ObjCollisionError {
    NoCollision,
    CloseToZero,
    IsZero,
    DualLocked
}

pub fn obj_collision(obj_a: Ref<Obj>, obj_b: Ref<Obj>) -> Result<Scalar, ObjCollisionError>
{
    match (&obj_a.is_locked, &obj_a.obj_type, &obj_b.is_locked, &obj_b.obj_type) {
        (true, _, true, _) => {
            return Err(ObjCollisionError::DualLocked);
        },
        (false, ObjType::Circle(circle_a), false, ObjType::Circle(circle_b)) => {
            return unlocked_circle_unlocked_circle_coll(&obj_a, circle_a, &obj_b, circle_b);
        }
        (true, ObjType::Circle(circle_a), false, ObjType::Circle(circle_b)) => {
            return locked_circle_unlocked_circle_coll(&obj_a, circle_a, &obj_b, circle_b)
        },
        (false, ObjType::Circle(circle_a), true, ObjType::Circle(circle_b)) => {
            return locked_circle_unlocked_circle_coll(&obj_b, circle_b, &obj_a, circle_a)
        }
    }
}

// Now specific collision cases must be handled.
// Must use naming scheme [locked/unlocked]_[obj type]_unlocked_[obj type]
// unlocked_[]_unlocked_[] should always be defined before locked_[]_unlocked_[]
// locked_[]_locked_[] should never be defined (will always return None in obj_collision)

fn unlocked_circle_unlocked_circle_coll(obj_a: &Obj, circle_a: &CircleSpec, obj_b: &Obj, circle_b: &CircleSpec) -> Result<Scalar, ObjCollisionError> {
    let mut d_x = obj_a.pos.x.clone();
    d_x -= obj_b.pos.x;
    let mut d_y = obj_a.pos.y.clone();
    d_y -= obj_b.pos.y;


    let mut d_v_x = obj_a.velocity.x.clone();
    d_v_x = obj_b.velocity.x;
    let mut d_v_y = obj_a.velocity.y.clone();
    d_v_y = obj_b.velocity.y;

    let mut r = circle_a.radius;
    r += circle_b.radius;

    // Using quadratic formula

    let mut a = d_v_x.clone();
    a = a.powi(2);
    {
        let mut temp = d_v_y.clone();
        temp = temp.powi(2);
        a += temp;
    }
    
    let mut b = d_x.clone();
    b *= d_v_x.clone();
    {
        let mut temp = d_y.clone();
        temp *= d_v_y.clone();
        b += temp;
    }
    b *= Scalar::from(2 as u8);

    let mut c = d_x.clone();
    c = c.powi(2);
    {
        let mut temp = d_y.clone();
        temp = temp.powi(2);
        c += temp;
    }
    c -= r;



    let discriminant_sqrt = {
        let mut discriminant = b.clone();
        discriminant = discriminant.powi(2);
        {
            let mut temp = a; // Move occurs
            temp *= c;
            temp *= Scalar::from(4 as u8);
            discriminant -= temp;
        }

        if discriminant.is_sign_negative() {
            // discriminant is negative, meaning the sqrt of discriminant would only have complex solutions
            return Err(ObjCollisionError::NoCollision);
        }

        discriminant.sqrt()
    };

    // Compare the magnitudes of each, but discriminant_sqrt is always positive so we don't need to do much with it
    let magnitude_b_tempname_sqrt_cmp = b.abs().partial_cmp(&discriminant_sqrt);

    // Calculating (b +- discriminant_sqrt)
    // Note that discriminant_sqrt will always be positive
    let mut top;
    match (b.is_sign_negative(), magnitude_b_tempname_sqrt_cmp) {
        (_, None) |
        (_, Some(Ordering::Equal)) => {
            return Err(ObjCollisionError::CloseToZero);
        },

        (false, Some(Ordering::Greater)) => {
            // b is positive, and |b| is greater than discriminant_sqrt
            // Therefore (-b + discriminant_sqrt) will be negative, and so will (-b - discriminant_sqrt), so no collision occurs
            return Err(ObjCollisionError::NoCollision);
        },

        (true, Some(Ordering::Greater)) => {
            // b is negative, and |b| is greater than discriminant_sqrt
            // Therefore (-b + discriminant_sqrt) will be positive, but larger than (-b - discriminant_sqrt), which will also be positive
            top = b.clone();
            top += discriminant_sqrt;
            top = -top;
        },

        (false, Some(Ordering::Less)) => {
            // b is positive, and |b| is less than discriminant_sqrt
            // Therefore (-b + discriminant_sqrt) will be positive, and (-b - discriminant_sqrt) will be negative
            top = b.clone();
            top = -top;
            top += discriminant_sqrt;
        },

        (true, Some(Ordering::Less)) => {
            // b is negative, and |b| is less than discriminant_sqrt
            // Therefore (-b + discriminant_sqrt) will be positive, and (-b - discriminant_sqrt) will be negative
            top = b.clone();
            top += discriminant_sqrt;
            top = -top;
        }
    };

    if top == 0.0 {
        return Err(ObjCollisionError::IsZero);
    }

    // This is a stupid way to do it but whatever lol
    // At this point we know top is positive
    // This is mostly to ensure we don't have an issue where a collision is counted doubly or something like that (due to float imprecision) 
    // (Wouldn't have this issue using Neoprene-Byzantine)
    if top < 0.0000001 {
        return Err(ObjCollisionError::CloseToZero);
    }

    if !top.is_normal() {
        // Uh oh!
        return Err(ObjCollisionError::NoCollision);
    }

    let mut bottom = a.clone();
    bottom *= Scalar::from(2 as u8);

    let mut t_prime = top.clone(); 
    t_prime /= bottom;

    return Ok(t_prime);
}

fn locked_circle_unlocked_circle_coll(obj_a: &Obj, circle_a: &CircleSpec, obj_b: &Obj, circle_b: &CircleSpec) -> Result<Scalar, ObjCollisionError> {
    todo!();
}