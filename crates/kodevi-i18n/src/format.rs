//! Turkish number, date, size and duration formats.
//!
//! Turkish uses a dot to group thousands and a comma for decimals
//! (`1.234,56`), and writes dates as day.month.year (`09.12.2026`).

/// Formats a whole number with dots between thousands: `1234567` → `1.234.567`.
pub fn integer(value: i64) -> String {
    let digits = value.unsigned_abs().to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3 + 1);
    if value < 0 {
        out.push('-');
    }
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push('.');
        }
        out.push(c);
    }
    out
}

/// Formats a decimal number with a fixed number of decimals:
/// `decimal(1234.56, 2)` → `1.234,56`.
pub fn decimal(value: f64, decimals: usize) -> String {
    if !value.is_finite() {
        return if value.is_nan() {
            "tanımsız".to_string()
        } else if value > 0.0 {
            "sonsuz".to_string()
        } else {
            "-sonsuz".to_string()
        };
    }
    let text = format!("{:.*}", decimals, value.abs());
    let (whole, fraction) = text.split_once('.').unwrap_or((&text, ""));
    // The whole part fits in i64 for every value a student would see; for
    // larger values we keep Rust's digits instead of panicking.
    let mut out = match whole.parse::<i64>() {
        Ok(n) => integer(n),
        Err(_) => whole.to_string(),
    };
    // Keep the sign for negative values, but not for "-0,00".
    let rounds_to_zero = whole.bytes().chain(fraction.bytes()).all(|b| b == b'0');
    if value < 0.0 && !rounds_to_zero {
        out.insert(0, '-');
    }
    if !fraction.is_empty() {
        out.push(',');
        out.push_str(fraction);
    }
    out
}

/// Formats a calendar date as `GG.AA.YYYY`, for example `09.12.2026`.
pub fn date(year: i32, month: u32, day: u32) -> String {
    format!("{day:02}.{month:02}.{year:04}")
}

/// Formats a file size: `1_258_291` bytes → `1,2 MB`.
///
/// Uses powers of 1024 and the unit names Windows shows in Turkish.
pub fn file_size(bytes: u64) -> String {
    const UNITS: [&str; 4] = ["KB", "MB", "GB", "TB"];
    if bytes < 1024 {
        return format!("{} bayt", integer(bytes as i64));
    }
    let mut size = bytes as f64 / 1024.0;
    let mut unit = 0;
    while size >= 1024.0 && unit < UNITS.len() - 1 {
        size /= 1024.0;
        unit += 1;
    }
    // One decimal below 10 ("1,2 MB"), none above ("120 MB"), as people read it.
    let decimals = if size < 10.0 { 1 } else { 0 };
    format!("{} {}", decimal(size, decimals), UNITS[unit])
}

/// Formats a run time in seconds: `0.42` → `0,42 sn`, `75.0` → `1 dk 15 sn`.
pub fn duration_seconds(seconds: f64) -> String {
    if seconds < 60.0 {
        return format!("{} sn", decimal(seconds, 2));
    }
    let total = seconds.round() as u64;
    let (minutes, secs) = (total / 60, total % 60);
    if minutes < 60 {
        return format!("{minutes} dk {secs} sn");
    }
    format!("{} sa {} dk", minutes / 60, minutes % 60)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn groups_thousands_with_dots() {
        assert_eq!(integer(0), "0");
        assert_eq!(integer(999), "999");
        assert_eq!(integer(1000), "1.000");
        assert_eq!(integer(1_234_567), "1.234.567");
        assert_eq!(integer(-1_234), "-1.234");
        assert_eq!(integer(i64::MIN), "-9.223.372.036.854.775.808");
    }

    #[test]
    fn uses_comma_for_decimals() {
        assert_eq!(decimal(1234.56, 2), "1.234,56");
        assert_eq!(decimal(0.5, 1), "0,5");
        assert_eq!(decimal(-2.25, 1), "-2,2");
        assert_eq!(decimal(-0.001, 2), "0,00");
        assert_eq!(decimal(3.0, 0), "3");
        assert_eq!(decimal(f64::INFINITY, 2), "sonsuz");
    }

    #[test]
    fn writes_day_month_year() {
        assert_eq!(date(2026, 12, 9), "09.12.2026");
    }

    #[test]
    fn readable_file_sizes() {
        assert_eq!(file_size(0), "0 bayt");
        assert_eq!(file_size(1023), "1.023 bayt");
        assert_eq!(file_size(1024), "1,0 KB");
        assert_eq!(file_size(1_258_291), "1,2 MB");
        assert_eq!(file_size(125_829_120), "120 MB");
    }

    #[test]
    fn readable_durations() {
        assert_eq!(duration_seconds(0.42), "0,42 sn");
        assert_eq!(duration_seconds(75.0), "1 dk 15 sn");
        assert_eq!(duration_seconds(3_700.0), "1 sa 1 dk");
    }
}
