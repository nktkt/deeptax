use crate::app::{App, Focus, Mode, Screen};
use crate::i18n::LANGS;
use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, List, ListItem, ListState, Paragraph, Wrap},
    Frame,
};
use unicode_width::UnicodeWidthStr;

// ===================== Theme =====================
// 主色 #2B4593 と前後のシェード (RGB)
const PRIMARY:       Color = Color::Rgb(0x2B, 0x45, 0x93); // #2B4593 — brand
const PRIMARY_LIGHT: Color = Color::Rgb(0x6B, 0x85, 0xCB); // 視認性のため fg 用に明るく
const PRIMARY_DARK:  Color = Color::Rgb(0x1B, 0x2D, 0x5E); // 控えめなハイライト bg 用

pub fn draw(f: &mut Frame, app: &App) {
    match app.screen {
        Screen::LangSelect => draw_lang_select(f, app),
        Screen::Main => {
            draw_main(f, app);
            if app.mode == Mode::SearchInput && !app.suggestions.is_empty() {
                draw_suggestions(f, app);
            }
        }
        Screen::History => {
            draw_main(f, app);
            draw_history_overlay(f, app);
        }
        Screen::ArticleList => {
            draw_main(f, app);
            draw_article_picker(f, app);
        }
        Screen::ModelSelect => {
            draw_main(f, app);
            draw_model_picker(f, app);
        }
        Screen::Help => {
            draw_main(f, app);
            draw_help_overlay(f, app);
        }
        Screen::Revisions => {
            draw_main(f, app);
            draw_revisions_overlay(f, app);
        }
    }
}

fn draw_help_overlay(f: &mut Frame, app: &App) {
    let area = f.area();
    let w: u16 = 70.min(area.width.saturating_sub(4));
    let h: u16 = (area.height.saturating_mul(8) / 10).max(15);
    let x = area.x + area.width.saturating_sub(w) / 2;
    let y = area.y + area.height.saturating_sub(h) / 2;
    let rect = Rect { x, y, width: w, height: h };

    f.render_widget(Clear, rect);

    let block = Block::default()
        .borders(Borders::ALL)
        .title(" ヘルプ — キーバインド ")
        .border_style(Style::default().fg(PRIMARY_LIGHT).add_modifier(Modifier::BOLD));
    f.render_widget(block, rect);

    let inner = Rect {
        x: rect.x + 2,
        y: rect.y + 1,
        width: rect.width.saturating_sub(4),
        height: rect.height.saturating_sub(2),
    };
    let parts = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(0), Constraint::Length(1)])
        .split(inner);

    let mut lines: Vec<Line<'static>> = Vec::new();
    let section = |title: &str| -> Line<'static> {
        Line::from(Span::styled(
            format!("▸ {title}"),
            Style::default().fg(PRIMARY_LIGHT).add_modifier(Modifier::BOLD),
        ))
    };
    let row = |key: &str, desc: &str| -> Line<'static> {
        Line::from(vec![
            Span::styled(
                format!("  {:<10}", key),
                Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD),
            ),
            Span::styled(desc.to_string(), Style::default().fg(Color::Gray)),
        ])
    };

    lines.push(section("検索 (左ペイン)"));
    lines.push(row("/", "検索バーへ入力"));
    lines.push(row("↓ ↑", "サジェスト候補移動"));
    lines.push(row("Tab", "サジェストを挿入"));
    lines.push(row("Enter", "検索実行 / 結果から章を開く"));
    lines.push(Line::from(""));

    lines.push(section("聖書本文 (右上)"));
    lines.push(row("j k ↓ ↑", "スクロール (3行)"));
    lines.push(row("d u", "高速スクロール (15行)"));
    lines.push(row("] [", "次/前の節へジャンプ"));
    lines.push(row("a", "節選択ピッカー (fzf風)"));
    lines.push(row("c", "節の選択を解除"));
    lines.push(row("Ctrl-F", "本文内インクリメンタル検索"));
    lines.push(row("n N", "検索の次/前マッチへ"));
    lines.push(row("r", "翻訳一覧を表示"));
    lines.push(Line::from(""));

    lines.push(section("DeepSeek 解説 (右下)"));
    lines.push(row("e", "選択中の節 or 章全体を解説"));
    lines.push(row("f", "質問ボックスにフォーカス"));
    lines.push(row("Tab", "ペイン巡回 (Question を含む)"));
    lines.push(row("Enter", "質問送信 (フォーカス時)"));
    lines.push(row("Esc", "質問ボックスからフォーカス解除"));
    lines.push(Line::from(""));

    lines.push(section("会話 / 履歴 / 設定"));
    lines.push(row("H", "会話履歴ブラウザ"));
    lines.push(row("  ・H内 r", "選択中の会話をリネーム"));
    lines.push(row("  ・H内 x", "選択中の会話を削除"));
    lines.push(row("y", "会話を Markdown としてクリップボードにコピー"));
    lines.push(row("Y", "会話を ~/Documents/deeptax/ にエクスポート"));
    lines.push(row("m", "DeepSeek モデルを切替 (永続化)"));
    lines.push(row("?", "このヘルプ"));
    lines.push(row("q / Ctrl-C", "終了"));

    let p = Paragraph::new(lines)
        .scroll((app.help_scroll, 0))
        .wrap(Wrap { trim: false });
    f.render_widget(p, parts[0]);

    let hint = Paragraph::new(Span::styled(
        " ↑/↓ スクロール · Esc / ? / q で閉じる ",
        Style::default().fg(Color::DarkGray),
    ));
    f.render_widget(hint, parts[1]);
}

