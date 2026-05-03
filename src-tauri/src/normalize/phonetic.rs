//! Phonetic dictionary — Trung văn ↔ phiên âm Việt.
//!
//! Hai phía nhập liệu thường ghi cùng 1 đối tác bằng 2 ngôn ngữ khác nhau:
//!   - Hệ thống (kế toán Trung): "宏星" / "中原" / "恒安"
//!   - Sao kê NH (Việt): "HONG TINH" / "TRUNG NGUYEN" / "HANG AN"
//!
//! Module này cung cấp:
//!   - `expand_phonetic`: append phía còn lại vào text, có spaces, để token hoá
//!     bắt được cả 2.
//!   - `find_cross_matches`: kiểm tra trực tiếp xem 2 text có cặp phiên âm
//!     nào trùng — dùng làm signal mạnh trong scoring.

/// Cặp phiên âm. Mỗi entry: (chinese, vietnamese_lowercase).
/// Vietnamese đã được loại dấu (no-accent) để khớp với pipeline normalize.
///
/// Khi mở rộng dict này, giữ Vietnamese **lowercase + no-accent** (e.g.
/// "trung nguyen" thay vì "Trung Nguyên").
/// Static phonetic dict — chỉ chứa tên doanh nghiệp / nhãn cụ thể có thể nhận
/// diện chắc chắn. KHÔNG include user company name (中原 → TRUNG NGUYEN) vì
/// nó xuất hiện trong hầu hết description bank (gây false-positive). Tên user
/// company được bắt qua auto-detect shared name tokens với stopwords lọc.
pub const PHONETIC_PAIRS: &[(&str, &str)] = &[
    // === Tên doanh nghiệp đối tác (counterparty) trong dataset ===
    ("宏星", "hong tinh"),
    ("恒安", "hang an"),
    ("鸿鑫", "hong richs"),
    ("鸿星", "hong tinh"),
    ("港鑫", "cang tan"),
    ("明明康", "minh minh khang"),
    ("艺龙", "nghe long"),
    ("木皇家", "moc hoang gia"),
    ("和展", "hoa trien"),
    ("苏迪马", "sudima"),
    ("东华", "dongwha"),
    ("五一", "wuyi"),
    ("龙京", "long jing"),
    ("达鸿", "danh uu"),
    ("仕达", "shida"),
    ("华洋", "hua yang"),
    ("泰亚", "thai a"),
    ("志莲", "chi lien"),
    ("长山", "truong son"),
    ("越秀", "viet tu"),
    ("越泰", "viet thai"),
    ("稳发", "vung phat"),
    ("统一", "thong nhat"),
    ("双银", "song ngan"),
    ("诚幸", "thanh hanh"),
    ("强盛", "cuong thinh"),
    ("福盛光", "phu thinh quang"),
    ("平安", "binh an"),
    ("武家", "vu gia"),
    ("王青", "vuong thanh"),
    ("黄都", "huynh do"),
    ("黄河", "hoang ha"),
    ("爱德", "advanced"),
    ("富伟", "phu vi"),
    ("宏溢", "hong yi"),
    ("根建", "keng chien"),
    ("欧文", "owen"),
    ("松江", "tung giang"),
    ("永发", "vinh phat"),
    ("永盛", "vinh thinh"),
    ("信发", "tin phat"),

    // === Địa danh / quốc gia ===
    ("胡志明", "ho chi minh"),
    ("越南", "viet nam"),

    // === Tiền tệ / forex ===
    ("美金", "usd"),
    ("美元", "usd"),
    ("越南盾", "vnd"),
    ("越盾", "vnd"),

    // === Thuế / phí phổ biến ===
    ("增值税", "vat gtgt"),
    ("含税", "co thue"),
    ("发票", "hoa don hd"),
    ("水电费", "tien dien nuoc"),
    ("仓库", "kho"),
    ("运费", "tien van"),
    ("货款", "tien hang"),
    ("运输", "van chuyen"),
    ("进口", "nhap khau"),
    ("出口", "xuat khau"),
    ("海关", "hai quan"),
    ("码头", "cang"),
    ("保险", "bao hiem"),
    ("社保", "bhxh bao hiem xa hoi"),
    ("税额", "thue"),
    ("利息", "lai"),
    ("本金", "no goc"),
    ("结汇", "ban ngoai te"),
    ("银行", "ngan hang"),
    ("退款", "hoan tien"),
    ("订金", "tien coc"),
    ("押金", "tien coc"),
];

