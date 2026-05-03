use anyhow::{anyhow, Result};
use std::sync::Arc;
use std::time::Duration;

/// Default fiscal year for the active session ("translation" slot).
pub const DEFAULT_YEAR: &str = "FY2023";

/// Pick a default fiscal year given the UI language. We always default to the
/// most recent finalised fiscal year regardless of language.
pub fn default_year_for(_lang: crate::i18n::Lang) -> &'static str {
    DEFAULT_YEAR
}

/// 47都道府県 + 国 (id=0). Aliases include English romaji and bare prefecture
/// stems for substring matching (so "Tokyo", "東京", "東京都" all hit Tokyo).
/// `population_man` is approximate 2022 population in 万人, used to scale the
/// embedded per-capita budget breakdown.
pub struct Region {
    pub id: u32,
    pub name: &'static str,
    pub aliases: &'static [&'static str],
    /// Population in 万人 (10 thousands)
    pub population_man: u32,
    /// Total annual 歳出 in 億円 (FY2023 approximate)
    pub total_oku: u32,
}

pub const REGIONS: &[Region] = &[
    Region { id: 0,  name: "国 (中央政府)",   aliases: &["national", "中央", "国家", "日本", "Japan"],
             population_man: 12500, total_oku: 1_142_000 },
    Region { id: 1,  name: "北海道",     aliases: &["Hokkaido", "ほっかいどう"],
             population_man: 514, total_oku: 30_500 },
    Region { id: 2,  name: "青森県",     aliases: &["Aomori", "青森"],
             population_man: 122, total_oku: 7_400 },
    Region { id: 3,  name: "岩手県",     aliases: &["Iwate", "岩手"],
             population_man: 119, total_oku: 8_900 },
    Region { id: 4,  name: "宮城県",     aliases: &["Miyagi", "宮城"],
             population_man: 228, total_oku: 11_500 },
    Region { id: 5,  name: "秋田県",     aliases: &["Akita", "秋田"],
             population_man: 93,  total_oku: 6_200 },
    Region { id: 6,  name: "山形県",     aliases: &["Yamagata", "山形"],
             population_man: 105, total_oku: 6_400 },
    Region { id: 7,  name: "福島県",     aliases: &["Fukushima", "福島"],
             population_man: 181, total_oku: 13_500 },
    Region { id: 8,  name: "茨城県",     aliases: &["Ibaraki", "茨城"],
             population_man: 284, total_oku: 11_800 },
    Region { id: 9,  name: "栃木県",     aliases: &["Tochigi", "栃木"],
             population_man: 192, total_oku: 8_500 },
    Region { id: 10, name: "群馬県",     aliases: &["Gunma", "群馬"],
             population_man: 192, total_oku: 8_300 },
    Region { id: 11, name: "埼玉県",     aliases: &["Saitama", "埼玉"],
             population_man: 734, total_oku: 21_900 },
    Region { id: 12, name: "千葉県",     aliases: &["Chiba", "千葉"],
             population_man: 627, total_oku: 19_800 },
    Region { id: 13, name: "東京都",     aliases: &["Tokyo", "東京", "とうきょう"],
             population_man: 1404, total_oku: 80_300 },
    Region { id: 14, name: "神奈川県",   aliases: &["Kanagawa", "神奈川"],
             population_man: 924, total_oku: 24_500 },
    Region { id: 15, name: "新潟県",     aliases: &["Niigata", "新潟"],
             population_man: 215, total_oku: 12_700 },
    Region { id: 16, name: "富山県",     aliases: &["Toyama", "富山"],
             population_man: 102, total_oku: 5_800 },
    Region { id: 17, name: "石川県",     aliases: &["Ishikawa", "石川"],
             population_man: 112, total_oku: 6_400 },
    Region { id: 18, name: "福井県",     aliases: &["Fukui", "福井"],
             population_man: 75,  total_oku: 5_200 },
    Region { id: 19, name: "山梨県",     aliases: &["Yamanashi", "山梨"],
             population_man: 80,  total_oku: 5_000 },
    Region { id: 20, name: "長野県",     aliases: &["Nagano", "長野"],
             population_man: 202, total_oku: 9_800 },
    Region { id: 21, name: "岐阜県",     aliases: &["Gifu", "岐阜"],
             population_man: 195, total_oku: 8_700 },
    Region { id: 22, name: "静岡県",     aliases: &["Shizuoka", "静岡"],
             population_man: 358, total_oku: 13_200 },
    Region { id: 23, name: "愛知県",     aliases: &["Aichi", "愛知"],
             population_man: 750, total_oku: 26_800 },
    Region { id: 24, name: "三重県",     aliases: &["Mie", "三重"],
             population_man: 174, total_oku: 7_800 },
    Region { id: 25, name: "滋賀県",     aliases: &["Shiga", "滋賀"],
             population_man: 141, total_oku: 6_200 },
    Region { id: 26, name: "京都府",     aliases: &["Kyoto", "京都"],
             population_man: 254, total_oku: 10_500 },
    Region { id: 27, name: "大阪府",     aliases: &["Osaka", "大阪"],
             population_man: 878, total_oku: 33_400 },
    Region { id: 28, name: "兵庫県",     aliases: &["Hyogo", "兵庫"],
             population_man: 540, total_oku: 22_400 },
    Region { id: 29, name: "奈良県",     aliases: &["Nara", "奈良"],
             population_man: 131, total_oku: 5_500 },
    Region { id: 30, name: "和歌山県",   aliases: &["Wakayama", "和歌山"],
             population_man: 91,  total_oku: 6_200 },
    Region { id: 31, name: "鳥取県",     aliases: &["Tottori", "鳥取"],
             population_man: 54,  total_oku: 3_700 },
    Region { id: 32, name: "島根県",     aliases: &["Shimane", "島根"],
             population_man: 66,  total_oku: 5_100 },
    Region { id: 33, name: "岡山県",     aliases: &["Okayama", "岡山"],
             population_man: 186, total_oku: 8_200 },
    Region { id: 34, name: "広島県",     aliases: &["Hiroshima", "広島"],
             population_man: 276, total_oku: 11_300 },
    Region { id: 35, name: "山口県",     aliases: &["Yamaguchi", "山口"],
             population_man: 132, total_oku: 7_500 },
    Region { id: 36, name: "徳島県",     aliases: &["Tokushima", "徳島"],
             population_man: 71,  total_oku: 5_100 },
    Region { id: 37, name: "香川県",     aliases: &["Kagawa", "香川"],
             population_man: 93,  total_oku: 4_900 },
    Region { id: 38, name: "愛媛県",     aliases: &["Ehime", "愛媛"],
             population_man: 131, total_oku: 6_900 },
    Region { id: 39, name: "高知県",     aliases: &["Kochi", "高知"],
             population_man: 67,  total_oku: 4_700 },
    Region { id: 40, name: "福岡県",     aliases: &["Fukuoka", "福岡"],
             population_man: 511, total_oku: 19_500 },
    Region { id: 41, name: "佐賀県",     aliases: &["Saga", "佐賀"],
             population_man: 80,  total_oku: 5_000 },
    Region { id: 42, name: "長崎県",     aliases: &["Nagasaki", "長崎"],
             population_man: 129, total_oku: 7_900 },
    Region { id: 43, name: "熊本県",     aliases: &["Kumamoto", "熊本"],
             population_man: 171, total_oku: 8_700 },
    Region { id: 44, name: "大分県",     aliases: &["Oita", "大分"],
             population_man: 110, total_oku: 6_400 },
    Region { id: 45, name: "宮崎県",     aliases: &["Miyazaki", "宮崎"],
             population_man: 105, total_oku: 6_200 },
    Region { id: 46, name: "鹿児島県",   aliases: &["Kagoshima", "鹿児島"],
             population_man: 156, total_oku: 8_400 },
    Region { id: 47, name: "沖縄県",     aliases: &["Okinawa", "沖縄"],
             population_man: 146, total_oku: 8_500 },
];