fn draw_revisions_overlay(f: &mut Frame, app: &App) {
    let area = f.area();
    let w: u16 = 80.min(area.width.saturating_sub(4));
    let h: u16 = (area.height.saturating_mul(8) / 10).max(15);
    let x = area.x + area.width.saturating_sub(w) / 2;
    let y = area.y + area.height.saturating_sub(h) / 2;
    let rect = Rect { x, y, width: w, height: h };

    f.render_widget(Clear, rect);

    let title = if app.revisions_loading {
        " 翻訳一覧 [読み込み中…] "
    } else {
        " 翻訳一覧 "
    };
    let block = Block::default()
        .borders(Borders::ALL)
        .title(title)
        .border_style(Style::default().fg(PRIMARY_LIGHT).add_modifier(Modifier::BOLD));
    f.render_widget(block, rect);

    let inner = Rect {
        x: rect.x + 2,
        y: rect.y + 1,
        width: rect.width.saturating_sub(4),
        height: rect.height.saturating_sub(2),
    };
    let parts = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(0), Constraint::Length(1)])
        .split(inner);

    if app.revisions_loading {
        let p = Paragraph::new(Span::styled(
            "  bolls.life から翻訳一覧を取得しています…",
            Style::default().fg(Color::DarkGray),
        ));
        f.render_widget(p, parts[0]);
    } else if let Some(revs) = &app.revisions {
        if revs.is_empty() {
            let p = Paragraph::new(Span::styled(
                "  翻訳が見つかりませんでした",
                Style::default().fg(Color::DarkGray),
            ));
            f.render_widget(p, parts[0]);
        } else {
            let items: Vec<ListItem> = revs
                .iter()
                .enumerate()
                .map(|(i, r)| {
                    let selected = i == app.revisions_idx;
                    let mark = if selected { "▶ " } else { "  " };
                    let title_style = if selected {
                        Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)
                    } else {
                        Style::default().fg(Color::White).add_modifier(Modifier::BOLD)
                    };
                    let head = Line::from(vec![
                        Span::raw(mark),
                        Span::styled(
                            format!("[{}] ", r.amendment_law_num),
                            Style::default().fg(PRIMARY_LIGHT),
                        ),
                        Span::styled(
                            if r.amendment_law_title.is_empty() { "(translation)".to_string() } else { r.amendment_law_title.clone() },
                            title_style,
                        ),
                    ]);
                    let year = if r.amendment_promulgate_date.is_empty() { "—".to_string() } else { r.amendment_promulgate_date.clone() };
                    let lang = if r.category.is_empty() { "—".to_string() } else { r.category.clone() };
                    let meta = format!("    年: {}  ·  言語: {}", year, lang);
                    let meta_line =
                        Line::from(Span::styled(meta, Style::default().fg(Color::DarkGray)));
                    ListItem::new(vec![head, meta_line])
                })
                .collect();
            let mut state = ListState::default();
            state.select(Some(app.revisions_idx));
            let list = List::new(items);
            f.render_stateful_widget(list, parts[0], &mut state);
        }
    }

    let hint = Paragraph::new(Span::styled(
        " ↑/↓ 移動 · Enter で翻訳を切替 · Esc / r / q で閉じる ",
        Style::default().fg(Color::DarkGray),
    ));
    f.render_widget(hint, parts[1]);
}

fn draw_model_picker(f: &mut Frame, app: &App) {
    use crate::app::MODELS;
    let area = f.area();

    let w: u16 = 60.min(area.width.saturating_sub(4));
    let h: u16 = (MODELS.len() as u16 + 5).min(area.height.saturating_sub(4));
    let x = area.x + area.width.saturating_sub(w) / 2;
    let y = area.y + area.height.saturating_sub(h) / 2;
    let rect = Rect { x, y, width: w, height: h };

    f.render_widget(Clear, rect);

    let block = Block::default()
        .borders(Borders::ALL)
        .title(" DeepSeek モデルを選択 ")
        .border_style(Style::default().fg(PRIMARY_LIGHT).add_modifier(Modifier::BOLD));
    f.render_widget(block, rect);

    let inner = Rect {
        x: rect.x + 2,
        y: rect.y + 1,
        width: rect.width.saturating_sub(4),
        height: rect.height.saturating_sub(2),
    };

    let parts = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(0), Constraint::Length(1)])
        .split(inner);

    let current = app.deepseek.model();

    let items: Vec<ListItem> = MODELS
        .iter()
        .enumerate()
        .map(|(i, (id, desc))| {
            let selected = i == app.model_idx;
            let active = *id == current;
            let mark = if selected { "▶ " } else { "  " };
            let id_style = if selected {
                Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(PRIMARY_LIGHT).add_modifier(Modifier::BOLD)
            };
            let desc_style = Style::default().fg(Color::Gray);

            let mut head = vec![
                Span::raw(mark),
                Span::styled(format!("{:<22}", id), id_style),
                Span::raw("  "),
                Span::styled(desc.to_string(), desc_style),
            ];
            if active {
                head.push(Span::styled(
                    "  ★ 使用中",
                    Style::default().fg(PRIMARY_LIGHT),
                ));
            }
            ListItem::new(Line::from(head))
        })
        .collect();

    let list = List::new(items);
    let mut state = ListState::default();
    state.select(Some(app.model_idx));
    f.render_stateful_widget(list, parts[0], &mut state);

    let hint = Paragraph::new(Span::styled(
        " ↑/↓ 移動 · Enter 確定 · Esc 取消 ",
        Style::default().fg(Color::DarkGray),
    ));
    f.render_widget(hint, parts[1]);
}

// ===================== Lang Select / Banner =====================

const BANNER: &[&str] = &[
    "██████╗ ███████╗███████╗██████╗ ████████╗ █████╗ ██╗  ██╗",
    "██╔══██╗██╔════╝██╔════╝██╔══██╗╚══██╔══╝██╔══██╗╚██╗██╔╝",
    "██║  ██║█████╗  █████╗  ██████╔╝   ██║   ███████║ ╚███╔╝ ",
    "██║  ██║██╔══╝  ██╔══╝  ██╔═══╝    ██║   ██╔══██║ ██╔██╗ ",
    "██████╔╝███████╗███████╗██║        ██║   ██║  ██║██╔╝ ██╗",
    "╚═════╝ ╚══════╝╚══════╝╚═╝        ╚═╝   ╚═╝  ╚═╝╚═╝  ╚═╝",
];
const BANNER_W: u16 = 57;
const TAGLINE: &str  = "日本の税金を地域別に追跡  ·  DeepSeek 分析";
const VERSION: &str  = concat!("v", env!("CARGO_PKG_VERSION"));

