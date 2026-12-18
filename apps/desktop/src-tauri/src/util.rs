//! Exact parsing of prices, sizes and dates typed or imported by the user.

/// Largest price accepted for one item, in pence (£100,000).
pub const MAX_PRICE_PENCE: i64 = 10_000_000;
/// Largest dimension accepted, in millimetres (100 m).
pub const MAX_DIMENSION_MM: i64 = 100_000;

/// Parses a price such as `12.99`, `£1,299.00`, `GBP 5` or `12,99` into whole pence.
/// Never rounds: more than two decimal places is an error. Other currencies are rejected.
pub fn parse_money(input: &str) -> Result<i64, String> {
    let mut s = input.trim().to_string();
    if s.is_empty() {
        return Err("Please enter a price.".into());
    }
    if s.contains('$') || s.contains('€') || s.contains('¥') {
        return Err("Only prices in pounds (£) are supported in this version.".into());
    }
    let upper = s.to_uppercase();
    if let Some(rest) = upper.strip_prefix("GBP") {
        s = rest.trim().to_string();
    } else if upper.chars().take(3).all(|c| c.is_ascii_alphabetic()) && upper.chars().count() > 3 {
        let code: String = upper.chars().take(3).collect();
        return Err(format!(
            "Only prices in pounds (£) are supported in this version, not {code}."
        ));
    }
    s = s.trim_start_matches('£').trim().to_string();
    s = s.replace(' ', "");
    let comma = s.matches(',').count();
    if s.contains('.') {
        s = s.replace(',', "");
    } else if comma == 1 {
        let (_, after) = s.split_once(',').unwrap_or(("", ""));
        if (1..=2).contains(&after.len()) {
            s = s.replace(',', ".");
        } else {
            s = s.replace(',', "");
        }
    } else {
        s = s.replace(',', "");
    }
    let (whole, frac) = match s.split_once('.') {
        Some((w, f)) => (w, f),
        None => (s.as_str(), ""),
    };
    let bad = || {
        format!(
            "“{}” is not a valid price. Use a number such as 129.99.",
            input.trim()
        )
    };
    if whole.is_empty() && frac.is_empty() {
        return Err(bad());
    }
    if !whole.chars().all(|c| c.is_ascii_digit()) || !frac.chars().all(|c| c.is_ascii_digit()) {
        return Err(bad());
    }
    if frac.len() > 2 {
        return Err(format!(
            "“{}” has more than two decimal places, so it can't be an exact price in pounds and pence.",
            input.trim()
        ));
    }
    let whole_n: i64 = if whole.is_empty() {
        0
    } else {
        whole.parse().map_err(|_| bad())?
    };
    let frac_n: i64 = match frac.len() {
        0 => 0,
        1 => frac.parse::<i64>().map_err(|_| bad())? * 10,
        _ => frac.parse::<i64>().map_err(|_| bad())?,
    };
    let pence = whole_n
        .checked_mul(100)
        .and_then(|v| v.checked_add(frac_n))
        .ok_or_else(bad)?;
    if pence <= 0 {
        return Err("The price must be more than £0.00.".into());
    }
    if pence > MAX_PRICE_PENCE {
        return Err("That price is too large (the limit is £100,000 per item).".into());
    }
    Ok(pence)
}

/// Formats whole pence as pounds and pence with no currency symbol, e.g. `1299.00`.
pub fn pence_plain(p: i64) -> String {
    format!("{}.{:02}", p / 100, p % 100)
}

/// Parses a size into whole millimetres. `default_unit` is `mm`, `cm` or `m` and is used
/// when the text has no unit. Empty text means "not set" and gives 0. Rounds to the nearest mm.
pub fn parse_dimension_mm(input: &str, default_unit: &str) -> Result<i64, String> {
    let s = input.trim().to_lowercase();
    if s.is_empty() {
        return Ok(0);
    }
    let (num, unit) = if let Some(n) = s.strip_suffix("mm") {
        (n, "mm")
    } else if let Some(n) = s.strip_suffix("cm") {
        (n, "cm")
    } else if let Some(n) = s.strip_suffix('m') {
        (n, "m")
    } else {
        (s.as_str(), default_unit)
    };
    let num = num.trim().replace(',', ".");
    let v: f64 = num
        .parse()
        .map_err(|_| format!("“{}” is not a valid size.", input.trim()))?;
    let factor = match unit {
        "mm" => 1.0,
        "cm" => 10.0,
        "m" => 1000.0,
        other => return Err(format!("Unknown size unit “{other}”.")),
    };
    let mm = (v * factor).round();
    if !mm.is_finite() || mm < 0.0 || mm > MAX_DIMENSION_MM as f64 {
        return Err(format!(
            "“{}” is outside the sizes this app accepts.",
            input.trim()
        ));
    }
    Ok(mm as i64)
}

