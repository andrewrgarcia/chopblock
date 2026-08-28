# ChopBlock — schema, style contract, and build plan

**Crate:** `chopblock` · **binary:** `chop` · **license:** MIT · **maintainer:** Andrew R. Garcia

**Revision 4** — reframed around the chat round-trip (§0, §2b, §7); time model (§5b); hardening pass after review (§2b unwrap/force, §5 key/verify, §5c Detail guard, §7 oracle rule). This document is the handoff. It is written so that a smaller model can build the crate one milestone per session without re-deriving any decision. Every decision that matters is here; anything not here is open and should be decided in the direction of *less*.

The Python prototype (`cleave.py` + `SPEC.md` + `prompts/` + `examples/`) is the **oracle**. It is not the product. The Rust crate must produce byte-identical `roll` and `pack` output and identical `lint`/`stats` findings on the two example days, then it may diverge.

---

## 0. What ChopBlock is, in one breath

**The model is the interface. The file is the state. The CLI is the round-trip.**

One markdown file per day — a **chop** — ordered by priority, every number measured, every slip written down. The chop carries its own update rules inside it, so you can paste it into any chat model, say *"update my list"*, and get back a correct next version. That is the workflow ChopBlock is built around, because that is how the work actually happens now: you do three tasks with a model, then tell it to update the list in the same session.

The CLI (`chop`) exists to make that round-trip fast and safe:

- `chop print` — put today's chop (plus its update protocol, plus optional context days) on your clipboard.
- `chop take` — accept the model's returned chop, verify it against the previous version (no silent drops, heads intact, slips tagged), show what changed, write it, keep the old one in history.
- `chop roll` / `lint` / `stats` / `pack` — the mechanical parts a model shouldn't be trusted with, or that need the whole block.

Two modes, one file format:

- **Mode A — chat (Claude Web, ChatGPT, anything with a text box).** Zero install works: the file's embedded protocol is enough. The CLI is an accelerator, not a requirement.
- **Mode B — agent (Claude Code, Cowork, any tool with a filesystem).** The agent reads and writes the chop directly and runs `chop lint`/`chop take` itself. Ship an `AGENTS.md` snippet so the agent knows the protocol without being told.

What it is *not*: a CLI to add items by hand. That's the tedious part every task manager already has, and it's exactly the part the model removes.
---

## 1. Vocabulary — cleave → ChopBlock

| was | is | note |
|---|---|---|
| cleave | **ChopBlock** / `chop` | crate `chopblock`, binary `chop` |
| block (dir) | **block** | unchanged — it's the butcher's block |
| cut (daily file) | **chop** | `block/2026-08-26.md` |
| `cleave roll` | `chop roll` | |
| `cleave lint` | `chop lint` | |
| `cleave pack` | `chop pack` | adds `--copy` (clipboard) |
| `cleave stats` | `chop stats` | |
| `cleave new` | `chop new` | |
| — | bare `chop` | renders today's chop as a board (§6) — the ygg pattern: bare command does the useful thing |
| — | `chop print` | emit the **packet** — chop + protocol + context — to clipboard/stdout (fur/ygg `printed` pattern) |
| — | `chop take` | accept an updated chop back from a model, verify, diff, write, keep history |
| — | **packet** | what travels to the model: protocol block + chop(s). Not stored; `take` unwraps it |
| — | **protocol block** | the versioned HTML comment inside every chop that tells a model how to update it |
| — | `.chop/` | disposable history dir for `take`/`undo` — the `.fur/` idea: safe to delete, never the record |
| `# CLEAVE PACK` | `# CHOP PACK` | header line of the pack format |
| `# Cut — <date>` | `# Chop — <date>` | title convention |
| `<!-- carried from … -->` | unchanged | |
| `.md` header comment | says `SPEC.md` | unchanged |

Everything else in `SPEC.md` (front matter, item grammar, `!`, `#slipped`, `#est`, `#policy`, `#blocked`, `@who`, `→ evidence`, head-is-identity, rolling rules, silent-drop rule, pack format) carries over verbatim. Rename the words, keep the rules.

The four prompts (`ingest`, `roll`, `audit`, `brief`) carry over with the same rename. They are part of the crate — shipped under `prompts/` and embedded with `include_str!` so `chop prompt audit` can print one.

---

## 2. Landscape — what it competes with, and where the gap is

Surveyed August 2026. The point is not to beat every tool at its own job; it is to show that nobody is doing *this* job.

| category | representatives | what they hold | what they don't |
|---|---|---|---|
| **Task managers** | Todoist, Things, TickTick, Notion, Linear, Jira | state: open/closed, assignee, due | the *argument* — why an item waited, what it was blocked on, what was measured. Vendor-owned; export is a copy you take on faith. |
| **PKM daily notes** | Obsidian daily notes, Logseq journals, SilverBullet | free-form markdown, one page per day, carry-over plugins | a grammar. Nothing enforces order-by-priority, measured numbers, or that a slipped urgent item stays visible. A model can read them but cannot lint or roll them deterministically. |
| **Plain-text task grammars** | todo.txt, Taskwarrior, org-mode | todo.txt has a real grammar (`(A)`, `+project`, `@context`); Taskwarrior has urgency math; org has agenda | todo.txt is one list, not a dated record — there's no yesterday. Taskwarrior is a database with a text UI. org-mode is Emacs-bound. None produce a defensible period summary. |
| **Daily-note CLIs** | `daylog` (scaffolds day/week/sprint files), `daylog` (Rust, frontmatter → dashboard), `jrnl`, assorted notes CLIs | file scaffolding, journaling, life metrics (sleep, lifts) | work semantics. Closest in *shape* (one md/day, YAML front matter, Rust binary, no deps) — ChopBlock should look like a sibling of these, not a stranger. |
| **Brag documents / work logs** | Julia Evans' brag doc, Pragmatic Engineer work-log template, BragBook, Locu | the *goal*: evidence for reviews and promotions | they are reconstructed quarterly from memory and PRs. The advice everywhere is "5 minutes daily beats 2 hours quarterly" — and nobody ships the daily side with a grammar. |
| **Standup bots** | Geekbot, Standuply, Slack workflows | manager-side visibility | ephemeral, chat-bound, no evidence, no aging, not the worker's record. |

**The gap ChopBlock fills:** the intersection of (a) daily and priority-ordered, (b) a grammar strict enough to lint and compute from, (c) plain markdown with no database, (d) designed from the first line to be read and written by an LLM, and (e) *producing* the brag document as a derivative instead of asking you to write one. `chop brief` over a quarter of chops **is** the brag doc — derived, so it can't claim more than the record supports.

**Closest ancestor in spirit:** todo.txt — one plain-text grammar, many tools. ChopBlock is todo.txt for the *day record* instead of the *task list*.

**One-paragraph positioning (reuse for README, crates.io description, LinkedIn):**

> Task managers store state; they don't store the argument. ChopBlock is a plain-markdown daily work record with a grammar: ordered by priority, every number measured, every slipped item tagged instead of quietly rolled forward. A Rust binary rolls yesterday into today, lints the rules, computes throughput and aging, and packs a window of days for a model — which can then audit the week or write the brief you'd otherwise reconstruct from memory before a review. No database, no account, no vendor. `rm -rf` the binary and the record is still there.

