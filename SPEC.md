# ChopBlock — Chop Format v0.1

A **chop** is one markdown file for one day. A **block** is a directory of chops. This document is the grammar. Everything a tool or a model needs to read or write a chop is here.

The spec is deliberately small. If a rule isn't here, it isn't a rule.

---

## 1. File

- Path: `<block>/<YYYY-MM-DD>.md`. One chop per day per author.
- Encoding: UTF-8. Line endings: LF.
- A chop has, in order: **front matter**, **title**, **Index**, **Detail**. Nothing else.

## 2. Front matter

YAML between `---` fences. Flat keys only — no nesting.

| key | required | meaning |
|---|---|---|
| `date` | yes | `YYYY-MM-DD`. Must match the filename. |
| `author` | yes | Free text. Convention: `Name · Team`. |
| `from` | no | Filename of the chop this one was rolled from. Absent on the first chop of a block. |
| `priority_1` | no | Name of block 1. Redundant with the Index on purpose — it lets a reader (or a grep) see the day's top priority without parsing. |
| `team` | no | Free text. |
| `tags` | no | Comma-separated. |

Unknown keys are allowed and preserved by tools.

## 2b. Protocol block

Immediately after the front matter, every chop carries a versioned HTML comment telling a model how to update it. `chop new` and `chop roll` write it; `chop lint` warns when it is missing or outdated. It renders as nothing in any Markdown viewer.

The current text is `chopblock:protocol 0.1` — see any file in `examples/`. Tools locate it by the opening token `<!-- chopblock:protocol ` and read the version that follows.

## 3. Title

One `# ` line. Convention: `# Chop — <date>`. Tools don't parse it.

## 4. Index

Begins with `## Index`. Contains one or more **blocks**, each a `### ` heading followed by **items**.

### 4.1 Blocks

```
### <n> · <name>
```

- `n` is a 1-based integer. Blocks are numbered in **priority order**, 1 = highest.
- The separator is ` · ` (U+00B7). Tools also accept `.`, `:` or `-`.
- Block names are stable across days so items can be tracked. If a block is reprioritized, its number changes; its name doesn't.

### 4.2 Items

```
- [<state>] [!] <text> [<tags>] [<evidence>]
```

- **state** — `[ ]` open, `[x]` closed today. Nothing else. There is no "in progress"; an item is either done or it isn't.
- **`!`** — urgent. Placed immediately after the checkbox. An urgent item is one that, if not done today, costs something tomorrow. Three or more urgent items in one chop is a lint warning: if everything is urgent, nothing is.
- **text** — one line, plus optional continuation lines indented by at least two spaces. Bold (`**`) inside the text is for human eyes; tools ignore it.
  - **The head is the identity.** Everything before the first ` — ` (space, em-dash, space) is the item's *head*. Tools track an item across chops by its head (case-, punctuation- and markup-insensitive). Keep the head stable from day to day; put today's progress, numbers and state **after the dash**. `Cap the routing-api leak — 6000M + restart 04:00, fleet 12.1 → 4.6 GB` is the same item as yesterday's `Cap the routing-api leak — without it, it's back tomorrow`. If you rename the head, the old item is a silent drop (§8) and the new one is a new item.
- **tags** — anywhere in the text, but by convention at the end:
  - `#slipped` — this urgent item was inherited from a previous chop without being closed. Added by the roll, not by hand. Never remove it by hand; closing the item retires it.
  - `#est` — a number in this item is an estimate, not a measurement.
  - `#policy` — this item is a decision, not work. It needs an owner, not code.
  - `#blocked` — cannot move until something outside the author's control happens. Pair with `@`.
  - `@<who>` — waiting on a person or a team. Free text after `@`, no spaces.
  - `~HH:MM` — local time this item was closed. **Written only by `chop take --stamp`, never by a person and never by a model.** Valid only on a closed item. Stripped by `key()`, so it never affects identity.
- **evidence** — `→ <path or URL>` (also accepted: `-> `). Points at where the proof lives: a file in `evidence/`, a commit, a ticket, a log. Closed items that made a claim with a number **should** carry evidence. Lint hints when they don't.

Examples:

```
- [ ] ! Cap the routing-api leak today — without it, it's back tomorrow
- [x] Adopt orphan on 5055 — 7.3 GB, 130 restarts → evidence/2026-08-25-adopt.txt
- [ ] Decide the ETA gate: 11 of 38 orders pass #policy @ops
- [ ] Ask for `v$version` and charset before cutting over @dba #blocked
- [ ] Sporadic drops — start counting them. Roughly 3/week #est
- [ ] ! 12 unmanaged sockets — start with the 79xx block #slipped
```

