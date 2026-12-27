//! The cube (−20, −20, −20)–(20, 20, 20) with a round void of radius 13 about the origin sealed
//! inside it, and a vent of radius 5 drilled into the void from the cube's top, its axis through the
//! origin and leaning 30° from z toward +x. The void's far side is not touched.
//!
//! cad-kernel has no hole feature that drills up to a face: a hole is a cylinder cut away. So the
//! drill starts at the void's middle, where there is nothing left to cut, and runs up along the axis
//! until it is out of the top.
use crate::sketch::block;
use cad_kernel::boolean::{combined, Op};
use cad_kernel::build::{disc, prism, sphere};
use cad_kernel::topo::Brep;

const HALF: f64 = 20.;
const VOID_RADIUS: f64 = 13.;
const VENT_RADIUS: f64 = 5.;
const LEAN: f64 = 30.;
const DRILL_LENGTH: f64 = 30.;

pub fn build() -> Result<Brep, String> {
    let cube = block([-HALF; 3], [HALF; 3])?;
    let hollow = combined(&cube, &sphere([0.; 3], [0., 0., 1.], VOID_RADIUS)?, Op::Cut, 0.)?;
    let (s, c) = LEAN.to_radians().sin_cos();
    let drill = prism(&disc([0.; 3], [s, 0., c], VENT_RADIUS), 0., DRILL_LENGTH)?;
    Ok(combined(&hollow, &drill, Op::Cut, 0.)?)
}
