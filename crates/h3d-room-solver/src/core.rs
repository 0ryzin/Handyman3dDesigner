//! Tolerance-weighted nonlinear least squares over corner positions.
//!
//! Unknowns: the plan positions of the room's `n` corners, with the gauge
//! fixed (corner 0 at the origin, wall 0 along +x), so `2n − 3` unknowns.
//! Each constraint residual is divided by its tolerance, so a residual of
//! magnitude ≤ 1 means "agrees within practical measuring accuracy".

use crate::linalg::{rank, solve_square, Mat};
use std::f64::consts::PI;

/// A geometric quantity in the loop.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Quantity {
    /// Distance between corners `a` and `b` (mm).
    Distance(usize, usize),
    /// Interior angle at corner `i` (radians, 0..2π).
    InteriorAngle(usize),
}

/// A constraint: quantity = target ± tolerance.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Constraint {
    pub q: Quantity,
    pub target: f64,
    pub tol: f64,
}

pub(crate) type Pts = Vec<[f64; 2]>;

/// Evaluates a quantity on a set of points.
pub(crate) fn eval(q: Quantity, p: &[[f64; 2]]) -> f64 {
    match q {
        Quantity::Distance(a, b) => {
            let dx = p[b][0] - p[a][0];
            let dy = p[b][1] - p[a][1];
            (dx * dx + dy * dy).sqrt()
        }
        Quantity::InteriorAngle(i) => interior_angle(p, i),
    }
}

/// Interior angle at corner `i` of a counter-clockwise loop.
pub(crate) fn interior_angle(p: &[[f64; 2]], i: usize) -> f64 {
    let n = p.len();
    let a = p[(i + n - 1) % n];
    let b = p[i];
    let c = p[(i + 1) % n];
    let din = [b[0] - a[0], b[1] - a[1]];
    let dout = [c[0] - b[0], c[1] - b[1]];
    let cross = din[0] * dout[1] - din[1] * dout[0];
    let dot = din[0] * dout[0] + din[1] * dout[1];
    let turn = cross.atan2(dot);
    PI - turn
}

fn wrap_pi(a: f64) -> f64 {
    let mut a = a % (2.0 * PI);
    if a > PI {
        a -= 2.0 * PI;
    } else if a < -PI {
        a += 2.0 * PI;
    }
    a
}

/// Normalised residual (model − target) / tolerance.
pub(crate) fn residual(c: &Constraint, p: &[[f64; 2]]) -> f64 {
    let v = eval(c.q, p);
    let d = match c.q {
        Quantity::Distance(..) => v - c.target,
        Quantity::InteriorAngle(_) => wrap_pi(v - c.target),
    };
    d / c.tol
}

/// Gauge-fixed parameterisation: x = [x1, x2, y2, …, x_{n−1}, y_{n−1}].
pub(crate) fn unknowns(n: usize) -> usize {
    2 * n - 3
}

pub(crate) fn to_points(x: &[f64], n: usize) -> Pts {
    let mut p = vec![[0.0, 0.0]; n];
    p[1] = [x[0], 0.0];
    for i in 2..n {
        p[i] = [x[2 * i - 3], x[2 * i - 2]];
    }
    p
}

/// Converts points to parameters after moving corner 0 to the origin and
/// rotating wall 0 onto +x.
pub(crate) fn to_params(p: &[[f64; 2]]) -> Vec<f64> {
    let n = p.len();
    let o = p[0];
    let d = [p[1][0] - o[0], p[1][1] - o[1]];
    let ang = d[1].atan2(d[0]);
    let (s, c) = (-ang).sin_cos();
    let rot = |q: [f64; 2]| {
        let v = [q[0] - o[0], q[1] - o[1]];
        [c * v[0] - s * v[1], s * v[0] + c * v[1]]
    };
    let mut x = Vec::with_capacity(unknowns(n));
    x.push(rot(p[1])[0]);
    for q in p.iter().skip(2) {
        let r = rot(*q);
        x.push(r[0]);
        x.push(r[1]);
    }
    x
}