fn draw_lang_select(f: &mut Frame, app: &App) {
    let area = f.area();
    let s = app.s();

    let picker_w: u16 = 52.min(area.width.saturating_sub(2));
    let picker_h: u16 = (LANGS.len() as u16 + 4).min(area.height.saturating_sub(2));
    let banner_lines = BANNER.len() as u16;
    let show_banner = area.width >= BANNER_W + 4
        && area.height >= banner_lines + picker_h + 6;

    let banner_block_h = if show_banner { banner_lines + 3 } else { 0 };
    let total_h = banner_block_h + picker_h;
    let start_y = area.y + area.height.saturating_sub(total_h) / 2;

    if show_banner {
        let banner_x = area.x + area.width.saturating_sub(BANNER_W) / 2;
        // バナーは PRIMARY を中心に明→暗のグラデーション
        let palette = [
            PRIMARY_LIGHT,
            PRIMARY_LIGHT,
            PRIMARY,
            PRIMARY,
            PRIMARY_DARK,
            PRIMARY_DARK,
        ];
        for (i, line) in BANNER.iter().enumerate() {
            let style = Style::default()
                .fg(palette[i.min(palette.len() - 1)])
                .add_modifier(Modifier::BOLD);
            let p = Paragraph::new(Line::from(Span::styled(line.to_string(), style)));
            let r = Rect {
                x: banner_x,
                y: start_y + i as u16,
                width: BANNER_W,
                height: 1,
            };
            f.render_widget(p, r);
        }

        // Tagline + version
        let tag = format!("{TAGLINE}  ·  {VERSION}");
        let tag_w = UnicodeWidthStr::width(tag.as_str()) as u16;
        let tag_x = area.x + area.width.saturating_sub(tag_w) / 2;
        let tag_p = Paragraph::new(Span::styled(tag, Style::default().fg(Color::DarkGray)));
        f.render_widget(
            tag_p,
            Rect {
                x: tag_x,
                y: start_y + banner_lines + 1,
                width: tag_w,
                height: 1,
            },
        );
    } else {
        // Compact fallback for narrow terminals
        let label = format!("  deeptax {VERSION}  ");
        let lw = UnicodeWidthStr::width(label.as_str()) as u16;
        let lx = area.x + area.width.saturating_sub(lw) / 2;
        let p = Paragraph::new(Span::styled(
            label,
            Style::default()
                .bg(PRIMARY)
                .fg(Color::White)
                .add_modifier(Modifier::BOLD),
        ));
        f.render_widget(p, Rect { x: lx, y: start_y, width: lw, height: 1 });
    }

    // Picker box
    let picker_y = start_y + banner_block_h;
    let picker_x = area.x + area.width.saturating_sub(picker_w) / 2;
    let rect = Rect {
        x: picker_x,
        y: picker_y,
        width: picker_w,
        height: picker_h,
    };

    let block = Block::default()
        .borders(Borders::ALL)
        .title(s.picker_title)
        .border_style(Style::default().fg(PRIMARY_LIGHT).add_modifier(Modifier::BOLD));
    f.render_widget(block, rect);

    let inner = Rect {
        x: rect.x + 2,
        y: rect.y + 1,
        width: rect.width.saturating_sub(4),
        height: rect.height.saturating_sub(2),
    };

    let parts = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(0), Constraint::Length(1)])
        .split(inner);

    let items: Vec<ListItem> = LANGS
        .iter()
        .enumerate()
        .map(|(i, (_, code, native, en))| {
            let selected = i == app.lang_idx;
            let mark = if selected { "▶ " } else { "  " };
            let line = Line::from(vec![
                Span::raw(mark),
                Span::styled(
                    format!("{:<3}", code),
                    Style::default()
                        .fg(if selected { Color::Yellow } else { Color::DarkGray })
                        .add_modifier(Modifier::BOLD),
                ),
                Span::raw("  "),
                Span::styled(
                    format!("{:<14}", native),
                    Style::default()
                        .fg(if selected { Color::White } else { Color::Gray })
                        .add_modifier(if selected { Modifier::BOLD } else { Modifier::empty() }),
                ),
                Span::styled(format!("({en})"), Style::default().fg(Color::DarkGray)),
            ]);
            ListItem::new(line)
        })
        .collect();

    let list = List::new(items);
    let mut state = ListState::default();
    state.select(Some(app.lang_idx));
    f.render_stateful_widget(list, parts[0], &mut state);

    let hint = Paragraph::new(Span::styled(s.picker_hint, Style::default().fg(Color::DarkGray)))
        .alignment(Alignment::Center);
    f.render_widget(hint, parts[1]);
}

// ===================== Main =====================

fn draw_main(f: &mut Frame, app: &App) {
    let area = f.area();

    let outer = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(0), Constraint::Length(1)])
        .split(area);

    let cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(36), Constraint::Percentage(64)])
        .split(outer[0]);

    let left = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(3), Constraint::Min(0)])
        .split(cols[0]);

    let right = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage(40),
            Constraint::Min(8),
            Constraint::Length(5),
        ])
        .split(cols[1]);

    draw_search(f, app, left[0]);
    draw_results(f, app, left[1]);
    draw_law(f, app, right[0]);
    draw_explanation(f, app, right[1]);
    draw_question_box(f, app, right[2]);
    draw_status(f, app, outer[1]);
}

fn draw_search(f: &mut Frame, app: &App, area: Rect) {
    let s = app.s();
    let active = app.mode == Mode::SearchInput;
    let title = if active { s.title_search_act } else { s.title_search_idle };
    let style = if active {
        Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(Color::Gray)
    };
    let block = Block::default().borders(Borders::ALL).title(title).border_style(style);

    let inner_w = area.width.saturating_sub(2) as usize;
    let (text, text_w) = clip_visible(&app.query, inner_w);

    let p = Paragraph::new(text).block(block);
    f.render_widget(p, area);

    if active {
        // 本物のターミナルカーソルをボックス内に置く（IME 変換中もここに表示される）
        let cursor_x = (area.x + 1).saturating_add(text_w).min(area.x + area.width.saturating_sub(2));
        let cursor_y = area.y + 1;
        f.set_cursor_position((cursor_x, cursor_y));
    }
}

fn draw_suggestions(f: &mut Frame, app: &App) {
    let area = f.area();
    let s = app.s();

    // Compute popup position (just below the search box)
    let cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(36), Constraint::Percentage(64)])
        .split(Rect { x: area.x, y: area.y, width: area.width, height: area.height.saturating_sub(1) });
    let left = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(3), Constraint::Min(0)])
        .split(cols[0]);
    let search_area = left[0];

    let max_h = (app.suggestions.len() as u16 + 3).min(12);
    let max_h = max_h.min(area.height.saturating_sub(search_area.y + search_area.height + 2));
    let h = max_h.max(4);
    let popup = Rect {
        x: search_area.x,
        y: search_area.y + search_area.height,
        width: search_area.width,
        height: h,
    };

    f.render_widget(Clear, popup);

    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Yellow));
    f.render_widget(block, popup);

    let inner = Rect {
        x: popup.x + 1,
        y: popup.y + 1,
        width: popup.width.saturating_sub(2),
        height: popup.height.saturating_sub(2),
    };
    let parts = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(0), Constraint::Length(1)])
        .split(inner);

    let items: Vec<ListItem> = app
        .suggestions
        .iter()
        .enumerate()
        .map(|(i, sug)| {
            let active = app.suggestion_idx == Some(i);
            let mark = if active { "▶ " } else { "  " };
            let style = if active {
                Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(Color::Gray)
            };
            ListItem::new(Line::from(vec![
                Span::styled(mark, style),
                Span::styled(sug.clone(), style),
            ]))
        })
        .collect();

    let list = List::new(items);
    let mut state = ListState::default();
    if let Some(i) = app.suggestion_idx {
        state.select(Some(i));
    }
    f.render_stateful_widget(list, parts[0], &mut state);

    let hint = Paragraph::new(Span::styled(s.suggest_hint, Style::default().fg(Color::DarkGray)));
    f.render_widget(hint, parts[1]);
}

