//! Practical measurement tolerances.
//!
//! Tolerances express how accurately a measurement can realistically be taken
//! on site. They are used to judge whether a reference measurement agrees with
//! the room, and whether redundant driving measurements are consistent.

use crate::{Angle, Length};

/// How a measurement was taken (affects its expected accuracy).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum MeasureMethod {
    /// Tape measure (default).
    #[default]
    Tape,
    /// Laser distance measure.
    Laser,
    /// Value from a template, drawing or manufacturer data (no site error).
    Nominal,
}

/// Practical tolerance policy.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tolerance {
    /// Allowed difference for lengths up to `long_threshold`.
    pub length_short: Length,
    /// Allowed difference for lengths above `long_threshold`.
    pub length_long: Length,
    /// Threshold between short and long lengths.
    pub long_threshold: Length,
    /// Allowed difference for angles.
    pub angle: Angle,
}

impl Default for Tolerance {
    /// ±3 mm up to 5 m, ±5 mm above, ±0.5° for angles (tape measure).
    fn default() -> Self {
        Tolerance {
            length_short: Length::from_mm(3),
            length_long: Length::from_mm(5),
            long_threshold: Length::from_mm(5000),
            angle: Angle::from_degrees_f64(0.5),
        }
    }
}

impl Tolerance {
    /// Tolerance policy for a measuring method.
    pub fn for_method(method: MeasureMethod) -> Self {
        match method {
            MeasureMethod::Tape => Tolerance::default(),
            MeasureMethod::Laser => Tolerance {
                length_short: Length::from_mm(2),
                length_long: Length::from_mm(3),
                ..Tolerance::default()
            },
            MeasureMethod::Nominal => Tolerance {
                length_short: Length::from_mm(1),
                length_long: Length::from_mm(1),
                angle: Angle::from_degrees_f64(0.05),
                ..Tolerance::default()
            },
        }
    }

    /// Allowed difference for a length of the given magnitude.
    pub fn for_length(&self, value: Length) -> Length {
        if value.abs() > self.long_threshold {
            self.length_long
        } else {
            self.length_short
        }
    }

    /// True if two lengths agree within tolerance.
    pub fn lengths_agree(&self, measured: Length, model: Length) -> bool {
        (measured - model).abs() <= self.for_length(measured)
    }

    /// True if two angles agree within tolerance.
    pub fn angles_agree(&self, measured: Angle, model: Angle) -> bool {
        (measured.micro_degrees() - model.micro_degrees()).abs() <= self.angle.micro_degrees()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_policy() {
        let t = Tolerance::default();
        assert!(t.lengths_agree(Length::from_mm(4327), Length::from_mm(4325)));
        assert!(!t.lengths_agree(Length::from_mm(4330), Length::from_mm(4325)));
        assert!(t.lengths_agree(Length::from_mm(6005), Length::from_mm(6000)));
        assert!(!t.lengths_agree(Length::from_mm(6006), Length::from_mm(6000)));
        assert!(t.angles_agree(Angle::from_degrees_f64(90.4), Angle::RIGHT));
        assert!(!t.angles_agree(Angle::from_degrees_f64(90.6), Angle::RIGHT));
    }
}