fn days_in_month(y: i64, m: i64) -> i64 {
    match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if (y % 4 == 0 && y % 100 != 0) || y % 400 == 0 => 29,
        _ => 28,
    }
}

/// Accepts `YYYY-MM-DD` (optionally followed by a time) and `D/M/YYYY`, `D-M-YYYY`, `D.M.YYYY`
/// (UK order). Returns `YYYY-MM-DD`. Empty input gives an empty string.
pub fn normalise_date(input: &str) -> Result<String, String> {
    let s = input.trim();
    if s.is_empty() {
        return Ok(String::new());
    }
    let head = s.split(['T', ' ']).next().unwrap_or(s);
    let parts: Vec<&str> = head.split(['-', '/', '.']).collect();
    let bad = || format!("“{s}” is not a valid date. Use YYYY-MM-DD or DD/MM/YYYY.");
    if parts.len() != 3
        || parts
            .iter()
            .any(|p| p.is_empty() || !p.chars().all(|c| c.is_ascii_digit()))
    {
        return Err(bad());
    }
    let n: Vec<i64> = parts
        .iter()
        .map(|p| p.parse::<i64>().unwrap_or(-1))
        .collect();
    let (y, m, d) = if parts[0].len() == 4 {
        (n[0], n[1], n[2])
    } else if parts[2].len() == 4 {
        (n[2], n[1], n[0])
    } else {
        return Err(bad());
    };
    if !(2000..=2100).contains(&y) || !(1..=12).contains(&m) || d < 1 || d > days_in_month(y, m) {
        return Err(bad());
    }
    Ok(format!("{y:04}-{m:02}-{d:02}"))
}

/// Converts an Excel serial date number to `YYYY-MM-DD`.
pub fn excel_serial_to_iso(serial: f64) -> String {
    let days = serial.floor() as i64 - 25569; // days since 1970-01-01
                                              // Howard Hinnant's civil_from_days.
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    format!("{y:04}-{m:02}-{d:02}")
}

/// Today's date (UTC) as `YYYY-MM-DD`.
pub fn today_iso() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    excel_serial_to_iso((secs / 86_400) as f64 + 25_569.0)
}

/// Days since 1970-01-01 for a `YYYY-MM-DD` date.
pub fn iso_to_days(s: &str) -> Option<i64> {
    let p: Vec<i64> = s.split('-').filter_map(|x| x.parse().ok()).collect();
    if p.len() != 3 {
        return None;
    }
    let (mut y, m, d) = (p[0], p[1], p[2]);
    if !(1..=12).contains(&m) || !(1..=31).contains(&d) {
        return None;
    }
    if m <= 2 {
        y -= 1;
    }
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    Some(era * 146_097 + doe - 719_468)
}

/// A comparable form of a product link: lower-case host without `www.`, path without a trailing
/// slash, no query string or fragment. Empty when the link is empty.
pub fn url_key(url: &str) -> String {
    let u = url.trim().to_lowercase();
    let rest = u
        .strip_prefix("https://")
        .or_else(|| u.strip_prefix("http://"))
        .unwrap_or(&u);
    let rest = rest.split(['?', '#']).next().unwrap_or("");
    let rest = rest.strip_prefix("www.").unwrap_or(rest);
    rest.trim_end_matches('/').to_string()
}

