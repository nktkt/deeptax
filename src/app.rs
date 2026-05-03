use crate::tax::{TaxClient, LawDocument, SearchHit};
use crate::deepseek::{ChatMessage, DeepSeekClient, StreamEvent};
use crate::event::AppEvent;
use crate::history::{self, Conversation, History};
use crate::i18n::{self, Lang, Strings, LANGS};
use crate::suggest;
use tokio::sync::mpsc;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    LangSelect,
    Main,
    History,
    ArticleList,
    ModelSelect,
    Help,
    Revisions,
}

/// (id, 短い説明)
pub const MODELS: &[(&str, &str)] = &[
    ("deepseek-chat",     "汎用チャット (高速・非思考)"),
    ("deepseek-reasoner", "推論モード (思考あり)"),
    ("deepseek-v4-flash", "v4 Flash (新命名・軽量高速)"),
    ("deepseek-v4-pro",   "v4 Pro (新命名・高性能)"),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Normal,
    SearchInput,
    RenameInput,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Focus {
    Results,
    Law,
    Explanation,
    Question,
}

pub struct App {
    pub screen: Screen,
    pub lang: Lang,
    pub lang_idx: usize,

    pub mode: Mode,
    pub focus: Focus,

    pub query: String,
    pub status: String,
    pub searching: bool,

    pub suggestions: Vec<String>,
    pub suggestion_idx: Option<usize>,
    pub search_history: Vec<String>,

    pub results: Vec<SearchHit>,
    pub selected: usize,

    pub law: Option<LawDocument>,
    pub law_loading: bool,
    pub law_scroll: u16,
    pub article_idx: Option<usize>,

    pub explanation: String,
    pub streaming: bool,
    pub explain_scroll: u16,

    pub question: String,
    pub history: History,
    pub history_idx: usize,
    pub current_conv: Option<Conversation>,

    pub picker_filter: String,
    pub picker_idx: usize,

    pub model_idx: usize,

    pub help_scroll: u16,
    pub revisions: Option<Vec<crate::tax::Revision>>,
    #[allow(dead_code)]
    pub revisions_loading: bool,
    pub revisions_idx: usize,

    pub in_law_search_active: bool,
    pub in_law_query: String,
    pub in_law_match_idx: usize,
    pub in_law_matches: Vec<usize>,

    pub spinner_tick: u32,

    pub rename_buf: String,

    pub should_quit: bool,

    pub tax: TaxClient,
    pub deepseek: DeepSeekClient,
    pub tx: mpsc::Sender<AppEvent>,
}

impl App {
    pub fn new(
        tax: TaxClient,
        deepseek: DeepSeekClient,
        history: History,
        tx: mpsc::Sender<AppEvent>,
    ) -> Self {
        let mut app = Self {
            screen: Screen::LangSelect,
            lang: Lang::Ja,
            lang_idx: 0,
            mode: Mode::Normal,
            focus: Focus::Results,
            query: String::new(),
            status: String::new(),
            searching: false,
            suggestions: Vec::new(),
            suggestion_idx: None,
            search_history: history::load_search_history(),
            results: Vec::new(),
            selected: 0,
            law: None,
            law_loading: false,
            law_scroll: 0,
            article_idx: None,
            explanation: String::new(),
            streaming: false,
            explain_scroll: 0,
            question: String::new(),
            history,
            history_idx: 0,
            current_conv: None,
            picker_filter: String::new(),
            picker_idx: 0,
            model_idx: 0,
            help_scroll: 0,
            revisions: None,
            revisions_loading: false,
            revisions_idx: 0,
            in_law_search_active: false,
            in_law_query: String::new(),
            in_law_match_idx: 0,
            in_law_matches: Vec::new(),
            spinner_tick: 0,
            rename_buf: String::new(),
            should_quit: false,
            tax,
            deepseek,
            tx,
        };
        app.update_suggestions();
        app
    }

    pub fn s(&self) -> &'static Strings {
        i18n::s(self.lang)
    }

    // ---------- LangSelect ----------

    pub fn confirm_lang(&mut self) {
        self.lang = LANGS[self.lang_idx].0;
        self.tax
            .set_translation(crate::tax::default_year_for(self.lang).to_string());
        self.screen = Screen::Main;
        self.mode = Mode::SearchInput;
        self.status = self.s().status_initial.to_string();
    }

    pub fn move_lang(&mut self, delta: isize) {
        let n = LANGS.len() as isize;
        let mut next = self.lang_idx as isize + delta;
        if next < 0 {
            next += n;
        }
        if next >= n {
            next -= n;
        }
        self.lang_idx = next as usize;
    }

    // ---------- Suggestions ----------

    pub fn update_suggestions(&mut self) {
        self.suggestions = suggest::suggest(&self.query, &self.search_history, 8);
        self.suggestion_idx = None;
    }

    pub fn suggest_move(&mut self, delta: isize) {
        if self.suggestions.is_empty() {
            self.suggestion_idx = None;
            return;
        }
        let n = self.suggestions.len() as isize;
        let cur = self.suggestion_idx.map(|i| i as isize).unwrap_or(-1);
        let mut next = cur + delta;
        if next < 0 {
            self.suggestion_idx = None;
            return;
        }
        if next >= n {
            next = n - 1;
        }
        self.suggestion_idx = Some(next as usize);
    }

    pub fn accept_suggestion(&mut self) {
        if let Some(i) = self.suggestion_idx {
            if let Some(s) = self.suggestions.get(i).cloned() {
                self.query = s;
                self.update_suggestions();
            }
        }
    }

    // ---------- async event sink ----------

    pub fn on_event(&mut self, ev: AppEvent) {
        match ev {
            AppEvent::SearchOk(hits) => {
                self.searching = false;
                self.status = self.s().status_search_ok.replace("{n}", &hits.len().to_string());
                self.results = hits;
                self.selected = 0;
                self.focus = Focus::Results;
            }
            AppEvent::SearchErr(e) => {
                self.searching = false;
                self.status = self.s().status_search_err.replace("{e}", &e);
            }
            AppEvent::LawOk(doc) => {
                self.law_loading = false;
                self.status = self.s().status_law_ok.replace("{t}", &doc.title);
                self.law_scroll = 0;
                self.article_idx = None;
                self.law = Some(*doc);
                self.focus = Focus::Law;
            }
            AppEvent::LawErr(e) => {
                self.law_loading = false;
                self.status = self.s().status_law_err.replace("{e}", &e);
            }
            AppEvent::RevisionsOk(rev) => {
                self.revisions_loading = false;
                self.status = format!("翻訳 {} 件", rev.len());
                self.revisions_idx = 0;
                self.revisions = Some(rev);
            }
            AppEvent::RevisionsErr(e) => {
                self.revisions_loading = false;
                self.status = format!("翻訳一覧の取得に失敗: {e}");
            }
            AppEvent::Delta(s) => {
                self.explanation.push_str(&s);
            }
            AppEvent::StreamDone => {
                self.streaming = false;
                self.commit_assistant_turn();
                self.status = self.s().status_explain_ok.to_string();
            }
            AppEvent::StreamErr(e) => {
                self.streaming = false;
                self.status = self.s().status_explain_err.replace("{e}", &e);
                if !self.explanation.is_empty() {
                    self.commit_assistant_turn();
                }
            }
        }
    }

    fn commit_assistant_turn(&mut self) {
        let buf = std::mem::take(&mut self.explanation);
        if buf.trim().is_empty() {
            return;
        }
        if let Some(conv) = self.current_conv.as_mut() {
            conv.messages.push(ChatMessage {
                role: "assistant".into(),
                content: buf,
            });
            conv.touch();
            if let Err(e) = self.history.save(conv) {
                self.status = format!("save error: {e:#}");
            }
        }
    }

    // ---------- search / law ----------

    pub fn start_search(&mut self) {
        let q = self.query.trim().to_string();
        if q.is_empty() {
            self.status = self.s().status_empty.to_string();
            return;
        }
        if !self.search_history.iter().any(|h| h == &q) {
            self.search_history.push(q.clone());
            if self.search_history.len() > 50 {
                self.search_history.remove(0);
            }
            let _ = history::save_search_history(&self.search_history);
        }
        self.searching = true;
        // Short queries trigger a one-time full-translation download for local
        // search; flag that in the status line so the user knows why it might
        // pause briefly the first time.
        self.status = if q.chars().count() < 3 {
            format!(
                "{} (短いクエリ → ローカル全文検索)",
                self.s().status_searching.replace("{q}", &q)
            )
        } else {
            self.s().status_searching.replace("{q}", &q)
        };
        let tax = self.tax.clone();
        let tx = self.tx.clone();
        tokio::spawn(async move {
            let res = tax.search(&q, 30).await;
            let ev = match res {
                Ok(hits) => AppEvent::SearchOk(hits),
                Err(e) => AppEvent::SearchErr(format!("{e:#}")),
            };
            let _ = tx.send(ev).await;
        });
    }

    pub fn open_selected(&mut self) {
        let Some(hit) = self.results.get(self.selected).cloned() else {
            return;
        };
        self.law_loading = true;
        self.status = self.s().status_law_load.replace("{t}", &hit.title);
        let tax = self.tax.clone();
        let tx = self.tx.clone();
        tokio::spawn(async move {
            let res = tax.fetch_law(&hit.law_id).await;
            let ev = match res {
                Ok(doc) => AppEvent::LawOk(Box::new(doc)),
                Err(e) => AppEvent::LawErr(format!("{e:#}")),
            };
            let _ = tx.send(ev).await;
        });
    }

    // ---------- Article selection ----------

    pub fn next_article(&mut self) {
        let Some(n_articles) = self.law.as_ref().map(|l| l.articles.len()) else { return };
        if n_articles == 0 {
            return;
        }
        let next = match self.article_idx {
            None => 0,
            Some(i) => (i + 1).min(n_articles - 1),
        };
        self.article_idx = Some(next);
        self.scroll_to_article();
        let header = self
            .law
            .as_ref()
            .and_then(|l| l.articles.get(next))
            .map(|a| a.header.clone())
            .unwrap_or_default();
        self.status = self.s().status_article_sel.replace("{h}", &header);
    }

    pub fn prev_article(&mut self) {
        let Some(n_articles) = self.law.as_ref().map(|l| l.articles.len()) else { return };
        if n_articles == 0 {
            return;
        }
        let next = match self.article_idx {
            None => 0,
            Some(0) => 0,
            Some(i) => i - 1,
        };
        self.article_idx = Some(next);
        self.scroll_to_article();
        let header = self
            .law
            .as_ref()
            .and_then(|l| l.articles.get(next))
            .map(|a| a.header.clone())
            .unwrap_or_default();
        self.status = self.s().status_article_sel.replace("{h}", &header);
    }

    pub fn clear_article_selection(&mut self) {
        if self.article_idx.is_some() {
            self.article_idx = None;
            self.status = self.s().status_article_clr.to_string();
        }
    }

    // ---------- Export / Copy (y / Y) ----------

    pub fn copy_conversation_to_clipboard(&mut self) {
        let Some(conv) = &self.current_conv else {
            self.status = "コピーする会話がありません".to_string();
            return;
        };
        let md = conversation_to_markdown(conv);
        match arboard::Clipboard::new().and_then(|mut cb| cb.set_text(md)) {
            Ok(_) => self.status = "クリップボードにコピーしました (Markdown)".to_string(),
            Err(e) => self.status = format!("クリップボードコピー失敗: {e}"),
        }
    }

    pub fn export_conversation_to_file(&mut self) {
        let Some(conv) = &self.current_conv else {
            self.status = "エクスポートする会話がありません".to_string();
            return;
        };
        let dir = match std::env::var_os("HOME") {
            Some(h) => std::path::PathBuf::from(h).join("Documents/deeptax"),
            None => std::path::PathBuf::from("./deeptax_exports"),
        };
        if let Err(e) = std::fs::create_dir_all(&dir) {
            self.status = format!("ディレクトリ作成失敗: {e}");
            return;
        }
        let safe_title: String = conv
            .title()
            .chars()
            .map(|c| if matches!(c, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|') { '_' } else { c })
            .collect();
        let path = dir.join(format!("{}_{}.md", safe_title, conv.id));
        match std::fs::write(&path, conversation_to_markdown(conv)) {
            Ok(_) => self.status = format!("エクスポート完了: {}", path.display()),
            Err(e) => self.status = format!("ファイル書き込み失敗: {e}"),
        }
    }

    // ---------- Conversation rename (history screen, r) ----------

    pub fn begin_rename(&mut self) {
        if self.history.items.get(self.history_idx).is_none() {
            return;
        }
        self.rename_buf = self
            .history
            .items
            .get(self.history_idx)
            .map(|c| c.title())
            .unwrap_or_default();
        self.mode = Mode::RenameInput;
    }

    pub fn cancel_rename(&mut self) {
        self.mode = Mode::Normal;
        self.rename_buf.clear();
    }

    pub fn submit_rename(&mut self) {
        let new_title = self.rename_buf.trim().to_string();
        self.mode = Mode::Normal;
        self.rename_buf.clear();
        let Some(conv) = self.history.items.get_mut(self.history_idx) else {
            return;
        };
        conv.custom_title = if new_title.is_empty() { None } else { Some(new_title) };
        conv.touch();
        let saved = conv.clone();
        if let Err(e) = self.history.save(&saved) {
            self.status = format!("リネーム保存失敗: {e:#}");
        } else {
            self.status = "リネームしました".to_string();
            // 現在表示中の会話なら反映
            if let Some(cur) = self.current_conv.as_mut() {
                if cur.id == saved.id {
                    cur.custom_title = saved.custom_title.clone();
                }
            }
        }
    }

    // ---------- Help (? key) ----------

    pub fn open_help(&mut self) {
        self.screen = Screen::Help;
        self.help_scroll = 0;
    }

    pub fn close_help(&mut self) {
        self.screen = Screen::Main;
    }

    pub fn scroll_help(&mut self, delta: i32) {
        let n = self.help_scroll as i32 + delta;
        self.help_scroll = n.clamp(0, u16::MAX as i32) as u16;
    }

    // ---------- Revisions (r key) ----------

    pub fn open_revisions(&mut self) {
        let Some(law) = self.law.clone() else {
            self.status = self.s().status_no_law.to_string();
            return;
        };
        self.screen = Screen::Revisions;
        self.revisions_loading = true;
        self.revisions = None;
        self.revisions_idx = 0;
        self.status = "翻訳一覧を取得中…".to_string();
        let key = if !law.law_num.is_empty() {
            law.law_num.clone()
        } else {
            law.law_id.clone()
        };
        let tax = self.tax.clone();
        let tx = self.tx.clone();
        tokio::spawn(async move {
            let res = tax.fetch_revisions(&key).await;
            let ev = match res {
                Ok(rev) => AppEvent::RevisionsOk(rev),
                Err(e) => AppEvent::RevisionsErr(format!("{e:#}")),
            };
            let _ = tx.send(ev).await;
        });
    }

    pub fn close_revisions(&mut self) {
        self.screen = Screen::Main;
    }

    pub fn revisions_move(&mut self, delta: isize) {
        let Some(r) = &self.revisions else { return };
        if r.is_empty() { return; }
        let n = r.len() as isize;
        let mut next = self.revisions_idx as isize + delta;
        if next < 0 { next = 0; }
        if next >= n { next = n - 1; }
        self.revisions_idx = next as usize;
    }

    /// Apply the highlighted translation as the active one and reload the
    /// currently-open chapter in it (if any).
    pub fn revisions_select(&mut self) {
        let Some(rev) = self
            .revisions
            .as_ref()
            .and_then(|r| r.get(self.revisions_idx))
            .cloned()
        else {
            return;
        };
        if rev.amendment_law_num.is_empty() {
            return;
        }
        self.tax.set_translation(rev.amendment_law_num.clone());
        self.status = format!(
            "翻訳を切替: {} ({})",
            rev.amendment_law_num, rev.amendment_law_title
        );
        self.screen = Screen::Main;

        // Reload the currently-open chapter in the new translation, if any
        if let Some(law) = self.law.clone() {
            let parts: Vec<&str> = law.law_id.split('/').collect();
            if parts.len() >= 3 {
                let new_id = format!("{}/{}/{}", rev.amendment_law_num, parts[1], parts[2]);
                self.law_loading = true;
                let tax = self.tax.clone();
                let tx = self.tx.clone();
                tokio::spawn(async move {
                    let res = tax.fetch_law(&new_id).await;
                    let ev = match res {
                        Ok(doc) => AppEvent::LawOk(Box::new(doc)),
                        Err(e) => AppEvent::LawErr(format!("{e:#}")),
                    };
                    let _ = tx.send(ev).await;
                });
            }
        }
    }

    // ---------- In-law search (Ctrl-F) ----------

    pub fn open_in_law_search(&mut self) {
        if self.law.is_none() {
            self.status = self.s().status_no_law.to_string();
            return;
        }
        self.in_law_search_active = true;
        self.in_law_query.clear();
        self.in_law_matches.clear();
        self.in_law_match_idx = 0;
    }

    pub fn close_in_law_search(&mut self) {
        self.in_law_search_active = false;
    }

    pub fn in_law_search_input(&mut self, c: char) {
        self.in_law_query.push(c);
        self.recompute_in_law_matches();
    }

    pub fn in_law_search_backspace(&mut self) {
        self.in_law_query.pop();
        self.recompute_in_law_matches();
    }

    pub fn in_law_next_match(&mut self) {
        if self.in_law_matches.is_empty() { return; }
        self.in_law_match_idx = (self.in_law_match_idx + 1) % self.in_law_matches.len();
        self.scroll_to_in_law_match();
    }

    pub fn in_law_prev_match(&mut self) {
        if self.in_law_matches.is_empty() { return; }
        let n = self.in_law_matches.len();
        self.in_law_match_idx = (self.in_law_match_idx + n - 1) % n;
        self.scroll_to_in_law_match();
    }

    fn recompute_in_law_matches(&mut self) {
        self.in_law_matches.clear();
        self.in_law_match_idx = 0;
        let q = self.in_law_query.trim();
        if q.is_empty() { return; }
        let Some(law) = &self.law else { return };
        for (i, line) in law.body.lines().enumerate() {
            if line.contains(q) {
                self.in_law_matches.push(i);
            }
        }
        self.scroll_to_in_law_match();
    }

    fn scroll_to_in_law_match(&mut self) {
        if let Some(&line_idx) = self.in_law_matches.get(self.in_law_match_idx) {
            self.law_scroll = (line_idx as u16).saturating_sub(2);
        }
    }

    // ---------- Model picker (m key) ----------

    pub fn open_model_picker(&mut self) {
        // Highlight the currently active model in the picker
        let cur = self.deepseek.model();
        self.model_idx = MODELS
            .iter()
            .position(|(id, _)| *id == cur)
            .unwrap_or(0);
        self.screen = Screen::ModelSelect;
    }

    pub fn close_model_picker(&mut self) {
        self.screen = Screen::Main;
    }

    pub fn model_picker_move(&mut self, delta: isize) {
        let n = MODELS.len() as isize;
        if n == 0 {
            return;
        }
        let mut next = self.model_idx as isize + delta;
        if next < 0 {
            next = 0;
        }
        if next >= n {
            next = n - 1;
        }
        self.model_idx = next as usize;
    }

    pub fn model_picker_confirm(&mut self) {
        let Some((id, _)) = MODELS.get(self.model_idx).copied() else {
            return;
        };
        self.deepseek.set_model(id.to_string());
        let _ = history::save_model_pref(id);
        self.screen = Screen::Main;
        self.status = format!("モデルを切替 (永続化): {id}");
    }

    // ---------- Article picker (a key) ----------

    pub fn open_article_picker(&mut self) {
        let Some(law) = &self.law else {
            self.status = self.s().status_no_law.to_string();
            return;
        };
        if law.articles.is_empty() {
            self.status = "(この章には節がありません)".to_string();
            return;
        }
        self.screen = Screen::ArticleList;
        self.picker_filter.clear();
        self.picker_idx = self.article_idx.unwrap_or(0);
    }

    pub fn close_article_picker(&mut self) {
        self.screen = Screen::Main;
    }

    /// 現在のフィルタにマッチする条のインデックス一覧を返す。
    pub fn picker_filtered(&self) -> Vec<usize> {
        let Some(law) = &self.law else { return Vec::new() };
        let q = self.picker_filter.trim();
        if q.is_empty() {
            return (0..law.articles.len()).collect();
        }
        law.articles
            .iter()
            .enumerate()
            .filter(|(_, a)| a.header.contains(q) || a.body.contains(q))
            .map(|(i, _)| i)
            .collect()
    }

    pub fn picker_move(&mut self, delta: isize) {
        let filt = self.picker_filtered();
        if filt.is_empty() {
            return;
        }
        let n = filt.len() as isize;
        let cur_pos = filt
            .iter()
            .position(|&i| i == self.picker_idx)
            .map(|p| p as isize)
            .unwrap_or(0);
        let mut next = cur_pos + delta;
        if next < 0 {
            next = 0;
        }
        if next >= n {
            next = n - 1;
        }
        self.picker_idx = filt[next as usize];
    }

    pub fn picker_confirm(&mut self) {
        let filt = self.picker_filtered();
        if filt.is_empty() {
            return;
        }
        if !filt.contains(&self.picker_idx) {
            self.picker_idx = filt[0];
        }
        self.article_idx = Some(self.picker_idx);
        self.screen = Screen::Main;
        self.scroll_to_article();
        let header = self
            .law
            .as_ref()
            .and_then(|l| l.articles.get(self.picker_idx))
            .map(|a| a.header.clone())
            .unwrap_or_default();
        self.status = self.s().status_article_sel.replace("{h}", &header);
        self.focus = Focus::Law;
    }

    pub fn picker_filter_push(&mut self, c: char) {
        self.picker_filter.push(c);
        if let Some(&first) = self.picker_filtered().first() {
            self.picker_idx = first;
        }
    }

    pub fn picker_filter_pop(&mut self) {
        self.picker_filter.pop();
        if let Some(&first) = self.picker_filtered().first() {
            self.picker_idx = first;
        }
    }

    fn scroll_to_article(&mut self) {
        let Some(law) = &self.law else { return };
        if let Some(i) = self.article_idx {
            if let Some(a) = law.articles.get(i) {
                self.law_scroll = a.start_line.saturating_sub(2) as u16;
            }
        }
    }

    // ---------- DeepSeek (initial explanation = new conversation) ----------

    pub fn explain_current(&mut self) {
        let Some(law) = self.law.clone() else {
            self.status = self.s().status_no_law.to_string();
            return;
        };
        if self.streaming {
            return;
        }

        let lang_name = i18n::english_name(self.lang);
        let (system, user, status_msg) = if let Some(idx) = self.article_idx {
            let Some(article) = law.articles.get(idx) else {
                self.status = self.s().status_no_law.to_string();
                return;
            };
            let sys = format!(
                "You are a Japanese public-finance analyst. The user is examining a SPECIFIC expense category in a region's budget. Explain (1) what this category covers in concrete terms (programs, services, beneficiaries), (2) how the amount compares to national averages and to neighbouring or peer regions, (3) why it might be high or low for this region given its demographics, geography, or policy priorities, (4) the main funding sources (国庫支出金, 地方交付税, 地方税, 地方債) typically used. Cite known figures from 総務省 地方財政状況調査 / 財務省 一般会計予算 where relevant. Note that the embedded numbers are concise approximations, not official decisive accounts. Use Markdown headings. Reply ENTIRELY in {lang_name}."
            );
            let usr = format!(
                "## 対象\n{} ({})\n\n## 注目している支出項目\n{}\n{}",
                law.title, law.law_num, article.header, article.body.trim_end()
            );
            let stat = self.s().status_explain_a
                .replace("{h}", &article.header)
                .replace("{t}", &law.title);
            (sys, usr, stat)
        } else {
            let sys = format!(
                "You are a Japanese public-finance analyst. The user provides a region's annual expenditure breakdown. Produce a concise analysis: (1) total scale and per-capita level, (2) which categories dominate and why (demographics, industry mix, geography), (3) notable contrasts vs. national averages, (4) main revenue sources that typically fund this kind of region (地方税, 地方交付税, 国庫支出金, 地方債), (5) one or two policy implications a citizen could reasonably draw. Cite known figures from 総務省 地方財政状況調査 / 財務省 一般会計予算 where relevant. Note that the embedded numbers are concise approximations. Use Markdown headings and end with a bulleted '主要ポイント' list. Reply ENTIRELY in {lang_name}."
            );
            let excerpt = truncate_chars(&law.body, 12000);
            let usr = format!(
                "## 対象\n{} ({})\n\n## 歳出内訳\n{}",
                law.title, law.law_num, excerpt
            );
            let stat = self.s().status_explain.replace("{t}", &law.title);
            (sys, usr, stat)
        };

        let mut conv = Conversation::new(
            self.lang,
            Some(law.law_id.clone()),
            Some(law.title.clone()),
            Some(law.law_num.clone()),
        );
        conv.messages.push(ChatMessage::system(system));
        conv.messages.push(ChatMessage::user(user));
        self.current_conv = Some(conv);

        self.explanation.clear();
        self.explain_scroll = 0;
        self.streaming = true;
        self.status = status_msg;

        self.spawn_stream();
    }

    // ---------- Question box ----------

    pub fn focus_question(&mut self) {
        if self.streaming {
            return;
        }
        self.focus = Focus::Question;
    }

    pub fn defocus_question(&mut self) {
        if self.focus == Focus::Question {
            self.focus = Focus::Explanation;
        }
    }

    pub fn submit_question(&mut self) {
        let q = self.question.trim().to_string();
        if q.is_empty() {
            return;
        }
        if self.streaming {
            return;
        }

        // 1. 既存の会話 → フォローアップ
        if self.current_conv.is_some() {
            self.question.clear();
            let conv = self.current_conv.as_mut().expect("checked above");
            conv.messages.push(ChatMessage::user(q));
            conv.touch();
            if let Err(e) = self.history.save(conv) {
                self.status = format!("save error: {e:#}");
            }
            self.explanation.clear();
            self.streaming = true;
            self.status = self.s().status_followup.to_string();
            self.spawn_stream();
            return;
        }

        // 2. 会話は無いが法令が開かれている → その質問で新会話を開始
        if let Some(law) = self.law.clone() {
            self.question.clear();

            let lang_name = i18n::english_name(self.lang);
            let (system, user, status_msg) = if let Some(idx) = self.article_idx {
                let Some(article) = law.articles.get(idx) else {
                    self.status = self.s().status_no_law.to_string();
                    return;
                };
                let sys = format!(
                    "You are a Japanese public-finance analyst. Answer the user's question about a SPECIFIC expense category in a regional budget. Be precise; cite known figures where relevant; flag uncertainty when the answer depends on year or assumptions. Use Markdown. Reply ENTIRELY in {lang_name}."
                );
                let usr = format!(
                    "## 対象\n{} ({})\n\n## 注目している支出項目\n{}\n{}\n\n## 質問\n{}",
                    law.title, law.law_num, article.header, article.body.trim_end(), q
                );
                let stat = self.s().status_explain_a
                    .replace("{h}", &article.header)
                    .replace("{t}", &law.title);
                (sys, usr, stat)
            } else {
                let sys = format!(
                    "You are a Japanese public-finance analyst. Answer the user's question about a region's annual budget breakdown. Be precise; cite known figures where relevant; flag uncertainty when the answer depends on year or assumptions. Use Markdown. Reply ENTIRELY in {lang_name}."
                );
                let excerpt = truncate_chars(&law.body, 12000);
                let usr = format!(
                    "## 対象\n{} ({})\n\n## 歳出内訳\n{}\n\n## 質問\n{}",
                    law.title, law.law_num, excerpt, q
                );
                let stat = self.s().status_explain.replace("{t}", &law.title);
                (sys, usr, stat)
            };

            let mut conv = Conversation::new(
                self.lang,
                Some(law.law_id.clone()),
                Some(law.title.clone()),
                Some(law.law_num.clone()),
            );
            conv.messages.push(ChatMessage::system(system));
            conv.messages.push(ChatMessage::user(user));
            self.current_conv = Some(conv);

            self.explanation.clear();
            self.explain_scroll = 0;
            self.streaming = true;
            self.status = status_msg;
            self.spawn_stream();
            return;
        }

        // 3. どちらも無い → 入力内容は保持してエラー表示。再送可。
        self.status = self.s().status_no_law.to_string();
    }

    fn spawn_stream(&self) {
        let Some(conv) = &self.current_conv else { return };
        let messages = conv.messages.clone();

        let (chunk_tx, mut chunk_rx) = mpsc::channel::<StreamEvent>(64);
        self.deepseek.stream_chat(messages, chunk_tx);

        let app_tx = self.tx.clone();
        tokio::spawn(async move {
            while let Some(ev) = chunk_rx.recv().await {
                let out = match ev {
                    StreamEvent::Delta(s) => AppEvent::Delta(s),
                    StreamEvent::Done => AppEvent::StreamDone,
                    StreamEvent::Error(e) => AppEvent::StreamErr(e),
                };
                if app_tx.send(out).await.is_err() {
                    break;
                }
            }
        });
    }

    // ---------- History browser ----------

    pub fn open_history(&mut self) {
        self.screen = Screen::History;
        if self.history_idx >= self.history.items.len() {
            self.history_idx = 0;
        }
    }

    pub fn close_history(&mut self) {
        self.screen = Screen::Main;
    }

    pub fn move_history(&mut self, delta: isize) {
        let n = self.history.items.len() as isize;
        if n == 0 {
            return;
        }
        let mut next = self.history_idx as isize + delta;
        if next < 0 {
            next = 0;
        }
        if next >= n {
            next = n - 1;
        }
        self.history_idx = next as usize;
    }

    pub fn load_selected_history(&mut self) {
        let Some(conv) = self.history.items.get(self.history_idx).cloned() else {
            return;
        };
        self.lang = conv.lang;
        self.explanation.clear();
        self.explain_scroll = 0;
        self.streaming = false;
        let title = conv.title();
        self.current_conv = Some(conv);
        self.screen = Screen::Main;
        self.focus = Focus::Explanation;
        self.status = self.s().status_loaded_conv.replace("{t}", &title);
    }

    pub fn delete_selected_history(&mut self) {
        if self.history.items.is_empty() {
            return;
        }
        let removed_id = self
            .history
            .items
            .get(self.history_idx)
            .map(|c| c.id.clone());
        if let Err(e) = self.history.delete(self.history_idx) {
            self.status = format!("delete error: {e:#}");
            return;
        }
        if let (Some(rid), Some(cur)) = (removed_id, &self.current_conv) {
            if cur.id == rid {
                self.current_conv = None;
                self.explanation.clear();
            }
        }
        if self.history_idx >= self.history.items.len() && self.history_idx > 0 {
            self.history_idx -= 1;
        }
        self.status = self.s().status_deleted.to_string();
    }

    // ---------- Misc movement ----------

    pub fn move_selection(&mut self, delta: isize) {
        if self.results.is_empty() {
            return;
        }
        let len = self.results.len() as isize;
        let mut next = self.selected as isize + delta;
        if next < 0 {
            next = 0;
        }
        if next >= len {
            next = len - 1;
        }
        self.selected = next as usize;
    }

    pub fn scroll_law(&mut self, delta: i32) {
        self.law_scroll = scroll_apply(self.law_scroll, delta);
    }

    pub fn scroll_explain(&mut self, delta: i32) {
        self.explain_scroll = scroll_apply(self.explain_scroll, delta);
    }

    pub fn cycle_focus(&mut self) {
        self.focus = match self.focus {
            Focus::Results => Focus::Law,
            Focus::Law => Focus::Explanation,
            Focus::Explanation => Focus::Question,
            Focus::Question => Focus::Results,
        };
    }
}

fn scroll_apply(cur: u16, delta: i32) -> u16 {
    let next = cur as i32 + delta;
    if next < 0 {
        0
    } else if next > u16::MAX as i32 {
        u16::MAX
    } else {
        next as u16
    }
}

fn conversation_to_markdown(conv: &Conversation) -> String {
    use std::fmt::Write;
    let mut out = String::new();
    writeln!(out, "# {}", conv.title()).ok();
    if let Some(t) = &conv.law_title {
        writeln!(out, "_{} ({})_", t, conv.law_num.clone().unwrap_or_default()).ok();
    }
    writeln!(out, "\n_Saved: {}_  _Language: {:?}_\n", conv.updated_at, conv.lang).ok();
    writeln!(out, "---").ok();
    for msg in &conv.messages {
        if msg.role == "system" {
            continue;
        }
        if msg.role == "user" {
            writeln!(out, "\n## あなた\n").ok();
        } else if msg.role == "assistant" {
            writeln!(out, "\n## DeepSeek\n").ok();
        }
        writeln!(out, "{}", msg.content).ok();
    }
    out
}

fn truncate_chars(s: &str, max: usize) -> String {
    let mut out = String::new();
    let mut count = 0;
    for ch in s.chars() {
        if count >= max {
            out.push_str("\n...(truncated)...");
            break;
        }
        out.push(ch);
        count += 1;
    }
    out
}