fn draw_results(f: &mut Frame, app: &App, area: Rect) {
    let s = app.s();
    let focused = app.focus == Focus::Results && app.mode == Mode::Normal;
    let border = if focused { PRIMARY_LIGHT } else { Color::Gray };

    let items: Vec<ListItem> = app
        .results
        .iter()
        .enumerate()
        .map(|(i, h)| {
            let mark = if i == app.selected { "▶ " } else { "  " };
            let title = format!("{mark}{}", h.title);
            let mut lines = vec![Line::from(Span::styled(
                title,
                Style::default().fg(Color::White).add_modifier(Modifier::BOLD),
            ))];
            if !h.law_num.is_empty() {
                lines.push(Line::from(Span::styled(
                    format!("    {}", h.law_num),
                    Style::default().fg(Color::DarkGray),
                )));
            }
            if !h.snippet.is_empty() {
                let mut snip = h.snippet.clone();
                if snip.chars().count() > 80 {
                    snip = snip.chars().take(80).collect::<String>() + "…";
                }
                lines.push(Line::from(Span::styled(
                    format!("    {snip}"),
                    Style::default().fg(Color::Gray),
                )));
            }
            ListItem::new(lines)
        })
        .collect();

    let mut title = s.title_results.replace("{n}", &app.results.len().to_string());
    if app.searching {
        title.push_str(s.badge_searching);
    }

    let list = List::new(items).block(
        Block::default()
            .borders(Borders::ALL)
            .title(title)
            .border_style(Style::default().fg(border)),
    );

    let mut state = ListState::default();
    if !app.results.is_empty() {
        state.select(Some(app.selected));
    }
    f.render_stateful_widget(list, area, &mut state);
}

fn draw_law(f: &mut Frame, app: &App, area: Rect) {
    let s = app.s();
    let focused = app.focus == Focus::Law && app.mode == Mode::Normal;
    let border = if focused { PRIMARY_LIGHT } else { Color::Gray };

    let mut title = match &app.law {
        Some(l) => s.title_law_with.replace("{t}", &l.title),
        None => s.title_law.to_string(),
    };
    if app.law_loading {
        title.push_str(s.badge_loading);
    }
    if let Some(idx) = app.article_idx {
        if let Some(law) = &app.law {
            if let Some(a) = law.articles.get(idx) {
                title.push_str(&format!(" · {}", a.header));
            }
        }
    }
    if app.in_law_search_active {
        title.push_str(&format!(
            " · 検索: \"{}\" {}/{}",
            app.in_law_query,
            if app.in_law_matches.is_empty() { 0 } else { app.in_law_match_idx + 1 },
            app.in_law_matches.len()
        ));
    }

    let raw: Vec<Line<'static>> = match &app.law {
        Some(l) => render_law_lines(l, app.article_idx, s.article_marker),
        None => s.help_body.lines().map(|x| Line::from(x.to_string())).collect(),
    };

    let inner_w = area.width.saturating_sub(2);
    let lines = wrap_lines(raw, inner_w);
    let p = Paragraph::new(lines)
        .scroll((app.law_scroll, 0))
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title(title)
                .border_style(Style::default().fg(border)),
        );
    f.render_widget(p, area);
}

fn render_law_lines(
    law: &crate::tax::LawDocument,
    selected: Option<usize>,
    marker: &str,
) -> Vec<Line<'static>> {
    let highlight_range: Option<(usize, usize)> = selected.and_then(|i| {
        let a = law.articles.get(i)?;
        let next_start = law
            .articles
            .get(i + 1)
            .map(|n| n.start_line)
            .unwrap_or(usize::MAX);
        Some((a.start_line, next_start))
    });

    let highlight_style = Style::default()
        .bg(PRIMARY_DARK)
        .fg(Color::White)
        .add_modifier(Modifier::BOLD);

    let mut out: Vec<Line<'static>> = Vec::new();
    for (i, line) in law.body.lines().enumerate() {
        let is_in_sel = highlight_range
            .map(|(s, e)| i >= s && i < e)
            .unwrap_or(false);
        let is_header = highlight_range.map(|(s, _)| i == s).unwrap_or(false);

        if is_in_sel {
            let mut spans = vec![Span::styled(line.to_string(), highlight_style)];
            if is_header {
                spans.push(Span::styled(
                    marker.to_string(),
                    Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD),
                ));
            }
            out.push(Line::from(spans));
        } else {
            out.push(Line::from(line.to_string()));
        }
    }
    out
}

fn draw_explanation(f: &mut Frame, app: &App, area: Rect) {
    let s = app.s();
    let focused = app.focus == Focus::Explanation && app.mode == Mode::Normal;
    let border = if focused { Color::Magenta } else { Color::Gray };
    let title = if app.streaming { s.badge_streaming } else { s.title_explain };

    let raw = render_conversation(app);
    let inner_w = area.width.saturating_sub(2);
    let lines = wrap_lines(raw, inner_w);
    let p = Paragraph::new(lines)
        .scroll((app.explain_scroll, 0))
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title(title)
                .border_style(Style::default().fg(border)),
        );
    f.render_widget(p, area);
}

