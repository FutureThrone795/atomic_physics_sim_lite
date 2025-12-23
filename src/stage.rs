use std::rc::Rc;
use std::cell::RefCell;

use crate::{Scalar, Vec2d};
use crate::obj_generic::Obj;

pub struct Stage {
    pub objs: Vec<Rc<RefCell<Obj>>>,
    pub size: Vec2d,

    pub current_time: Scalar
}

impl Stage {
    pub fn new(x: Scalar, y: Scalar) -> Stage {
        return Stage { 
            objs: Vec::new(), 
            size: Vec2d::new(x, y),

            current_time: 0.0
        }
    }

    pub fn add_obj(&mut self, obj: Obj) {
        self.objs.push(Rc::new(RefCell::new(obj)));
    }

    pub fn run_for(&mut self, time: Scalar) {
        let time_goal = self.current_time + time;

        while self.current_time < time_goal {
            
        }
    }
}