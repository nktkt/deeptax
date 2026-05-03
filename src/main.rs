mod app;
mod tax;
mod deepseek;
mod event;
mod history;
mod i18n;
mod suggest;
mod ui;

use anyhow::{Context, Result};
use app::{App, Focus, Mode, Screen};
use crossterm::{
    event::{
        DisableMouseCapture, EnableMouseCapture, Event as CtEvent, EventStream, KeyCode,
        KeyEventKind, KeyModifiers,
    },
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use event::AppEvent;
use futures::StreamExt;
use ratatui::{backend::CrosstermBackend, Terminal};
use std::{io, time::Duration};
use tokio::sync::mpsc;

#[tokio::main]
async fn main() -> Result<()> {
    load_env();

    let api_key = std::env::var("DEEPSEEK_API_KEY")
        .ok()
        .filter(|s| !s.is_empty())
        .context("環境変数 DEEPSEEK_API_KEY が設定されていません. .env に書くか export してください")?;
    // 永続化されたモデル選好 > 環境変数 > デフォルト
    let model = history::load_model_pref()
        .or_else(|| std::env::var("DEEPSEEK_MODEL").ok())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "deepseek-chat".to_string());

    let tax = tax::TaxClient::new()?;
    let deepseek = deepseek::DeepSeekClient::new(api_key, model)?;
    let history = history::History::open()?;

    let mut stdout = io::stdout();
    enable_raw_mode().context("raw mode")?;
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture).context("enter alt screen")?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend).context("init terminal")?;

    let result = run(&mut terminal, tax, deepseek, history).await;

    disable_raw_mode().ok();
    execute!(terminal.backend_mut(), LeaveAlternateScreen, DisableMouseCapture).ok();
    terminal.show_cursor().ok();

    result
}

async fn run<B: ratatui::backend::Backend>(
    terminal: &mut Terminal<B>,
    tax: tax::TaxClient,
    deepseek: deepseek::DeepSeekClient,
    history: history::History,
) -> Result<()> {
    let (tx, mut rx) = mpsc::channel::<AppEvent>(256);
    let mut app = App::new(tax, deepseek, history, tx.clone());

    let mut term_events = EventStream::new();
    let mut tick = tokio::time::interval(Duration::from_millis(250));

    terminal.draw(|f| ui::draw(f, &app))?;

    loop {
        tokio::select! {
            biased;
            maybe_term = term_events.next() => {
                if let Some(Ok(ev)) = maybe_term {
                    if let CtEvent::Key(k) = ev {
                        if k.kind == KeyEventKind::Press {
                            handle_key(&mut app, k);
                        }
                    }
                }
            }
            Some(ev) = rx.recv() => {
                app.on_event(ev);
            }
            _ = tick.tick() => {
                if app.streaming || app.searching || app.law_loading {
                    app.spinner_tick = app.spinner_tick.wrapping_add(1);
                }
            }
        }

        if app.should_quit {
            break;
        }
        terminal.draw(|f| ui::draw(f, &app))?;
    }
    Ok(())
}

fn load_env() {
    let _ = dotenvy::dotenv();
    if let Some(home) = std::env::var_os("HOME") {
        let p = std::path::PathBuf::from(home).join(".config/deeptax/.env");
        let _ = dotenvy::from_path(&p);
    }
}

