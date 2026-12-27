//! A stepped block, the polygon through (x, z) = (0, 0), (40, 0), (40, 10), (20, 10), (20, 20),
//! (0, 20) in the plane y = 0 extruded along +y to y = 30, with a hole of radius 5 right through it.
//! The hole's axis passes through (20, 15, 14), on the riser, leaning 30° from z toward +x, so its
//! upper mouth takes a piece of both treads and of the riser between them.
use crate::sketch::polygon;
use cad_kernel::boolean::{combined, Op};
use cad_kernel::build::{disc, prism};
use cad_kernel::geom::V;
use cad_kernel::topo::Brep;
use cad_kernel::util::space::{scale, sub};

/// The block's section, walked so that it faces +y.
const SECTION: [[f64; 2]; 6] = [[0., 0.], [0., 20.], [20., 20.], [20., 10.], [40., 10.], [40., 0.]];
const DEPTH: f64 = 30.;
const HOLE_RADIUS: f64 = 5.;
const HOLE_THROUGH: V = [20., 15., 14.];
const LEAN: f64 = 30.;
/// How far the hole's cylinder runs each way from that point: past the floor and the upper tread.
const REACH: f64 = 30.;

pub fn build() -> Result<Brep, String> {
    let step = prism(&polygon(&SECTION.map(|[x, z]| [x, 0., z])), 0., DEPTH)?;
    let (s, c) = LEAN.to_radians().sin_cos();
    let along = [s, 0., c];
    let foot = sub(HOLE_THROUGH, scale(along, REACH));
    let drill = prism(&disc(foot, along, HOLE_RADIUS), 0., 2. * REACH)?;
    Ok(combined(&step, &drill, Op::Cut, 0.)?)
}
