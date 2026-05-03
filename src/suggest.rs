/// Static dictionary of regions and expense categories.
/// Used as the autocomplete pool in the search bar.
pub const STATIC: &[&str] = &[
    // 国
    "国",
    "国 FY2023",
    "国 FY2022",
    // 47 都道府県
    "北海道",
    "青森県",
    "岩手県",
    "宮城県",
    "秋田県",
    "山形県",
    "福島県",
    "茨城県",
    "栃木県",
    "群馬県",
    "埼玉県",
    "千葉県",
    "東京都",
    "神奈川県",
    "新潟県",
    "富山県",
    "石川県",
    "福井県",
    "山梨県",
    "長野県",
    "岐阜県",
    "静岡県",
    "愛知県",
    "三重県",
    "滋賀県",
    "京都府",
    "大阪府",
    "兵庫県",
    "奈良県",
    "和歌山県",
    "鳥取県",
    "島根県",
    "岡山県",
    "広島県",
    "山口県",
    "徳島県",
    "香川県",
    "愛媛県",
    "高知県",
    "福岡県",
    "佐賀県",
    "長崎県",
    "熊本県",
    "大分県",
    "宮崎県",
    "鹿児島県",
    "沖縄県",
    // 主要な引きの良い検索 (年度付き)
    "東京都 FY2023",
    "大阪府 FY2023",
    "沖縄県 FY2023",
    "北海道 FY2023",
    // 歳出目的別カテゴリ (キーワード検索)
    "民生費",
    "教育費",
    "公債費",
    "土木費",
    "総務費",
    "商工費",
    "衛生費",
    "警察費",
    "農林水産業費",
    "災害復旧費",
    "諸支出金",
    "労働費",
    "消防費",
    "議会費",
    // よく聞く政策キーワード
    "社会保障",
    "防衛費",
    "地方交付税",
    "国債費",
    "公共事業",
    "文教科学",
];

/// Return up to `limit` suggestions containing `query`.
/// Prefix matches first, then substring matches. Duplicates removed.
pub fn suggest(query: &str, history: &[String], limit: usize) -> Vec<String> {
    let q = query.trim();
    if q.is_empty() {
        return history.iter().rev().take(limit).cloned().collect();
    }
    let q_lower = q.to_lowercase();

    let mut prefix: Vec<String> = Vec::new();
    let mut contains: Vec<String> = Vec::new();
    let mut seen: std::collections::HashSet<String> = std::collections::HashSet::new();

    let push_to = |bucket: &mut Vec<String>, s: &str, seen: &mut std::collections::HashSet<String>| {
        if seen.insert(s.to_string()) {
            bucket.push(s.to_string());
        }
    };

    // History first (most recent on top)
    for h in history.iter().rev() {
        if h == q {
            continue;
        }
        let hl = h.to_lowercase();
        if hl.starts_with(&q_lower) {
            push_to(&mut prefix, h, &mut seen);
        } else if hl.contains(&q_lower) {
            push_to(&mut contains, h, &mut seen);
        }
    }

    for s in STATIC {
        let sl = s.to_lowercase();
        if sl.starts_with(&q_lower) {
            push_to(&mut prefix, s, &mut seen);
        } else if sl.contains(&q_lower) {
            push_to(&mut contains, s, &mut seen);
        }
    }

    let mut out = Vec::with_capacity(limit);
    for v in prefix.into_iter().chain(contains.into_iter()) {
        if out.len() >= limit {
            break;
        }
        out.push(v);
    }
    out
}