Sources for the survey: jvns.ca/blog/brag-documents · blog.pragmaticengineer.com/work-log-template-for-software-engineers · bragbook.io/what-is-a-brag-document · github.com/daylog/daylog · tylerfolkman.substack.com/p/i-tracked-my-life-in-markdown-for (daylog, Rust) · anarlog.so/blog/notetakers-for-developers (Logseq/Obsidian context) · todotxt.org · taskwarrior.org.


---

## 2b. The round-trip — the thing the product is

### The protocol block

Every chop carries, immediately after its front matter, a versioned HTML comment that a model reads and a renderer hides. It is the day-two metadata idea, formalized. It is short because it lives in every file; the long instructions live in the packet wrapper (below).

```markdown
<!-- chopblock:protocol 0.1
This is a ChopBlock chop: one day's work record. If asked to update it:
1. Return the WHOLE file, front matter to last line. Never a fragment.
2. Keep every item's head (text before the first " — ") exactly as is.
   Put progress, numbers, and state after the dash. Never rename a head.
3. Tick [x] only what the user says is done. Never remove an open item;
   to drop one write "- [x] DROP: <head> — <reason>".
4. Add new items to the block they belong to, at the position their
   priority earns. Do not reorder blocks unless told to.
5. Numbers stay as given. Hedged numbers get #est. Decisions that aren't
   code get #policy @owner. Waiting on someone gets @who.
6. Detail: add only what someone needs to act; cut what no longer does.
Rules: SPEC.md at github.com/andrewrgarcia/chopblock
-->
```

`chop lint` warns if the block is missing and `chop new`/`roll` always write it. The version number is what lets a model know which rules apply and lets the crate upgrade the text later.

### The packet (`chop print`)

What goes to the model. A wrapper around the chop in the same register as the ygg codex header:

```
# CHOP PACKET
chopblock: 0.1
block: block
today: 2026-08-26
context: 2026-08-25          ← optional earlier days, index only
mode: update                 ← update | roll | ingest

## INSTRUCTIONS
<the full update instructions — prompts/update.md — which say: return
 exactly one fenced markdown block containing the whole updated chop,
 nothing else; if the user gave raw notes, ingest them first per the
 rules; if mode is roll, produce tomorrow from today per SPEC §7>

## CONTEXT (read-only)
=== CHOP 2026-08-25 (index only) ===
…
=== END ===

## CHOP (update this one)
=== CHOP 2026-08-26 ===
<verbatim file>
=== END ===
```

- `chop print` → today's packet to stdout. `--copy` → clipboard (ygg clipboard module, verbatim). `--context N` → prepend N earlier days' *indexes* so the model has aging and slips in view without paying for their detail. `--mode roll` → the instructions ask for tomorrow instead of an update; the model does the roll with judgment, `chop take` verifies it against the mechanical roll.
- The user's message then is literally: *"update my list"* + paste. Or with notes: *"I finished the email and the deploy; the leak is at 1.2 GB/h now. Update my list"* + paste. The instructions tell the model how to ingest that.
- **Claude Projects shortcut:** put `prompts/update.md` in the project instructions once, then paste only the chop. `chop print --bare` emits the chop without the wrapper for exactly this.

### The return (`chop take`)

The model returns a fenced block. The user copies it. `chop take` (from clipboard by default; `--file`, or stdin) does, in order:

1. **Unwrap — by structure, never by fences.** Detail sections legitimately contain code blocks, so the reply has nested fences and a fence-based unwrapper takes the wrong one or errors on a good update. Rule: find the first line that is exactly `---` and is followed within 8 lines by a `date:` line; the chop runs from there to the last non-empty line, minus any trailing line that is only backticks. `=== CHOP … ===` / `=== END ===` wrapper markers, if echoed, are stripped. Two front-matter starts → Error ("two chops in reply"). No front matter → Error. The packet instructions still ask for a four-backtick fence, for readability in the chat — but nothing depends on it.
2. **Parse** — must parse. If not: print the error with line, write nothing.
3. **Verify against the current file** (the previous version of the same date) — this is `lint` with the previous chop as `prev`, plus three take-specific checks:
   - every open item in the previous version is present (by key), closed, or `DROP:`'d — *no silent drops*;
   - no head was renamed (a key that vanished while a similar new one appeared → Warn, show both);
   - front matter `date` unchanged, protocol block present.
4. **Diff summary** — `✔️ 3 ticked · +2 items · 1 slipped · 1 detail section rewritten`. `--diff` prints the line diff.
5. **Write** — previous version to `.chop/history/2026-08-26.<unix>.md`, new version to `block/2026-08-26.md`. Warns print and write (`--force` silences them). **Errors refuse, and no flag overrides an Error.** The escape hatch is the file itself: edit it, or write the `DROP:` line, and take again. The trust story rests on `take` being unbulldozable by a tired person at 6pm, and a second uglier flag is the first flag with extra steps.

`chop undo` restores the last history entry for a date. `.chop/` is disposable: delete it and nothing is lost but undo.

### Mode B — agents

An agent with a filesystem doesn't need the packet: it reads the file, edits it, runs `chop lint`. Ship:

- `AGENTS.md` (and a `SKILL.md` in the same words) — ten lines: what a block is, the head rule, "run `chop lint` after every edit and fix Errors", "run `chop roll` at the start of a new day, never write tomorrow by hand", "end the session by asking whether to update the chop".
- `chop take --file` (with `--stamp` if wanted) also works for agents that prefer to emit the whole file and let the crate verify.

The same protocol block in the file serves both modes; the wrapper is only for models that can't see the disk.

### Why this beats the tedious tools

Every task manager makes *you* the clerk. Here the model is the clerk and the crate is the auditor. The user never types an item into a form; they say what happened. The file is the record; the auditor guarantees nothing was lost in translation; history makes a bad update reversible. That is the sentence for the README and the post.
---

## 3. Style contract — "written like Andrew's tools"

Extracted from `yggdrasil-cli` and `fur-cli`. These are the rules the crate follows so it reads as a sibling. A model building this should treat the list as lint for its own code.

### 3.1 Code