/// Available fiscal years (FY = 会計年度).
pub const YEARS: &[(&str, &str)] = &[
    ("FY2023", "令和5年度 (2023)"),
    ("FY2022", "令和4年度 (2022)"),
    ("FY2021", "令和3年度 (2021)"),
];

/// Expense category breakdown. The percentages are the **average split** for
/// 都道府県 歳出目的別 (FY2022 actuals from 総務省「地方財政状況調査」). The 国
/// uses a different breakdown, handled separately.
///
/// Reference: 総務省 令和4年度地方財政白書, 財務省 一般会計予算
pub struct Category {
    #[allow(dead_code)]
    pub key: &'static str,
    pub jp: &'static str,
    pub en: &'static str,
    /// Average share of 歳出 for prefectures (basis points, 10000 = 100%)
    pub pref_share_bp: u32,
    /// Brief description of what this covers
    pub description: &'static str,
}

pub const CATEGORIES: &[Category] = &[
    Category { key: "民生費",       jp: "民生費",       en: "Welfare",
               pref_share_bp: 1700, description: "児童福祉・高齢者福祉・生活保護・社会保障" },
    Category { key: "教育費",       jp: "教育費",       en: "Education",
               pref_share_bp: 1700, description: "学校教育・社会教育・教員人件費" },
    Category { key: "公債費",       jp: "公債費",       en: "Debt service",
               pref_share_bp: 1300, description: "地方債の元利償還" },
    Category { key: "土木費",       jp: "土木費",       en: "Public works",
               pref_share_bp: 1100, description: "道路・河川・港湾・住宅・公園" },
    Category { key: "総務費",       jp: "総務費",       en: "General administration",
               pref_share_bp: 800,  description: "庁舎・人事・徴税・選挙・統計" },
    Category { key: "商工費",       jp: "商工費",       en: "Commerce & industry",
               pref_share_bp: 600,  description: "中小企業支援・観光・産業振興" },
    Category { key: "衛生費",       jp: "衛生費",       en: "Public health",
               pref_share_bp: 600,  description: "公衆衛生・保健所・廃棄物処理・医療" },
    Category { key: "警察費",       jp: "警察費",       en: "Police",
               pref_share_bp: 600,  description: "都道府県警察 (国は除く)" },
    Category { key: "農林水産業費", jp: "農林水産業費", en: "Agriculture, forestry & fishery",
               pref_share_bp: 400,  description: "農業・林業・水産業の振興と災害対策" },
    Category { key: "災害復旧費",   jp: "災害復旧費",   en: "Disaster recovery",
               pref_share_bp: 200,  description: "公共土木施設・農林水産施設等の災害復旧" },
    Category { key: "諸支出金",     jp: "諸支出金",     en: "Miscellaneous",
               pref_share_bp: 700,  description: "公営企業繰出金・特別会計繰出金等" },
    Category { key: "労働費",       jp: "労働費",       en: "Labor",
               pref_share_bp: 100,  description: "雇用対策・職業訓練" },
    Category { key: "消防費",       jp: "消防費",       en: "Fire protection",
               pref_share_bp: 100,  description: "市町村に多く、都道府県は航空消防等" },
    Category { key: "議会費",       jp: "議会費",       en: "Assembly",
               pref_share_bp: 100,  description: "地方議会の議員歳費・運営費" },
];

