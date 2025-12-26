use std::rc::Rc;
use std::cell::RefCell;

use image::{Rgb, RgbImage};

use crate::collision_handler::{apply_obj_collision, apply_stage_collision, get_soonest_collision, get_soonest_stage_collision};
use crate::collision_ticket::{ObjCollisionTicket, ObjStageCollisionTicket};
use crate::{Scalar, Vec2d, obj_collision, stage_collision};
use crate::obj_generic::{Obj, ObjType};

const SNAPSHOT_PIXELS_PER_UNIT: u32 = 10;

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

        loop {
            let soonest_obj_collision = get_soonest_collision(self);
            let soonest_stage_collision = get_soonest_stage_collision(self);

            enum SoonestEvent {
                ObjCollision(ObjCollisionTicket),
                StageCollision(ObjStageCollisionTicket),
                TimePassToGoal
            }

            let mut soonest_event: SoonestEvent = SoonestEvent::TimePassToGoal;

            match soonest_obj_collision {
                None => {},
                Some(obj_collision) => {
                    if obj_collision.collision_time < time_goal {
                        soonest_event = SoonestEvent::ObjCollision(obj_collision);
                    }
                }
            }

            match (soonest_stage_collision, &soonest_event) {
                (None, _) | (_, SoonestEvent::StageCollision(..)) => {}
                (Some(stage_collision), SoonestEvent::TimePassToGoal) => {
                    if stage_collision.collision_time < time_goal {
                        soonest_event = SoonestEvent::StageCollision(stage_collision);
                    }
                },
                (Some(stage_collision), SoonestEvent::ObjCollision(obj_collision)) => {
                    if stage_collision.collision_time < obj_collision.collision_time {
                        soonest_event = SoonestEvent::StageCollision(stage_collision);
                    }
                }
            }

            let time_to_pass = match &soonest_event {
                SoonestEvent::TimePassToGoal => {
                    time_goal
                },
                SoonestEvent::ObjCollision(obj_collision) => {
                    obj_collision.collision_time
                }
                SoonestEvent::StageCollision(stage_collision) => {
                    stage_collision.collision_time
                }
            };

            match soonest_event {
                SoonestEvent::TimePassToGoal => {
                    for obj in &self.objs {
                        let obj = &mut *obj.borrow_mut();

                        obj.apply_simple_movement(self.current_time, time_to_pass);
                    }

                    return;
                },
                SoonestEvent::ObjCollision(obj_collision) => {
                    apply_obj_collision(self, obj_collision);
                },
                SoonestEvent::StageCollision(stage_collision) => {
                    apply_stage_collision(self, stage_collision);
                }
            }
        }
    }

    pub fn snapshot(&self) -> RgbImage {
        let mut image = RgbImage::new(SNAPSHOT_PIXELS_PER_UNIT * self.size.x as u32, SNAPSHOT_PIXELS_PER_UNIT * self.size.y as u32);
        image.fill(100);

        for obj in &self.objs {
            let obj = &*obj.borrow();

            match &obj.obj_type {
                ObjType::Circle(circle) => {

                    for (p_x, p_y, p) in image.enumerate_pixels_mut() {
                        let pixel_pos_normalized = Vec2d::new(p_x as Scalar, p_y as Scalar) / SNAPSHOT_PIXELS_PER_UNIT as Scalar;

                        let dist = (pixel_pos_normalized - obj.pos).magnitude();
                        let color_multiplier = 1.0 - ((dist - circle.radius) * SNAPSHOT_PIXELS_PER_UNIT as Scalar).clamp(0.0, 1.0);
                        
                        if color_multiplier > 0.0 {
                            *p = Rgb([obj.color.0, obj.color.1, obj.color.2].map(|x| (x as Scalar * color_multiplier) as u8));
                        }
                        
                    }
                }
            }
        }

        return image;
    }
}