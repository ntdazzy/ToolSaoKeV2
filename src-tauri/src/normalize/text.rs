use ahash::AHashSet;
use once_cell::sync::Lazy;
use regex::Regex;
use unicode_normalization::UnicodeNormalization;

// Whitespace collapse.
static MULTI_SPACE: Lazy<Regex> = Lazy::new(|| Regex::new(r"\s+").unwrap());
// Slash/underscore/pipe separators → space.
static SEPARATOR: Lazy<Regex> = Lazy::new(|| Regex::new(r"[_/|]+").unwrap());

// Tax keywords (port từ utils.py:19-27).
static TAX_KEYWORDS: &[&str] = &["vat", "tax", "thue", "thuegtgt", "shui", "税", "thue/transaction"];

// Convert any text/number-like into a string. NaN/None → "".
pub fn to_text(value: &str) -> String {
    value.trim().to_string()
}

pub fn compact_spaces(value: &str) -> String {
    MULTI_SPACE.replace_all(value.trim(), " ").to_string()
}

/// Loại bỏ dấu Tiếng Việt nhưng giữ ký tự CJK.
/// NFD decomposition + filter ra combining marks (Mn).
pub fn remove_accents(value: &str) -> String {
    value
        .nfd()
        .filter(|c| {
            // Loại combining marks (categories Mn, Mc, Me).
            // Dùng unicode-properties qua bitwise-friendly check.
            let codepoint = *c as u32;
            !is_combining(codepoint)
        })
        .collect()
}

#[inline]
fn is_combining(cp: u32) -> bool {
    // Combining marks ranges (đủ cho Latin Vietnamese):
    // Mn block: U+0300–U+036F (combining diacritical marks)
    //           U+1AB0–U+1AFF, U+1DC0–U+1DFF, U+20D0–U+20FF, U+FE20–U+FE2F
    matches!(
        cp,
        0x0300..=0x036F
            | 0x1AB0..=0x1AFF
            | 0x1DC0..=0x1DFF
            | 0x20D0..=0x20FF
            | 0xFE20..=0xFE2F
    )
}

/// Chèn space tại biên Latin↔CJK để tách token đúng.
/// Vd. "YANG收款单" → "YANG 收款单" (sys hệ thống thường ghi dính nhau).
pub fn insert_script_boundary_spaces(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 8);
    let mut prev_is_cjk = false;
    let mut prev_is_latin = false;
    for c in text.chars() {
        let is_cjk = ('\u{4E00}'..='\u{9FFF}').contains(&c);
        let is_latin = c.is_ascii_alphabetic();
        if (is_cjk && prev_is_latin) || (is_latin && prev_is_cjk) {
            out.push(' ');
        }
        out.push(c);
        prev_is_cjk = is_cjk;
        prev_is_latin = is_latin;
    }
    out
}

/// `normalize_text` — chuẩn hoá text giống utils.py:51-55.
/// 1. Tách Latin↔CJK boundary
/// 2. Mở rộng phonetic (Trung ↔ phiên âm Việt)
/// 3. Remove accents
/// 4. Lowercase
/// 5. Replace [_/|]+ → space
/// 6. Keep [0-9a-zA-Z一-鿿.-], thay phần còn lại bằng space
/// 7. Compact spaces
pub fn normalize_text(value: &str) -> String {
    let with_boundaries = insert_script_boundary_spaces(value);
    let expanded = super::phonetic::expand_phonetic(&with_boundaries);
    let stripped = remove_accents(&expanded).to_lowercase();
    let with_separator = SEPARATOR.replace_all(&stripped, " ");
    let mut buf = String::with_capacity(with_separator.len());
    for ch in with_separator.chars() {
        let keep = ch.is_ascii_alphanumeric()
            || ch == '.'
            || ch == '-'
            || ('\u{4E00}'..='\u{9FFF}').contains(&ch);
        if keep {
            buf.push(ch);
        } else {
            buf.push(' ');
        }
    }
    compact_spaces(&buf)
}