/// 国の一般会計 歳出 (令和5年度予算, 単位: 億円).
/// Reference: 財務省 令和5年度予算政府案
pub const NATIONAL_FY2023: &[(&str, u32, &str)] = &[
    ("社会保障関係費",     368_889, "年金・医療・介護・子ども子育て・生活保護"),
    ("国債費",             252_503, "国債の元利償還および国債事務取扱費"),
    ("地方交付税交付金等", 163_992, "地方公共団体の財源を保障するための交付金"),
    ("公共事業関係費",     60_600,  "道路・治水・住宅・港湾・農林水産基盤"),
    ("文教及び科学振興費", 54_158,  "義務教育・科学技術・国立大学・教育振興"),
    ("防衛関係費",         68_219,  "自衛隊の人件費・装備品・施設" ),
    ("経済協力費",         5_114,   "ODA・国際機関拠出"),
    ("中小企業対策費",     1_704,   "中小企業の経営支援・金融"),
    ("エネルギー対策費",   8_540,   "再エネ普及・電源立地・燃料安定供給"),
    ("食料安定供給関係費", 12_654,  "農林水産業・食料安全保障"),
    ("恩給関係費",         1_120,   "旧軍人遺族等への恩給"),
    ("予備費",             50_000,  "新型コロナおよびウクライナ情勢の予備費含む"),
    ("その他",             95_007,  "司法警察消防・経済産業・国土交通その他"),
];

