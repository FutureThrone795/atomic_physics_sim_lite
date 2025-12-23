use std::rc::Rc;
use std::cell::RefCell;

use crate::obj_collision_ticket::ObjCollisionTicket;
use crate::{GRAV, GRAV_VEC2D, Scalar, Vec2d};
use crate::obj_collision::obj_collision;
use crate::obj_generic::Obj;

pub fn get_obj_collisions(objs: &Vec<Rc<RefCell<Obj>>>, current_time: Scalar) -> Vec<ObjCollisionTicket> {
    let mut obj_collision_tickets: Vec<ObjCollisionTicket> = vec![];
    
    for (obj_a_index, obj_a) in objs.iter().enumerate() {
        for obj_b in &objs[0..obj_a_index] {
            match obj_collision(obj_a.as_ref().borrow(), obj_b.as_ref().borrow(), current_time) {
                Ok(time_unto) => {
                    obj_collision_tickets.push(ObjCollisionTicket::new(time_unto, obj_a.clone(), obj_b.clone()));
                }
                Err(_err) => {}
            }
        }
    }

    return obj_collision_tickets;
}

pub fn get_soonest_collision(obj_collision_tickets: &Vec<ObjCollisionTicket>) -> &ObjCollisionTicket {
    let k = |x: &&ObjCollisionTicket , y: &&ObjCollisionTicket| x.time_unto.partial_cmp(&y.time_unto).expect("Failed to sort collision tickets in get_soonest_collision");
    return obj_collision_tickets.iter().min_by(k).expect("Failed to sort collision tickets in get_soonest_collision");
}

pub fn apply_obj_collision(all_objs: &mut Vec<Rc<RefCell<Obj>>>, obj_collision_ticket: &ObjCollisionTicket, current_time: &mut Scalar) {
    let collision_time = obj_collision_ticket.time_unto + *current_time;

    for obj in all_objs {
        let obj = &mut *obj.borrow_mut();

        obj.apply_simple_movement(*current_time, collision_time);
    }

    let obj_a = &mut *obj_collision_ticket.obj_a.borrow_mut();
    let obj_b = &mut *obj_collision_ticket.obj_b.borrow_mut();

    let pos_a = obj_a.pos;
    let mass_a = obj_a.get_mass();
    let velocity_a = obj_a.velocity;
    let pos_b = obj_b.pos;
    let mass_b = obj_b.get_mass();
    let velocity_b = obj_b.velocity;

    let mass_sum = obj_a.get_mass() + obj_b.get_mass();
    let pos_a_minus_pos_b = pos_a - pos_b;
    let pos_b_minus_pos_a = pos_b - pos_a;

    obj_a.velocity -= pos_a_minus_pos_b * (2.0 * mass_b * (velocity_a - velocity_b).dot(pos_a_minus_pos_b)) / (mass_sum * (pos_a_minus_pos_b).magnitude().powi(2));
    obj_b.velocity -= pos_b_minus_pos_a * (2.0 * mass_a * (velocity_b - velocity_a).dot(pos_b_minus_pos_a)) / (mass_sum * (pos_b_minus_pos_a).magnitude().powi(2));
}