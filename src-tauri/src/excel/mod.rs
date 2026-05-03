pub mod bank;
pub mod detect;
pub mod system;

pub use bank::load_bank_transactions;
pub use detect::detect_excel_file_kind;
pub use system::load_system_transactions;

use calamine::{Data, Range};
use chrono::{NaiveDate, NaiveDateTime};

/// Convert calamine Data → display string (handles dates, numbers, errors).
pub(crate) fn cell_to_text(value: &Data) -> String {
    match value {
        Data::Empty => String::new(),
        Data::String(s) => s.clone(),
        Data::Int(i) => i.to_string(),
        Data::Float(f) => {
            if f.fract() == 0.0 && f.is_finite() {
                format!("{}", *f as i64)
            } else {
                format!("{}", f)
            }
        }
        Data::Bool(b) => b.to_string(),
        Data::DateTime(dt) => format_excel_datetime(dt.as_f64()),
        Data::DateTimeIso(s) => s.clone(),
        Data::DurationIso(s) => s.clone(),
        Data::Error(e) => format!("#ERR:{:?}", e),
    }
}

pub(crate) fn cell_as_str(value: &Data) -> String {
    cell_to_text(value).trim().to_string()
}

pub(crate) fn cell_to_date(value: &Data) -> Option<NaiveDate> {
    match value {
        Data::DateTime(dt) => excel_serial_to_naive(dt.as_f64()).map(|x| x.date()),
        Data::DateTimeIso(s) => crate::normalize::parse_date(s),
        Data::String(s) => crate::normalize::parse_date(s),
        Data::Float(f) => excel_serial_to_naive(*f).map(|x| x.date()),
        _ => None,
    }
}

pub(crate) fn cell_to_datetime(value: &Data) -> Option<NaiveDateTime> {
    match value {
        Data::DateTime(dt) => excel_serial_to_naive(dt.as_f64()),
        Data::DateTimeIso(s) => crate::normalize::parse_datetime(s),
        Data::String(s) => crate::normalize::parse_datetime(s),
        Data::Float(f) => excel_serial_to_naive(*f),
        _ => None,
    }
}

pub(crate) fn cell_to_amount(value: &Data) -> i64 {
    match value {
        Data::Empty => 0,
        Data::Int(i) => *i,
        Data::Float(f) => {
            if !f.is_finite() {
                0
            } else {
                f.round() as i64
            }
        }
        Data::String(s) => crate::normalize::parse_vnd_int(s),
        _ => crate::normalize::parse_vnd_int(&cell_to_text(value)),
    }
}

fn excel_serial_to_naive(serial: f64) -> Option<NaiveDateTime> {
    // Excel epoch with leap-year bug: serial 60 is fictional 1900-02-29.
    // We use 1899-12-30 as base so serial 1 = 1900-01-01, serial 60 = 1900-02-28.
    let base = NaiveDate::from_ymd_opt(1899, 12, 30)?;
    let days = serial.trunc() as i64;
    let frac = serial - serial.trunc();
    let date = base.checked_add_signed(chrono::Duration::days(days))?;
    let secs = (frac * 86_400.0).round() as i64;
    let dt = date.and_hms_opt(0, 0, 0)?
        .checked_add_signed(chrono::Duration::seconds(secs))?;
    Some(dt)
}

fn format_excel_datetime(serial: f64) -> String {
    if let Some(dt) = excel_serial_to_naive(serial) {
        if dt.time() == chrono::NaiveTime::from_hms_opt(0, 0, 0).unwrap() {
            dt.format("%Y-%m-%d").to_string()
        } else {
            dt.format("%Y-%m-%d %H:%M:%S").to_string()
        }
    } else {
        format!("{}", serial)
    }
}

#[allow(dead_code)]
pub(crate) fn range_rows(range: &Range<Data>) -> Vec<Vec<Data>> {
    range.rows().map(|r| r.to_vec()).collect()
}