/// Tìm các cặp phiên âm (Trung ↔ Việt) match giữa 2 chuỗi text.
/// Trả về list Chinese terms (làm key) — dùng để in lý do match.
pub fn find_cross_matches(sys_text: &str, bank_text: &str) -> Vec<&'static str> {
    let bank_lower = bank_text.to_lowercase();
    let sys_lower = sys_text.to_lowercase();
    let mut hits: Vec<&'static str> = Vec::new();
    for (cn, vi) in PHONETIC_PAIRS {
        // sys có Trung văn + bank có phiên âm Việt → hit
        let sys_has_cn = sys_text.contains(cn);
        let bank_has_vi = contains_token(&bank_lower, vi);
        if sys_has_cn && bank_has_vi && !hits.contains(cn) {
            hits.push(cn);
            continue;
        }
        // Trường hợp ngược: sys có Việt + bank có Trung (hiếm nhưng vẫn check)
        let sys_has_vi = contains_token(&sys_lower, vi);
        let bank_has_cn = bank_text.contains(cn);
        if sys_has_vi && bank_has_cn && !hits.contains(cn) {
            hits.push(cn);
        }
    }
    hits
}

/// Stopwords cho name-token detection — bỏ qua các từ business chung
/// để tránh false positive khi check tên đối tác.
const NAME_STOPWORDS: &[&str] = &[
    // Tên user company (Trung Nguyen) — gặp trong hầu hết description bank
    "trung", "nguyen", "wood", "company", "limited", "comp", "pany",
    // Company suffix
    "cty", "tnhh", "tnh", "ltd", "company", "limited", "joint", "stock",
    "cong", "ngnh", "ngh", "ty",
    // Banking / accounting
    "tt", "hd", "mst", "ck", "stk", "vat", "tx", "ngn", "nh",
    "thu", "chi", "ddu", "khoan", "ngnhang",
    // Common verbs / nouns
    "tien", "thanh", "toan", "tra", "hang", "phi", "mua", "ban", "the",
    "ngay", "thang", "nam", "cho", "theo", "vao", "qua", "den",
    "thue", "gtgt", "dvh", "fee", "vat", "kho", "kiem", "tra",
    "noi", "dung", "noidung", "with",
    // Place / location
    "viet", "nam", "vietnam", "vn", "hcm", "hn",
    "tphcm", "ho", "chi", "minh", "ha", "noi",
    // Misc
    "obo", "boo",
];

/// Lấy các "name tokens" Latin từ text:
///   - sau normalize (lowercase, no-accent, no-digit)
///   - len ≥ 3
///   - chỉ chứa chữ cái (không digit)
///   - không thuộc stopwords
///
/// Dùng để compare 2 phía hệ thống/bank: nếu chia sẻ ≥ 2 token → tên đối tác
/// gần như chắc chắn trùng (các token này là tên doanh nghiệp).
pub fn extract_name_tokens(normalized_text: &str) -> Vec<String> {
    normalized_text
        .split_whitespace()
        .filter(|t| {
            t.len() >= 3
                && t.chars().all(|c| c.is_ascii_alphabetic())
                && !NAME_STOPWORDS.contains(&t.to_lowercase().as_str())
        })
        .map(|t| t.to_lowercase())
        .collect()
}

/// Đếm số name tokens chia sẻ giữa 2 normalized text. ≥ 2 = bằng chứng mạnh
/// rằng 2 dòng cùng nói về 1 đối tác.
pub fn shared_name_token_count(sys_norm: &str, bank_norm: &str) -> usize {
    let sys_tokens = extract_name_tokens(sys_norm);
    let bank_set: std::collections::HashSet<String> =
        extract_name_tokens(bank_norm).into_iter().collect();
    let mut seen = std::collections::HashSet::new();
    let mut count = 0;
    for t in sys_tokens {
        if bank_set.contains(&t) && seen.insert(t) {
            count += 1;
        }
    }
    count
}