### 4.3 The see-detail hint

An item that has a Detail section may end with `(see detail)`. Purely a reading aid.

## 5. Detail

Begins with `## Detail`. Contains `### ` headings that **mirror the Index block headings** (`### <n> · <name>`), each followed by free markdown: prose, tables, code, diagrams.

Rules:

- A block appears in Detail **only if** at least one of its items needs context to be acted on. An Index-only block is normal.
- Detail is for *what a reader needs to act*, not a diary. If it doesn't change what someone does next, chop it.
- Sub-sections (`### 1b · ...`) are allowed for a single item that needs its own space.
- Numbers in Detail obey rule 6.

## 5b. Identity and collisions

An item's **key** is its head, normalized: strip tags, `@who`, the evidence pointer, `~HH:MM`, `**`, backticks, `(see detail)`, and a leading `DROP:`; take the text before the first ` — `; lowercase; normalize punctuation; collapse whitespace.

Punctuation is normalized in two ways, because a model retyping a head will normalize it too:

- An **apostrophe is an elision** and vanishes, so `supplier's` and `suppliers` are one item.
- **Every other mark is a joiner** and becomes a space, so `byte-diff`, `byte diff` and `byte/diff` are one item.

Treating them alike would either fuse two words that were never one or split a word that always was, and either shows up in `chop take` as an item dropped plus an item added.

Keys are **file-scoped**. Two items in one chop that normalize to the same key are a lint Error — they cannot be tracked apart, and it is always a writing mistake. Keys are deliberately *not* scoped per block: moving an item between blocks is normal reprioritization, and block-scoped keys would make every move look like a drop plus an add.

## 6. Numbers

Every number is **measured** unless tagged `#est` or written next to a hedge word (`about`, `roughly`, `around`, `~`, `approx`). Lint flags hedge words without `#est`.

"Measured" means someone ran the query, read the counter, or counted. The chop may say *how* it was measured; it should say *where the evidence is*.

## 7. Rolling

Rolling produces chop *N+1* from chop *N*. `chop roll` does it mechanically; a model does it with judgment when handed a packet in `mode: roll` (see `prompts/update.md`). The mechanical rules:

1. Copy front matter. Set `date` to the new day and `from` to the old filename.
2. For each Index block, keep the block heading and **only the open items**. Closed items are dropped — their record is the old chop and its evidence.
3. Every open item that is **urgent (`!`)** and does not already carry `#slipped` gets `#slipped` appended.
4. Blocks left with no open items are dropped from the Index.
5. Detail is carried verbatim under an HTML comment marker (`<!-- carried from <file> -->`) for the author or model to rewrite or delete. Stale detail is a lint warning.
6. Block order is **not** preserved automatically. Reordering is the author's first act of the day. (A tool may keep yesterday's order as a default; a reader should not assume it was reconsidered.)

An item that is **not** urgent can be inherited indefinitely without a tag. Aging is visible in `stats`, not in the file — that's deliberate. The file records the day; the block records the history.

## 8. Retiring

An open item leaves a block in exactly two ways: it's closed (`[x]`) in some chop, or it's explicitly **dropped** — closed with the text prefixed `DROP:` and a reason. Silent disappearance between chops is a lint error when the two chops are compared.

## 9. Evidence directory

`<block>/evidence/` holds whatever the chops point at. Convention: files are prefixed with the chop date, `2026-08-26-listeners.txt`. Evidence is never edited after the day it was written; write a new file.

## 10. Pack

A **pack** is one text file containing N chops with a header index, built for feeding to a model. Format:

```
# CHOP PACK
block: <name>
chops: <n>
range: <first date> .. <last date>
generated: <ISO timestamp>
tokens_est: <int>

## INDEX
<path> : lines | words | tokens_est
...

## CHOPS
=== CHOP_BEGIN path=<path> ===
<verbatim file content>
=== CHOP_END ===
```

Token estimates are `ceil(chars / 4)`. They are estimates.

## 11. What is not in the spec

No assignees, no due dates, no story points, no status other than open/closed, no nesting deeper than one continuation. Each of these was left out on purpose. If you need them, you need a ticket system — and chops should point at it, not replace it.

## 12. Versioning

This is v0.1. Breaking changes bump the minor version until 1.0. A chop may declare `spec: 0.1` in front matter; absent means "latest at the time of writing".