fn residuals(cs: &[Constraint], x: &[f64], n: usize) -> Vec<f64> {
    let p = to_points(x, n);
    cs.iter().map(|c| residual(c, &p)).collect()
}

/// Numerical Jacobian of the normalised residuals.
pub(crate) fn jacobian(cs: &[Constraint], x: &[f64], n: usize) -> Mat {
    let k = x.len();
    let mut j = Mat::zeros(cs.len(), k);
    let mut xp = x.to_vec();
    for col in 0..k {
        let h = 1e-4 * (1.0 + x[col].abs() * 1e-4);
        let orig = xp[col];
        xp[col] = orig + h;
        let rp = residuals(cs, &xp, n);
        xp[col] = orig - h;
        let rm = residuals(cs, &xp, n);
        xp[col] = orig;
        for row in 0..cs.len() {
            j.set(row, col, (rp[row] - rm[row]) / (2.0 * h));
        }
    }
    j
}

/// Relative tolerance for numerical rank.
pub(crate) const RANK_TOL: f64 = 1e-7;

/// Rank of the constraint Jacobian at `p`.
pub(crate) fn constraint_rank(cs: &[Constraint], p: &[[f64; 2]]) -> usize {
    if cs.is_empty() {
        return 0;
    }
    let x = to_params(p);
    rank(&jacobian(cs, &x, p.len()), RANK_TOL)
}

/// Result of a least-squares solve.
#[derive(Clone, Debug)]
pub(crate) struct Fit {
    pub points: Pts,
    /// Normalised residuals per constraint.
    pub residuals: Vec<f64>,
    /// Rank of the Jacobian at the solution.
    pub rank: usize,
    /// Number of unknowns.
    pub unknowns: usize,
}

impl Fit {
    /// All constraints within tolerance.
    pub fn consistent(&self) -> bool {
        self.residuals.iter().all(|r| r.abs() <= 1.0 + 1e-6)
    }
    /// Fully determined (no free movement left).
    pub fn determined(&self) -> bool {
        self.rank >= self.unknowns
    }
}

/// Levenberg–Marquardt from an initial guess. With fewer constraints than
/// unknowns the damping keeps the result close to the initial guess, which is
/// what the user expects ("move as little as possible").
pub(crate) fn fit(cs: &[Constraint], initial: &[[f64; 2]]) -> Fit {
    let n = initial.len();
    let mut x = to_params(initial);
    let k = x.len();
    let cost = |x: &[f64]| residuals(cs, x, n).iter().map(|r| r * r).sum::<f64>();
    let mut c0 = cost(&x);
    let mut lambda = 1e-3;
    if !cs.is_empty() {
        for _ in 0..300 {
            let r = residuals(cs, &x, n);
            let j = jacobian(cs, &x, n);
            // Normal equations JᵀJ and Jᵀr.
            let mut a = Mat::zeros(k, k);
            let mut g = vec![0.0; k];
            for (row, r_row) in r.iter().enumerate() {
                let jrow = &j.data[row * k..(row + 1) * k];
                for (c1, &v1) in jrow.iter().enumerate() {
                    if v1 == 0.0 {
                        continue;
                    }
                    g[c1] += v1 * r_row;
                    for (c2, &v2) in jrow.iter().enumerate() {
                        a.data[c1 * k + c2] += v1 * v2;
                    }
                }
            }
            let gmax = g.iter().fold(0.0_f64, |m, v| m.max(v.abs()));
            if gmax < 1e-12 || c0 < 1e-20 {
                break;
            }
            let mut improved = false;
            for _ in 0..30 {
                let mut damped = a.clone();
                for d in 0..k {
                    let diag = a.get(d, d).max(1e-9);
                    damped.set(d, d, a.get(d, d) + lambda * diag + 1e-12);
                }
                let neg_g: Vec<f64> = g.iter().map(|v| -v).collect();
                if let Some(step) = solve_square(&damped, &neg_g) {
                    let xn: Vec<f64> = x.iter().zip(&step).map(|(a, b)| a + b).collect();
                    let cn = cost(&xn);
                    if cn < c0 {
                        let step_norm = step.iter().map(|v| v * v).sum::<f64>().sqrt();
                        let rel = (c0 - cn) / c0.max(1e-30);
                        x = xn;
                        c0 = cn;
                        lambda = (lambda / 3.0).max(1e-12);
                        improved = true;
                        if step_norm < 1e-9 || rel < 1e-14 {
                            return finish(cs, &x, n);
                        }
                        break;
                    }
                }
                lambda *= 4.0;
            }
            if !improved {
                break;
            }
        }
    }
    finish(cs, &x, n)
}