/// Mở rộng text: nếu chứa Trung văn trong dict, append phiên âm Việt
/// (và ngược lại). Spaces xen vào để tokeniser tách được.
pub fn expand_phonetic(text: &str) -> String {
    let lower = text.to_lowercase();
    let mut additions: Vec<&'static str> = Vec::new();
    for (cn, vi) in PHONETIC_PAIRS {
        if text.contains(cn) {
            additions.push(vi);
        } else if contains_token(&lower, vi) {
            additions.push(cn);
        }
    }
    if additions.is_empty() {
        return text.to_string();
    }
    let mut out = String::with_capacity(text.len() + additions.iter().map(|s| s.len() + 1).sum::<usize>());
    out.push_str(text);
    for a in additions {
        out.push(' ');
        out.push_str(a);
    }
    out
}

/// Check `needle` xuất hiện như token trong `haystack` (đã lowercase).
/// Multi-word needle (e.g. "trung nguyen") chỉ match khi cả 2 từ đứng cạnh nhau
/// hoặc cách bằng whitespace/punctuation.
fn contains_token(haystack: &str, needle: &str) -> bool {
    if needle.is_empty() {
        return false;
    }
    if !haystack.contains(needle) {
        return false;
    }
    // Boundary check: ký tự trước/sau needle không phải alpha-num.
    let bytes = haystack.as_bytes();
    let nbytes = needle.as_bytes();
    let mut start = 0usize;
    while let Some(pos) = haystack[start..].find(needle) {
        let abs = start + pos;
        let prev_ok = abs == 0 || !is_alnum_byte(bytes[abs - 1]);
        let end = abs + nbytes.len();
        let next_ok = end == bytes.len() || !is_alnum_byte(bytes[end]);
        if prev_ok && next_ok {
            return true;
        }
        start = abs + 1;
    }
    false
}

fn is_alnum_byte(b: u8) -> bool {
    // Coi mọi byte non-ASCII (>= 0x80) là alnum vì đó là mid-byte của UTF-8
    // multi-byte char (vd. Vietnamese "ả" = E1 BA A3) — nếu coi non-alnum sẽ
    // gây partial match như "kho" trong "khoản".
    b.is_ascii_alphanumeric() || b >= 0x80
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cross_match_chinese_vietnamese() {
        let hits = find_cross_matches("存现金到宏星TCB", "FANG ZHILONG NOP TIEN VAO TAI KHOAN HONG TINH");
        assert_eq!(hits, vec!["宏星"]);
    }

    #[test]
    fn cross_match_company_pair() {
        let hits = find_cross_matches(
            "恒安退货款到宏星",
            "CTY HONG TINH TT CHO HANG AN",
        );
        // Cả 恒安 lẫn 宏星 đều phải nhận diện được.
        assert!(hits.contains(&"恒安"));
        assert!(hits.contains(&"宏星"));
    }

    #[test]
    fn cross_match_no_hit() {
        let hits = find_cross_matches("支付办公费", "FANG ZHILONG RUT TIEN");
        assert!(hits.is_empty());
    }

    #[test]
    fn cross_match_avoids_substring_token() {
        // "vnd" không được match một phần của "internal" hay "cvnd"
        let hits = find_cross_matches("付款", "Internal payment cvnd");
        assert!(hits.is_empty(), "không được match vnd nửa từ");
    }

    #[test]
    fn expand_appends_vietnamese() {
        let out = expand_phonetic("宏星账户结汇");
        assert!(out.contains("宏星"), "giữ nguyên Trung văn");
        assert!(out.contains("hong tinh"), "append phiên âm Việt");
        assert!(out.contains("ban ngoai te"), "append cụm 结汇");
    }

    #[test]
    fn expand_appends_chinese_when_vietnamese_present() {
        let out = expand_phonetic("HONG TINH ONE MEMBER");
        assert!(out.contains("宏星") || out.contains("鸿星"));
    }

    #[test]
    fn expand_no_op_when_no_match() {
        let s = "abcd 1234 random";
        assert_eq!(expand_phonetic(s), s);
    }
}