1. **clap derive, one `Cli` with `Option<Commands>` + flattened `Args`.** Subcommand doc comments carry a one-line summary and a second paragraph saying *why the command exists* (see `Tree` and `Pick` in ygg `main.rs`).
2. **Bare invocation does the useful default.** `if std::env::args().len() == 1 { board::run_today("."); return; }` before `Cli::parse()`. `chop --help` still prints help.
3. **Pure core / thin shell.** Everything about *what* lives in modules with no I/O and full unit tests (`pick/state.rs`); everything about *how it's drawn* lives in a render module (`pick/ui.rs`). The parser and the roll must be testable without a filesystem.
4. **Byte-stable serialize/parse.** `render(parse(text)) == render(parse(render(parse(text))))` — the fur `document.rs` round-trip test is the model. A hand-edited chop that parses must re-serialize identically.
5. **Errors are `Result<T, String>`**, surfaced with an emoji `eprintln!`. Never panic on user data. "One bad document costs that document, not the archive" (fur `rebuild.rs`).
6. **Destructive operations refuse without `--force`.** `chop roll` won't overwrite an existing today. `chop new` won't clobber.
7. **Module docs (`//!`) explain design trade-offs, not just contents.** Read fur `lineage.rs` and `document.rs` headers: "Assertions, not records", "Cycles are data, not errors". ChopBlock's equivalents: "Order is the signal", "The head is the identity", "Slips are information".
8. **`// viceroy:` comments** mark deliberate changes from an earlier shape, with the reason. When porting from the Python and choosing to differ, mark it.
9. **Tests are sentences.** `oversized_payload_is_refused_rather_than_truncated`, `a_cycle_between_two_documents_is_representable`. Name the invariant, not the function.
10. **Small hand-rolled helpers over dependencies** when the thing is small (ygg's `base64`). Dependencies allowed: `clap`, `colored`, `chrono`, and `crossterm` only if/when an interactive picker ships. Not `atty` — `std::io::IsTerminal`. No serde for v0.1 — front matter is flat `key: value` and the Python parses it with a split; do the same.
11. **Zero-config.** No dotfile, no init step. A block is any directory with `YYYY-MM-DD.md` files in it.

### 3.2 Output aesthetics

1. **Emoji-led status lines**, one per event: `🪵`, `🔪`, `📋`, `⚠️`, `✔️`, `📦`. Pick a small fixed set and reuse (ygg: 🌳 📋 ⚠️ 📦 🐺 ✨; fur: ✍️ 📘 🏷️ ✔️ ❌).
2. **Heat colours on the same truecolor scale as ygg** — grey `130,130,130` / green `120,220,120` / amber `255,200,50` / red `255,95,95` — but the axis is **days open**, not tokens: 0 grey, 1–2 green, 3–6 amber, ≥7 red. Same function shape as `heat_color`; same `human_tokens` humanizer for pack sizes.
3. **Box-drawing separators** `━` / `─` for headers and footers, exactly like the sniff header in ygg `snapshot/run.rs`. Colour off when `!stdout().is_terminal()` or `NO_COLOR` is set.
4. **A bold magenta program name + cyan subject in the header line**: `✨ ygg pick  yggdrasil-cli/  46 files · 22.1k tok` → `🔪 chop  block/  2026-08-26 · 14 open · 2 slipped`.
5. **A footer that totals.** ygg's running token bill; ChopBlock's running counts. The footer is the reason the screen exists.
6. **Aligned columns padded past the longest name**, computed per frame (ygg `draw`). No table crate.
7. **Flavour header on the "smart" command**, the way `--sniff` has its wolf. `chop pack` gets one; keep it to four lines, and keep it in the same mythic register (a butcher's block, a cleaver — not Norse this time; it's its own thing).

### 3.3 README

Same skeleton as ygg/fur: centered logo placeholder → one-line tagline → **What is ChopBlock** → **Quick Start** (five commands) → one section per command with a terminal mockup → **How rolling works (Critical)** → **Philosophy** with the metaphor → **Roadmap** as *Completed (vX)* blocks → License. Crates.io badges once published.

---

## 4. Crate layout

```
chopblock/
├── Cargo.toml
├── README.md
├── SPEC.md                    ← ported from cleave, words renamed
├── PROTOCOL.md                ← ported
├── AGENTS.md                  ← Mode B protocol for agents (also shipped as SKILL.md)
├── prompts/
│   ├── update.md              ← the packet instructions (absorbs ingest + roll)
│   ├── audit.md  brief.md     ← ported, embedded via include_str!
├── examples/
│   ├── README.md
│   ├── 2026-03-09.md          ← ported verbatim (title line renamed)
│   └── 2026-03-10.md
├── tests/
│   ├── fixtures/              ← copies of examples + expected outputs from the Python
│   │   ├── roll-2026-03-11.expected.md
│   │   ├── pack-2.expected.md
│   │   ├── lint.expected.txt
│   │   └── stats.expected.txt
│   └── oracle.rs              ← integration tests: Rust output == Python output
└── src/
    ├── main.rs                ← Cli, Commands, Args, bare-invocation default
    ├── chop/
    │   ├── mod.rs
    │   ├── model.rs           ← Chop, Block, Item, FrontMatter, Tag (pure data)
    │   ├── parse.rs           ← &str → Chop  (Result<Chop, String>)
    │   ├── render.rs          ← &Chop → String (canonical; byte-stable)
    │   ├── key.rs             ← item identity: head normalization
    │   └── walk.rs            ← find chops in a dir, sort by date, prev/next
    ├── roll/
    │   ├── mod.rs             ← roll(prev: &Chop, date) -> Chop (pure)
    │   └── run.rs             ← file I/O, --force, messages
    ├── lint/
    │   ├── mod.rs             ← Finding { level, line, msg }; lint(chop, prev) -> Vec<Finding>
    │   ├── rules.rs           ← one fn per rule, each unit-tested
    │   └── run.rs             ← printing, exit code
    ├── stats/
    │   ├── mod.rs             ← per-day counts, slip rate, aging table (pure)
    │   └── run.rs
    ├── packet/
    │   ├── mod.rs             ← Packet { mode, today, context } ; wrap(&Chop, ctx) -> String ; unwrap(text) -> Result<String,String>
    │   ├── protocol.rs        ← PROTOCOL_BLOCK const (versioned), ensure/upgrade in a Chop
    │   ├── print.rs           ← chop print: --copy --context N --mode --bare
    │   └── take.rs            ← chop take: source (clip|file|stdin), verify, diff summary, history, undo
    ├── history/
    │   └── mod.rs             ← .chop/history/<date>.<unix>.md ; push / last / restore / log
    ├── pack/
    │   ├── mod.rs             ← pack(chops) -> String; tokens_est = ceil(chars/4)
    │   ├── clipboard.rs       ← ported from ygg pick/clipboard.rs, unchanged (also used by print/take)
    │   └── run.rs             ← --days/--since/--out/--copy, rescue-to-disk on clipboard failure
    ├── board/
    │   ├── mod.rs
    │   └── render.rs          ← bare `chop`: today's chop as a coloured board
    └── ui/
        ├── heat.rs            ← heat_color(days_open), human_tokens
        └── style.rs           ← header/footer/separator helpers, colour on/off
```

`chop/` is the only module the others depend on. `packet::take` depends on `lint` (verification is lint-with-prev plus three checks) and `history`; nothing else depends on each other.

---

## 5. Data model

```rust
// src/chop/model.rs

/// One line of the Index. `text` is everything after the checkbox and
/// optional `!`, first line only; `cont` holds continuation lines verbatim.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Item {
    pub closed: bool,
    pub urgent: bool,
    pub text: String,
    pub cont: Vec<String>,
    /// 1-based line in the source file; 0 when synthesized by roll.
    pub line: usize,
}

impl Item {
    pub fn full(&self) -> String;            // text + cont joined by ' '
    pub fn tags(&self) -> Vec<String>;       // "#slipped", "#est", ...
    pub fn waits(&self) -> Vec<String>;      // "@ops", ...
    pub fn has_evidence(&self) -> bool;      // contains "→ " or "-> "
    pub fn key(&self) -> String;             // see key.rs
    pub fn render(&self) -> String;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Block {
    /// "1", "2", "1b" — kept as text; ordering uses the numeric prefix.
    pub num: String,
    pub name: String,
    pub items: Vec<Item>,
    pub line: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Chop {
    pub path: Option<PathBuf>,
    /// Flat, ordered; unknown keys preserved.
    pub front: Vec<(String, String)>,
    /// Lines between front matter and `## Index`: title + comments.
    pub preamble: Vec<String>,
    /// Non-item lines inside Index (e.g. `<!-- order carried … -->`).
    pub index_extra: Vec<String>,
    pub blocks: Vec<Block>,
    /// Raw lines after `## Detail`, untouched.
    pub detail: Vec<String>,
}

