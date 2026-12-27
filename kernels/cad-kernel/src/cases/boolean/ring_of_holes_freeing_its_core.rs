//! A disk of radius 30 about the z axis, from z = 0 to 5, less six round holes of radius 10 along z,
//! their axes 16 from it at every 60°, cut one after another. Each overlaps the next, and the last
//! parts the disk into an outer ring and a six-pointed core: one solid of two pieces.
use cad_kernel::boolean::{combined, Op};
use cad_kernel::build::{disc, prism};
use cad_kernel::topo::Brep;
use std::f64::consts::PI;

const RADIUS: f64 = 30.;
const HEIGHT: f64 = 5.;
const HOLE_RADIUS: f64 = 10.;
const HOLES_AT: f64 = 16.;
/// How far each hole's cylinder runs past the disk's two faces.
const PAST: f64 = 1.;

pub fn build() -> Result<Brep, String> {
    let mut disk = prism(&disc([0., 0., 0.], [0., 0., 1.], RADIUS), 0., HEIGHT)?;
    for k in 0..6 {
        let (s, c) = (k as f64 * PI / 3.).sin_cos();
        let hole = disc([HOLES_AT * c, HOLES_AT * s, -PAST], [0., 0., 1.], HOLE_RADIUS);
        disk = combined(&disk, &prism(&hole, 0., HEIGHT + 2. * PAST)?, Op::Cut, 0.)?;
    }
    Ok(disk)
}
