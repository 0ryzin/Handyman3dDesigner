//! Units for Handyman 3D Designer.
//!
//! * The canonical unit is the **millimetre**.
//! * [`Length`] stores millimetres as a fixed-point integer with three decimal
//!   places (thousandths of a millimetre) so that typed values such as `2.45 m`
//!   are stored *exactly* and long chains of calculations do not drift.
//!   This is storage exactness only; it is **not** a claim of measuring accuracy.
//! * Users enter and read lengths in millimetres, centimetres or metres
//!   ([`Unit`]). Display uses *practical* precision: whole millimetres,
//!   0.1 cm or 0.001 m ([`format_length`]).
//! * Measurement checks use practical tolerances ([`Tolerance`]), never raw
//!   floating-point equality.

use std::fmt;

mod angle;
mod parse;
mod tolerance;

pub use angle::Angle;
pub use parse::{parse_length, ParseLengthError};
pub use tolerance::{MeasureMethod, Tolerance};

/// Number of stored units per millimetre (fixed-point scale).
pub const THOUSANDTHS_PER_MM: i64 = 1000;

/// A length in millimetres, stored as an integer number of thousandths of a
/// millimetre.
///
/// Lengths may be negative where they represent signed offsets; user-entered
/// room dimensions are validated as positive by the parsing and authoring layers.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Length(i64);

impl Length {
    /// Zero length.
    pub const ZERO: Length = Length(0);

    /// Creates a length from a whole number of millimetres.
    pub const fn from_mm(mm: i64) -> Self {
        Length(mm * THOUSANDTHS_PER_MM)
    }

    /// Creates a length from thousandths of a millimetre (the storage unit).
    pub const fn from_thousandths(t: i64) -> Self {
        Length(t)
    }

    /// Creates a length from a floating-point millimetre value, rounding to the
    /// nearest thousandth of a millimetre. Used for *derived* values computed by
    /// geometry; user input is parsed exactly by [`parse_length`].
    pub fn from_mm_f64(mm: f64) -> Self {
        Length((mm * THOUSANDTHS_PER_MM as f64).round() as i64)
    }

    /// The raw stored value in thousandths of a millimetre.
    pub const fn thousandths(self) -> i64 {
        self.0
    }

    /// The value in millimetres as `f64`, for geometry computation.
    pub fn mm_f64(self) -> f64 {
        self.0 as f64 / THOUSANDTHS_PER_MM as f64
    }

    /// The value rounded to the nearest whole millimetre (half away from zero).
    pub fn round_mm(self) -> i64 {
        div_round_half_away(self.0, THOUSANDTHS_PER_MM)
    }

    /// True if the value is a whole number of millimetres.
    pub const fn is_whole_mm(self) -> bool {
        self.0 % THOUSANDTHS_PER_MM == 0
    }

    /// Absolute value.
    pub const fn abs(self) -> Self {
        Length(self.0.abs())
    }

    /// True if strictly greater than zero.
    pub const fn is_positive(self) -> bool {
        self.0 > 0
    }
}

impl std::ops::Add for Length {
    type Output = Length;
    fn add(self, rhs: Length) -> Length {
        Length(self.0 + rhs.0)
    }
}

impl std::ops::Sub for Length {
    type Output = Length;
    fn sub(self, rhs: Length) -> Length {
        Length(self.0 - rhs.0)
    }
}

impl std::ops::Neg for Length {
    type Output = Length;
    fn neg(self) -> Length {
        Length(-self.0)
    }
}

impl std::ops::Mul<i64> for Length {
    type Output = Length;
    fn mul(self, rhs: i64) -> Length {
        Length(self.0 * rhs)
    }
}

impl std::iter::Sum for Length {
    fn sum<I: Iterator<Item = Length>>(iter: I) -> Length {
        iter.fold(Length::ZERO, |a, b| a + b)
    }
}

impl fmt::Debug for Length {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", format_exact_mm(*self))
    }
}

impl fmt::Display for Length {
    /// Practical display in millimetres (whole mm, `≈` when rounded).
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&format_length(*self, Unit::Mm).text)
    }
}

/// Display and input units supported by the application: millimetres,
/// centimetres and metres.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum Unit {
    /// Millimetres (default).
    #[default]
    Mm,
    /// Centimetres.
    Cm,
    /// Metres.
    M,
}