fn render_conversation(app: &App) -> Vec<Line<'static>> {
    let s = app.s();
    let mut lines: Vec<Line<'static>> = Vec::new();
    let conv = match &app.current_conv {
        Some(c) => c,
        None => {
            for line in s.explain_empty.lines() {
                lines.push(Line::from(line.to_string()));
            }
            return lines;
        }
    };

    let user_style = Style::default().fg(PRIMARY_LIGHT).add_modifier(Modifier::BOLD);
    let asst_style = Style::default().fg(Color::Magenta).add_modifier(Modifier::BOLD);
    let mut first = true;
    for msg in &conv.messages {
        if msg.role == "system" {
            continue;
        }
        if !first {
            lines.push(Line::from(""));
        }
        first = false;
        if msg.role == "user" {
            lines.push(Line::from(vec![Span::styled(
                format!("▌ {}", s.role_user),
                user_style,
            )]));
            for line in display_user_content(&msg.content).lines() {
                lines.push(Line::from(format!("  {line}")));
            }
        } else if msg.role == "assistant" {
            lines.push(Line::from(vec![Span::styled(
                format!("▌ {}", s.role_assistant),
                asst_style,
            )]));
            lines.extend(render_markdown(&msg.content));
        }
    }

    if app.streaming {
        if !lines.is_empty() {
            lines.push(Line::from(""));
        }
        lines.push(Line::from(vec![Span::styled(
            format!("▌ {}", s.role_assistant),
            Style::default().fg(Color::Magenta).add_modifier(Modifier::BOLD),
        )]));
        lines.extend(render_markdown(&app.explanation));
        lines.push(Line::from(Span::styled(
            "▏",
            Style::default().fg(Color::Magenta),
        )));
    }

    lines
}

// =================== Line wrapping (hanging indent) ===================

/// 与えられた Line 群を `max_w` セル幅に収まるように手動ラップする。
/// 行頭のスペース + マーカ ("• ", "│ ", "1. ", "▌ " 等) を検出し、
/// 折り返し後の継続行にも同じ幅のスペースを敷く。
fn wrap_lines(lines: Vec<Line<'static>>, max_w: u16) -> Vec<Line<'static>> {
    let mut out = Vec::with_capacity(lines.len());
    for line in lines {
        out.extend(wrap_one(line, max_w));
    }
    out
}

fn wrap_one(line: Line<'static>, max_w: u16) -> Vec<Line<'static>> {
    if max_w < 4 {
        return vec![line];
    }
    let max_w = max_w as usize;

    let total_w: usize = line
        .spans
        .iter()
        .map(|s| UnicodeWidthStr::width(s.content.as_ref()))
        .sum();
    if total_w <= max_w {
        return vec![line];
    }

    let prefix_w = detect_prefix_width(&line).min(max_w.saturating_sub(4));

    let mut result: Vec<Line<'static>> = Vec::new();
    let mut cur_spans: Vec<Span<'static>> = Vec::new();
    let mut cur_w = 0usize;
    let mut is_first = true;

    for span in line.spans {
        let style = span.style;
        let mut buf = String::new();
        let mut buf_w = 0usize;

        for ch in span.content.chars() {
            let cw = UnicodeWidthStr::width(ch.to_string().as_str()).max(1);
            let avail = if is_first { max_w } else { max_w.saturating_sub(prefix_w) };

            if cur_w + buf_w + cw > avail && cur_w + buf_w > 0 {
                if !buf.is_empty() {
                    cur_spans.push(Span::styled(std::mem::take(&mut buf), style));
                    buf_w = 0;
                }
                result.push(Line::from(std::mem::take(&mut cur_spans)));
                cur_w = 0;
                is_first = false;
                if prefix_w > 0 {
                    cur_spans.push(Span::raw(" ".repeat(prefix_w)));
                    cur_w = prefix_w;
                }
            }
            buf.push(ch);
            buf_w += cw;
        }

        if !buf.is_empty() {
            cur_spans.push(Span::styled(buf, style));
            cur_w += buf_w;
        }
    }

    if !cur_spans.is_empty() {
        result.push(Line::from(cur_spans));
    }
    if result.is_empty() {
        result.push(Line::from(""));
    }
    result
}

/// 行頭の "leading spaces + marker + trailing space" の合計セル幅を返す。
fn detect_prefix_width(line: &Line<'static>) -> usize {
    let text: String = line.spans.iter().map(|s| s.content.as_ref()).collect();
    let chars: Vec<char> = text.chars().collect();
    let mut total = 0usize;
    let mut i = 0;

    // 前置スペース
    while i < chars.len() && (chars[i] == ' ' || chars[i] == '\t') {
        total += 1;
        i += 1;
    }

    if i >= chars.len() {
        return total;
    }

    // 単一文字マーカ
    let ch = chars[i];
    if matches!(ch, '•' | '▶' | '│' | '▌' | '-' | '*' | '+' | '>') {
        total += UnicodeWidthStr::width(ch.to_string().as_str()).max(1);
        i += 1;
        if i < chars.len() && chars[i] == ' ' {
            total += 1;
        }
        return total;
    }

    // 番号付き "12. "
    if ch.is_ascii_digit() {
        let mut j = i;
        while j < chars.len() && chars[j].is_ascii_digit() {
            j += 1;
        }
        if j + 1 < chars.len() && chars[j] == '.' && chars[j + 1] == ' ' {
            total += (j - i) + 2;
            return total;
        }
    }

    total
}

// =================== Markdown renderer ===================

fn render_markdown(text: &str) -> Vec<Line<'static>> {
    let mut lines: Vec<Line<'static>> = Vec::new();
    let mut in_code_block = false;

    for raw_line in text.lines() {
        let trimmed = raw_line.trim_start();

        // ``` フェンス: コードブロックの開始/終了
        if trimmed.starts_with("```") {
            in_code_block = !in_code_block;
            lines.push(Line::from(Span::styled(
                "─".repeat(40),
                Style::default().fg(Color::DarkGray),
            )));
            continue;
        }

        if in_code_block {
            lines.push(Line::from(Span::styled(
                raw_line.to_string(),
                Style::default().fg(Color::Green),
            )));
            continue;
        }

        // 見出し
        if let Some(rest) = trimmed.strip_prefix("# ") {
            lines.push(Line::from(Span::styled(
                rest.to_string(),
                Style::default()
                    .fg(PRIMARY_LIGHT)
                    .add_modifier(Modifier::BOLD | Modifier::UNDERLINED),
            )));
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("## ") {
            lines.push(Line::from(Span::styled(
                rest.to_string(),
                Style::default()
                    .fg(Color::LightBlue)
                    .add_modifier(Modifier::BOLD),
            )));
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("### ") {
            lines.push(Line::from(Span::styled(
                rest.to_string(),
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD),
            )));
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("#### ") {
            lines.push(Line::from(Span::styled(
                rest.to_string(),
                Style::default()
                    .fg(Color::LightYellow)
                    .add_modifier(Modifier::BOLD),
            )));
            continue;
        }

        // 罫線
        if trimmed == "---" || trimmed == "***" || trimmed == "___" {
            lines.push(Line::from(Span::styled(
                "─".repeat(40),
                Style::default().fg(Color::DarkGray),
            )));
            continue;
        }

        // 引用
        if let Some(rest) = trimmed.strip_prefix("> ") {
            let mut spans: Vec<Span<'static>> = vec![Span::styled(
                "│ ",
                Style::default().fg(Color::DarkGray),
            )];
            spans.extend(parse_inline(rest));
            lines.push(Line::from(spans));
            continue;
        }

        // 箇条書き (- / *)
        let bullet = trimmed
            .strip_prefix("- ")
            .or_else(|| trimmed.strip_prefix("* "))
            .or_else(|| trimmed.strip_prefix("+ "));
        if let Some(rest) = bullet {
            let indent = leading_spaces(raw_line);
            let mut spans: Vec<Span<'static>> = vec![
                Span::raw(" ".repeat(indent)),
                Span::styled("• ", Style::default().fg(PRIMARY_LIGHT)),
            ];
            spans.extend(parse_inline(rest));
            lines.push(Line::from(spans));
            continue;
        }

        // 番号付きリスト ("1. text" / "12. text")
        if let Some((num, rest)) = strip_numbered(trimmed) {
            let indent = leading_spaces(raw_line);
            let mut spans: Vec<Span<'static>> = vec![
                Span::raw(" ".repeat(indent)),
                Span::styled(
                    format!("{num}. "),
                    Style::default()
                        .fg(PRIMARY_LIGHT)
                        .add_modifier(Modifier::BOLD),
                ),
            ];
            spans.extend(parse_inline(rest));
            lines.push(Line::from(spans));
            continue;
        }

        // 通常行 (空行も含めて)
        if raw_line.is_empty() {
            lines.push(Line::from(""));
        } else {
            lines.push(Line::from(parse_inline(raw_line)));
        }
    }

    lines
}