/// Checks a product link: it must be an https address with a host. Nothing is ever fetched.
pub fn check_https_url(url: &str) -> Result<String, String> {
    let u = url.trim();
    if u.is_empty() {
        return Ok(String::new());
    }
    if u.len() > 2000 {
        return Err("That web address is too long.".into());
    }
    let rest = u
        .strip_prefix("https://")
        .ok_or_else(|| "Product links must start with https://".to_string())?;
    let host = rest.split(['/', '?', '#']).next().unwrap_or("");
    let host_only = host.rsplit('@').next().unwrap_or("");
    if host_only.is_empty()
        || !host_only.contains('.')
        || host_only.chars().any(|c| c.is_whitespace() || c == '\\')
        || u.chars().any(|c| c.is_whitespace() || c.is_control())
    {
        return Err("That doesn't look like a valid web address.".into());
    }
    Ok(u.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn money_is_exact() {
        for (s, p) in [
            ("12.99", 1299),
            ("£1,299.00", 129_900),
            ("GBP 5", 500),
            ("12,99", 1299),
            ("0.5", 50),
            (" £7 ", 700),
            ("1,299", 129_900),
            ("1.299,50", 0),
        ] {
            if s == "1.299,50" {
                assert!(parse_money(s).is_err(), "ambiguous");
                continue;
            }
            assert_eq!(parse_money(s).expect(s), p, "{s}");
        }
        assert!(parse_money("12.999").is_err(), "never rounds");
        assert!(parse_money("").is_err());
        assert!(parse_money("abc").is_err());
        assert!(parse_money("0").is_err());
        assert!(parse_money("-5").is_err());
        assert!(parse_money("$5").unwrap_err().contains("pounds"));
        assert!(parse_money("EUR 5").unwrap_err().contains("EUR"));
        assert!(parse_money("999999999").unwrap_err().contains("too large"));
        assert_eq!(pence_plain(129_900), "1299.00");
        assert_eq!(pence_plain(5), "0.05");
    }

    #[test]
    fn dimensions_convert_units() {
        assert_eq!(parse_dimension_mm("600", "mm").expect("a"), 600);
        assert_eq!(parse_dimension_mm("60", "cm").expect("b"), 600);
        assert_eq!(parse_dimension_mm("0.6", "m").expect("c"), 600);
        assert_eq!(parse_dimension_mm("600mm", "m").expect("d"), 600);
        assert_eq!(parse_dimension_mm("2.4 m", "mm").expect("e"), 2400);
        assert_eq!(parse_dimension_mm("59,5cm", "mm").expect("f"), 595);
        assert_eq!(parse_dimension_mm("  ", "mm").expect("g"), 0);
        assert!(parse_dimension_mm("wide", "mm").is_err());
        assert!(parse_dimension_mm("-3", "mm").is_err());
        assert!(parse_dimension_mm("999999", "mm").is_err());
    }

    #[test]
    fn dates_are_validated() {
        assert_eq!(normalise_date("2026-12-01").expect("a"), "2026-12-01");
        assert_eq!(normalise_date("1/12/2026").expect("b"), "2026-12-01");
        assert_eq!(normalise_date("01-12-2026").expect("c"), "2026-12-01");
        assert_eq!(
            normalise_date("2026-12-01T10:00:00").expect("d"),
            "2026-12-01"
        );
        assert_eq!(normalise_date("").expect("e"), "");
        assert!(normalise_date("2026-02-30").is_err());
        assert!(normalise_date("31/04/2026").is_err());
        assert!(normalise_date("yesterday").is_err());
        assert_eq!(normalise_date("29/02/2028").expect("leap"), "2028-02-29");
        assert!(normalise_date("29/02/2027").is_err());
    }

    #[test]
    fn excel_dates_convert() {
        assert_eq!(excel_serial_to_iso(46_000.0), "2025-12-09");
        assert_eq!(excel_serial_to_iso(25_569.0), "1970-01-01");
        assert_eq!(excel_serial_to_iso(45_292.5), "2024-01-01");
    }

    #[test]
    fn day_numbers_and_link_keys() {
        assert_eq!(iso_to_days("1970-01-01"), Some(0));
        assert_eq!(iso_to_days("2000-03-01"), Some(11_017));
        assert_eq!(
            iso_to_days("2026-12-10").map(|d| d - iso_to_days("2026-12-01").unwrap_or(0)),
            Some(9)
        );
        assert_eq!(iso_to_days("nope"), None);
        assert!(iso_to_days(&today_iso()).unwrap_or(0) > 20_000);
        assert_eq!(
            url_key("https://www.Example.co.uk/p/Thing/?a=1#x"),
            "example.co.uk/p/thing"
        );
        assert_eq!(
            url_key("http://example.co.uk/p/thing"),
            "example.co.uk/p/thing"
        );
        assert_eq!(url_key(""), "");
    }

    #[test]
    fn only_https_links_pass() {
        assert_eq!(
            check_https_url("https://www.example.co.uk/p/123?a=1").expect("ok"),
            "https://www.example.co.uk/p/123?a=1"
        );
        assert_eq!(check_https_url("").expect("empty"), "");
        for bad in [
            "http://example.com",
            "javascript:alert(1)",
            "file:///C:/x",
            "https://",
            "https://localhost/x",
            "https://exa mple.com",
            "ftp://a.com",
            "example.com",
        ] {
            assert!(check_https_url(bad).is_err(), "{bad}");
        }
    }
}