impl Unit {
    /// Unit suffix as shown to users.
    pub const fn suffix(self) -> &'static str {
        match self {
            Unit::Mm => "mm",
            Unit::Cm => "cm",
            Unit::M => "m",
        }
    }

    /// Stored thousandths-of-a-millimetre per one of this unit.
    pub const fn thousandths_per_unit(self) -> i64 {
        match self {
            Unit::Mm => 1_000,
            Unit::Cm => 10_000,
            Unit::M => 1_000_000,
        }
    }

    /// Decimal places shown for practical precision (1 mm in every unit).
    pub const fn practical_decimals(self) -> u32 {
        match self {
            Unit::Mm => 0,
            Unit::Cm => 1,
            Unit::M => 3,
        }
    }
}

/// A formatted length for display.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DisplayLength {
    /// Text including unit and a leading `≈` when the value was rounded.
    pub text: String,
    /// True if the stored value is not exactly representable at practical
    /// precision (for example a derived diagonal of 566.274 mm).
    pub approximate: bool,
}

/// Formats a length at **practical precision** (the nearest millimetre) in the
/// given unit. Values that are not whole millimetres are prefixed with `≈`.
///
/// ```
/// use h3d_units::{format_length, Length, Unit};
/// assert_eq!(format_length(Length::from_mm(2450), Unit::M).text, "2.450 m");
/// assert_eq!(format_length(Length::from_mm(2450), Unit::Cm).text, "245.0 cm");
/// assert_eq!(format_length(Length::from_thousandths(566_274), Unit::Mm).text, "≈ 566 mm");
/// ```
pub fn format_length(len: Length, unit: Unit) -> DisplayLength {
    let whole_mm = len.round_mm();
    let approximate = !len.is_whole_mm();
    let decimals = unit.practical_decimals();
    let mm_per_unit = unit.thousandths_per_unit() / THOUSANDTHS_PER_MM; // 1, 10, 1000
    let negative = whole_mm < 0;
    let abs = whole_mm.unsigned_abs() as i64;
    let int_part = abs / mm_per_unit;
    let frac_part = abs % mm_per_unit;
    let mut number = if decimals == 0 {
        format!("{int_part}")
    } else {
        format!(
            "{int_part}.{:0width$}",
            frac_part,
            width = decimals as usize
        )
    };
    if negative {
        number.insert(0, '-');
    }
    let text = if approximate {
        format!("≈ {number} {}", unit.suffix())
    } else {
        format!("{number} {}", unit.suffix())
    };
    DisplayLength { text, approximate }
}

/// Exact representation in millimetres with up to three decimals, trailing
/// zeros removed (for debugging, logs and file formats, not for users).
pub fn format_exact_mm(len: Length) -> String {
    let v = len.thousandths();
    let sign = if v < 0 { "-" } else { "" };
    let a = v.unsigned_abs();
    let int = a / 1000;
    let frac = a % 1000;
    if frac == 0 {
        format!("{sign}{int}mm")
    } else {
        let s = format!("{frac:03}");
        format!("{sign}{int}.{}mm", s.trim_end_matches('0'))
    }
}

/// Integer division rounding half away from zero.
fn div_round_half_away(n: i64, d: i64) -> i64 {
    debug_assert!(d > 0);
    let q = n / d;
    let r = n % d;
    if 2 * r.abs() >= d {
        q + n.signum()
    } else {
        q
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_storage() {
        assert_eq!(Length::from_mm(2450).thousandths(), 2_450_000);
        assert_eq!(Length::from_mm_f64(566.2741).thousandths(), 566_274);
        assert_eq!(Length::from_mm(3) + Length::from_mm(4), Length::from_mm(7));
    }

    #[test]
    fn rounding_half_away_from_zero() {
        assert_eq!(Length::from_thousandths(1_500).round_mm(), 2);
        assert_eq!(Length::from_thousandths(1_499).round_mm(), 1);
        assert_eq!(Length::from_thousandths(-1_500).round_mm(), -2);
    }

    #[test]
    fn practical_formatting() {
        let l = Length::from_mm(2450);
        assert_eq!(format_length(l, Unit::Mm).text, "2450 mm");
        assert_eq!(format_length(l, Unit::Cm).text, "245.0 cm");
        assert_eq!(format_length(l, Unit::M).text, "2.450 m");
        assert!(!format_length(l, Unit::M).approximate);
        let d = Length::from_thousandths(4_326_661);
        let f = format_length(d, Unit::Mm);
        assert_eq!(f.text, "≈ 4327 mm");
        assert!(f.approximate);
        assert_eq!(format_length(Length::from_mm(5), Unit::M).text, "0.005 m");
        assert_eq!(
            format_length(Length::from_mm(-12), Unit::Cm).text,
            "-1.2 cm"
        );
    }

    #[test]
    fn exact_debug_format() {
        assert_eq!(
            format_exact_mm(Length::from_thousandths(566_270)),
            "566.27mm"
        );
        assert_eq!(format_exact_mm(Length::from_mm(10)), "10mm");
    }
}
