//! Exact parsing of user-entered lengths in mm, cm or m.

use crate::{Length, Unit, THOUSANDTHS_PER_MM};
use std::fmt;

/// Why a length could not be parsed. Messages are written for end users.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ParseLengthError {
    /// Nothing was entered.
    Empty,
    /// The text is not a number with an optional unit.
    NotANumber(String),
    /// The unit is not mm, cm or m.
    UnknownUnit(String),
    /// Negative values are not allowed for this field.
    Negative,
    /// More precision than a thousandth of a millimetre.
    TooPrecise,
    /// The value is unrealistically large.
    TooLarge,
}

impl fmt::Display for ParseLengthError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseLengthError::Empty => write!(f, "Please enter a measurement."),
            ParseLengthError::NotANumber(s) => {
                write!(
                    f,
                    "\"{s}\" isn't a measurement. Try something like 2450, 245 cm or 2.45 m."
                )
            }
            ParseLengthError::UnknownUnit(u) => {
                write!(f, "\"{u}\" isn't a supported unit. Use mm, cm or m.")
            }
            ParseLengthError::Negative => write!(f, "The measurement can't be negative."),
            ParseLengthError::TooPrecise => {
                write!(f, "That's more precise than a thousandth of a millimetre.")
            }
            ParseLengthError::TooLarge => write!(f, "That measurement is too large."),
        }
    }
}

impl std::error::Error for ParseLengthError {}

/// Largest accepted length: 1 km (far beyond any room; guards overflow).
const MAX_THOUSANDTHS: i64 = 1_000_000 * THOUSANDTHS_PER_MM;

