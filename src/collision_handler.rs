use crate::collision_ticket::{ObjCollisionTicket, ObjStageCollisionTicket};
use crate::stage::Stage;
use crate::obj_collision::obj_collision;
use crate::stage_collision::stage_collision;


//////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////
// BEGIN OBJ COLLISIONS
//////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////

pub fn get_soonest_collision(stage: &Stage) -> Option<ObjCollisionTicket> {
    let mut obj_collision_tickets: Vec<ObjCollisionTicket> = vec![];
    
    for (obj_a_index, obj_a) in stage.objs.iter().enumerate() {
        for obj_b in &stage.objs[0..obj_a_index] {
            match obj_collision(stage, obj_a.borrow(), obj_b.borrow()) {
                Ok(collision_time) => {
                    obj_collision_tickets.push(ObjCollisionTicket::new(collision_time, obj_a.clone(), obj_b.clone()));
                }
                Err(_err) => {}
            }
        }
    }

    let mut soonest: Option<ObjCollisionTicket> = None;    
    for ticket in obj_collision_tickets {
        match &soonest {
            Some(current_ticket) => {
                if ticket.collision_time < current_ticket.collision_time {
                    soonest = Some(ticket);
                }
            }
            None => {
                soonest = Some(ticket);
            }
        }
    }

    return soonest;
}

pub fn apply_obj_collision(stage: &mut Stage, ticket: ObjCollisionTicket) {
    for obj in &stage.objs {
        let obj = &mut *obj.borrow_mut();

        obj.apply_simple_movement(stage.current_time, ticket.collision_time);
    }

    let obj_a = &mut *ticket.obj_a.borrow_mut();
    let obj_b = &mut *ticket.obj_b.borrow_mut();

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

//////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////
// BEGIN STAGE COLLISIONS
//////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////

pub fn get_soonest_stage_collision(stage: &Stage) -> Option<ObjStageCollisionTicket> {
    let mut stage_collision_tickets: Vec<ObjStageCollisionTicket> = vec![];

    for obj in stage.objs.iter() {
        match stage_collision(stage, obj.borrow()) {
            Ok(collision_time) => {
                stage_collision_tickets.push(ObjStageCollisionTicket::new(collision_time, obj.clone()));
            }
            Err(_err) => {}
        }
    }

    let mut soonest: Option<ObjStageCollisionTicket> = None;    
    for ticket in stage_collision_tickets {
        match &soonest {
            Some(current_ticket) => {
                if ticket.collision_time < current_ticket.collision_time {
                    soonest = Some(ticket);
                }
            }
            None => {
                soonest = Some(ticket);
            }
        }
    }

    return soonest;
}

pub fn apply_stage_collision(stage: &Stage, ticket: ObjStageCollisionTicket) {
    let collision_time = ticket.collision_time;

    for obj in &stage.objs {
        let obj = &mut *obj.borrow_mut();

        obj.apply_simple_movement(stage.current_time, collision_time);
    }

    let obj = &mut *ticket.obj.borrow_mut();

    match (obj.pos.x / stage.size.x > obj.pos.y / stage.size.y, obj.pos.x / stage.size.x > 1.0 - obj.pos.y / stage.size.y) {
        (false, false) => {
            // Left collision
            obj.pos.x = -obj.pos.x;
            obj.velocity.x = obj.velocity.x.abs();
        },
        (true, false) => {
            // Down collision
            obj.pos.y = -obj.pos.y;
            obj.velocity.y = obj.velocity.y.abs();
        },
        (false, true) => {
            // Up collision
            obj.pos.y = stage.size.y - (obj.pos.y - stage.size.y);
            obj.velocity.y = -obj.velocity.y.abs();
        },
        (true, true) => {
            // Right collision
            obj.pos.x = stage.size.x - (obj.pos.x - stage.size.x);
            obj.velocity.x = -obj.velocity.x.abs();
        }
    }
}