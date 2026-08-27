<p align="center">
  <img width="200" alt="chopblock" src="https://github.com/user-attachments/assets/REPLACE-ME" />
</p>

<h1 align="center">ChopBlock</h1>

<p align="center">
  <strong>A daily work record with a grammar.</strong><br/>
  One markdown file per day, ordered by priority, every number measured, every slip written down —
  and readable by a model, so you never type an item into a form.
</p>

---

# Why this exists

Task managers store *state*. They don't store the *argument*.

When someone asks what you did, why an item waited three days, what it was blocked on, and what you measured before deciding — a board of tickets doesn't answer. A dated, ordered, plain-text record does.

And because it's plain text with a fixed shape, the model you already work with can do the tedious part. You finish three tasks with it, you say **"update my list"**, and it hands the file back. `chop` verifies nothing was lost in translation and writes it.

**The model is the interface. The file is the state. This binary is the round-trip.**

---

# Two modes

**Mode A — chat.** Works with **nothing installed**. Every chop carries its own update protocol inside it, so pasting one into Claude, ChatGPT, or any text box is enough for the model to update it correctly. The binary just makes the round-trip fast and safe.

**Modchopblock(3)e B — agent.** Claude Code, Cowork, anything with a filesystem: the agent edits the chop directly and runs `chop lint`. Same file, no clipboard.

---

# Quick start

```bash
cargo install chopblock
```

```bash
mkdir block && cd block
chop new                    # today's chop
chop                        # the board: what's open, how long, who you're waiting on

chop print --copy           # chop + protocol → clipboard
                            # paste into any model, say "update my list"
chop take                   # accept the reply: verify, diff, write, keep history

chop roll                   # next morning: carry forward, tag what slipped
chop lint                   # check the grammar
chop stats                  # throughput, slip rate, aging
chop pack --days 7 --prompt audit --copy    # the weekly audit, in one command
```

---

# The five rules

1. **Order is the signal.** Blocks are sorted by priority, not project. If the priority changes tomorrow, the blocks move.
2. **Index on top, with checks.** `[x]` closed today, `[ ]` alive, `!` urgent.
3. **Detail only where it's needed.** If an item is understood from its index line, it gets no detail.
4. **Rolling is honest.** Closed items leave. Open items are inherited. An urgent item that didn't get done is inherited tagged `#slipped` — the slip is information.
5. **Measured numbers, not estimated.** If it's an estimate, tag it `#est`.

One convention makes tracking work: an item is `<head> — <today's state>`. **The head is the identity** and stays the same day to day; everything after the dash is what changed. `chop lint` treats a renamed head as a silent drop.

Full grammar in [SPEC.md](SPEC.md). Daily loop in [PROTOCOL.md](PROTOCOL.md). Design decisions and the build plan in [DESIGN.md](DESIGN.md).

---

# What a chop looks like

```markdown
---
date: 2026-03-10
author: Marisol Vega · Sous
from: 2026-03-09.md
priority_1: spring-menu
---

<!-- chopblock:protocol 0.1
  ... the rules a model needs to update this file, so Mode A needs no install
-->

# Chop — 2026-03-10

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

- Not a task manager: no assignees, no due dates, no sync, no app, and **no form to type items into** — the model is the clerk.
- Not a journal: feelings go elsewhere.
- Not a ticket system: chops point at tickets, they don't replace them.
- Not model-specific: it ships prompts and a pack format, not an API key.
- No database, ever. Delete the binary and the block is still the record.

---

# Philosophy

To *chop* is to cut a day into ordered pieces; a **block** is what you cut on. Daily files are **chops**; the folder is the **block**.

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

* Chop format v0.1: front matter, priority blocks, item grammar, protocol block
* Parser and canonical renderer, byte-stable and clock-free
* Item identity (`key`) and rename detection
* Block walking; bare `chop` board with age heat and flags
* Reference implementation (`oracle/`) and fixtures

### Planned

* **M2** — `chop print` / `chop take` / `chop log` / `chop undo`: the round-trip, with history
* **M3** — `chop lint` / `chop roll`
* **M4** — `chop stats` / `chop pack` / `chop prompt`
* **M5** — board polish, `AGENTS.md` for Mode B
* **v0.2** — `chop tick` / `chop add` for people with no model in the loop
* **v0.3** — interactive picker; multi-author blocks
* **v1.0** — MCP server, so an agent can `print`/`take` without a shell

---

# License

MIT License.