/// Fuzzy region lookup: case-insensitive prefix match across name + aliases.
/// Returns (region_idx_in_REGIONS, matched_prefix_len).
fn match_region(s: &str) -> Option<(usize, usize)> {
    let s_lower = s.to_lowercase();
    let mut best: Option<(usize, usize)> = None;
    for (i, r) in REGIONS.iter().enumerate() {
        let candidates = std::iter::once(r.name).chain(r.aliases.iter().copied());
        for cand in candidates {
            let cand_lower = cand.to_lowercase();
            if s_lower.starts_with(&cand_lower) {
                let after = s_lower.as_bytes().get(cand_lower.len()).copied();
                let ok = match after {
                    None => true,
                    Some(b' ') | Some(b'\t') => true,
                    Some(b':') | Some(b'.') => true,
                    Some(b) if b.is_ascii_digit() => true,
                    _ => false,
                };
                if ok && best.map_or(true, |(_, len)| cand_lower.len() > len) {
                    best = Some((i, cand_lower.len()));
                }
            }
        }
    }
    best
}

/// Returns "国 (中央政府)" / "北海道" etc. for an `id`.
#[allow(dead_code)]
pub fn region_name(id: u32) -> &'static str {
    REGIONS
        .iter()
        .find(|r| r.id == id)
        .map(|r| r.name)
        .unwrap_or("(不明)")
}

fn region_by_id(id: u32) -> Option<&'static Region> {
    REGIONS.iter().find(|r| r.id == id)
}

/// "TOKYO" → "東京都"-style fuzzy parse used by the search bar.
/// Recognises trailing fiscal year ("東京都 FY2023" or "東京 2023").
pub fn parse_query(input: &str) -> Option<(u32, String)> {
    let s = input.trim();
    if s.is_empty() {
        return None;
    }
    let (idx, prefix_len) = match_region(s)?;
    let region = &REGIONS[idx];
    let rest = s[prefix_len..].trim();

    // Optional "FY2023" / "2023" suffix
    let year = parse_year_suffix(rest).unwrap_or_else(|| DEFAULT_YEAR.to_string());
    Some((region.id, year))
}

fn parse_year_suffix(s: &str) -> Option<String> {
    let s = s.trim();
    if s.is_empty() {
        return None;
    }
    let s_up = s.to_uppercase();
    if let Some(rest) = s_up.strip_prefix("FY") {
        let digits: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
        if digits.len() == 4 {
            return Some(format!("FY{digits}"));
        }
    }
    let digits: String = s.chars().take_while(|c| c.is_ascii_digit()).collect();
    if digits.len() == 4 {
        return Some(format!("FY{digits}"));
    }
    None
}

#[derive(Clone)]
pub struct TaxClient {
    #[allow(dead_code)]
    http: reqwest::Client,
    /// Active fiscal year ("translation" slot in the original architecture)
    year: String,
}

#[derive(Debug, Clone)]
pub struct SearchHit {
    /// Encoded reference: "YEAR/REGION_ID"
    pub law_id: String,
    /// Year code, e.g. "FY2023"
    pub law_num: String,
    /// Display title, e.g. "東京都 (FY2023)"
    pub title: String,
    /// One-line summary (total budget + top category)
    pub snippet: String,
}

#[derive(Debug, Clone)]
pub struct LawDocument {
    pub law_id: String,
    pub title: String,
    pub law_num: String,
    /// Fully formatted body (used by the scripture pane)
    pub body: String,
    pub articles: Vec<Article>,
}

#[derive(Debug, Clone)]
pub struct Article {
    /// Category name, e.g. "民生費"
    pub header: String,
    pub body: String,
    pub start_line: usize,
}

#[derive(Debug, Clone)]
pub struct Revision {
    #[allow(dead_code)]
    pub revision_id: String,
    #[allow(dead_code)]
    pub law_title: String,
    pub amendment_law_title: String,
    pub amendment_law_num: String,
    pub amendment_promulgate_date: String,
    #[allow(dead_code)]
    pub amendment_enforcement_date: String,
    pub category: String,
    #[allow(dead_code)]
    pub repeal_status: String,
}

impl TaxClient {
    pub fn new() -> Result<Self> {
        let http = reqwest::Client::builder()
            .user_agent("deeptax/0.1 Rust TUI")
            .timeout(Duration::from_secs(120))
            .build()?;
        Ok(Self { http, year: DEFAULT_YEAR.to_string() })
    }

    #[allow(dead_code)]
    pub fn translation(&self) -> &str {
        &self.year
    }

    pub fn set_translation(&mut self, t: String) {
        self.year = t;
    }