fn leading_spaces(s: &str) -> usize {
    s.chars().take_while(|c| *c == ' ' || *c == '\t').count()
}

fn strip_numbered(s: &str) -> Option<(String, &str)> {
    let bytes = s.as_bytes();
    let mut i = 0;
    while i < bytes.len() && bytes[i].is_ascii_digit() {
        i += 1;
    }
    if i == 0 || i + 1 >= bytes.len() {
        return None;
    }
    if bytes[i] != b'.' || bytes[i + 1] != b' ' {
        return None;
    }
    Some((s[..i].to_string(), &s[i + 2..]))
}

/// インラインの **bold** / *italic* / `code` をパースして Span 群に変換。
/// 不完全マーカ (ストリーミング途中など) はテキストとして扱う。
fn parse_inline(text: &str) -> Vec<Span<'static>> {
    let mut out: Vec<Span<'static>> = Vec::new();
    let mut buf = String::new();
    let chars: Vec<char> = text.chars().collect();
    let mut i = 0;

    let flush = |buf: &mut String, out: &mut Vec<Span<'static>>| {
        if !buf.is_empty() {
            out.push(Span::raw(std::mem::take(buf)));
        }
    };

    while i < chars.len() {
        let c = chars[i];

        // **bold**
        if c == '*' && i + 1 < chars.len() && chars[i + 1] == '*' {
            // 閉じ ** を探す
            if let Some(end) = find_marker(&chars, i + 2, "**") {
                flush(&mut buf, &mut out);
                let body: String = chars[i + 2..end].iter().collect();
                out.push(Span::styled(
                    body,
                    Style::default()
                        .fg(Color::White)
                        .add_modifier(Modifier::BOLD),
                ));
                i = end + 2;
                continue;
            }
        }

        // `code`
        if c == '`' {
            if let Some(end) = find_char(&chars, i + 1, '`') {
                flush(&mut buf, &mut out);
                let body: String = chars[i + 1..end].iter().collect();
                out.push(Span::styled(
                    body,
                    Style::default()
                        .fg(Color::Green)
                        .bg(Color::Rgb(30, 30, 30)),
                ));
                i = end + 1;
                continue;
            }
        }

        // *italic* (CJK 文字に挟まれた '*' は誤検知しやすいので、両端が空白/句読点の場合のみ)
        if c == '*' {
            let prev_ok = i == 0 || matches!(chars.get(i - 1), Some(' ') | Some('\t') | None);
            if prev_ok {
                if let Some(end) = find_char(&chars, i + 1, '*') {
                    let next_ok = chars.get(end + 1).map(|c| *c == ' ' || *c == '\t' || matches!(*c, '.'|','|'。'|'、'|':'|'：'|'!'|'?'|'！'|'？')).unwrap_or(true);
                    if next_ok && end > i + 1 {
                        flush(&mut buf, &mut out);
                        let body: String = chars[i + 1..end].iter().collect();
                        out.push(Span::styled(
                            body,
                            Style::default().add_modifier(Modifier::ITALIC),
                        ));
                        i = end + 1;
                        continue;
                    }
                }
            }
        }

        buf.push(c);
        i += 1;
    }

    if !buf.is_empty() {
        out.push(Span::raw(buf));
    }
    if out.is_empty() {
        out.push(Span::raw(String::new()));
    }
    out
}

fn find_marker(chars: &[char], from: usize, marker: &str) -> Option<usize> {
    let m: Vec<char> = marker.chars().collect();
    if m.is_empty() {
        return None;
    }
    let mut i = from;
    while i + m.len() <= chars.len() {
        if chars[i..i + m.len()] == m[..] {
            return Some(i);
        }
        i += 1;
    }
    None
}

fn find_char(chars: &[char], from: usize, target: char) -> Option<usize> {
    chars[from..].iter().position(|c| *c == target).map(|p| p + from)
}

fn display_user_content(s: &str) -> String {
    if s.starts_with("## Statute\n") {
        let mut iter = s.lines();
        iter.next();
        let stat = iter.next().unwrap_or("").to_string();
        let mut out = stat;
        out.push_str("\n  …");
        out
    } else if s.starts_with("## Law\n") {
        let mut iter = s.lines();
        iter.next();
        let stat = iter.next().unwrap_or("").to_string();
        let mut out = stat;
        out.push_str("\n  …");
        out
    } else {
        s.to_string()
    }
}

