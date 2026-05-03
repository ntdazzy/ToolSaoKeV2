/// Parse VND amount: bỏ phẩy, ngoặc → âm, NaN → 0.
/// Port của utils.py:115-132 (parse_vnd_int).
pub fn parse_vnd_int(value: &str) -> i64 {
    let s = value.trim();
    if s.is_empty() {
        return 0;
    }
    let mut buf: String = s
        .chars()
        .filter(|c| !matches!(c, ',' | ' ' | '\u{00A0}' | '+'))
        .collect();
    let negative = buf.starts_with('(') && buf.ends_with(')');
    if negative {
        buf.remove(0);
        buf.pop();
    }
    let parsed: f64 = buf.parse().unwrap_or(0.0);
    if !parsed.is_finite() {
        return 0;
    }
    let magnitude = parsed.round() as i64;
    if negative {
        -magnitude
    } else {
        magnitude
    }
}

/// Convert serde_json::Value or excel cell into i64 amount.
pub fn parse_vnd_int_any<S: AsRef<str>>(value: S) -> i64 {
    parse_vnd_int(value.as_ref())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_basic() {
        assert_eq!(parse_vnd_int("1,234,567"), 1_234_567);
        assert_eq!(parse_vnd_int("(2,083,562)"), -2_083_562);
        assert_eq!(parse_vnd_int(""), 0);
        assert_eq!(parse_vnd_int("1400000.0"), 1_400_000);
        assert_eq!(parse_vnd_int(" 1 234 "), 1234);
    }

    #[test]
    fn parse_garbage_returns_zero() {
        assert_eq!(parse_vnd_int("abc"), 0);
        assert_eq!(parse_vnd_int("--"), 0);
    }

    #[test]
    fn parse_negative_sign() {
        assert_eq!(parse_vnd_int("-1234"), -1234);
    }
}
