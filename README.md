# deeptax

Terminal UI for tracking how **Japanese taxes are spent** — by region and
by category — with **DeepSeek** AI analysis. Written in Rust.

```
┌─ Search ──────┐┌─ Expenditure breakdown ─────┐
│ /Tokyo         ││ Tokyo — FY2023               │
└──────────────┘│ Welfare    ≈ 1兆3651億 (17.0%) │
┌─ Results ─────┐│ Education  ≈ 1兆3651億 (17.0%) │
│ ▶ Tokyo        │└──────────────────────────────┘
│   Osaka        │┌─ DeepSeek analysis ──────────┐
│   Okinawa      ││ ## Overview                  │
│   ...          ││ Tokyo's expenditure mix...    │
│                │├─ Question ───────────────────┤
│                ││ ▏                            │
└──────────────┘└──────────────────────────────┘
 deeptax  ⠹ Analysing...
```

## What it does

- **Expenditure breakdowns for the 47 prefectures + the national government**
  (sources: 総務省 地方財政状況調査 / 財務省 一般会計予算, approximate values)
- **14 expense categories** by purpose (民生費 Welfare · 教育費 Education ·
  公債費 Debt service · 土木費 Public works · 総務費 General administration ·
  商工費 Commerce & industry · 衛生費 Public health · 警察費 Police ·
  農林水産業費 Agriculture/forestry/fishery · 災害復旧費 Disaster recovery ·
  諸支出金 Misc. · 労働費 Labor · 消防費 Fire · 議会費 Assembly)
- **Central-government general account** broken into 13 lines (social security,
  debt service, local allocation tax grants, defense, public works, etc.)
- **Keyword search**: type a category name like `民生費` ("welfare") and the
  app surfaces the top-3 prefectures spending the most on it
- **DeepSeek streaming analysis** (Markdown): for any region or single category,
  ask why the spend looks the way it does, what funds it
  (地方税 / 地方交付税 / 国庫支出金 / 地方債), and how it compares to peers
- **Fiscal year switcher** (`r`): FY2021 / FY2022 / FY2023
- **Conversation history** persisted as JSON, exportable to Markdown
- **7 UI / output languages**: Japanese, English, French, Chinese, Russian,
  Hebrew, Korean

## Build

```bash
cargo build --release
```

Or install globally to `~/.cargo/bin/`:

```bash
cargo install --path .
```

Requires Rust ≥ 1.75 and a terminal with truecolor for the best look
(brand color: `#2B4593`).

## Configuration

Get a DeepSeek API key from <https://platform.deepseek.com>, then either:

**A. Project-local `.env`** (copy from `.env.example`):

```bash
cp .env.example .env
$EDITOR .env  # paste your sk-... key
```

**B. User-global `~/.config/deeptax/.env`** (recommended when installed
globally):

```bash
mkdir -p ~/.config/deeptax
chmod 700 ~/.config/deeptax
cat > ~/.config/deeptax/.env <<'EOF'
DEEPSEEK_API_KEY=sk-your-key-here
DEEPSEEK_MODEL=deepseek-chat
EOF
chmod 600 ~/.config/deeptax/.env
```

**C. Shell environment**:

```bash
export DEEPSEEK_API_KEY=sk-your-key-here
deeptax
```

The model can also be picked at runtime with `m` and is persisted to
`~/.config/deeptax/model.txt`.

## Run

```bash
deeptax
```

A startup banner and a language selection screen appear first
(`↑/↓` + `Enter`).

## Examples

| You type        | What happens                                                 |
|-----------------|--------------------------------------------------------------|
| `Tokyo`         | Opens Tokyo's FY2023 expenditure breakdown                  |
| `東京都`         | Same, in Japanese                                            |
| `Osaka FY2022`  | Opens Osaka prefecture's FY2022 breakdown                   |
| `国`             | Opens the central-government general account               |
| `Okinawa`       | Opens Okinawa's breakdown                                    |
| `民生費`         | Top-3 prefectures by welfare spending                        |
| `education`     | Same, by keyword (matches 教育費 description)               |

## Keys

### Search pane (left)
| Key | Action |
|---|---|
| `/` | Focus the search box |
| `↓` `↑` | Move within suggestion popup |
| `Tab` | Insert highlighted suggestion |
| `Enter` | Run search (or open the highlighted result) |
| `Esc` | Cancel input |

### Breakdown pane (top right)
| Key | Action |
|---|---|
| `j` `k` (or `↓` `↑`) | Scroll 3 lines |
| `d` `u` (or `PgDn` `PgUp`) | Scroll 15 lines |
| `]` `[` | Next / previous category |
| `a` | Open the category picker (filterable list) |
| `c` | Clear the current category selection |
| `Ctrl-F` | Incremental search inside the breakdown |
| `n` `N` | Next / previous match |
| `r` | Switch fiscal year |

### Analysis & question (bottom right)
| Key | Action |
|---|---|
| `e` | Ask DeepSeek to analyse (whole region or selected category) |
| `Tab` | Cycle focus through Results → Breakdown → Analysis → Question |
| `f` | Focus the question box |
| `Enter` (in question box) | Submit the question |
| `Esc` (in question box) | Defocus the question box |

### Global
| Key | Action |
|---|---|
| `H` | Conversation history browser |
| `y` / `Y` | Copy conversation to clipboard / export to `~/Documents/deeptax/` |
| `m` | DeepSeek model picker (persists choice) |
| `?` | In-app help |
| `q` / `Ctrl-C` | Quit |

In the **history browser**: `Enter` opens, `r` renames, `x` / `Del` deletes.

## Architecture

- `src/tax.rs` — 47 prefectures + central government dataset, 14 categories,
  search / fetch API
- `src/deepseek.rs` — DeepSeek `/chat/completions` SSE streaming
- `src/suggest.rs` — Static dictionary (region & category names) for autocomplete
- `src/history.rs` — `Conversation` schema + JSON persistence + search history
  / model preference files
- `src/app.rs` — App state, screen / mode / focus state machine
- `src/event.rs` — `AppEvent` enum (channel between async tasks and the UI)
- `src/i18n.rs` — UI strings for 7 languages, language → DeepSeek prompt mapping
- `src/ui.rs` — All `ratatui` rendering: panes, overlays, banner, Markdown
  renderer, hanging-indent line wrapper
- `src/main.rs` — `tokio::select!` event loop, terminal setup, key dispatch

## Persistence layout

```
~/.config/deeptax/
├── .env                      # your API key (chmod 600)
├── model.txt                 # last selected DeepSeek model
├── search_history.json       # past search queries
└── history/
    └── <id>.json             # one conversation per file
```

## Data sources & caveats

- The embedded prefecture-level numbers are **approximations**, derived from
  the average prefecture expenditure mix in 総務省「令和4年度 地方財政状況調査」
  scaled by population and total 歳出 size — they are *not* official decisive
  accounts. For policy or reporting work, cross-check with primary sources:
  - e-Stat: <https://www.e-stat.go.jp/>
  - 総務省 地方財政白書 / 地方財政状況調査
  - Each municipality's published 決算書
- Central-government figures are based on the FY2023 (令和5年度) budget
  proposal published by 財務省.
- DeepSeek answers are commentary, not authoritative analysis. Treat them as
  a starting point for further research.

## Acknowledgements

This project began as a fork of the [deepbible](https://github.com/nktkt/deepbible)
TUI: the rendering, streaming, history, and i18n scaffolding are reused
from there. The bible-lookup domain has been swapped out for a Japanese
public-finance dataset and an analyst-oriented prompt.

## License

MIT