fn draw_question_box(f: &mut Frame, app: &App, area: Rect) {
    let s = app.s();
    // フォーカスが質問ボックスにある = そのまま入力モード（モードは持たない）
    let active = app.focus == Focus::Question;
    let title = if active { s.box_question_act } else { s.box_question_idle };
    let border = if active {
        Color::Yellow
    } else {
        Color::DarkGray
    };

    let block = Block::default()
        .borders(Borders::ALL)
        .title(title)
        .border_style(Style::default().fg(border).add_modifier(if active {
            Modifier::BOLD
        } else {
            Modifier::empty()
        }));

    let inner_w = area.width.saturating_sub(2) as usize;
    let inner_h = area.height.saturating_sub(2);

    let (text, text_w) = clip_visible(&app.question, inner_w);

    let mut lines: Vec<Line<'static>> = Vec::new();
    if app.question.is_empty() && !active {
        lines.push(Line::from(Span::styled(
            s.box_question_empty,
            Style::default().fg(Color::DarkGray),
        )));
    } else {
        lines.push(Line::from(text));
    }
    if inner_h >= 2 {
        let hint_text: &str = if active {
            " Enter 送信 · Esc でフォーカスを外す "
        } else if app.law.is_none() {
            " 章を開いてから Tab/f で質問 "
        } else if app.current_conv.is_none() {
            " Tab または f でここに入力 (この箇所について自由に質問) "
        } else {
            " Tab または f で深掘り質問 "
        };
        lines.push(Line::from(Span::styled(hint_text, Style::default().fg(Color::DarkGray))));
    }

    let p = Paragraph::new(lines).block(block);
    f.render_widget(p, area);

    if active {
        let cursor_x = (area.x + 1).saturating_add(text_w).min(area.x + area.width.saturating_sub(2));
        let cursor_y = area.y + 1;
        f.set_cursor_position((cursor_x, cursor_y));
    }
}

/// 入力テキストをボックス幅に収まるように末尾優先で切り詰める。
/// 戻り値: `(表示文字列, セル幅)`。セル幅はカーソル位置の計算に使う。
fn clip_visible(input: &str, max_w: usize) -> (String, u16) {
    if max_w == 0 {
        return (String::new(), 0);
    }
    let total_w = UnicodeWidthStr::width(input);
    if total_w <= max_w {
        return (input.to_string(), total_w as u16);
    }
    // 末尾優先で詰める。先頭に "…" を入れる分の幅を確保。
    let avail = max_w.saturating_sub(1);
    let mut out = String::new();
    let mut acc = 0usize;
    let chars: Vec<char> = input.chars().collect();
    for &ch in chars.iter().rev() {
        let w = UnicodeWidthStr::width(ch.to_string().as_str());
        if acc + w > avail {
            break;
        }
        out.insert(0, ch);
        acc += w;
    }
    let final_str = format!("…{out}");
    let final_w = UnicodeWidthStr::width(final_str.as_str()) as u16;
    (final_str, final_w)
}

fn draw_status(f: &mut Frame, app: &App, area: Rect) {
    const SPINNER: &[&str] = &["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"];
    let busy = app.streaming || app.searching || app.law_loading;
    let mut spans: Vec<Span<'static>> = vec![
        Span::styled(
            " deeptax ",
            Style::default().bg(PRIMARY).fg(Color::White).add_modifier(Modifier::BOLD),
        ),
        Span::raw(" "),
    ];
    if busy {
        let frame = SPINNER[(app.spinner_tick as usize) % SPINNER.len()];
        spans.push(Span::styled(
            format!("{frame} "),
            Style::default().fg(PRIMARY_LIGHT).add_modifier(Modifier::BOLD),
        ));
    }
    spans.push(Span::styled(app.status.clone(), Style::default().fg(Color::Gray)));
    let p = Paragraph::new(Line::from(spans));
    f.render_widget(p, area);
}

// ===================== History overlay =====================

fn draw_history_overlay(f: &mut Frame, app: &App) {
    let area = f.area();
    let s = app.s();

    let w = area.width.saturating_mul(8) / 10;
    let h = area.height.saturating_mul(8) / 10;
    let x = area.x + (area.width.saturating_sub(w)) / 2;
    let y = area.y + (area.height.saturating_sub(h)) / 2;
    let rect = Rect { x, y, width: w.max(40), height: h.max(10) };

    f.render_widget(Clear, rect);

    let block = Block::default()
        .borders(Borders::ALL)
        .title(s.history_title)
        .border_style(Style::default().fg(PRIMARY_LIGHT).add_modifier(Modifier::BOLD));
    f.render_widget(block, rect);

    let inner = Rect {
        x: rect.x + 1,
        y: rect.y + 1,
        width: rect.width.saturating_sub(2),
        height: rect.height.saturating_sub(2),
    };

    let parts = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(0), Constraint::Length(1)])
        .split(inner);

    if app.history.items.is_empty() {
        let p = Paragraph::new(Span::styled(s.history_empty, Style::default().fg(Color::Gray)))
            .alignment(Alignment::Center);
        f.render_widget(p, parts[0]);
    } else {
        let body = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Percentage(45), Constraint::Percentage(55)])
            .split(parts[0]);

        let items: Vec<ListItem> = app
            .history
            .items
            .iter()
            .enumerate()
            .map(|(i, c)| {
                let selected = i == app.history_idx;
                let mark = if selected { "▶ " } else { "  " };
                let lang_code = LANGS.iter().find(|x| x.0 == c.lang).map(|x| x.1).unwrap_or("?");
                let title_line = Line::from(vec![
                    Span::raw(mark),
                    Span::styled(
                        c.title(),
                        Style::default()
                            .fg(if selected { Color::Yellow } else { Color::White })
                            .add_modifier(Modifier::BOLD),
                    ),
                ]);
                let meta = format!(
                    "    {}  ·  [{}]  ·  {}",
                    fmt_ts(c.updated_at),
                    lang_code,
                    s.turn_count.replace("{n}", &c.turn_count().to_string())
                );
                let meta_line = Line::from(Span::styled(meta, Style::default().fg(Color::DarkGray)));
                ListItem::new(vec![title_line, meta_line])
            })
            .collect();

        let list = List::new(items);
        let mut state = ListState::default();
        state.select(Some(app.history_idx));
        f.render_stateful_widget(list, body[0], &mut state);

        let preview_text: Vec<Line<'static>> = if let Some(c) = app.history.items.get(app.history_idx) {
            let mut v: Vec<Line<'static>> = Vec::new();
            if let Some(t) = &c.law_title {
                v.push(Line::from(Span::styled(
                    t.clone(),
                    Style::default().fg(Color::White).add_modifier(Modifier::BOLD),
                )));
            }
            if let Some(n) = &c.law_num {
                v.push(Line::from(Span::styled(
                    n.clone(),
                    Style::default().fg(Color::DarkGray),
                )));
            }
            v.push(Line::from(""));
            for msg in &c.messages {
                if msg.role == "system" {
                    continue;
                }
                let label = if msg.role == "user" { s.role_user } else { s.role_assistant };
                let style = if msg.role == "user" {
                    Style::default().fg(PRIMARY_LIGHT).add_modifier(Modifier::BOLD)
                } else {
                    Style::default().fg(Color::Magenta).add_modifier(Modifier::BOLD)
                };
                v.push(Line::from(Span::styled(format!("▌ {label}"), style)));
                let display = if msg.role == "user" {
                    display_user_content(&msg.content)
                } else {
                    msg.content.clone()
                };
                for line in display.lines().take(20) {
                    v.push(Line::from(line.to_string()));
                }
                v.push(Line::from(""));
            }
            v
        } else {
            Vec::new()
        };
        let preview = Paragraph::new(preview_text)
            .wrap(Wrap { trim: false })
            .block(Block::default().borders(Borders::LEFT));
        f.render_widget(preview, body[1]);
    }

    if app.mode == Mode::RenameInput {
        let mut t = String::from(" 新しいタイトル: ");
        t.push_str(&app.rename_buf);
        t.push_str("  · Enter で保存 · Esc 取消 ");
        let hint = Paragraph::new(Span::styled(
            t,
            Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD),
        ));
        f.render_widget(hint, parts[1]);
    } else {
        let extra = "  · r でリネーム";
        let hint = Paragraph::new(Span::styled(
            format!("{}{}", s.history_hint, extra),
            Style::default().fg(Color::DarkGray),
        ))
        .alignment(Alignment::Center);
        f.render_widget(hint, parts[1]);
    }
}

