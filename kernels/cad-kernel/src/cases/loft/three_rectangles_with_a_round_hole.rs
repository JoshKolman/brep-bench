//! A ruled loft through three level rectangles centred on the z axis, a round hole in each: 40 × 40
//! with a hole of radius 10 at z = 0, 30 × 22 with 5 at z = 12, and 44 × 42 with 12 at z = 36.
use cad_kernel::{family, Run, Sheet, Stations, Wall, NODES};
use cad_kernel::topo::Brep;
use std::f64::consts::TAU;
use std::sync::Arc;

/// Each section: its height, half its rectangle along x and along y, and its hole's radius.
const SECTIONS: [[f64; 4]; 3] = [[0., 20., 20., 10.], [12., 15., 11., 5.], [36., 22., 21., 12.]];
/// The signs of x and y of each corner, counter-clockwise about z.
const CORNERS: [[f64; 2]; 4] = [[1., -1.], [1., 1.], [-1., 1.], [-1., -1.]];

/// Half the rectangle along x and along y, and the hole's radius, at the height `z`.
fn section(z: f64) -> [f64; 3] {
    let [low, middle, high] = SECTIONS;
    let (a, b) = if z <= middle[0] { (low, middle) } else { (middle, high) };
    let t = (z - a[0]) / (b[0] - a[0]);
    [1, 2, 3].map(|i| a[i] + t * (b[i] - a[i]))
}

pub fn build() -> Result<Brep, String> {
    // The loft is a face family over the height, in two pieces that meet at the middle section, each
    // with its six stations at the Gauss–Lobatto nodes. Every number of the section is linear in the
    // height on each piece, so the family is exact, and the middle section is a crease.
    let pieces = [0, 1].map(|k| [SECTIONS[k][0], SECTIONS[k + 1][0]]);
    let at = pieces.iter().map(|&[a, b]| NODES.map(|x| (a + b) / 2. + x * (b - a) / 2.)).collect();
    let stations = Arc::new(Stations::new(pieces.to_vec(), at)?);
    let corner = |k: usize, z: f64| {
        let ([a, b, _], [i, j]) = (section(z), CORNERS[k % 4]);
        [i * a, j * b, z]
    };
    let sides = (0..4).map(|k| {
        let nodes = stations.at.iter().flatten().map(|&z| [corner(k, z), corner(k + 1, z)].concat()).collect();
        let sheet = Sheet::new(Run::Line, stations.clone(), nodes, false)?;
        Ok(Wall { sheet: Arc::new(sheet), name: "side".into() })
    }).collect::<Result<Vec<_>, cad_kernel::KernelError>>()?;
    // the hole's circle: its centre, its radius toward +x and toward +y, and a whole turn, clockwise
    // so that the material is on its left as it is on the sides'
    let circle = stations.at.iter().flatten().map(|&z| {
        let [_, _, r] = section(z);
        vec![0., 0., z, r, 0., 0., 0., r, 0., -TAU]
    }).collect();
    let hole = Wall { sheet: Arc::new(Sheet::new(Run::Round, stations.clone(), circle, true)?), name: "hole".into() };
    Ok(family(&[sides, vec![hole]], 0., None)?)
}
