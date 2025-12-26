use std::rc::Rc;
use std::cell::RefCell;

use crate::Scalar;
use crate::obj_generic::Obj;

pub struct ObjCollisionTicket {
    pub collision_time: Scalar, // scalar, secs

    pub obj_a: Rc<RefCell<Obj>>,
    pub obj_b: Rc<RefCell<Obj>>,
}

impl ObjCollisionTicket {
    pub fn new(collision_time: Scalar, obj_a: Rc<RefCell<Obj>>, obj_b: Rc<RefCell<Obj>>) -> ObjCollisionTicket {
        return ObjCollisionTicket { collision_time, obj_a, obj_b }
    }
}

pub struct ObjStageCollisionTicket {
    pub collision_time: Scalar,
    pub obj: Rc<RefCell<Obj>>
}

impl ObjStageCollisionTicket {
    pub fn new(collision_time: Scalar, obj: Rc<RefCell<Obj>>) -> ObjStageCollisionTicket {
        return ObjStageCollisionTicket { collision_time, obj };
    }
}