use chrono::{NaiveDate, NaiveDateTime};

const DATE_FORMATS: &[&str] = &["%Y-%m-%d", "%d/%m/%Y", "%Y/%m/%d"];
const DATETIME_FORMATS: &[&str] = &[
    "%Y-%m-%d %H:%M:%S",
    "%Y-%m-%d %H:%M",
    "%d/%m/%Y %H:%M:%S",
    "%d/%m/%Y %H:%M",
];

/// Port utils.py:82-95 (parse_date).
pub fn parse_date(value: &str) -> Option<NaiveDate> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return None;
    }
    // Lấy 10 ký tự đầu (cho trường hợp datetime → date).
    let head: String = trimmed.chars().take(10).collect();
    for fmt in DATE_FORMATS {
        if let Ok(d) = NaiveDate::parse_from_str(&head, fmt) {
            return Some(d);
        }
    }
    // Thử full string với datetime format → date.
    for fmt in DATETIME_FORMATS {
        if let Ok(dt) = NaiveDateTime::parse_from_str(trimmed, fmt) {
            return Some(dt.date());
        }
    }
    None
}

pub fn parse_datetime(value: &str) -> Option<NaiveDateTime> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return None;
    }
    for fmt in DATETIME_FORMATS {
        if let Ok(dt) = NaiveDateTime::parse_from_str(trimmed, fmt) {
            return Some(dt);
        }
    }
    if let Some(d) = parse_date(trimmed) {
        return Some(d.and_hms_opt(0, 0, 0).unwrap());
    }
    None
}

/// Convert calamine ExcelDateTime serial → NaiveDate.
pub fn excel_serial_to_date(serial: f64) -> Option<NaiveDate> {
    // Excel serial date: 1 = 1900-01-01 (with leap-year bug).
    // calamine 0.26 has built-in conversion, but as fallback:
    let base = NaiveDate::from_ymd_opt(1899, 12, 30)?;
    let days = serial.trunc() as i64;
    base.checked_add_signed(chrono::Duration::days(days))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_iso() {
        assert_eq!(parse_date("2026-03-27"), NaiveDate::from_ymd_opt(2026, 3, 27));
    }

    #[test]
    fn parse_dmy() {
        assert_eq!(parse_date("27/03/2026"), NaiveDate::from_ymd_opt(2026, 3, 27));
    }

    #[test]
    fn parse_invalid_returns_none() {
        assert!(parse_date("not-a-date").is_none());
        assert!(parse_date("").is_none());
    }

    #[test]
    fn parse_datetime_full() {
        let dt = parse_datetime("2026-03-27 14:30:00");
        assert!(dt.is_some());
    }
}
