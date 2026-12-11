//! Piecewise-linear look-up table, clamped at both ends (LibreCorsa `lut.ts`)

#[derive(Clone, Debug)]
pub struct Lut {
    xs: Vec<f64>,
    ys: Vec<f64>,
}

impl Lut {
    pub fn new(points: &[(f64, f64)]) -> Self {
        assert!(!points.is_empty(), "Lut requires at least one point");
        let mut sorted = points.to_vec();
        sorted.sort_by(|a, b| a.0.total_cmp(&b.0));
        Self { xs: sorted.iter().map(|p| p.0).collect(), ys: sorted.iter().map(|p| p.1).collect() }
    }

    pub fn evaluate(&self, x: f64) -> f64 {
        let n = self.xs.len();
        if n == 1 || x <= self.xs[0] {
            return self.ys[0];
        }
        if x >= self.xs[n - 1] {
            return self.ys[n - 1];
        }
        let (mut lo, mut hi) = (0usize, n - 1);
        while hi - lo > 1 {
            let mid = (lo + hi) / 2;
            if self.xs[mid] <= x { lo = mid } else { hi = mid }
        }
        let t = (x - self.xs[lo]) / (self.xs[hi] - self.xs[lo]);
        self.ys[lo] + (self.ys[hi] - self.ys[lo]) * t
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn clamps_and_interpolates() {
        let l = Lut::new(&[(10.0, 1.0), (0.0, 0.0)]);
        assert_eq!(l.evaluate(-1.0), 0.0);
        assert_eq!(l.evaluate(5.0), 0.5);
        assert_eq!(l.evaluate(11.0), 1.0);
    }
}
