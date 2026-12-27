//! A frame, the box (0, 0, 0)–(36, 20, 30) with an opening through it along y, whose ceiling is two
//! slopes meeting in a ridge at x = 20, z = 25; and in the opening a round post of radius 4 about
//! (18, 10), from its floor, z = 4, up to both slopes, joined to the frame.
//!
//! cad-kernel's prism runs between two given heights and has no extrusion up to a face. So the post
//! is raised from z = 2, in the frame's floor, to z = 28: above the ridge and short of the frame's
//! top, so both its ends lie in the frame, and the union leaves it ending on the slopes.
use crate::sketch::polygon;
use cad_kernel::boolean::{combined, Op};
use cad_kernel::build::{disc, prism};
use cad_kernel::topo::Brep;

/// The frame's outline and its opening in x and z, each walked so that it faces +y (the kernel
/// takes a loop inside another as a hole).
const OUTLINE: [[f64; 2]; 4] = [[0., 0.], [0., 30.], [36., 30.], [36., 0.]];
const OPENING: [[f64; 2]; 5] = [[4., 4.], [32., 4.], [32., 20.], [20., 25.], [4., 13.]];
const DEPTH: f64 = 20.;
const POST_AT: [f64; 2] = [18., 10.];
const POST_RADIUS: f64 = 4.;
const POST_FROM: f64 = 2.;
const POST_TO: f64 = 28.;

pub fn build() -> Result<Brep, String> {
    let mut section = polygon(&OUTLINE.map(|[x, z]| [x, 0., z]));
    section.loops.extend(polygon(&OPENING.map(|[x, z]| [x, 0., z])).loops);
    let frame = prism(&section, 0., DEPTH)?;
    let foot = disc([POST_AT[0], POST_AT[1], POST_FROM], [0., 0., 1.], POST_RADIUS);
    let post = prism(&foot, 0., POST_TO - POST_FROM)?;
    Ok(combined(&frame, &post, Op::Union, 0.)?)
}
