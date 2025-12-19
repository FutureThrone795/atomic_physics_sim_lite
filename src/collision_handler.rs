use std::rc::Rc;
use std::cell::RefCell;

use crate::collision_ticket::CollisionTicket;
use crate::{GRAV, GRAV_VEC2D, Scalar};
use crate::obj_collision::obj_collision;
use crate::obj_generic::Obj;

pub fn get_collisions(objs: &Vec<Rc<RefCell<Obj>>>) -> Vec<CollisionTicket> {
    let mut collision_tickets: Vec<CollisionTicket> = vec![];
    
    for (obj_a_index, obj_a) in objs.iter().enumerate() {
        for obj_b in &objs[0..obj_a_index] {
            match obj_collision(obj_a.as_ref().borrow(), obj_b.as_ref().borrow()) {
                Ok(time_unto) => {
                    collision_tickets.push(CollisionTicket::new(time_unto, obj_a.clone(), obj_b.clone()));
                }
                Err(_err) => {}
            }
        }
    }

    return collision_tickets;
}

pub fn get_soonest_collision(collision_tickets: &Vec<CollisionTicket>) -> &CollisionTicket {
    let k = |x: &&CollisionTicket , y: &&CollisionTicket| x.time_unto.partial_cmp(&y.time_unto).expect("Failed to sort collision tickets in get_soonest_collision");
    return collision_tickets.iter().min_by(k).expect("Failed to sort collision tickets in get_soonest_collision");
}

pub fn apply_collision(all_objs: &mut Vec<Rc<RefCell<Obj>>>, collision_ticket: &CollisionTicket) {
    let t = &collision_ticket.time_unto;
    
    for obj in all_objs {
        let obj = &mut *obj.as_ref().borrow_mut();

        obj.pos += &(obj.velocity.clone() * *t);
        obj.pos += &(GRAV_VEC2D.clone() * 0.5 * t.powi(2));

        obj.velocity += &(GRAV_VEC2D.clone() * *t);
    }
}