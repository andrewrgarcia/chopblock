<p align="center">
  <img width="200" alt="chopblock" src="https://github.com/user-attachments/assets/REPLACE-ME" />
</p>

<h1 align="center">ChopBlock</h1>

<p align="center">
  <strong>A daily work record with a grammar.</strong><br/>
  One markdown file per period, ordered by priority, every number measured, every slip written down —
  and readable by a model, so you never type a task into a form.
</p>

---

# Why this exists

Task managers store *state*. They don't store the *argument*.

When someone asks what you did, why an item waited three days, what it was blocked on, and what you measured before deciding — a board of tickets doesn't answer. A dated, ordered, plain-text record does.

And because it's plain text with a fixed shape, the model you already work with can do the tedious part. You finish three tasks with it, you say **"update my list"**, and it hands the block back. `chop` verifies nothing was lost in translation and writes it.

**The model is the interface. The file is the state. This binary is the round-trip.**

---

# Two modes

**Mode A — chat.** Works with **nothing installed**. Every chop carries its own update protocol inside it, so pasting one into Claude, ChatGPT, or any text box is enough for the model to update it correctly. The binary just makes the round-trip fast and safe.

**Mode B — agent.** Claude Code, Cowork, anything with a filesystem: the agent edits the chop directly and runs `chop lint`. Same file, no clipboard.

---

# Quick start

```bash
cargo install chopblock
```

```bash
mkdir board && cd board
chop new                    # today's block: BLOCK-20260827-95b3d845.md
chop                        # the board: what's open, how long, who you're waiting on

chop print --copy           # block + protocol → clipboard
                            # paste into any model, say "update my list"
chop take                   # accept the reply: verify, diff, write, keep history

chop roll                   # next morning: carry forward, tag what slipped, mint a new id
chop lint                   # check the grammar
chop stats                  # throughput, slip rate, aging
chop pack --days 7 --prompt audit --copy    # the weekly audit, in one command
```

---

# The words

A **chop** is one item of work. A **block** is the file holding a period's chops — usually a day. A **board** is a folder of blocks. Chops, on the block.

# The six rules

1. **Order is the signal.** Sections are sorted by priority, not project. If the priority changes tomorrow, the sections move.
2. **Index on top, with checks.** `[x]` closed, `[ ]` alive, `!` urgent.
3. **Detail only where it's needed.** If a chop is understood from its index line, it gets no detail.
4. **Rolling is honest.** Closed chops leave. Open chops are inherited. An urgent chop that didn't get done is inherited tagged `#slipped` — the slip is information.
5. **Measured numbers, not estimated.** If it's an estimate, tag it `#est`.
6. **A block has a budget.** Twenty open chops by default. Past that, lint says so — because a model in the loop adds for free and never prunes, and a block that only grows is a backlog wearing a day's clothes.

One convention makes tracking work: a chop is `<head> — <today's state>`. **The head is the identity** and stays the same day to day; everything after the dash is what changed. `chop lint` treats a renamed head as a silent drop.

Full grammar in [SPEC.md](SPEC.md). Daily loop in [PROTOCOL.md](PROTOCOL.md). Design decisions and the build plan in [DESIGN.md](DESIGN.md).

---

# What a block looks like

```markdown
---
id: 4d0f8b27-91ac-4e63-b5d2-6a83f10c4e97
date: 2026-03-10
author: Marisol Vega · Sous
from: 7c1e9a04-3b52-4d18-8f6a-2e91c4d70b83
priority_1: spring-menu
---

<!-- chopblock:protocol 0.2
  ... the rules a model needs to update this file, so Mode A needs no install
-->

# Block — 2026-03-10 #4d0f8b27

## Index

### 1 · spring-menu
- [ ] ! Cost the spring menu — first pass on 14 of 19 dishes, missing the desserts #slipped
- [ ] Decide the cut-off for the board — 11 of 38 services have a number. Policy, not kitchen #policy @gm
- [x] Confirm whether the POS already counts plates — it does; nothing to tally

### 4 · prep-line
- [x] Veal stock losing 1.6 L/h on the range — lid on, timer on the rail. Overnight 1.6 → 0.2 L/h → evidence/stock.txt
```

Two full example days are in [`examples/`](examples/) — a sous chef's Monday and Tuesday. Read them in order; the second shows what rolling looks like. The format is domain-agnostic: the examples are a kitchen because the shape is easiest to see somewhere unfamiliar.

---

# What ChopBlock is not

- Not a task manager: no assignees, no due dates, no sync, no app, and **no form to type chops into** — the model is the clerk.
- Not a journal: feelings go elsewhere.
- Not a ticket system: chops point at tickets, they don't replace them.
- Not model-specific: it ships prompts and a pack format, not an API key.
- No database, ever. Delete the binary and the block is still the record.

---

# Philosophy

To *chop* is to cut work into pieces you can act on; the **block** is what you cut them on. One block per period, a board of blocks over time.

Design principles:

* The record is plain markdown, and the markdown is the record
* Order is the signal
* Measured over estimated
* The slip is information
* Every derived thing is disposable
* The model writes; the tool audits

A tool that asks you to trust it has made a claim. A tool whose record you can read without running it has made a guarantee.

---

# Roadmap

### Completed (v0.1.0-dev, M0–M1)

* Block format v0.2: front matter with `id`/`until`/`budget`, priority sections, chop grammar, protocol block
* Parser and canonical renderer, byte-stable and clock-free
* Chop identity (`key`) and rename detection
* Block ids: UUID in the file, short form on screen; `from:` chains by id
* Spans (`until:`) and the open/closed budget
* FUR-style filenames — `BLOCK-YYYYMMDD-<shortid>.md`, with v0.1 names still read
* Board walking; bare `chop` view with age heat, flags, and the budget
* Reference implementation (`oracle/`) and fixtures

### Planned

* **M2** — `chop print` / `chop take` / `chop log` / `chop undo`: the round-trip, with history
* **M3** — `chop lint` / `chop roll`
* **M4** — `chop stats` / `chop pack` / `chop prompt`
* **M5** — board polish, `AGENTS.md` for Mode B
* **v0.2** — `chop migrate`, to rename chop heads across a board in one pass and record the mapping once
* **v0.2** — `chop tick` / `chop add` for people with no model in the loop
* **v0.3** — interactive picker; multi-author blocks
* **v1.0** — MCP server, so an agent can `print`/`take` without a shell

---

# License

MIT License.
