use std::ops::{Add, Div, Mul, Sub};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Complex {
    real: f64,
    imaginary: f64,
}

impl Complex {
    pub fn new(real: f64, imaginary: f64) -> Self {
        return Complex { real, imaginary };
    }

    pub fn real(self) -> f64 {
        self.real
    }

    pub fn imaginary(self) -> f64 {
        self.imaginary
    }

    /// Get the conjugate of the complex number.
    /// A complex number times it's conjugate always equals real^2 + imaginary^2
    pub fn conjugate(self) -> Complex {
        Complex { real: self.real, imaginary: self.imaginary * -1.0}
    }

    // A magnitude is like `how big` a complex number is, independent of direction
    // Kinda like how the absolute value of real numbers removes direction
    pub fn magnitude_squared(self) -> f64 {
        (self * self.conjugate()).real
    }

    // Get the phase angle of a complex number
    pub fn phase(self) -> f64 {
        self.imaginary.atan2(self.real)
    }
}

impl Add for Complex {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Complex {
            real: self.real + rhs.real,
            imaginary: self.imaginary + rhs.imaginary,
        }
    }
}

impl Sub for Complex {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        Complex {
            real: self.real - rhs.real,
            imaginary: self.imaginary - rhs.imaginary,
        }
    }
}

impl Mul for Complex {
    type Output = Self;

    fn mul(self, rhs: Self) -> Self::Output {
        Complex {
            real: (self.real * rhs.real) - (self.imaginary * rhs.imaginary),
            imaginary: (self.real * rhs.imaginary) + (self.imaginary * rhs.real),
        }
    }
}

impl Div for Complex {
    type Output = Self;

    fn div(self, rhs: Self) -> Self::Output {
        let denominator = rhs.magnitude_squared();
        Complex {
            real: ((self.real * rhs.real) + (self.imaginary * rhs.imaginary)) / denominator,
            imaginary: ((self.imaginary * rhs.real) - (self.real * rhs.imaginary)) / denominator
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_combines_real_and_imaginary_parts() {
        let sum = Complex::new(1.0, 2.0) + Complex::new(3.0, -4.0);
        assert_eq!(sum.real, 4.0);
        assert_eq!(sum.imaginary, -2.0);
    }

    #[test]
    fn sub_combines_real_and_imaginary_parts() {
        let difference = Complex::new(5.0, 1.0) - Complex::new(2.0, 3.0);
        assert_eq!(difference.real, 3.0);
        assert_eq!(difference.imaginary, -2.0);
    }

    #[test]
    fn mul_follows_the_complex_product_rule() {
        // (3 + 2i)(1 + 4i) = 3 + 12i + 2i + 8i^2 = -5 + 14i
        let product = Complex::new(3.0, 2.0) * Complex::new(1.0, 4.0);
        assert_eq!(product.real, -5.0);
        assert_eq!(product.imaginary, 14.0);
    }

    #[test]
    fn div_multiplies_by_the_conjugate() {
        // (3 + 2i) / (1 - i) = (3 + 2i)(1 + i) / 2 = (1 + 5i) / 2
        let quotient = Complex::new(3.0, 2.0) / Complex::new(1.0, -1.0);
        assert_eq!(quotient.real, 0.5);
        assert_eq!(quotient.imaginary, 2.5);
    }

    #[test]
    fn conjugate_flips_only_the_imaginary_sign() {
        assert_eq!(Complex::new(3.0, 2.0).conjugate(), Complex::new(3.0, -2.0));
        assert_eq!(Complex::new(3.0, -2.0).conjugate(), Complex::new(3.0, 2.0));
    }

    #[test]
    fn magnitude_squared_is_real_squared_plus_imaginary_squared() {
        // 3-4-5 triangle: |3 + 4i|^2 = 25
        assert_eq!(Complex::new(3.0, 4.0).magnitude_squared(), 25.0);
        assert_eq!(Complex::new(0.0, 0.0).magnitude_squared(), 0.0);
    }

    #[test]
    fn multiplying_by_own_conjugate_gives_a_real_magnitude_squared() {
        let z = Complex::new(3.0, -2.0);
        let product = z * z.conjugate();
        assert_eq!(product.real, z.magnitude_squared());
        assert_eq!(product.imaginary, 0.0);
    }

    #[test]
    fn phase_measures_the_angle_from_the_positive_real_axis() {
        use std::f64::consts::{FRAC_PI_2, FRAC_PI_4, PI};

        assert_eq!(Complex::new(1.0, 0.0).phase(), 0.0);
        assert_eq!(Complex::new(0.0, 1.0).phase(), FRAC_PI_2);
        assert_eq!(Complex::new(-1.0, 0.0).phase(), PI);
        assert_eq!(Complex::new(1.0, 1.0).phase(), FRAC_PI_4);
        assert_eq!(Complex::new(0.0, -1.0).phase(), -FRAC_PI_2);
    }
}