impl Chop {
    pub fn date(&self) -> Option<&str>;
    pub fn front_get(&self, key: &str) -> Option<&str>;
    pub fn items(&self) -> impl Iterator<Item = (&Block, &Item)>;
}
```

```rust
// src/chop/key.rs — the head is the identity
//
// strip #tags, @who, evidence pointer, ~HH:MM, **, `, "(see detail)", leading "DROP:";
// take text before the first " — " / " – " / " - " / " -- ";
// lowercase; drop punctuation; collapse whitespace.
pub fn key(full: &str) -> String;

// Keys are FILE-scoped, not block-scoped. A duplicate key anywhere in one chop
// is a lint Error: two items with the same head cannot be tracked, and it is
// always a writing mistake. Per-block scoping was considered and rejected —
// moving an item between blocks is a normal reprioritization act, and
// block-scoped keys would make every move look like a drop plus an add.

// Rename detection for `take`. Hand-rolled Levenshtein on the two keys
// (small enough not to be worth a dependency — the ygg base64 argument).
// similarity = 1 - lev(a, b) / max(len(a), len(b)); a vanished key and a new
// key with similarity >= 0.80 is reported as a probable rename.
pub fn levenshtein(a: &str, b: &str) -> usize;
pub fn similarity(a: &str, b: &str) -> f64;
// test vectors:
//   ("cap the routing api leak", "cap the routing api leak today")  -> 0.80 (rename)
//   ("cap the routing api leak", "cap the leak")                    -> 0.50 (not)
//   ("decide the gate", "decide the gate for the counter")          -> 0.48 (not)
//   (x, x)                                                          -> 1.0
```

```rust
// src/packet/mod.rs
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode { Update, Roll }

pub struct Packet<'a> {
    pub mode: Mode,
    pub today: &'a Chop,
    /// Earlier chops, rendered index-only, oldest first.
    pub context: Vec<&'a Chop>,
    pub bare: bool,
}

pub fn wrap(p: &Packet) -> String;
/// Accept: a raw chop; a chop inside one ```markdown fence; a chop still
/// wrapped in `=== CHOP … ===` markers. Reject: zero or >1 fenced chops.
pub fn unwrap(text: &str) -> Result<String, String>;

// src/packet/take.rs
pub struct DetailDelta { pub block: String, pub before: usize, pub after: usize }
pub struct TakeReport { pub ticked: usize, pub added: usize, pub slipped: usize,
                        pub dropped: usize, pub renamed: Vec<(String, String)>,
                        pub detail: Vec<DetailDelta>, pub findings: Vec<Finding> }
/// Pure. Matches items across prev/next by key() over the whole file.
pub fn verify(prev: &Chop, next: &Chop) -> TakeReport;

```

```rust
// src/lint/mod.rs
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Level { Hint, Warn, Error }

pub struct Finding { pub level: Level, pub line: usize, pub msg: String }

pub fn lint(chop: &Chop, prev: Option<&Chop>) -> Vec<Finding>;
```

Rules, one function each in `rules.rs`, ported 1:1 from `cleave.py::lint`:

| rule | level |
|---|---|
| no front matter / missing `date` or `author` / date≠filename | Error |
| no Index blocks | Error |
| block numbering out of sequence (`1b` suffixes exempt) | Warn |
| block with no items | Warn |
| ≥3 open urgent items — "if everything is urgent, nothing is" | Warn |
| Detail heading number with no Index block | Warn |
| carried detail marker still present | Warn |
| hedge word (`about`, `roughly`, `around`, `approx`, `maybe`, `circa`, `~`) next to a number, no `#est` — Index and Detail | Warn |
| closed item with a number and no evidence pointer | Hint |
| `#blocked` without `@who` | Warn |
| `#policy` without `@who` | Hint |
| `#slipped` on a non-urgent open item | Hint |
| **silent drop** — open in prev, absent here (by key), not closed, not `DROP:` | Error |
| protocol block missing or older version | Warn |
| **duplicate key** — two items in the same chop normalize to the same head | Error |
| *(take only)* head renamed — a prev key vanished and a new key with `similarity() ≥ 0.80` appeared | Warn, show both |
| *(take only)* `date` changed between prev and next | Error |
| *(take only)* **Detail shrink** — a block's Detail lost > 40% of its non-empty lines, or > 8 lines, or vanished while the block still has open items | Warn, show before/after |
| *(take only)* whole `## Detail` vanished while open items remain (the truncated-paste signature) | Error |
| urgent open item whose key was urgent+open in prev, missing `#slipped` | Warn |

Exit code: 1 if any Error, else 0.

```rust
// src/stats/mod.rs
pub struct DayRow { pub date: String, pub opened: usize, pub closed: usize, pub open: usize,
                    pub urgent: usize, pub slipped: usize, pub waiting: usize, pub policy: usize }
pub struct AgeRow { pub days: i64, pub urgent: bool, pub slipped: bool, pub waiting: bool,
                    pub policy: bool, pub blocked: bool, pub block: String, pub text: String }
pub struct Stats { pub days: Vec<DayRow>, pub slipped_urgent: usize, pub total_urgent: usize,
                   pub aging: Vec<AgeRow>, pub waits: Vec<(String, usize)> }
pub fn stats(chops: &[Chop]) -> Stats;
```

---

## 5b. Time — what is stamped, by whom, and what is deliberately not

**The rule: the model never writes a timestamp.** A chat model doesn't reliably know the clock and will fabricate a plausible one. Only the crate stamps, because only the crate has a clock. `chop take` rejects any `~HH:MM` marker it didn't write itself (Warn, stripped) and `prompts/update.md` says so explicitly.

Four layers, in order of cost:

**1. The date — always, free.** The filename and front-matter `date` are the timestamp for everything in the file. Most work does not need finer resolution than "which day", and pretending otherwise is how a work record turns into a timesheet.

**2. History — always, free, and the strongest answer.** `.chop/history/<date>.<unix>.md` already holds a full snapshot per `take`. The sequence of those files *is* a timestamped audit trail at minute resolution, and it costs zero characters inside the chop. "When did I mark the leak fixed?" is answered by diffing consecutive history entries, not by reading the chop. This is the fur move: the derived index carries the operational detail; the document stays readable.

- `chop log [DATE]` — one line per take: `14:32  +2 items · 3 ticked`, `16:05  1 ticked · detail rewritten`. Reads `.chop/history/`, writes nothing.
- Since `.chop/` is disposable, this is best-effort by design. A block under git gets the same trail permanently from `git log` — which is the recommended setup and should be one line in the README.

**3. Closure stamps — opt-in, written by the crate.** `chop take --stamp` (and `stamp = true` if a config ever exists) appends `~14:32` to exactly the items that went `[ ]` → `[x]` in this update. Local time, no date (the file is the date).

```
- [x] Cap the routing-api leak — 6000M + restart 04:00. Fleet 12.15 → 4.60 GB ~14:32 → evidence/2026-03-10-mem.txt
```

Grammar: `~HH:MM` sits after the text, before the evidence pointer; `key()` strips it like any other marker, so it never affects identity; `lint` accepts it only on closed items. Off by default — most people don't want it, and the ones who bill hours do.

**4. `updated_at` in front matter — written by `take` and `roll` only.** Never by `render`. This preserves the byte-stability invariant (`render(parse(x)) == x`): re-rendering a file must never change it, so no clock may be read during render. Same reasoning as fur's derived `updated_at`, arrived at from the other direction.

