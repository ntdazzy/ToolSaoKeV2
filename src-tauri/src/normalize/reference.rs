use ahash::AHashSet;
use once_cell::sync::Lazy;
use regex::Regex;

/// 6 reference patterns — port nguyên si từ utils.py:10-16.
static REFERENCE_PATTERNS: Lazy<Vec<Regex>> = Lazy::new(|| {
    vec![
        Regex::new(r"\bFT[0-9A-Z.\-]{8,}\b").unwrap(),
        Regex::new(r"\bTT[0-9A-Z.\-]{8,}\b").unwrap(),
        Regex::new(r"\bLD[0-9A-Z.\-]{8,}\b").unwrap(),
        Regex::new(r"\bST[0-9A-Z.\-]{6,}\b").unwrap(),
        Regex::new(r"\bSK\d{8}\-\d+\b").unwrap(),
        Regex::new(r"\bHB\.[0-9A-Z.\-]+\b").unwrap(),
    ]
});

/// Trích các token tham chiếu (uppercase).
pub fn extract_reference_tokens(value: &str) -> AHashSet<String> {
    let upper = value.to_uppercase();
    let mut out = AHashSet::new();
    for re in REFERENCE_PATTERNS.iter() {
        for m in re.find_iter(&upper) {
            out.insert(m.as_str().to_string());
        }
    }
    out
}

/// Lấy prefix 2 ký tự đầu của mỗi token. (FT, ST, SK, LD, HB, TT)
pub fn extract_reference_prefixes(tokens: &AHashSet<String>) -> AHashSet<String> {
    tokens
        .iter()
        .filter_map(|t| {
            if t.len() >= 2 {
                Some(t[..2].to_string())
            } else {
                None
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_ft_token() {
        let tokens = extract_reference_tokens("Tham chiếu FT26069704396721 ngày 27/03");
        assert!(tokens.contains("FT26069704396721"));
    }

    #[test]
    fn extracts_ld_token() {
        let tokens = extract_reference_tokens("LD2534680807 lãi vay");
        assert!(tokens.contains("LD2534680807"));
    }

    #[test]
    fn extracts_sk_token() {
        let tokens = extract_reference_tokens("SK20260310-0021");
        assert!(tokens.contains("SK20260310-0021"));
    }

    #[test]
    fn prefixes() {
        let mut set = AHashSet::new();
        set.insert("FT123456789".to_string());
        set.insert("LD2534680807".to_string());
        let prefixes = extract_reference_prefixes(&set);
        assert!(prefixes.contains("FT"));
        assert!(prefixes.contains("LD"));
    }
}
