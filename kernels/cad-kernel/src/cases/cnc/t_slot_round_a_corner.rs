//! A plate, the box (0, 0, −20)–(100, 80, 0), with a T-slot milled into it: in at the side x = 0,
//! square round a corner at (60, 50) and out at the side y = 0, the mill's tip 12 below the top.
//! The mill is a head of radius 8 up to 5 above its tip, and on it a neck of radius 4 up to 30.
use crate::cnc::Program;
use crate::sketch::{block, polygon};
use cad_kernel::build::revolve;
use cad_kernel::geom::tolerance;
use cad_kernel::sweeps::cut_from;
use cad_kernel::topo::Brep;
use std::f64::consts::TAU;

/// The tip's positions, each move between two of them straight.
const PATH: [[f64; 3]; 3] = [[-15., 50., -12.], [60., 50., -12.], [60., -15., -12.]];
/// The mill's meridian: how far from its axis, and how high above its tip.
const MILL: [[f64; 2]; 6] = [[0., 0.], [8., 0.], [8., 5.], [4., 5.], [4., 30.], [0., 30.]];
/// How closely the mill is meshed for the sweep's membership reads: a hundredth of its neck's
/// radius.
const BAR: f64 = 0.04;

pub fn build() -> Result<Brep, String> {
    let plate = block([0., 0., -20.], [100., 80., 0.])?;
    let tip = PATH[0];
    let mill = revolve(&polygon(&MILL.map(|[r, h]| [tip[0] + r, tip[1], tip[2] + h])), tip, [0., 0., 1.], TAU)?;
    let mut program = Program::from(tip);
    program.line(PATH[1]).line(PATH[2]);
    let size = plate.size();
    let (path, roll) = program.path(tolerance(size), size)?;
    cut_from(&plate, &mill, &path, roll, BAR, tolerance(size))
        .map_err(|why| format!("the mill's sweep not built: {why:?}"))
}
