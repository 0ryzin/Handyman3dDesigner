//! Small dense linear algebra (no external dependencies).

/// Row-major dense matrix.
#[derive(Clone, Debug)]
pub(crate) struct Mat {
    pub rows: usize,
    pub cols: usize,
    pub data: Vec<f64>,
}

impl Mat {
    pub fn zeros(rows: usize, cols: usize) -> Self {
        Mat {
            rows,
            cols,
            data: vec![0.0; rows * cols],
        }
    }

    #[inline]
    pub fn get(&self, r: usize, c: usize) -> f64 {
        self.data[r * self.cols + c]
    }

    #[inline]
    pub fn set(&mut self, r: usize, c: usize, v: f64) {
        self.data[r * self.cols + c] = v;
    }
}

/// Numerical rank by Householder QR with column pivoting.
/// A diagonal entry counts if it exceeds `rel_tol` times the largest one.
pub(crate) fn rank(a: &Mat, rel_tol: f64) -> usize {
    let (m, n) = (a.rows, a.cols);
    if m == 0 || n == 0 {
        return 0;
    }
    let mut r = a.clone();
    let mut first = 0.0_f64;
    let steps = m.min(n);
    for k in 0..steps {
        // Choose the remaining column with the largest norm.
        let mut best = k;
        let mut best_norm = -1.0;
        for c in k..n {
            let s: f64 = (k..m).map(|i| r.get(i, c).powi(2)).sum();
            if s > best_norm {
                best_norm = s;
                best = c;
            }
        }
        let norm = best_norm.max(0.0).sqrt();
        if k == 0 {
            first = norm;
            if first == 0.0 {
                return 0;
            }
        }
        if norm <= rel_tol * first {
            return k;
        }
        if best != k {
            for i in 0..m {
                let t = r.get(i, k);
                r.set(i, k, r.get(i, best));
                r.set(i, best, t);
            }
        }
        // Householder vector for column k below the diagonal.
        let x0 = r.get(k, k);
        let alpha = if x0 >= 0.0 { -norm } else { norm };
        let mut v: Vec<f64> = (k..m).map(|i| r.get(i, k)).collect();
        v[0] -= alpha;
        let vnorm2: f64 = v.iter().map(|x| x * x).sum();
        if vnorm2 > 0.0 {
            for c in k..n {
                let dot: f64 = (k..m).map(|i| v[i - k] * r.get(i, c)).sum();
                let f = 2.0 * dot / vnorm2;
                for i in k..m {
                    r.set(i, c, r.get(i, c) - f * v[i - k]);
                }
            }
        }
    }
    steps
}

/// Solves `a x = b` for square `a` by Gaussian elimination with partial
/// pivoting. Returns `None` if singular.
pub(crate) fn solve_square(a: &Mat, b: &[f64]) -> Option<Vec<f64>> {
    let n = a.rows;
    debug_assert_eq!(a.cols, n);
    let mut m = a.clone();
    let mut x = b.to_vec();
    for k in 0..n {
        let piv = (k..n).max_by(|&i, &j| m.get(i, k).abs().total_cmp(&m.get(j, k).abs()))?;
        if m.get(piv, k).abs() < 1e-300 {
            return None;
        }
        if piv != k {
            for c in 0..n {
                let t = m.get(k, c);
                m.set(k, c, m.get(piv, c));
                m.set(piv, c, t);
            }
            x.swap(k, piv);
        }
        let d = m.get(k, k);
        for i in (k + 1)..n {
            let f = m.get(i, k) / d;
            if f != 0.0 {
                for c in k..n {
                    m.set(i, c, m.get(i, c) - f * m.get(k, c));
                }
                x[i] -= f * x[k];
            }
        }
    }
    for k in (0..n).rev() {
        let s: f64 = ((k + 1)..n).map(|c| m.get(k, c) * x[c]).sum();
        x[k] = (x[k] - s) / m.get(k, k);
    }
    Some(x)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rank_detects_dependence() {
        let mut a = Mat::zeros(3, 3);
        a.data = vec![1.0, 2.0, 3.0, 2.0, 4.0, 6.0, 1.0, 0.0, 1.0];
        assert_eq!(rank(&a, 1e-10), 2);
        a.data = vec![1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
        assert_eq!(rank(&a, 1e-10), 3);
    }

    #[test]
    fn solves() {
        let mut a = Mat::zeros(2, 2);
        a.data = vec![0.0, 2.0, 3.0, 1.0];
        let x = solve_square(&a, &[4.0, 5.0]).expect("solve");
        assert!((x[0] - 1.0).abs() < 1e-12 && (x[1] - 2.0).abs() < 1e-12);
    }
}