**Deliberately not:** start times, durations, elapsed-time fields, session tracking, "time spent". Those make a timesheet, which is a different and worse product — it measures presence instead of outcome, and it's the thing every tedious tool already does. Aging (`days` in `chop stats`) is the temporal metric that matters here, and it's derived from the block, not stored.

**Where it lands in the plan:** the `~HH:MM` grammar and the `key()`/`lint` handling go in **M1**; `--stamp`, `updated_at`, and `chop log` go in **M2** alongside `take` and `history`.

---

## 5c. Detail is the unguarded surface — the guard

The silent-drop rule protects the Index. Detail is the evidence, and a model that trims a section from twelve lines to two — or a chat UI that truncates a long paste — would pass every Index check. So `take` audits Detail too, per block, by comparing non-empty line counts between prev and next:

| what happened | verdict |
|---|---|
| a block's Detail grew, or shrank ≤ 40% and ≤ 8 lines | nothing to say |
| a block's Detail shrank > 40% or > 8 lines | **Warn** — `detail 3 · infrastructure: 14 → 4 lines` |
| a block's Detail vanished while the block still has open items | **Warn**, louder |
| the whole `## Detail` section vanished while open items remain | **Error** — this is what a truncated paste looks like, and nothing is written |

The thresholds are deliberately loose: the protocol *asks* the model to cut Detail that no longer changes what anyone does, so shrinking is normal. The point is only that a shrink is on the screen before it's on disk, and that the one shape that is almost never legitimate — everything below the fold gone — cannot be written by accident.

`take --diff` shows the Detail diff in full. `chop undo` is one command away regardless.

---

## 6. CLI surface and output

### `chop` (bare) — the board

```
🔪 chop  block/  2026-08-26 · 14 open · 2 slipped · waiting on @ops(2) @dba(1)

1 · dispatch-board
  [ ] !S  1d  Prototype with the ETA column — running at 10.0.4.18:4406, missing…
  [ ]     0d  ETA-to-dock counter — backend working end to end, still has to be…
  [ ]  @P 0d  Decide the gate for the counter — with "released" only, 11 of 38…
  [x]         Email the two devs who own the legacy screens — sent, cc ops lead
  [x]         Confirm whether the scheduler already computes lead times — it does
2 · yard-kiosk
  [ ]     1d  Sporadic crashes — start counting them. Hardware ruled out
4 · process-supervisor
  [x] !       routing-api leaking 1.6 GB/h — ceiling 6000M + restart 04:00. Fleet…
  [ ] !S  1d  21 sockets with no supervisor — 21 → 12 today, no outages. Left:…

───────────────────────────────────────────────────────────────────────────
🪵 9 closed · 14 open · slip 2/4 · flags: ! urgent S slipped @ waiting P policy B blocked
```

- Days-open column coloured on the heat scale (§3.2). Closed items dim. Urgent `!` red. `#slipped` amber.
- `chop 2026-08-25` renders a specific day; `chop --path other/block` another block.
- Bare `chop` in a directory with no chops prints the one-line hint: `⚠️  no chops here — chop new`.

### `chop print [DATE] [--copy] [--context N] [--mode update|roll] [--bare]`
The packet (§2b). Default stdout; `--copy` to clipboard with the ygg three-branch report.

```
📋 packet 2026-08-26 · context 2 days · 6.1k tok → clipboard (wl-copy)
   say: "update my list" — then paste. Bring the reply back with: chop take
```

### `chop take [--file F | --clip | -] [--diff] [--force]`
```
🔪 take 2026-08-26   ✔️ 3 ticked · +2 items · 1 slipped · detail 1 · dispatch-board: 31 → 26 lines
WARN  block/2026-08-26.md:31  hedged number without #est: 'Sporadic crashes — roughly 3/week'
WARN  detail 3 · infrastructure: 14 → 4 lines — check nothing was lost (chop take --diff)
   previous → .chop/history/2026-08-26.1787801122.md   (chop undo to revert)
```
On an Error nothing is written and the reasons are listed; the model's text is left on the clipboard so the user can reply "fix: …" and take again. There is no flag that writes over an Error; `--force` only silences Warns.

### `chop log [DATE]`
The take trail for a date, from `.chop/history/`. Best-effort; empty if history was deleted.

```
🪵 2026-08-26
   14:32  +2 items · 3 ticked
   16:05  1 ticked · detail rewritten (1 · dispatch-board)
   17:41  1 slipped · +1 item
```

### `chop undo [DATE]`
Restores the last history entry. `🩹 restored 2026-08-26 from 12:38`.

### `chop new [--date D] [--path P]`
Writes the template. Prints `📄 block/2026-08-26.md`.

### `chop roll [--date D] [--no-detail] [--stdout] [--force]`
```
🔪 rolled 2026-08-25 → 2026-08-26   14 open carried · 2 slipped · order carried, not reconsidered
```
Output file byte-identical to the Python's for the fixtures.

### `chop lint [PATHS…]`
```
WARN  block/2026-08-26.md:13  4 open urgent items — if everything is urgent, nothing is
HINT  block/2026-08-26.md:41  #policy without an owner (@who): 'Decide target: cluster vs VM — …'
ERROR block/2026-08-26.md     silent drop — open in 2026-08-25.md but absent here: '…'
```
Levels coloured (amber/grey/red). Same line format as the Python so the fixtures compare.

### `chop stats [--path P]`
Same table as the Python, plus colour on the days column. Footer `flags:` line unchanged.

