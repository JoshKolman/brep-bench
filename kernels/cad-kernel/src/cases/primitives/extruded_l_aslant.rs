//! The L through (0, 0), (24, 0), (24, 8), (6, 8), (6, 20), (0, 20) in the plane z = 0, with the
//! rectangle from (12, 2) to (20, 6) a window in it, extruded along the vector (5, 9, 12).
//!
//! cad-kernel's prism runs square to its profile and has no extrusion aslant. So the profile is
//! extruded straight up to z = 12 and the solid sheared by the kernel's affine map, each level z
//! slid along by z/12 of (5, 9): the points a profile's point passes through going up are taken to
//! the points it passes through along the vector.
use crate::sketch::{polygon, rectangle};
use cad_kernel::build::prism;
use cad_kernel::topo::Brep;
use cad_kernel::Affine;

const L: [[f64; 2]; 6] = [[0., 0.], [24., 0.], [24., 8.], [6., 8.], [6., 20.], [0., 20.]];
const WINDOW: [[f64; 2]; 2] = [[12., 2.], [20., 6.]];
const ALONG: [f64; 3] = [5., 9., 12.];

pub fn build() -> Result<Brep, String> {
    let mut profile = polygon(&L.map(|[x, y]| [x, y, 0.]));
    // (the kernel takes a loop inside another as a hole)
    profile.loops.extend(rectangle(WINDOW[0], WINDOW[1], 0.).loops);
    let upright = prism(&profile, 0., ALONG[2])?;
    let shear = [[1., 0., ALONG[0] / ALONG[2]], [0., 1., ALONG[1] / ALONG[2]], [0., 0., 1.]];
    Ok(upright.mapped(&Affine::new(shear, [0.; 3])?))
}