// =================== Article picker overlay ===================

fn draw_article_picker(f: &mut Frame, app: &App) {
    let area = f.area();
    let s = app.s();

    let w = (area.width.saturating_mul(7) / 10).max(50);
    let h = (area.height.saturating_mul(8) / 10).max(12);
    let x = area.x + area.width.saturating_sub(w) / 2;
    let y = area.y + area.height.saturating_sub(h) / 2;
    let rect = Rect { x, y, width: w, height: h };

    f.render_widget(Clear, rect);
    let block = Block::default()
        .borders(Borders::ALL)
        .title(s.picker_arts_title)
        .border_style(Style::default().fg(PRIMARY_LIGHT).add_modifier(Modifier::BOLD));
    f.render_widget(block, rect);

    let inner = Rect {
        x: rect.x + 1,
        y: rect.y + 1,
        width: rect.width.saturating_sub(2),
        height: rect.height.saturating_sub(2),
    };

    let parts = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3), // filter input
            Constraint::Min(0),    // list
            Constraint::Length(1), // hint
        ])
        .split(inner);

    // ---- Filter input ----
    let filter_block = Block::default()
        .borders(Borders::ALL)
        .title(s.picker_arts_filter)
        .border_style(Style::default().fg(Color::Yellow));
    let filter_inner_w = parts[0].width.saturating_sub(2) as usize;
    let (filter_text, filter_w) = clip_visible(&app.picker_filter, filter_inner_w);
    let filter_p = Paragraph::new(filter_text).block(filter_block);
    f.render_widget(filter_p, parts[0]);
    // place real terminal cursor inside the filter input
    let cur_x = (parts[0].x + 1)
        .saturating_add(filter_w)
        .min(parts[0].x + parts[0].width.saturating_sub(2));
    let cur_y = parts[0].y + 1;
    f.set_cursor_position((cur_x, cur_y));

    // ---- Filtered list ----
    let filt = app.picker_filtered();
    let total = app.law.as_ref().map(|l| l.articles.len()).unwrap_or(0);

    if filt.is_empty() {
        let p = Paragraph::new(Span::styled(
            s.picker_arts_empty,
            Style::default().fg(Color::DarkGray),
        ))
        .alignment(Alignment::Center);
        f.render_widget(p, parts[1]);
    } else if let Some(law) = &app.law {
        let items: Vec<ListItem> = filt
            .iter()
            .map(|&i| {
                let a = &law.articles[i];
                let is_cur = i == app.picker_idx;
                let mark = if is_cur { "▶ " } else { "  " };

                let header_style = if is_cur {
                    Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)
                } else {
                    Style::default().fg(Color::White).add_modifier(Modifier::BOLD)
                };
                let mut head_line: Vec<Span<'static>> =
                    vec![Span::raw(mark), Span::styled(a.header.clone(), header_style)];
                if app.article_idx == Some(i) {
                    head_line.push(Span::styled(
                        "  ★",
                        Style::default().fg(PRIMARY_LIGHT),
                    ));
                }

                // first non-empty line of the body as a preview
                let preview: String = a
                    .body
                    .lines()
                    .find(|l| !l.trim().is_empty())
                    .map(|l| {
                        let s: String = l.chars().take(80).collect();
                        if l.chars().count() > 80 { format!("    {s}…") } else { format!("    {s}") }
                    })
                    .unwrap_or_default();

                let preview_line = Line::from(Span::styled(
                    preview,
                    Style::default().fg(Color::DarkGray),
                ));
                ListItem::new(vec![Line::from(head_line), preview_line])
            })
            .collect();

        let mut state = ListState::default();
        let cur_pos = filt.iter().position(|&i| i == app.picker_idx).unwrap_or(0);
        state.select(Some(cur_pos));
        let list = List::new(items);
        f.render_stateful_widget(list, parts[1], &mut state);
    }

    // ---- Hint with count ----
    let count = s
        .picker_arts_count
        .replace("{n}", &filt.len().to_string())
        .replace("{total}", &total.to_string());
    let hint = Paragraph::new(Line::from(vec![
        Span::styled(format!(" {count} "), Style::default().fg(PRIMARY_LIGHT).add_modifier(Modifier::BOLD)),
        Span::styled(s.picker_arts_hint, Style::default().fg(Color::DarkGray)),
    ]));
    f.render_widget(hint, parts[2]);
}

fn fmt_ts(unix_secs: u64) -> String {
    let days = unix_secs / 86400;
    let secs_of_day = unix_secs % 86400;
    let h = secs_of_day / 3600;
    let m = (secs_of_day % 3600) / 60;
    let (y, mo, d) = days_to_ymd(days as i64);
    format!("{y:04}-{mo:02}-{d:02} {h:02}:{m:02}Z")
}

fn days_to_ymd(mut days: i64) -> (i64, u32, u32) {
    days += 719468;
    let era = if days >= 0 { days / 146097 } else { (days - 146096) / 146097 };
    let doe = days - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = (if mp < 10 { mp + 3 } else { mp - 9 }) as u32;
    let y = if m <= 2 { y + 1 } else { y };
    (y, m, d)
}