/// Parses a non-negative length such as `"2450"`, `"245cm"`, `"245 cm"`,
/// `"2.45m"`, `"2,450 mm"` (thousands separator) or `"2.45 M"`.
///
/// A bare number is interpreted in `default_unit` (the user's chosen unit).
/// Parsing is exact decimal arithmetic: no floating point is involved.
///
/// ```
/// use h3d_units::{parse_length, Length, Unit};
/// assert_eq!(parse_length("2.45 m", Unit::Mm).unwrap(), Length::from_mm(2450));
/// assert_eq!(parse_length("245", Unit::Cm).unwrap(), Length::from_mm(2450));
/// ```
pub fn parse_length(input: &str, default_unit: Unit) -> Result<Length, ParseLengthError> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Err(ParseLengthError::Empty);
    }
    // Split numeric part from unit suffix.
    let split_at = trimmed
        .char_indices()
        .find(|(_, c)| c.is_alphabetic())
        .map(|(i, _)| i)
        .unwrap_or(trimmed.len());
    let (num_part, unit_part) = trimmed.split_at(split_at);
    let num_part = num_part.trim();
    let unit_part = unit_part.trim();

    let unit = match unit_part.to_ascii_lowercase().as_str() {
        "" => default_unit,
        "mm" | "millimetre" | "millimetres" | "millimeter" | "millimeters" => Unit::Mm,
        "cm" | "centimetre" | "centimetres" | "centimeter" | "centimeters" => Unit::Cm,
        "m" | "metre" | "metres" | "meter" | "meters" => Unit::M,
        other => return Err(ParseLengthError::UnknownUnit(other.to_string())),
    };

    if num_part.is_empty() {
        return Err(ParseLengthError::NotANumber(trimmed.to_string()));
    }
    let (negative, digits) = match num_part.strip_prefix('-') {
        Some(rest) => (true, rest.trim_start()),
        None => (false, num_part.strip_prefix('+').unwrap_or(num_part)),
    };
    if negative {
        return Err(ParseLengthError::Negative);
    }
    // Remove thousands separators (commas or thin spaces) only in the integer part.
    let (int_str, frac_str) = match digits.split_once('.') {
        Some((i, f)) => (i, f),
        None => (digits, ""),
    };
    let int_clean: String = int_str
        .chars()
        .filter(|c| *c != ',' && *c != '\u{2009}' && *c != '_')
        .collect();
    let valid_int = !int_clean.is_empty() || !frac_str.is_empty();
    if !valid_int
        || !int_clean.chars().all(|c| c.is_ascii_digit())
        || !frac_str.chars().all(|c| c.is_ascii_digit())
        || (int_clean.is_empty() && frac_str.is_empty())
    {
        return Err(ParseLengthError::NotANumber(trimmed.to_string()));
    }

    let per_unit = unit.thousandths_per_unit(); // power of ten
    let unit_decimals = per_unit.ilog10() as usize; // 3, 4 or 6
    if frac_str.trim_end_matches('0').len() > unit_decimals {
        return Err(ParseLengthError::TooPrecise);
    }

    let int_val: i64 = if int_clean.is_empty() {
        0
    } else {
        if int_clean.len() > 12 {
            return Err(ParseLengthError::TooLarge);
        }
        int_clean
            .parse::<i64>()
            .map_err(|_| ParseLengthError::NotANumber(trimmed.to_string()))?
    };
    let frac_trimmed = frac_str.trim_end_matches('0');
    let mut frac_val: i64 = 0;
    if !frac_trimmed.is_empty() {
        frac_val = frac_trimmed
            .parse::<i64>()
            .map_err(|_| ParseLengthError::NotANumber(trimmed.to_string()))?;
        // scale to thousandths: per_unit / 10^len
        let scale = per_unit / 10_i64.pow(frac_trimmed.len() as u32);
        frac_val *= scale;
    }
    let total = int_val
        .checked_mul(per_unit)
        .and_then(|v| v.checked_add(frac_val))
        .ok_or(ParseLengthError::TooLarge)?;
    if total > MAX_THOUSANDTHS {
        return Err(ParseLengthError::TooLarge);
    }
    Ok(Length::from_thousandths(total))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mm(v: i64) -> Length {
        Length::from_mm(v)
    }

    #[test]
    fn accepts_all_supported_forms() {
        let cases = [
            ("2450", Unit::Mm, mm(2450)),
            ("2450mm", Unit::M, mm(2450)),
            ("2450 mm", Unit::Cm, mm(2450)),
            ("245cm", Unit::Mm, mm(2450)),
            ("245 cm", Unit::Mm, mm(2450)),
            ("245.5 cm", Unit::Mm, mm(2455)),
            ("2.45m", Unit::Mm, mm(2450)),
            ("2.45 m", Unit::Mm, mm(2450)),
            ("2.45 M", Unit::Mm, mm(2450)),
            ("2.45 metres", Unit::Mm, mm(2450)),
            ("2,450 mm", Unit::Mm, mm(2450)),
            ("  3600  ", Unit::Mm, mm(3600)),
            ("245", Unit::Cm, mm(2450)),
            ("2.45", Unit::M, mm(2450)),
            (".5 m", Unit::Mm, mm(500)),
            ("0", Unit::Mm, mm(0)),
            ("2.400", Unit::M, mm(2400)),
            ("12.5", Unit::Mm, Length::from_thousandths(12_500)),
            ("1.2345 m", Unit::Mm, Length::from_thousandths(1_234_500)),
        ];
        for (input, unit, expected) in cases {
            assert_eq!(parse_length(input, unit), Ok(expected), "input {input:?}");
        }
    }

    #[test]
    fn rejects_bad_input_with_reasons() {
        assert_eq!(parse_length("", Unit::Mm), Err(ParseLengthError::Empty));
        assert_eq!(parse_length("   ", Unit::Mm), Err(ParseLengthError::Empty));
        assert!(matches!(
            parse_length("abc", Unit::Mm),
            Err(ParseLengthError::UnknownUnit(_))
        ));
        assert!(matches!(
            parse_length("12ft", Unit::Mm),
            Err(ParseLengthError::UnknownUnit(_))
        ));
        assert!(matches!(
            parse_length("1.2.3", Unit::Mm),
            Err(ParseLengthError::NotANumber(_))
        ));
        assert_eq!(
            parse_length("-5", Unit::Mm),
            Err(ParseLengthError::Negative)
        );
        assert_eq!(
            parse_length("1.0001 mm", Unit::Mm),
            Err(ParseLengthError::TooPrecise)
        );
        assert_eq!(
            parse_length("99999999999999", Unit::Mm),
            Err(ParseLengthError::TooLarge)
        );
        assert!(matches!(
            parse_length("m", Unit::Mm),
            Err(ParseLengthError::NotANumber(_))
        ));
        assert!(matches!(
            parse_length(".", Unit::Mm),
            Err(ParseLengthError::NotANumber(_))
        ));
    }

    #[test]
    fn error_messages_are_plain_english() {
        let msg = parse_length("12ft", Unit::Mm).unwrap_err().to_string();
        assert!(msg.contains("mm, cm or m"), "{msg}");
    }

    #[test]
    fn round_trip_practical_display() {
        for v in [0, 1, 9, 10, 99, 100, 2450, 3600, 12_345] {
            for unit in [Unit::Mm, Unit::Cm, Unit::M] {
                let shown = crate::format_length(mm(v), unit).text;
                assert_eq!(parse_length(&shown, Unit::Mm), Ok(mm(v)), "{shown}");
            }
        }
    }
}
