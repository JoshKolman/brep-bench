//! A cup, the cylinder of radius 20 about the z axis from z = 0 to 30 cut flat by the plane x = −12
//! and kept where x ≥ −12, shelled inward and open at its top, its round wall 3 thick, its flat
//! back 4 and its floor 5.
//!
//! cad-kernel's shell takes one thickness for every wall. So the cavity is drawn as the outside is, a
//! D of radius 17 cut flat at x = −8, from the floor's top at z = 5 up past the cup's, and cut away.
use cad_kernel::boolean::{combined, Op};
use cad_kernel::build::{prism, Profile, ProfileEdge};
use cad_kernel::geom::Frame;
use cad_kernel::topo::Brep;

const RADIUS: f64 = 20.;
const BACK: f64 = -12.;
const HEIGHT: f64 = 30.;
const WALL: f64 = 3.;
const BACK_WALL: f64 = 4.;
const FLOOR: f64 = 5.;
/// How far the cavity runs past the cup's top.
const PAST: f64 = 5.;

/// The disk of radius `r` about the z axis kept where x ≥ `back`, in the plane z = `z`, facing +z.
fn d(r: f64, back: f64, z: f64) -> Profile {
    let y = (r * r - back * back).sqrt();
    let half = y.atan2(back);
    let frame = Frame::new([0., 0., z], [0., 0., 1.], [1., 0., 0.]);
    Profile { origin: [0., 0., z], normal: [0., 0., 1.], names: Vec::new(), loops: vec![vec![
        ProfileEdge::Arc { frame, r, span: Some([-half, half]) },
        ProfileEdge::Line { a: [back, y, z], b: [back, -y, z] },
    ]] }
}

pub fn build() -> Result<Brep, String> {
    let outside = prism(&d(RADIUS, BACK, 0.), 0., HEIGHT)?;
    let cavity = prism(&d(RADIUS - WALL, BACK + BACK_WALL, FLOOR), 0., HEIGHT - FLOOR + PAST)?;
    Ok(combined(&outside, &cavity, Op::Cut, 0.)?)
}
