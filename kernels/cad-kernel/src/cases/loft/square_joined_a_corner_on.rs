//! The square |x| ≤ 10, |y| ≤ 10 at z = 0 lofted to the same square at z = 20, each corner joined by
//! a straight line to the corner of the upper one a quarter turn on: four saddle walls, flat ends.
use cad_kernel::{family, Run, Sheet, Stations, Wall, NODES};
use cad_kernel::geom::V;
use cad_kernel::topo::Brep;
use std::sync::Arc;

const HALF: f64 = 10.;
const HEIGHT: f64 = 20.;
/// The square's corners, counter-clockwise about z.
const CORNERS: [[f64; 2]; 4] = [[HALF, -HALF], [HALF, HALF], [-HALF, HALF], [-HALF, -HALF]];

/// Where the line from the lower square's corner `k` to the upper one's next corner is, a fraction
/// `t` of the way up.
fn corner(k: usize, t: f64) -> V {
    let (a, b) = (CORNERS[k % 4], CORNERS[(k + 1) % 4]);
    [a[0] + t * (b[0] - a[0]), a[1] + t * (b[1] - a[1]), HEIGHT * t]
}

pub fn build() -> Result<Brep, String> {
    // The loft is a face family over the fraction t of the way up, one piece with its six stations
    // at the Gauss–Lobatto nodes: each corner is linear in t, so the family is exact.
    let at = vec![NODES.map(|x| (1. + x) / 2.)];
    let stations = Arc::new(Stations::new(vec![[0., 1.]], at)?);
    // each wall the straight level segment between two neighbouring lines
    let walls = (0..4).map(|k| {
        let nodes = stations.at.iter().flatten().map(|&t| [corner(k, t), corner(k + 1, t)].concat()).collect();
        let sheet = Sheet::new(Run::Line, stations.clone(), nodes, false)?;
        Ok(Wall { sheet: Arc::new(sheet), name: "side".into() })
    }).collect::<Result<Vec<_>, cad_kernel::KernelError>>()?;
    Ok(family(&[walls], 0., None)?)
}
