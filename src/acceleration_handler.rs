use crate::{Scalar, Vec2d, obj_generic::Obj};

/*
pub struct AccelerationHandler<Inst, Differ, Integ>
where
    Inst: Fn(&Obj, Scalar) -> Vec2d,
    Differ: Fn(&Obj, Scalar) -> Vec2d,
    Integ: Fn(&Obj, Scalar, Scalar) -> Vec2d 
{
    /// Instantaneous acceleration for Obj at time Scalar (secs)
    instantaneous_acceleration: Inst,
    /// Differentiated, instantaneous acceleration for Obj at time Scalar (secs)
    differentiated_acceleration: Differ,
    /// Integration of instantaneous acceleration for Obj between two Scalar values (secs)
    integrated_acceleration: Integ
}

impl<Inst, Differ, Integ> AccelerationHandler<Inst, Differ, Integ> 
where
    Inst: Fn(&Obj, Scalar) -> Vec2d,
    Differ: Fn(&Obj, Scalar) -> Vec2d,
    Integ: Fn(&Obj, Scalar, Scalar) -> Vec2d 
{
    pub fn new(instantaneous_acceleration: Inst, differentiated_acceleration: Differ, integrated_acceleration: Integ) -> AccelerationHandler<Inst, Differ, Integ> {
        return AccelerationHandler { instantaneous_acceleration, differentiated_acceleration, integrated_acceleration };
    }
}
*/

pub struct AccelerationHandler {
    /// Instantaneous acceleration for Obj at time Scalar (secs)
    pub instantaneous_acceleration: Box<dyn Fn(&Obj, Scalar) -> Vec2d>,
    /// Differentiated, instantaneous acceleration for Obj at time Scalar (secs)
    pub differentiated_acceleration: Box<dyn Fn(&Obj, Scalar) -> Vec2d>,
    /// Integration of instantaneous acceleration for Obj between two Scalar values (secs)
    pub integrated_acceleration: Box<dyn Fn(&Obj, Scalar, Scalar) -> Vec2d>,
    /// Double-integration of instantaneous acceleration for Obj between two Scalar values (secs)
    pub double_integrated_acceleration: Box<dyn Fn(&Obj, Scalar, Scalar) -> Vec2d>
}

impl AccelerationHandler {
    pub fn new(
        instantaneous_acceleration: Box<dyn Fn(&Obj, Scalar) -> Vec2d>, 
        differentiated_acceleration: Box<dyn Fn(&Obj, Scalar) -> Vec2d>, 
        integrated_acceleration: Box<dyn Fn(&Obj, Scalar, Scalar) -> Vec2d>,
        double_integrated_acceleration: Box<dyn Fn(&Obj, Scalar, Scalar) -> Vec2d>
    ) -> AccelerationHandler {
        return AccelerationHandler { instantaneous_acceleration, differentiated_acceleration, integrated_acceleration, double_integrated_acceleration };
    }
}