    pub async fn search(&self, keyword: &str, limit: u32) -> Result<Vec<SearchHit>> {
        let q = keyword.trim();
        if q.is_empty() {
            return Ok(Vec::new());
        }

        // Direct region match (with optional year suffix)
        if let Some((region_id, year)) = parse_query(q) {
            let region = region_by_id(region_id).ok_or_else(|| anyhow!("unknown region"))?;
            return Ok(vec![SearchHit {
                law_id: format!("{}/{}", year, region_id),
                law_num: year.clone(),
                title: format!("{} ({})", region.name, year),
                snippet: format!(
                    "歳出総額 約 {} 億円 / 人口 約 {} 万人 — Enter で内訳を表示",
                    fmt_oku(region.total_oku), region.population_man
                ),
            }]);
        }

        // Substring search across region names, category names, and category descriptions.
        let q_lower = q.to_lowercase();
        let mut hits = Vec::new();
        let year = self.year.clone();

        // 1. Match regions by partial name (e.g. "県")
        for region in REGIONS {
            let hay = format!("{} {} {}", region.name, region.aliases.join(" "), region.id);
            if hay.to_lowercase().contains(&q_lower) {
                hits.push(SearchHit {
                    law_id: format!("{}/{}", year, region.id),
                    law_num: year.clone(),
                    title: format!("{} ({})", region.name, year),
                    snippet: format!(
                        "歳出 約 {} 億円・人口 {} 万人",
                        fmt_oku(region.total_oku), region.population_man
                    ),
                });
                if hits.len() >= limit as usize {
                    return Ok(hits);
                }
            }
        }

        // 2. Match categories — show top-3 regions by spending in that category
        for cat in CATEGORIES {
            let hay = format!("{} {} {}", cat.jp, cat.en, cat.description).to_lowercase();
            if hay.contains(&q_lower) {
                // Surface the top spenders for this category (by absolute 億円).
                let mut ranked: Vec<&Region> = REGIONS.iter().filter(|r| r.id != 0).collect();
                ranked.sort_by_key(|r| std::cmp::Reverse(category_spend_oku(r, cat)));
                for region in ranked.into_iter().take(3) {
                    hits.push(SearchHit {
                        law_id: format!("{}/{}", year, region.id),
                        law_num: year.clone(),
                        title: format!("{} の {} ({})", region.name, cat.jp, year),
                        snippet: format!(
                            "{} ≈ {} 億円 ({}% of {} 億円総歳出)",
                            cat.jp,
                            fmt_oku(category_spend_oku(region, cat)),
                            (cat.pref_share_bp / 100),
                            fmt_oku(region.total_oku)
                        ),
                    });
                    if hits.len() >= limit as usize {
                        return Ok(hits);
                    }
                }
            }
        }

        if hits.is_empty() {
            return Err(anyhow!(
                "「{q}」に一致する地域・項目が見つかりませんでした. 例: 東京都, 沖縄, 民生費, 教育費, 国"
            ));
        }
        Ok(hits)
    }

    pub async fn fetch_law(&self, law_id: &str) -> Result<LawDocument> {
        // law_id format: "YEAR/REGION_ID"
        let parts: Vec<&str> = law_id.split('/').collect();
        if parts.len() < 2 {
            return Err(anyhow!("invalid reference: {law_id}"));
        }
        let year = parts[0];
        let region_id: u32 = parts[1].parse().map_err(|_| anyhow!("parse region id"))?;
        let region = region_by_id(region_id)
            .ok_or_else(|| anyhow!("unknown region id: {region_id}"))?;

        let title = format!("{} の歳出 — {}", region.name, year);
        let mut body = String::new();
        body.push_str(&title);
        body.push_str("\n\n");
        body.push_str(&format!(
            "出典: 総務省 地方財政状況調査 / 財務省 一般会計予算 (概算)\n人口: 約 {} 万人 / 歳出総額: 約 {} 億円\n\n",
            region.population_man, fmt_oku(region.total_oku)
        ));

        let mut articles: Vec<Article> = Vec::new();

        if region.id == 0 {
            // 国の一般会計 — use NATIONAL_FY2023 as the canonical breakdown
            for (cat, oku, desc) in NATIONAL_FY2023 {
                let header = (*cat).to_string();
                let line = format!(
                    "{} ≈ {} 億円 — {}",
                    header,
                    fmt_oku(*oku),
                    desc
                );
                let start_line = body.lines().count();
                body.push_str(&line);
                body.push('\n');
                articles.push(Article {
                    header,
                    body: format!("約 {} 億円 — {}", fmt_oku(*oku), desc),
                    start_line,
                });
            }
        } else {
            // 都道府県 — derive per-category from share_bp × total_oku
            for cat in CATEGORIES {
                let oku = category_spend_oku(region, cat);
                let pct = cat.pref_share_bp as f64 / 100.0;
                let header = cat.jp.to_string();
                let line = format!(
                    "{} ≈ {} 億円 ({:.1}%) — {}",
                    header, fmt_oku(oku), pct, cat.description
                );
                let start_line = body.lines().count();
                body.push_str(&line);
                body.push('\n');
                articles.push(Article {
                    header,
                    body: format!("約 {} 億円 ({:.1}%) — {}", fmt_oku(oku), pct, cat.description),
                    start_line,
                });
            }
        }

        body.push_str(
            "\n注: 数値は概算値であり、地域差・年度差は実際の決算と異なる場合があります.\n",
        );
        body.push_str("AI に解説させるには `e` を押してください.\n");

        Ok(LawDocument {
            law_id: format!("{}/{}", year, region_id),
            title,
            law_num: year.to_string(),
            body,
            articles,
        })
    }

