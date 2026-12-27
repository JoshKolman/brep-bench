//! The half of the regular tetrahedron A (10, 10, 10), B (10, −10, −10), C (−10, 10, −10),
//! D (−10, −10, 10) below the bilinearly blended Coons patch of its edges AB, BD, DC and CA: the
//! saddle z = xy/10, tangent to the flat face ABC at A and to BCD at D.
//!
//! The kernel fills the loop of the four edges (`nurbs::coons`), makes the patch's face (`sheet`) and
//! sews it to the tetrahedron's two faces under it (`sew::sewn`).
use super::coons_patch_of_four_lines::bezier;
use crate::sketch::polygon;
use cad_kernel::build::{face, sheet};
use cad_kernel::geom::{tolerance, V};
use cad_kernel::nurbs::coons;
use cad_kernel::sew::sewn;
use cad_kernel::topo::Brep;

const A: V = [10., 10., 10.];
const B: V = [10., -10., -10.];
const C: V = [-10., 10., -10.];
const D: V = [-10., -10., 10.];

pub fn build() -> Result<Brep, String> {
    // the loop counter-clockwise seen from above, so the patch faces up, out of the half below it
    let edges = [bezier(&[A, C])?, bezier(&[C, D])?, bezier(&[D, B])?, bezier(&[B, A])?];
    let patch = sheet(coons(edges.each_ref())?)?;
    // the two flat faces share the edge BC, each facing down and out
    let (abc, bcd) = (face(&polygon(&[A, B, C]))?, face(&polygon(&[B, D, C]))?);
    Ok(sewn(&[patch, abc, bcd], tolerance(20.))?)
}
