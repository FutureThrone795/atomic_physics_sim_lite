use std::rc::Rc;
use std::cell::RefCell;

use crate::Scalar;
use crate::obj_generic::Obj;

pub struct ObjCollisionTicket {
    pub time_unto: Scalar, // scalar, secs

    pub obj_a: Rc<RefCell<Obj>>,
    pub obj_b: Rc<RefCell<Obj>>,
}

impl ObjCollisionTicket {
    pub fn new(time_unto: Scalar, obj_a: Rc<RefCell<Obj>>, obj_b: Rc<RefCell<Obj>>) -> ObjCollisionTicket {
        return ObjCollisionTicket { time_unto, obj_a, obj_b }
    }
}