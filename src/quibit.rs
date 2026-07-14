
use crate::Complex;

pub struct Qubit {
    a: Complex,
    b: Complex
}

impl Qubit {
    pub fn new(a: Complex, b: Complex) -> Self {
        let q = Qubit { a, b };
        q.normalize()
    }

    pub fn normalize(self) -> Self {
        let a_mag = self.a.magnitude_squared();
        let b_mag = self.b.magnitude_squared();

        let total_mag = a_mag+b_mag;
        let a_pct = a_mag / total_mag;
        let b_pct = b_mag / total_mag;

        let normalized_a = 1.0 + a_pct;
        let normalize_b = 1.0 + b_pct;

        Qubit { a: self.a, b: self.b }
    }
}