fn handle_key(app: &mut App, k: crossterm::event::KeyEvent) {
    if k.modifiers.contains(KeyModifiers::CONTROL) && matches!(k.code, KeyCode::Char('c')) {
        app.should_quit = true;
        return;
    }

    if app.screen == Screen::LangSelect {
        match k.code {
            KeyCode::Char('q') | KeyCode::Esc => app.should_quit = true,
            KeyCode::Enter => app.confirm_lang(),
            KeyCode::Char('j') | KeyCode::Down => app.move_lang(1),
            KeyCode::Char('k') | KeyCode::Up => app.move_lang(-1),
            KeyCode::Home | KeyCode::Char('g') => app.lang_idx = 0,
            KeyCode::End | KeyCode::Char('G') => {
                app.lang_idx = crate::i18n::LANGS.len().saturating_sub(1);
            }
            _ => {}
        }
        return;
    }

    if app.screen == Screen::History {
        if app.mode == Mode::RenameInput {
            match k.code {
                KeyCode::Esc => app.cancel_rename(),
                KeyCode::Enter => app.submit_rename(),
                KeyCode::Backspace => {
                    app.rename_buf.pop();
                }
                KeyCode::Char(c) => {
                    app.rename_buf.push(c);
                }
                _ => {}
            }
            return;
        }
        match k.code {
            KeyCode::Esc | KeyCode::Char('q') | KeyCode::Char('H') => app.close_history(),
            KeyCode::Char('j') | KeyCode::Down => app.move_history(1),
            KeyCode::Char('k') | KeyCode::Up => app.move_history(-1),
            KeyCode::PageDown | KeyCode::Char('d') => app.move_history(10),
            KeyCode::PageUp | KeyCode::Char('u') => app.move_history(-10),
            KeyCode::Enter => app.load_selected_history(),
            KeyCode::Char('x') | KeyCode::Delete => app.delete_selected_history(),
            KeyCode::Char('r') => app.begin_rename(),
            _ => {}
        }
        return;
    }

    if app.screen == Screen::ArticleList {
        // fzf 風: 入力で絞り込み、↑/↓ で移動、Enter 確定、Esc 取消
        match k.code {
            KeyCode::Esc => app.close_article_picker(),
            KeyCode::Enter => app.picker_confirm(),
            KeyCode::Up => app.picker_move(-1),
            KeyCode::Down => app.picker_move(1),
            KeyCode::PageUp => app.picker_move(-10),
            KeyCode::PageDown => app.picker_move(10),
            KeyCode::Backspace => app.picker_filter_pop(),
            KeyCode::Char(c) => app.picker_filter_push(c),
            _ => {}
        }
        return;
    }

    if app.screen == Screen::ModelSelect {
        match k.code {
            KeyCode::Esc | KeyCode::Char('q') | KeyCode::Char('m') => app.close_model_picker(),
            KeyCode::Enter => app.model_picker_confirm(),
            KeyCode::Char('j') | KeyCode::Down => app.model_picker_move(1),
            KeyCode::Char('k') | KeyCode::Up => app.model_picker_move(-1),
            _ => {}
        }
        return;
    }

    if app.screen == Screen::Help {
        match k.code {
            KeyCode::Esc | KeyCode::Char('q') | KeyCode::Char('?') => app.close_help(),
            KeyCode::Char('j') | KeyCode::Down => app.scroll_help(1),
            KeyCode::Char('k') | KeyCode::Up => app.scroll_help(-1),
            KeyCode::PageDown | KeyCode::Char('d') => app.scroll_help(10),
            KeyCode::PageUp | KeyCode::Char('u') => app.scroll_help(-10),
            KeyCode::Char('g') => app.help_scroll = 0,
            _ => {}
        }
        return;
    }

    if app.screen == Screen::Revisions {
        match k.code {
            KeyCode::Esc | KeyCode::Char('q') | KeyCode::Char('r') => app.close_revisions(),
            KeyCode::Enter => app.revisions_select(),
            KeyCode::Char('j') | KeyCode::Down => app.revisions_move(1),
            KeyCode::Char('k') | KeyCode::Up => app.revisions_move(-1),
            KeyCode::PageDown | KeyCode::Char('d') => app.revisions_move(10),
            KeyCode::PageUp | KeyCode::Char('u') => app.revisions_move(-10),
            _ => {}
        }
        return;
    }

    match app.mode {
        Mode::RenameInput => {
            // RenameInput はメイン画面では発生しないが、念のため取消
            app.cancel_rename();
        }
        Mode::SearchInput => match k.code {
            KeyCode::Esc => {
                app.mode = Mode::Normal;
            }
            KeyCode::Enter => {
                if app.suggestion_idx.is_some() {
                    app.accept_suggestion();
                }
                app.mode = Mode::Normal;
                app.start_search();
            }
            KeyCode::Tab => app.accept_suggestion(),
            KeyCode::Down => app.suggest_move(1),
            KeyCode::Up => app.suggest_move(-1),
            KeyCode::Backspace => {
                app.query.pop();
                app.update_suggestions();
            }
            KeyCode::Char(c) => {
                app.query.push(c);
                app.update_suggestions();
            }
            _ => {}
        },
        Mode::Normal => {
            // フォーカスが質問ボックスなら、文字入力をそのまま流し込む
            // (IME がアルファベットキーを呑み込む環境でも Tab だけで使える)
            if app.focus == Focus::Question {
                match k.code {
                    KeyCode::Esc => app.defocus_question(),
                    KeyCode::Tab => app.cycle_focus(),
                    KeyCode::Enter => app.submit_question(),
                    KeyCode::Backspace => {
                        app.question.pop();
                    }
                    KeyCode::Char(c) => {
                        app.question.push(c);
                    }
                    _ => {}
                }
                return;
            }

            // 本文内検索モード (Ctrl-F の派生)
            if app.in_law_search_active {
                match k.code {
                    KeyCode::Esc => app.close_in_law_search(),
                    KeyCode::Enter => app.in_law_next_match(),
                    KeyCode::Backspace => app.in_law_search_backspace(),
                    KeyCode::Char(c) => app.in_law_search_input(c),
                    _ => {}
                }
                return;
            }

            match k.code {
                KeyCode::Char('f') if k.modifiers.contains(KeyModifiers::CONTROL) => {
                    app.open_in_law_search();
                }
                KeyCode::Char('q') => app.should_quit = true,
                KeyCode::Char('/') => app.mode = Mode::SearchInput,
                KeyCode::Tab => app.cycle_focus(),
                KeyCode::Char('e') => app.explain_current(),
                KeyCode::Char('f') => app.focus_question(),
                KeyCode::Char('H') => app.open_history(),
                KeyCode::Char('[') => app.prev_article(),
                KeyCode::Char(']') => app.next_article(),
                KeyCode::Char('a') => app.open_article_picker(),
                KeyCode::Char('m') => app.open_model_picker(),
                KeyCode::Char('?') => app.open_help(),
                KeyCode::Char('r') => app.open_revisions(),
                KeyCode::Char('y') => app.copy_conversation_to_clipboard(),
                KeyCode::Char('Y') => app.export_conversation_to_file(),
                KeyCode::Char('n') => app.in_law_next_match(),
                KeyCode::Char('N') => app.in_law_prev_match(),
                KeyCode::Char('c') => app.clear_article_selection(),
                KeyCode::Enter => {
                    if app.focus == Focus::Results {
                        app.open_selected();
                    }
                }
                KeyCode::Char('j') | KeyCode::Down => match app.focus {
                    Focus::Results => app.move_selection(1),
                    Focus::Law => app.scroll_law(3),
                    Focus::Explanation => app.scroll_explain(3),
                    Focus::Question => {}
                },
                KeyCode::Char('k') | KeyCode::Up => match app.focus {
                    Focus::Results => app.move_selection(-1),
                    Focus::Law => app.scroll_law(-3),
                    Focus::Explanation => app.scroll_explain(-3),
                    Focus::Question => {}
                },
                KeyCode::PageDown | KeyCode::Char('d') => match app.focus {
                    Focus::Results => app.move_selection(10),
                    Focus::Law => app.scroll_law(15),
                    Focus::Explanation => app.scroll_explain(15),
                    Focus::Question => {}
                },
                KeyCode::PageUp | KeyCode::Char('u') => match app.focus {
                    Focus::Results => app.move_selection(-10),
                    Focus::Law => app.scroll_law(-15),
                    Focus::Explanation => app.scroll_explain(-15),
                    Focus::Question => {}
                },
                KeyCode::Char('g') => match app.focus {
                    Focus::Law => app.law_scroll = 0,
                    Focus::Explanation => app.explain_scroll = 0,
                    _ => {}
                },
                _ => {}
            }
        }
    }
}