/// Tokenize: split by whitespace, lọc token có `len > 1` hoặc chứa digit.
pub fn tokenize(value: &str) -> AHashSet<String> {
    let normalized = normalize_text(value);
    normalized
        .split_whitespace()
        .filter(|t| t.chars().count() > 1 || t.chars().any(|c| c.is_ascii_digit()))
        .map(|t| t.to_string())
        .collect()
}

/// Có chứa keyword thuế không.
pub fn contains_tax_keywords(values: &[&str]) -> bool {
    let mut combined = String::new();
    for v in values {
        combined.push(' ');
        combined.push_str(&normalize_text(v));
    }
    TAX_KEYWORDS.iter().any(|kw| combined.contains(kw))
}

/// Text similarity = max(seq_ratio * 0.65 + jaccard * 0.35, jaccard).
/// Port của difflib.SequenceMatcher + token Jaccard.
pub fn text_similarity(left: &str, right: &str) -> f64 {
    let left_norm = normalize_text(left);
    let right_norm = normalize_text(right);
    if left_norm.is_empty() || right_norm.is_empty() {
        return 0.0;
    }
    let seq_ratio = sequence_matcher_ratio(&left_norm, &right_norm);
    let l_tokens = tokenize(&left_norm);
    let r_tokens = tokenize(&right_norm);
    let overlap = if l_tokens.is_empty() && r_tokens.is_empty() {
        0.0
    } else {
        let inter = l_tokens.intersection(&r_tokens).count() as f64;
        let uni = l_tokens.union(&r_tokens).count() as f64;
        if uni == 0.0 {
            0.0
        } else {
            inter / uni
        }
    };
    (seq_ratio * 0.65 + overlap * 0.35).max(overlap)
}

/// Tỉ lệ giống difflib.SequenceMatcher.ratio().
/// Sử dụng dynamic programming để đếm matching block.
fn sequence_matcher_ratio(a: &str, b: &str) -> f64 {
    let av: Vec<char> = a.chars().collect();
    let bv: Vec<char> = b.chars().collect();
    if av.is_empty() && bv.is_empty() {
        return 1.0;
    }
    if av.is_empty() || bv.is_empty() {
        return 0.0;
    }
    // LCS length via O(N*M) DP.
    let n = av.len();
    let m = bv.len();
    let mut prev = vec![0usize; m + 1];
    let mut curr = vec![0usize; m + 1];
    for i in 1..=n {
        for j in 1..=m {
            curr[j] = if av[i - 1] == bv[j - 1] {
                prev[j - 1] + 1
            } else {
                prev[j].max(curr[j - 1])
            };
        }
        std::mem::swap(&mut prev, &mut curr);
        for c in curr.iter_mut() {
            *c = 0;
        }
    }
    let lcs = prev[m];
    2.0 * lcs as f64 / (n + m) as f64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn remove_accents_keeps_cjk() {
        assert_eq!(remove_accents("Lưỡng"), "Luong");
        assert_eq!(remove_accents("Ngân hàng"), "Ngan hang");
        assert_eq!(remove_accents("收款"), "收款");
    }

    #[test]
    fn normalize_text_replaces_separators() {
        assert_eq!(normalize_text("FT/123_456|789"), "ft 123 456 789");
        assert_eq!(normalize_text("LƯỠNG-CHUYỂN KHOẢN"), "luong-chuyen khoan");
    }

    #[test]
    fn tokenize_filters_short_tokens_without_digit() {
        let toks = tokenize("a bc 1 22 foo");
        assert!(toks.contains("bc"));
        assert!(toks.contains("foo"));
        assert!(toks.contains("1"));
        assert!(toks.contains("22"));
        assert!(!toks.contains("a"));
    }

    #[test]
    fn tax_keywords_detected() {
        assert!(contains_tax_keywords(&["Phí dịch vụ + VAT"]));
        assert!(contains_tax_keywords(&["thue gtgt"]));
        assert!(!contains_tax_keywords(&["Lương tháng 3"]));
    }

    #[test]
    fn text_similarity_basic() {
        let s = text_similarity("FT123 lương tháng 3", "FT123 luong thang 3");
        assert!(s > 0.8, "expected high similarity, got {}", s);
        let s2 = text_similarity("abc", "xyz");
        assert!(s2 < 0.2);
    }
}