fn finish(cs: &[Constraint], x: &[f64], n: usize) -> Fit {
    let points = to_points(x, n);
    let residuals = residuals(cs, x, n);
    let rank = if cs.is_empty() {
        0
    } else {
        rank(&jacobian(cs, x, n), RANK_TOL)
    };
    Fit {
        points,
        residuals,
        rank,
        unknowns: unknowns(n),
    }
}

/// Signed area (positive for counter-clockwise).
pub(crate) fn signed_area(p: &[[f64; 2]]) -> f64 {
    let n = p.len();
    (0..n)
        .map(|i| {
            let a = p[i];
            let b = p[(i + 1) % n];
            a[0] * b[1] - b[0] * a[1]
        })
        .sum::<f64>()
        / 2.0
}

/// True if any two non-adjacent walls cross or touch.
pub(crate) fn self_intersects(p: &[[f64; 2]]) -> bool {
    let n = p.len();
    let orient = |a: [f64; 2], b: [f64; 2], c: [f64; 2]| {
        (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
    };
    for i in 0..n {
        for j in (i + 1)..n {
            if j == i + 1 || (i == 0 && j == n - 1) {
                continue;
            }
            let (a, b) = (p[i], p[(i + 1) % n]);
            let (c, d) = (p[j], p[(j + 1) % n]);
            let d1 = orient(c, d, a);
            let d2 = orient(c, d, b);
            let d3 = orient(a, b, c);
            let d4 = orient(a, b, d);
            if ((d1 > 0.0) != (d2 > 0.0)) && ((d3 > 0.0) != (d4 > 0.0)) {
                return true;
            }
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rect(w: f64, d: f64) -> Pts {
        vec![[0.0, 0.0], [w, 0.0], [w, d], [0.0, d]]
    }

    #[test]
    fn interior_angles_of_ccw_rectangle_are_right() {
        let p = rect(3000.0, 2000.0);
        for i in 0..4 {
            assert!((interior_angle(&p, i) - PI / 2.0).abs() < 1e-12);
        }
        assert!(signed_area(&p) > 0.0);
    }

    #[test]
    fn reflex_angle() {
        // L-shape: corner 3 is reflex (270°).
        let p = vec![
            [0.0, 0.0],
            [4.0, 0.0],
            [4.0, 2.0],
            [2.0, 2.0],
            [2.0, 4.0],
            [0.0, 4.0],
        ];
        assert!((interior_angle(&p, 3) - 1.5 * PI).abs() < 1e-12);
    }

    #[test]
    fn params_round_trip() {
        let p = rect(3000.0, 2000.0);
        let x = to_params(&p);
        assert_eq!(x.len(), 5);
        let q = to_points(&x, 4);
        for (a, b) in p.iter().zip(&q) {
            assert!((a[0] - b[0]).abs() < 1e-9 && (a[1] - b[1]).abs() < 1e-9);
        }
    }

    #[test]
    fn crossing_detected() {
        let bow = vec![[0.0, 0.0], [2.0, 2.0], [2.0, 0.0], [0.0, 2.0]];
        assert!(self_intersects(&bow));
        assert!(!self_intersects(&rect(1.0, 1.0)));
    }
}
