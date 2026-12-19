//! Angles stored exactly in millionths of a degree.

use std::fmt;

/// Micro-degrees per degree.
const MICRO: i64 = 1_000_000;

/// An angle in degrees, stored as millionths of a degree so that typed values
/// (e.g. `135`, `112.5`) are exact. Derived angles from geometry are rounded
/// to the nearest millionth.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Angle(i64);

impl Angle {
    /// A right angle.
    pub const RIGHT: Angle = Angle(90 * MICRO);
    /// A straight angle (180°), i.e. walls continuing in a straight line.
    pub const STRAIGHT: Angle = Angle(180 * MICRO);

    /// From whole degrees.
    pub const fn from_degrees(deg: i64) -> Self {
        Angle(deg * MICRO)
    }

    /// From floating-point degrees (rounded to a millionth of a degree).
    pub fn from_degrees_f64(deg: f64) -> Self {
        Angle((deg * MICRO as f64).round() as i64)
    }

    /// From radians (rounded to a millionth of a degree).
    pub fn from_radians(rad: f64) -> Self {
        Self::from_degrees_f64(rad.to_degrees())
    }

    /// Degrees as `f64`.
    pub fn degrees(self) -> f64 {
        self.0 as f64 / MICRO as f64
    }

    /// Radians as `f64`.
    pub fn radians(self) -> f64 {
        self.degrees().to_radians()
    }

    /// Raw micro-degrees.
    pub const fn micro_degrees(self) -> i64 {
        self.0
    }

    /// Practical display: one decimal place, `≈` when rounded.
    pub fn display(self) -> String {
        let tenths = (self.0 as f64 / (MICRO as f64 / 10.0)).round() as i64;
        let exact = self.0 % (MICRO / 10) == 0;
        let s = format!("{}.{}°", tenths / 10, (tenths % 10).abs());
        let s = s.replace(".0°", "°");
        if exact {
            s
        } else {
            format!("≈ {s}")
        }
    }
}

impl fmt::Debug for Angle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}°", self.degrees())
    }
}

impl fmt::Display for Angle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.display())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_and_display() {
        assert_eq!(Angle::from_degrees(90), Angle::RIGHT);
        assert_eq!(Angle::RIGHT.display(), "90°");
        assert_eq!(Angle::from_degrees_f64(112.5).display(), "112.5°");
        assert_eq!(Angle::from_degrees_f64(91.23).display(), "≈ 91.2°");
        assert!((Angle::RIGHT.radians() - std::f64::consts::FRAC_PI_2).abs() < 1e-12);
    }
}
