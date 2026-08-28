# ChopBlock — Block Format v0.2

A **chop** is one item of work. A **block** is one markdown file holding the chops for a period — usually a day. A directory of blocks is a **board**.

This document is the grammar. Everything a tool or a model needs in order to read or write a block is here. The spec is deliberately small: if a rule isn't here, it isn't a rule.

> **Changed in v0.2.** The words moved. What v0.1 called a *chop* (the file) is now a **block**; what it called a *block* (a priority group) is now a **section**; and *chop* now means a single item. Blocks also gained an `id`, an optional `until` for spans, and a `budget`.

---

## 1. File

```
BLOCK-YYYYMMDD-<shortid>.md
BLOCK-20260827-95b3d845.md
```

- Path: `<board>/BLOCK-<YYYYMMDD>[-<shortid>].md`, where the date is the block's **anchor** — its first day — and `shortid` is the first eight characters of the block's `id`.
- Encoding: UTF-8. Line endings: LF.
- A block has, in order: **front matter**, **protocol block**, **title**, **Index**, **Detail**. Nothing else.

Three things the name buys, and each is why the id is in it rather than only inside the file:

- **Identity without opening anything.** `ls` says which block is which, and a block attached to a mail or dropped in a chat keeps its name.
- **Room for more than one block on a date.** Spans, or a second block for the same day, would collide under a bare date.
- **Chronological sort for free**, because `YYYYMMDD` sorts as text and the id breaks ties stably.

**Accepted but never written:** `BLOCK-YYYYMMDD.md` for a block that has no id yet, and the bare `YYYY-MM-DD.md` that format v0.1 used. Both read without complaint; lint Hints that a rename is available, and the first write that mints an id renames the file. A format that cannot read what it wrote last month is not a durable format.

The front matter `date` and the filename's date must agree, and if the filename carries an id it must be the front matter's. Either mismatch is a lint Error — a file whose name lies about its contents is worse than one with no name at all.

## 2. Front matter

YAML between `---` fences. Flat keys only — no nesting.

| key | required | meaning |
|---|---|---|
| `date` | yes | `YYYY-MM-DD`. The anchor. Must match the date in the filename. |
| `author` | yes | Free text. Convention: `Name · Team`. |
| `id` | no | UUID. Optional so a person with nothing installed can write a block by hand; the tool mints one on the first write. See §2a. |
| `until` | no | `YYYY-MM-DD`. The last day covered, when a block spans more than one. See §2b. |
| `from` | no | The `id` of the block this one was rolled from. Absent on the first block of a board. |
| `budget` | no | Integer. Open chops this block is meant to hold before it warns. Default 20. See §2c. |
| `priority_1` | no | Name of section 1. Redundant with the Index on purpose — it lets a reader or a grep see the top priority without parsing. |
| `team`, `tags` | no | Free text. |

Unknown keys are allowed and preserved in source order.

### 2a. Identity

A block's id is a UUID in the front matter and its **first eight characters** everywhere a person reads it. Same split as a git hash: the long form is for the machine, the short form is for the eye.

```markdown
---
id: 95b3d845-1c2f-4e88-9a01-77c3b2e4f6d1
date: 2026-08-27
---
```

Three consequences, each deliberate:

- **`from:` points at an id, not a filename.** A block can be retitled, re-anchored, or given a span without breaking the chain behind it.
- **The id is optional.** Mode A's whole claim is that a block can be kept in a bare editor with nothing installed, and nobody mints a UUID by hand. A missing id is a lint Hint, never an Error, and the first `roll` or `take` adopts one.
- **A rolled block gets a new id.** It is a new record. Carrying the id forward would make two files claim to be the same block.

### 2b. Span

`date` is the anchor and is always required. `until` extends the block to cover a week, a month, or any range whose last day it names. Everything that sorts, ages, or rolls keys off `date`, so spans cost nothing structurally.

Spans are permitted because the period is the worker's call, not the format's. They are not encouraged: everything sharp about a block — the slip tag, the aging column, the roll — is sharpened by a short period. A month cannot slip; it only sags.