### `chop pack [--days N] [--since D] [--out PACK.md] [--copy] [--prompt audit|brief]`
- Default: stdout. `--out` writes. `--copy` puts it on the clipboard via the ported `clipboard.rs` (native tool first, OSC 52 fallback, **rescue to disk** if the clipboard can't be trusted — same three-branch reporting as ygg `pick/run.rs`).
- `--prompt audit` prepends `prompts/audit.md` with `{{PACK}}` substituted, so `chop pack --days 7 --prompt audit --copy` is the whole weekly loop: paste into any model.
- Flavour header (four lines, own register) printed to stderr on `--copy`/`--out`, never into the pack itself.

```
📋 7 chops · 31 KB → clipboard (wl-copy)
```

### `chop prompt <update|audit|brief>`
Prints the embedded prompt. For people who want to wire their own model.

### Deferred (roadmap, not v0.1)
- `chop tick <n>` / `chop add "<text>"` — shell mutation. Explicitly low priority: the model is the clerk. Only for people with no model in the loop.
- `chop pick` — crossterm picker to tick items interactively (ygg `pick` pattern). Only after the board is right.
- `chop audit` / `chop brief` calling a model directly. Keep the crate model-agnostic; the prompt + pack + clipboard path already does this with any model.

---

## 7. Development plan

Six milestones. Each is one session for a mid-tier model, with the Python as the oracle for `roll`/`lint`/`stats`/`pack` and hand-written fixtures for `print`/`take`. **Rule: no behaviour beyond this document.** Divergence from the Python is a `// viceroy:` comment with a reason.

The order is deliberate: the round-trip ships before the analytics, because the round-trip is the product and the analytics are why you keep using it.

### M0 — Skeleton and oracle fixtures *(30 min)* ✅ DONE
- `cargo init --name chopblock`, binary `chop`, deps per §8. **No `atty`** — unmaintained, carries an advisory; use `std::io::IsTerminal` (std since 1.70).
- Copy `SPEC.md`, `PROTOCOL.md`, `examples/`, `prompts/audit.md`, `prompts/brief.md`; rename words per §1. Write `prompts/update.md` by merging the old `ingest.md` + `roll.md` under the packet contract (§2b). Add the protocol block to both examples and the template.
- Generate fixtures from the Python (after the same rename + adding the protocol block to its examples): roll, pack, lint, stats. Strip `generated:` before comparing.
- `main.rs` with the full §6/§9 surface, handlers `todo!()`.
- **Done when:** builds, `chop --help` lists everything, fixtures committed.

### M1 — Parse, render, key, protocol *(pure)* ✅ DONE
- `chop/{model,parse,render,key,walk}.rs`; `packet/protocol.rs` (const + `ensure()` that inserts/upgrades the block without touching anything else).
- Tests: round-trip byte stability on both examples; `key()` cases **including `~HH:MM` stripping**; unknown front-matter keys preserved; Detail untouched; `ensure()` is idempotent; **`render` reads no clock** (render the same chop twice a second apart → identical bytes).
- Plain uncoloured board for bare `chop`.
- **Done when:** `render(parse(x)) == x` and `cargo test` green.

### M2 — Print and take *(the product)*
- `packet/{mod,print,take}.rs`, `history/mod.rs`, port `clipboard.rs` from ygg verbatim with tests.
- `unwrap()` tests: raw chop; one fence; fence with wrapper echoed; two fences → error; prose around the fence ignored.
- `unwrap()` is structural (§2b): tests for a chop whose Detail contains a ``` code block; a reply with no fence; the wrapper echoed back; two chops → Error.
- `verify()` tests: tick only; add item; move item between blocks (must be neutral, not drop+add); silent drop → Error; renamed head → Warn with both strings, using the §5 `similarity()` vectors; `DROP:` accepted; date change → Error; duplicate key → Error; Detail shrink per §5c (grow, small shrink, >40%, vanished-with-open-items, whole section gone → Error).
- `take` writes history before the file; `undo` restores; `log` reads the trail; `--stamp` marks newly-closed items and `updated_at` is set by `take`/`roll` only; a model-supplied `~HH:MM` is stripped with a Warn. `--force` overrides Warn only, never a parse failure.
- **Done when:** the hand-written take fixtures pass, and a real round-trip through Claude Web on `examples/2026-03-10.md` — "I finished the email; update my list" — takes cleanly with the expected summary.

### M3 — Lint and roll
- `lint/rules.rs` one fn per rule, positive + negative test each; `roll/` pure + run.
- **Done when:** `chop lint examples` and `chop roll examples --date 2026-03-11 --stdout` are byte-identical to the fixtures.
- **Oracle rule, stated once:** the Python is a transition test, not a spec. If the builder identifies a Python behaviour as wrong, the fixture may be regenerated by hand — with a `// viceroy:` at the divergence and a line in `tests/fixtures/DIVERGENCES.md` saying what changed and why. Nobody spends a session reproducing an off-by-one already known to be wrong.

### M4 — Stats and pack
- `stats/`, `pack/` with `--prompt audit|brief`, `--copy`, rescue-to-disk.
- **Done when:** fixtures match; `chop pack --days 7 --prompt audit --copy` round-trips through a model and the audit reads correctly.

### M5 — Board, aesthetics, README, AGENTS.md
- `ui/{heat,style}.rs`; colour the board, lint levels, stats days column; print/take status lines per §6; `IsTerminal`/`NO_COLOR` gating.
- README in the ygg/fur skeleton, **leading with Mode A** ("works with zero install") — that line is the hook, and it's how most people work today. But A is the slower path and B is the one that keeps them, so: **two GIFs, back to back.** First `chop print --copy` → paste → "update my list" → `chop take` (30 s). Second, Claude Code with `AGENTS.md`: the user says "I finished the deploy" and the chop is already updated and linted (10 s), captioned *"if your model has a filesystem, skip the clipboard."* Then `AGENTS.md`.
- **Done when:** board matches the §6 mockup; non-tty output plain; every subcommand has a mockup.

### M6 — Publish
- `cargo publish --dry-run`; metadata from §8. Tag `v0.1.0`.
- README roadmap: *Completed (v0.1)* = all above; *Planned (v0.2)* = `tick`/`add`, `chop pick`; *(v0.3)* = multi-author blocks, `audit`/`brief` in-binary; *(v1.0)* = MCP server so an agent can `print`/`take` without a shell.
- Then the post, from the §2 paragraph + the §2b closing sentence + one real `chop take` screenshot.

### Model / effort routing (moxi-session-pilot style)

| milestone | tier | effort | why |
|---|---|---|---|
| M0 | Haiku-class | low | mechanical |
| M1 | Sonnet-class | high | parser + `key()` + protocol insertion are where correctness lives |
| M2 | Sonnet-class | high | `unwrap`/`verify` semantics decide whether users trust `take`; test against a real chat model |
| M3 | Sonnet-class | medium | rule-by-rule port; fixtures catch drift |
| M4 | Sonnet-class | medium | string assembly; clipboard already ported |
| M5 | Sonnet-class | medium | taste work — hand it §3.2 and ygg `pick/ui.rs` |
| M6 | Haiku-class | low | metadata and tagging |

**Session protocol for the builder:** read this file and `SPEC.md`; run `cargo test`; state the next milestone; end with a `NEXT TASK` footer naming milestone, tier, and the one blocker if any.
---

## 8. Cargo.toml

```toml
[package]
name = "chopblock"
version = "0.1.0"
edition = "2021"
description = "A plain-markdown daily work record with a grammar: ordered by priority, measured, rolled honestly, readable by a model."
license = "MIT"
repository = "https://github.com/andrewrgarcia/chopblock"
keywords = ["worklog", "markdown", "cli", "productivity", "llm"]
categories = ["command-line-utilities"]

[[bin]]
name = "chop"
path = "src/main.rs"

[dependencies]
clap = { version = "4", features = ["derive"] }
colored = "2"
chrono = "0.4"
```

Three dependencies. Terminal detection is `std::io::stdout().is_terminal()`; colour is off when it's false or `NO_COLOR` is set.

---

## 9. main.rs skeleton (M0 target)

```rust
//! chopblock — one markdown chop per day. roll · lint · stats · pack

mod board;
mod chop;
mod history;
mod lint;
mod pack;
mod packet;
mod roll;
mod stats;
mod ui;

use clap::{Parser, Subcommand};

#[derive(Parser, Debug)]
#[command(
    name = "chop",
    author,
    version,
    about = "🔪 ChopBlock — a daily work record with a grammar.",
    long_about = "One markdown file per day, ordered by priority, every number measured, \
                  every slip written down.\n\nRun `chop` bare to see today's board."
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Option<Commands>,

    /// Block directory (default: current directory)
    #[arg(long, global = true, default_value = ".")]
    pub path: String,

    /// A date to show instead of today (bare `chop` only)
    pub date: Option<String>,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    /// Put today's chop and its update protocol on the clipboard
    ///
    /// This is the front door. Say "update my list" to any chat model,
    /// paste, and bring the reply back with `chop take`. `--context N`
    /// adds N earlier days as read-only indexes so slips and aging are in
    /// view; `--bare` omits the wrapper for a Project that already holds it.
    Print {
        date: Option<String>,
        #[arg(long, short = 'c')]
        copy: bool,
        #[arg(long, value_name = "N")]
        context: Option<usize>,
        #[arg(long, default_value = "update")]
        mode: String,
        #[arg(long)]
        bare: bool,
    },

    /// Accept a model's updated chop: verify, diff, write, keep history
    ///
    /// Reads the clipboard by default. Refuses on any Error — a silent
    /// drop, a changed date, a parse failure — and writes nothing, so a
    /// bad reply can never overwrite a good record.
    Take {
        #[arg(long)]
        file: Option<String>,
        /// Append ~HH:MM to items closed by this update (local time)
        #[arg(long)]
        stamp: bool,
        #[arg(long)]
        diff: bool,
        #[arg(long)]
        force: bool,
    },

    /// Show the take trail for a date, from .chop/history/
    Log {
        date: Option<String>,
    },

    /// Restore a chop from the last `take`
    Undo {
        date: Option<String>,
    },

    /// Create an empty chop for a date
    New {
        #[arg(long)]
        date: Option<String>,
    },

    /// Roll the latest chop forward into a new day
    ///
    /// Closed items leave, open items are inherited, and any urgent item
    /// that wasn't closed is tagged #slipped. Detail is carried under a
    /// marker for you to rewrite or delete. Block order is carried, not
    /// reconsidered — reordering is your first act of the day.
    Roll {
        #[arg(long)]
        date: Option<String>,
        #[arg(long)]
        no_detail: bool,
        #[arg(long)]
        stdout: bool,
        #[arg(long)]
        force: bool,
    },

    /// Check chops against the spec
    ///
    /// Errors are things a model or a reader would misread the record over:
    /// a silent drop, a date that doesn't match the file. Warnings are the
    /// rules that keep the record honest. Hints are taste.
    Lint {
        paths: Vec<String>,
    },

    /// Throughput, slip rate, and the aging table
    Stats,

    /// Bundle a window of chops for a model
    ///
    /// One file, with an index and token estimates, so a week fits in a
    /// context window. `--copy` sends it to the clipboard; `--prompt`
    /// prepends one of the shipped prompts.
    Pack {
        #[arg(long)]
        days: Option<usize>,
        #[arg(long)]
        since: Option<String>,
        #[arg(long)]
        out: Option<String>,
        #[arg(long, short = 'c')]
        copy: bool,
        #[arg(long, value_name = "NAME")]
        prompt: Option<String>,
    },

    /// Print one of the shipped prompts (ingest, roll, audit, brief)
    Prompt {
        name: String,
    },
}

fn main() {
    // Bare `chop` shows today's board, the way bare `ygg` lists the directory.
    if std::env::args().len() == 1 {
        board::run(".", None);
        return;
    }

    let cli = Cli::parse();

    match cli.command {
        None => board::run(&cli.path, cli.date.as_deref()),
        Some(Commands::Print { date, copy, context, mode, bare }) =>
            packet::print::run(&cli.path, date.as_deref(), copy, context, &mode, bare),
        Some(Commands::Take { file, stamp, diff, force }) => packet::take::run(&cli.path, file.as_deref(), stamp, diff, force),
        Some(Commands::Log { date }) => history::log(&cli.path, date.as_deref()),
        Some(Commands::Undo { date }) => history::undo(&cli.path, date.as_deref()),
        Some(Commands::New { date }) => roll::run::new(&cli.path, date.as_deref()),
        Some(Commands::Roll { date, no_detail, stdout, force }) =>
            roll::run::roll(&cli.path, date.as_deref(), no_detail, stdout, force),
        Some(Commands::Lint { paths }) => lint::run::lint(&cli.path, &paths),
        Some(Commands::Stats) => stats::run::stats(&cli.path),
        Some(Commands::Pack { days, since, out, copy, prompt }) =>
            pack::run::pack(&cli.path, days, since.as_deref(), out.as_deref(), copy, prompt.as_deref()),
        Some(Commands::Prompt { name }) => pack::run::prompt(&name),   // update | audit | brief
    }
}
```

---

## 10. Non-goals (write these into the README's "What ChopBlock is not")

- Not a task manager: no assignees, no due dates, no sync, no app, and no form to type items into — the model is the clerk.
- Not a journal: feelings go elsewhere.
- Not a ticket system: chops point at tickets, they don't replace them.
- Not model-specific: it ships prompts and a pack format, not an API key.
- No database, ever. `rm -rf` the binary and the block is still the record.

---

## 11. Open questions (decide during M4, not before)

1. Whether `chop` bare should show *today* or the *latest* chop when today doesn't exist yet. Leaning: latest, with a dim `(latest — run chop roll)` note in the header.
2. Whether the flavour header on `pack` is worth having at all. If it doesn't land in four lines, cut it.
3. Whether to accept `- [ ]` items outside any `###` block (a flat chop). The Python ignores them; a Warn is probably kinder.
4. The Detail-shrink thresholds (40% / 8 lines). Ship them, then tune from real takes; they only gate a Warn.

**Closed since:** the punctuation question in `key()` — settled 2026-08-26, apostrophes elide and other marks join. See `tests/fixtures/DIVERGENCES.md` and SPEC §5b.

Everything else is decided above. Settled in the review pass, so they don't get re-litigated: unwrap is structural (§2b); keys are file-scoped and duplicates are an Error (§5); `--force` never overrides an Error (§2b); rename = Levenshtein similarity ≥ 0.80 (§5); Detail is audited (§5c); no `atty` (§8); the oracle can be overruled with a marked divergence (§7 M3).


---

## 12. Session log

### 2026-08-26 — examples re-themed

`examples/` is now a sous chef's Monday and Tuesday (Marisol Vega, `spring-menu` / `walk-in` / `prep-line` / `equipment` / `supplier trial`). The previous examples were an infrastructure log, which made the format look domain-specific and read too close to the maintainer's own work.

The structure was preserved deliberately so the fixtures stay comparable: same item counts (18 opened / 7 closed on day one, 11 / 8 on day two), same two `#slipped` urgents, same `#policy` items, same lint findings by kind. Only `waiting` moved, 3 → 4, because a second `@chef` was added so the board test exercises aggregation rather than a count of one.

All four fixtures regenerated. Two assertions updated: `the_board_renders_the_latest_day` now looks for `spring-menu` and `@chef(2)`, and `first_seen_remembers_the_earliest_day_an_item_appeared` keys off the costing item.

**Choose examples from a domain the reader does not work in.** A kitchen makes the grammar visible — priority order, measured numbers, a slip — without anyone pattern-matching on the subject matter. That is a rule for any future example, not a one-off.

### 2026-08-26 — M0 + M1 complete

Built: `Cargo.toml` (3 deps, no `atty`), `src/lib.rs` + `src/main.rs` with the full CLI surface, `chop/{model,parse,render,key,walk}`, `packet/protocol` (+ `protocol_0_1.txt`), `ui/{heat,style}`, `board/render` (working, plain + coloured), and honest `pending` stubs for every unbuilt command. Vocabulary renamed throughout; protocol block added to both examples, the template, and SPEC §2b. Oracle renamed to `oracle/chop_oracle.py`; four fixtures generated and committed.

**44 tests green** (38 unit, 6 integration). The round-trip invariant is proven against the real example files, including a test that `render` reads no clock.

Two things worth carrying forward:

1. **`roll` ordering was wrong in the oracle** and was fixed there: it prepended the title, pushing the protocol block below it, which contradicted SPEC §2b ("immediately after the front matter"). The oracle now replaces the title in place. Fixtures were generated after the fix.
2. **A divergence candidate is open** — `tests/fixtures/DIVERGENCES.md`, the hyphen question in `key()`. Decide it in M3; it touches `stats.expected.txt` and `lint.expected.txt` if changed.

**Local toolchain note:** verified against rustc/cargo 1.75 (Ubuntu apt), which required pinning `clap = =4.4.18` temporarily — clap ≥ 4.6 needs edition2024. `Cargo.toml` ships the permissive ranges (`clap = "4"`); `rust-version = "1.70"` is declared. If CI uses a modern toolchain this is a non-issue; the pin was only to compile here.

### 2026-08-27 — FUR-style filenames

`BLOCK-YYYYMMDD-<shortid>.md`. Adopted for compatibility with the maintainer's other tools, but it pays for itself here too, and only became necessary this session: **once `until:` exists, an anchor date is no longer unique.** Two blocks can legitimately share one. The short id separates them, sorts them stably, and lets `ls` answer which block is which without opening anything.

`src/block/name.rs` owns the parsing; `walk.rs` sorts by `(date, short_id)` from the name alone, so listing a board never reads it. `find(board, date)` resolves by *anchor date* rather than filename, because a caller knows the day and not the id.

Read but never written: `BLOCK-YYYYMMDD.md` (no id yet) and the bare `YYYY-MM-DD.md` from v0.1. Lint Hints the rename; the first write that mints an id renames the file. New Error: a filename whose date or id disagrees with the front matter.

This is the migration problem from yesterday in its easy form, and here the format solves it — read the old shape, write the new, rename on touch. The head-rename case still has no path, and `chop migrate` is still owed. **60 tests.**

---

**NEXT TASK — M2: `chop print` / `chop take` / `chop log` / `chop undo`.**
Model: Sonnet-class, thinking on, high effort. This is the product; `unwrap()` and `verify()` semantics decide whether anyone trusts `take`.
Start by reading §2b, §5, §5c of this file and `src/chop/key.rs`. Port `clipboard.rs` from `yggdrasil-cli/src/pick/clipboard.rs` verbatim, tests included.
Blocked on nothing.


### 2026-08-26 — `prompts/update.md` written; punctuation settled

`prompts/update.md` was the gap M0 left: the plan said to merge the old `ingest.md` and `roll.md` under the packet contract, and only `audit.md` and `brief.md` had been carried over. Three shipped doc lines pointed at files that did not exist (`SPEC.md:113`, `PROTOCOL.md:17`, `PROTOCOL.md:27`); all three now point at `update.md`.

One file rather than two, because the packet header carries `mode: update | roll` — the model is told which job it is doing, so it cannot read the wrong instructions. Ingesting raw notes stopped being a mode of its own and became a section, since both modes do it. The prompt ends with a section listing what `take` refuses versus what it merely flags; telling the model the acceptance criteria up front should cut the refuse-and-retry loop.

**Punctuation in `key()` settled early**, ahead of M2 rather than in M3, because `take` is where it bites and the migration cost was zero on the day exactly one private block existed. Apostrophes elide, other marks join. Both implementations changed together, so it is a format decision rather than a divergence; the reasoning is in `tests/fixtures/DIVERGENCES.md`. **42 lib tests + 6 integration.**

The refinement worth remembering: the first attempt made *all* punctuation a joiner, and the test suite caught that it split `supplier's` into `supplier s` — which would break on any model that drops an apostrophe, the very failure the change was meant to prevent. Third time the tests have been right and the expectation wrong.


### 2026-08-27 — format v0.2

The vocabulary moved, and it moved because the title format forced the question. `# Block — <date> #<hash>` only parses one way: **the file is the block**. v0.1 had shipped with "block" meaning both the file and a priority group inside it — nobody caught it because each reading works alone.

Settled: **chop** = one item of work; **block** = one file, one period; **section** = a priority group; **board** = the folder. The binary stays `chop`, now purely the verb. Code: `Chop`→`Block`, `Block`→`Section`, `Item`→`Chop`, `src/chop/`→`src/block/`.

Also in v0.2:

- **Ids.** UUID in the front matter, first eight on screen — the FUR split. `from:` now chains by id rather than filename, so a block can be retitled or re-anchored without breaking the chain. Optional by design: a hand-written block is legal without one (Hint, not Error) and the first `roll`/`take` adopts it, which is what keeps the zero-install claim true. `src/block/id.rs` mints v4 UUIDs from `/dev/urandom` with a clock+address fallback.
- **Spans.** `until:` optional; `date` stays the anchor everything sorts and ages by. Permitted because the period is the worker's call, discouraged in the docs because a month cannot slip, it only sags.
- **The budget.** `budget:` default 20. The reason is stated in SPEC §2c: a model in the loop is an asymmetric pump — adding is free, carrying is automatic, and retiring needs a written `DROP:`. So the format had friction on pruning and none on planting. Three mechanisms: prompt rule 9 ("add only what the person named"), the front-matter key, and a lint Warn plus a coloured board count. No auto-archive, ever — the silent-drop rule is the trust story.

**53 tests green.** SPEC rewritten rather than substituted, because the first blind pass mapped both "chop" and "block" onto "block" and produced sentences like "A block is a directory of blocks."

Two bugs found in the process, both by tests or lint rather than by reading:

1. **`fs::read("/dev/urandom")`** hung the whole suite — an endless stream read to the end. `File::open` + `read_exact` instead. It failed as SIGKILL, not as an assertion, which is worth remembering: a test that hangs looks like a broken harness.
2. **A vocabulary change has no migration path.** Hand-writing the first v0.2 block produced three "silent drop" Errors, all correct: heads containing the words "chop" and "block" had to change, and the head is the identity. The format's own cure — `DROP:` each old head, open the new one — is honest but costs six lines to rename three things, and would be far worse on a board with history. `chop migrate` is now on the roadmap. Lint did its job, on its author, on the first day the rule could bite.

### 2026-08-27 — FUR-style filenames

`BLOCK-YYYYMMDD-<shortid>.md`. Adopted for compatibility with the maintainer's other tools, but it pays for itself here too, and only became necessary this session: **once `until:` exists, an anchor date is no longer unique.** Two blocks can legitimately share one. The short id separates them, sorts them stably, and lets `ls` answer which block is which without opening anything.

`src/block/name.rs` owns the parsing; `walk.rs` sorts by `(date, short_id)` from the name alone, so listing a board never reads it. `find(board, date)` resolves by *anchor date* rather than filename, because a caller knows the day and not the id.

Read but never written: `BLOCK-YYYYMMDD.md` (no id yet) and the bare `YYYY-MM-DD.md` from v0.1. Lint Hints the rename; the first write that mints an id renames the file. New Error: a filename whose date or id disagrees with the front matter.

This is the migration problem from yesterday in its easy form, and here the format solves it — read the old shape, write the new, rename on touch. The head-rename case still has no path, and `chop migrate` is still owed. **60 tests.**

---

**NEXT TASK — M2: `chop print` / `chop take` / `chop log` / `chop undo`.**
Model: Sonnet-class, thinking on, high effort. Format is settled; nothing in M2's design changed except that `take`/`roll` mint an id when the block has none, and `take` reports over-budget as a Warn.
Start by reading §2b, §5, §5c of this file, then `SPEC.md` §1, §2a and §6, then `src/block/key.rs` and `src/block/name.rs`. `take`/`roll` mint an id when the block has none **and rename the file to the canonical form**. Port `clipboard.rs` from `yggdrasil-cli/src/pick/clipboard.rs` verbatim, tests included, first.
Blocked on nothing.