    pub async fn fetch_revisions(&self, _key: &str) -> Result<Vec<Revision>> {
        // "Translations" pane lists available fiscal years.
        let cur = self.year.clone();
        let mut out: Vec<Revision> = YEARS
            .iter()
            .map(|(code, full)| Revision {
                revision_id: code.to_string(),
                law_title: String::new(),
                amendment_law_title: full.to_string(),
                amendment_law_num: code.to_string(),
                amendment_promulgate_date: code.trim_start_matches("FY").to_string(),
                amendment_enforcement_date: String::new(),
                category: "会計年度".into(),
                repeal_status: String::new(),
            })
            .collect();
        out.sort_by(|a, b| {
            (b.amendment_law_num == cur)
                .cmp(&(a.amendment_law_num == cur))
                .then(b.amendment_law_num.cmp(&a.amendment_law_num))
        });
        Ok(out)
    }
}

fn category_spend_oku(region: &Region, cat: &Category) -> u32 {
    // Different mix for 国 — but the 国 path uses NATIONAL_FY2023 so this only
    // ever runs for 都道府県.
    ((region.total_oku as u64 * cat.pref_share_bp as u64) / 10_000) as u32
}

fn fmt_oku(oku: u32) -> String {
    if oku >= 10_000 {
        let cho = oku / 10_000;
        let rem = oku % 10_000;
        format!("{cho}兆{rem:04}")
    } else {
        format!("{oku}")
    }
}

// Small Arc shim to keep the module self-contained even if future revisions
// want lazy/cached state. Currently unused.
#[allow(dead_code)]
fn _arc_placeholder<T>(t: T) -> Arc<T> {
    Arc::new(t)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn region_count_is_48() {
        assert_eq!(REGIONS.len(), 48, "国 + 47 都道府県");
    }

    #[test]
    fn parse_query_recognises_tokyo() {
        let (id, year) = parse_query("東京都").unwrap();
        assert_eq!(id, 13);
        assert_eq!(year, "FY2023");
    }

    #[test]
    fn parse_query_recognises_year_suffix() {
        let (id, year) = parse_query("Osaka FY2022").unwrap();
        assert_eq!(id, 27);
        assert_eq!(year, "FY2022");
    }

    #[tokio::test]
    async fn search_region_returns_hit() {
        let c = TaxClient::new().unwrap();
        let hits = c.search("東京都", 5).await.unwrap();
        assert!(!hits.is_empty());
        assert!(hits[0].title.contains("東京都"));
    }

    #[tokio::test]
    async fn search_category_returns_hits() {
        let c = TaxClient::new().unwrap();
        let hits = c.search("民生費", 5).await.unwrap();
        assert!(!hits.is_empty());
    }

    #[tokio::test]
    async fn fetch_national_budget() {
        let c = TaxClient::new().unwrap();
        let doc = c.fetch_law("FY2023/0").await.unwrap();
        assert!(doc.articles.len() >= 10);
        assert!(doc.body.contains("社会保障"));
    }

    #[tokio::test]
    async fn fetch_prefecture_budget() {
        let c = TaxClient::new().unwrap();
        let doc = c.fetch_law("FY2023/13").await.unwrap();
        assert_eq!(doc.articles.len(), CATEGORIES.len());
        assert!(doc.body.contains("東京都"));
    }
}