### 2c. Budget

`budget` is the number of open chops a block is meant to hold. Absent, it is 20.

It exists because **a model in the loop is an asymmetric pump**: adding a chop costs nothing, carrying one is automatic, and retiring one requires a written `DROP:` reason. Left alone, every block converges on a backlog wearing a day's clothes. Exceeding the budget is a lint Warn and colours the board's open count. It is never an Error, and nothing is ever closed or archived automatically — the format's job is to make the imbalance visible, and the human's job is to decide what goes.

## 3. Protocol block

Immediately after the front matter, every block carries a versioned HTML comment telling a model how to update it. `chop new` and `chop roll` write it; `chop lint` warns when it is missing or outdated. It renders as nothing in any Markdown viewer.

It lives inside the file rather than in the tool because pasting a block into a chat window has to be enough on its own. Tools locate it by the opening token `<!-- chopblock:protocol ` and read the version that follows.

## 4. Title

One `# ` line, by convention:

```
# Block — 2026-08-27 #95b3d845
# Block — 2026-08-24 → 2026-08-30 #a3f91c02
```

Date (or span), then the short id. Tools don't parse it; they rewrite it on roll.

## 5. Index

Begins with `## Index`. Contains one or more **sections**, each a `### ` heading followed by **chops**.

### 5.1 Sections

```
### <n> · <name>
```

- `n` is a 1-based integer. Sections are numbered in **priority order**, 1 = highest.
- The separator is ` · ` (U+00B7). Tools also accept `.`, `:` or `-`.
- Section names are stable across blocks so chops can be tracked. If a section is reprioritized its number changes; its name doesn't.
- A trailing letter (`1b`) marks a sub-section for a single chop that needs its own space.

### 5.2 Chops

```
- [<state>] [!] <head> — <today's state> [<tags>] [<evidence>]
```

- **state** — `[ ]` open, `[x]` closed. Nothing else. There is no "in progress"; a chop is done or it isn't, and progress belongs in the text after the dash.
- **`!`** — urgent, placed immediately after the checkbox: if it doesn't happen in this block's period, it costs something in the next. Three or more open urgent chops is a lint Warn — if everything is urgent, nothing is.
- **head** — the text before the first ` — `. This is the chop's **identity** (§6). It is expected to survive verbatim from block to block.
- **continuation** — further lines indented by at least two spaces.
- **tags** — anywhere in the text, by convention at the end:
  - `#slipped` — an urgent chop inherited without being closed. Added by the roll, never by hand. Closing the chop retires it.
  - `#est` — a number here is estimated, not measured.
  - `#policy` — a decision, not work. It needs an owner, not effort.
  - `#blocked` — cannot move until something outside the author's control happens. Pair with `@`.
  - `@<who>` — waiting on a person or team. No spaces after the `@`.
  - `~HH:MM` — local time this chop was closed. **Written only by `chop take --stamp`**, never by a person and never by a model. Valid only on a closed chop; stripped by `key()`.
- **evidence** — `→ <path or URL>` (also `-> `). Closed chops that made a numeric claim should carry one; lint hints when they don't.

```
- [ ] ! Cost the spring menu — chef asked for it directly
- [x] Recovered the veal stock — 7.3 L, 130 minutes unattended → evidence/2026-03-09-stock.txt
- [ ] Decide the cut-off — 11 of 38 services have a number #policy @gm
- [ ] Ask the supplier for churn date — before we switch @supplier #blocked
- [ ] Sporadic warm spells — roughly 3 a week #est
- [x] DROP: Garnish spec for the halibut — superseded by the new plating card
```

### 5.3 The see-detail hint

A chop with a Detail section may end with `(see detail)`. Purely a reading aid.

## 6. Identity and collisions

A chop's **key** is its head, normalized: strip tags, `@who`, the evidence pointer, `~HH:MM`, `**`, backticks, `(see detail)`, and a leading `DROP:`; take the text before the first ` — `; lowercase; normalize punctuation; collapse whitespace.

Punctuation is normalized two ways, because a model retyping a head will normalize it too:

- An **apostrophe is an elision** and vanishes, so `supplier's` and `suppliers` are one chop.
- **Every other mark is a joiner** and becomes a space, so `byte-diff`, `byte diff` and `byte/diff` are one chop.

Treating them alike would either fuse two words that were never one or split a word that always was, and either shows up in `chop take` as a chop dropped plus a chop added.

Keys are **file-scoped**. Two chops in one block that normalize to the same key are a lint Error. Keys are deliberately *not* scoped per section: moving a chop between sections is normal reprioritization, and section-scoped keys would make every move look like a drop plus an add.

## 7. Detail

Begins with `## Detail`. Contains `### ` headings mirroring the Index sections, each followed by free markdown: prose, tables, code, diagrams.

- A section appears in Detail **only if** one of its chops needs context to be acted on. An Index-only section is normal.
- Detail is for *what a reader needs to act*, not a diary. If it doesn't change what someone does next, cut it.
- Numbers in Detail obey §8.

Detail is the evidence, and it is the surface a truncated paste destroys first. `chop take` therefore audits it: a section that shrinks sharply is a Warn, and the whole Detail section vanishing while open chops remain is an Error.

## 8. Numbers

Every number is **measured** unless tagged `#est` or written next to a hedge (`about`, `roughly`, `around`, `~`, `approx`). Lint flags hedges without `#est`.

"Measured" means someone ran the query, read the gauge, or counted. The block may say how; it should say where the evidence is.

## 9. Rolling

Rolling produces the next block from the current one. `chop roll` does it mechanically; a model does it with judgment when handed a packet in `mode: roll` (see `prompts/update.md`). The mechanical rules:

1. Copy the front matter. Set `date` to the new anchor, **mint a new `id`**, set `from` to the previous block's id, and drop `until`.
2. For each section: keep the heading and **only the open chops**. Closed chops are dropped — their record is the previous block and its evidence.
3. Every open chop marked `!` that does not already carry `#slipped` gets `#slipped`. The slip is information.
4. Sections left with no open chops are dropped.
5. Detail is carried under `<!-- carried from <id> -->` for the author or model to rewrite or delete. Stale carried detail is a lint Warn.
6. Section order is **not** reconsidered. A tool keeps yesterday's order and marks it `<!-- order carried, not reconsidered -->`; reordering is the author's first act of the day, and a block that claims to have been reprioritized when it wasn't is a lie the record carries forward.

A non-urgent chop can be inherited indefinitely without a tag. Aging is visible in `chop stats`, not in the file — the file records the period; the board records the history. The `budget` (§2c) is what keeps indefinite inheritance from becoming invisible.

## 10. Retiring

An open chop leaves a block in exactly two ways: it is closed (`[x]`), or it is **dropped** — closed with the text prefixed `DROP:` and a reason. Silent disappearance between blocks is a lint Error.

## 11. Evidence directory

`<board>/evidence/` holds whatever the blocks point at. Convention: files are prefixed with the block's anchor date, `2026-03-09-listeners.txt`. Evidence is not named `BLOCK-…`, so it is never mistaken for a block. Evidence is never edited after the day it was written; write a new file.

## 12. Pack

A **pack** is one text file containing N blocks with a header index, for feeding to a model:

```
# CHOPBLOCK PACK
board: <name>
blocks: <n>
range: <first anchor> .. <last anchor>
generated: <ISO timestamp>
tokens_est: <int>

## INDEX
<path> : lines | words | tokens_est
...

## BLOCKS
=== BLOCK_BEGIN path=<path> ===
<verbatim file content>
=== BLOCK_END ===
```

Token estimates are `ceil(chars / 4)`. They are estimates.

## 13. What is not in the spec

No assignees, no due dates, no story points, no status other than open/closed, no start times or durations, no nesting deeper than one continuation. Each was left out on purpose. If you need them, you need a ticket system — and blocks should point at it, not replace it.

## 14. Versioning

This is v0.2. Breaking changes bump the minor version until 1.0. A block declares its grammar through the protocol block's version; absent, assume the latest.
