#!/usr/bin/env python3
"""chop_oracle — reference implementation (format v0.2). The crate is ported against this.

Zero dependencies. Python 3.9+. Format: SPEC.md v0.1.
"""
from __future__ import annotations

import argparse
import datetime as dt
import math
import os
import re
import sys
from dataclasses import dataclass, field
from pathlib import Path
from typing import Optional

SPEC_VERSION = "0.1"

FM_RE = re.compile(r"\A---\r?\n(.*?)\r?\n---\r?\n", re.S)
BLOCK_RE = re.compile(r"^###\s+(\d+[a-z]?)\s*(?:·|\.|:|-)\s*(.+?)\s*$")
ITEM_RE = re.compile(r"^- \[( |x|X)\]\s*(!?)\s*(.*)$")
DATE_RE = re.compile(r"^\d{4}-\d{2}-\d{2}$")
NAME_RE = re.compile(r"^BLOCK-(\d{8})(?:-([0-9a-f]+))?$")


def parse_name(stem):
    """(iso_date, short_id, legacy) or None. BLOCK-YYYYMMDD[-id], or a bare
    ISO date for blocks written under format v0.1."""
    m = NAME_RE.match(stem)
    if m:
        d = m.group(1)
        return ("{}-{}-{}".format(d[0:4], d[4:6], d[6:8]), m.group(2), False)
    if DATE_RE.match(stem):
        return (stem, None, True)
    return None


def canonical_name(date, short_id):
    compact = date.replace("-", "")
    return "BLOCK-{}-{}.md".format(compact, short_id) if short_id else "BLOCK-{}.md".format(compact)
HEDGE_RE = re.compile(r"(?:\b(?:about|roughly|around|approx\.?|approximately|maybe|circa)\b\s*|~\s*)\d", re.I)
NUMBER_RE = re.compile(r"\d")
EVIDENCE_RE = re.compile(r"(?:→|->)\s*\S+")
TAG_RE = re.compile(r"#[\w-]+")
AT_RE = re.compile(r"@[\w.-]+")
CARRIED_MARK = "<!-- carried from {} — rewrite or delete -->"
ORDER_MARK = "<!-- order carried, not reconsidered -->"


# ----------------------------------------------------------------- model

@dataclass
class Item:
    closed: bool
    urgent: bool
    text: str                     # first line, after markers
    cont: list[str] = field(default_factory=list)
    line: int = 0

    @property
    def full(self) -> str:
        return " ".join([self.text] + [c.strip() for c in self.cont])

    @property
    def tags(self) -> set[str]:
        return set(TAG_RE.findall(self.full))

    @property
    def waits(self) -> set[str]:
        return set(AT_RE.findall(self.full))

    @property
    def evidence(self) -> bool:
        return bool(EVIDENCE_RE.search(self.full))

    @property
    def key(self) -> str:
        """Normalized identity for tracking an item across cuts."""
        s = self.full
        s = TAG_RE.sub("", s)
        s = AT_RE.sub("", s)
        s = EVIDENCE_RE.sub("", s)
        s = s.replace("**", "").replace("`", "")
        s = re.sub(r"\(see detail\)", "", s, flags=re.I)
        s = re.sub(r"^DROP:\s*", "", s, flags=re.I)
        # keep only the part before the first em-dash; the head is the identity
        s = re.split(r"\s+[—–-]{1,2}\s+", s, maxsplit=1)[0]
        # Apostrophes are elisions and vanish; every other punctuation mark is
        # a joiner and becomes a space. So "supplier's" == "suppliers", and
        # "byte-diff" == "byte diff".
        s = re.sub(r"['\u2019]", "", s.lower())
        s = re.sub(r"[^\w\s]", " ", s)
        return re.sub(r"\s+", " ", s).strip()

    def render(self) -> str:
        head = "- [{}] {}{}".format("x" if self.closed else " ",
                                     "! " if self.urgent else "", self.text)
        return "\n".join([head] + self.cont)


@dataclass
class Block:
    num: str
    name: str
    items: list[Item] = field(default_factory=list)
    line: int = 0

    def render(self) -> str:
        out = ["### {} · {}".format(self.num, self.name)]
        out += [i.render() for i in self.items]
        return "\n".join(out)


@dataclass
class Chop:
    path: Path
    fm: dict[str, str]
    fm_order: list[str]
    title: str
    preamble: list[str]           # lines between front matter and ## Index (title, comments)
    blocks: list[Block]
    detail: list[str]             # raw lines after ## Detail
    index_extra: list[str]        # non-item, non-block lines inside Index (comments, ---)

    @property
    def date(self) -> Optional[str]:
        return self.fm.get("date")

    def items(self):
        for b in self.blocks:
            for i in b.items:
                yield b, i

    def render(self) -> str:
        out = ["---"]
        for k in self.fm_order:
            out.append("{}: {}".format(k, self.fm[k]))
        out.append("---")
        out.append("")
        out += self.preamble
        if not self.preamble or self.preamble[-1].strip():
            out.append("")
        out.append("## Index")
        out.append("")
        for extra in self.index_extra:
            out.append(extra)
        if self.index_extra:
            out.append("")
        for b in self.blocks:
            out.append(b.render())
            out.append("")
        out.append("---")
        out.append("")
        out.append("## Detail")
        out.append("")
        out += self.detail
        text = "\n".join(out).rstrip("\n") + "\n"
        return re.sub(r"\n{3,}", "\n\n", text)


# ----------------------------------------------------------------- parse

def parse(path: Path) -> Chop:
    raw = path.read_text(encoding="utf-8")
    fm: dict[str, str] = {}
    fm_order: list[str] = []
    m = FM_RE.match(raw)
    body = raw
    if m:
        for line in m.group(1).splitlines():
            if ":" in line:
                k, v = line.split(":", 1)
                fm[k.strip()] = v.strip()
                fm_order.append(k.strip())
        body = raw[m.end():]

    lines = body.splitlines()
    title = ""
    preamble: list[str] = []
    blocks: list[Block] = []
    detail: list[str] = []
    index_extra: list[str] = []
    section = "pre"
    cur: Optional[Block] = None
    cur_item: Optional[Item] = None
    offset = raw[: m.end()].count("\n") if m else 0

    for n, line in enumerate(lines, start=1 + offset):
        stripped = line.rstrip()
        if section == "pre":
            if stripped.startswith("## Index"):
                section = "index"
                continue
            if stripped.startswith("# ") and not title:
                title = stripped[2:].strip()
            preamble.append(stripped)
            continue
        if section == "index":
            if stripped.startswith("## Detail"):
                section = "detail"
                continue
            bm = BLOCK_RE.match(stripped)
            if bm:
                cur = Block(bm.group(1), bm.group(2), line=n)
                blocks.append(cur)
                cur_item = None
                continue
            im = ITEM_RE.match(stripped)
            if im and cur is not None:
                cur_item = Item(closed=im.group(1).lower() == "x",
                                urgent=im.group(2) == "!",
                                text=im.group(3).strip(), line=n)
                cur.items.append(cur_item)
                continue
            if cur_item is not None and stripped.startswith("  ") and stripped.strip():
                cur_item.cont.append(stripped)
                continue
            if stripped.strip() and stripped.strip() != "---":
                index_extra.append(stripped)
            continue
        detail.append(stripped)

    # trim leading/trailing blank lines of preamble & detail
    while preamble and not preamble[0].strip():
        preamble.pop(0)
    while preamble and not preamble[-1].strip():
        preamble.pop()
    while detail and not detail[0].strip():
        detail.pop(0)
    while detail and not detail[-1].strip():
        detail.pop()
    return Chop(path, fm, fm_order, title, preamble, blocks, detail, index_extra)


def chops_in(block_dir: Path) -> list[Chop]:
    named = []
    for p in block_dir.glob("*.md"):
        got = parse_name(p.stem)
        if got:
            named.append((got[0], got[1] or "", p))
    named.sort(key=lambda t: (t[0], t[1]))
    return [parse(p) for _, _, p in named]


# ----------------------------------------------------------------- lint

def lint(cut: Chop, prev: Optional[Chop] = None) -> list[tuple[str, int, str]]:
    """Returns (level, line, message). Levels: ERROR, WARN, HINT."""
    out: list[tuple[str, int, str]] = []
    name = cut.path.name

    if not cut.fm:
        out.append(("ERROR", 1, "no front matter"))
    else:
        for k in ("date", "author"):
            if k not in cut.fm:
                out.append(("ERROR", 1, "front matter missing '{}'".format(k)))
        d = cut.fm.get("date")
        if d and not DATE_RE.match(d):
            out.append(("ERROR", 1, "date '{}' is not YYYY-MM-DD".format(d)))
        got = parse_name(cut.path.stem)
        if d and got and got[0] != d:
            out.append(("ERROR", 1, "date '{}' does not match filename '{}'".format(d, cut.path.stem)))
        if got and got[2]:
            out.append(("HINT", 1, "legacy filename — rename to {}".format(
                canonical_name(d or got[0], (cut.fm.get("id") or "")[:8] or None))))
        if got and got[1] and cut.fm.get("id") and got[1] != cut.fm["id"][:8]:
            out.append(("ERROR", 1, "filename id '{}' does not match front matter id '{}'".format(
                got[1], cut.fm["id"][:8])))

    if not cut.blocks:
        out.append(("ERROR", 1, "no '## Index' blocks found"))
    expected = 1
    for b in cut.blocks:
        base = re.match(r"\d+", b.num)
        if base and int(base.group()) != expected and not re.search(r"[a-z]$", b.num):
            out.append(("WARN", b.line, "block '{}' out of sequence (expected {})".format(b.num, expected)))
        if base and not re.search(r"[a-z]$", b.num):
            expected = int(base.group()) + 1
        if not b.items:
            out.append(("WARN", b.line, "block '{}' has no items".format(b.name)))

    if "id" not in cut.fm:
        out.append(("HINT", 1, "no id — the tool mints one on the next write"))

    open_items = [i for _, i in cut.items() if not i.closed]
    try:
        budget = int(cut.fm.get("budget", "20"))
    except ValueError:
        budget = 20
    if len(open_items) > budget:
        out.append(("WARN", 1,
                    "{} open chops against a budget of {} — close, DROP, or move some to a later block".format(
                        len(open_items), budget)))

    urgent_open = [i for _, i in cut.items() if i.urgent and not i.closed]
    if len(urgent_open) >= 3:
        out.append(("WARN", urgent_open[0].line,
                    "{} open urgent items — if everything is urgent, nothing is".format(len(urgent_open))))

    index_nums = {re.match(r"\d+", b.num).group() for b in cut.blocks if re.match(r"\d+", b.num)}
    for l in cut.detail:
        dm = BLOCK_RE.match(l)
        if dm:
            dnum = re.match(r"\d+", dm.group(1)).group()
            if dnum not in index_nums:
                out.append(("WARN", 0, "detail section '{} · {}' has no Index block numbered {}".format(
                    dm.group(1), dm.group(2), dnum)))

    for l_no, l in enumerate(cut.detail):
        if l.startswith("<!-- carried from"):
            out.append(("WARN", 0, "carried detail not yet rewritten: {}".format(l.strip())))
            break

    for b, i in cut.items():
        f = i.full
        if HEDGE_RE.search(f) and "#est" not in i.tags:
            out.append(("WARN", i.line, "hedged number without #est: '{}'".format(i.text[:70])))
        if i.closed and NUMBER_RE.search(f) and not i.evidence and not f.startswith("DROP:"):
            out.append(("HINT", i.line, "closed item with a number but no evidence pointer: '{}'".format(i.text[:70])))
        if "#blocked" in i.tags and not i.waits:
            out.append(("WARN", i.line, "#blocked without @who: '{}'".format(i.text[:70])))
        if "#policy" in i.tags and not i.waits:
            out.append(("HINT", i.line, "#policy without an owner (@who): '{}'".format(i.text[:70])))
        if "#slipped" in i.tags and not i.urgent and not i.closed:
            out.append(("HINT", i.line, "#slipped on a non-urgent item — either it's urgent (!) or drop the tag"))

    for l in cut.detail:
        if HEDGE_RE.search(l) and "#est" not in l:
            out.append(("WARN", 0, "hedged number in Detail without #est: '{}'".format(l.strip()[:70])))

    if prev is not None:
        cur_keys = {i.key for _, i in cut.items()}
        for b, i in prev.items():
            if not i.closed and i.key not in cur_keys:
                out.append(("ERROR", 0, "silent drop — open in {} but absent here: '{}'".format(
                    prev.path.name, i.text[:70])))
        for b, i in cut.items():
            if i.urgent and not i.closed and "#slipped" not in i.tags:
                pk = i.key
                if any(pi.key == pk and pi.urgent and not pi.closed for _, pi in prev.items()):
                    out.append(("WARN", i.line, "urgent item inherited without #slipped: '{}'".format(i.text[:70])))
    return out


# ----------------------------------------------------------------- roll

def roll(prev: Chop, new_date: str, keep_detail: bool = True, new_id: str = "") -> Chop:
    fm = dict(prev.fm)
    order = list(prev.fm_order)
    fm["date"] = new_date
    if new_id:
        fm["id"] = new_id
    elif "id" in fm:
        # A rolled block is a new block; carrying the id would make two files
        # claim to be the same record. The tool mints on write.
        del fm["id"]
        order = [k for k in order if k != "id"]
    fm.pop("until", None)
    order = [k for k in order if k != "until"]
    if "from" not in fm:
        order.insert(order.index("date") + 1 if "date" in order else 1, "from")
    fm["from"] = prev.fm.get("id", prev.path.name)

    blocks: list[Block] = []
    for b in prev.blocks:
        kept: list[Item] = []
        for i in b.items:
            if i.closed:
                continue
            ni = Item(closed=False, urgent=i.urgent, text=i.text, cont=list(i.cont))
            if ni.urgent and "#slipped" not in ni.tags:
                if ni.cont:
                    ni.cont[-1] = ni.cont[-1].rstrip() + " #slipped"
                else:
                    ni.text = ni.text.rstrip() + " #slipped"
            kept.append(ni)
        if kept:
            blocks.append(Block(b.num, b.name, kept))
    # renumber sequentially, preserving order (author reorders by hand)
    for n, b in enumerate(blocks, start=1):
        suffix = re.search(r"[a-z]$", b.num)
        b.num = "{}{}".format(n, suffix.group() if suffix else "")

    # Replace the title in place so the protocol block keeps its position
    # (SPEC 2b: immediately after the front matter, before the title).
    title = "# Block — {}{}".format(new_date, " #" + new_id[:8] if new_id else "")
    preamble = list(prev.preamble)
    for i, l in enumerate(preamble):
        if l.startswith("# "):
            preamble[i] = title
            break
    else:
        preamble += ["", title]
    if preamble and preamble[-1].strip():
        preamble.append("")

    detail: list[str] = []
    if keep_detail and prev.detail:
        detail = [CARRIED_MARK.format(prev.path.name), ""] + list(prev.detail)

    return Chop(prev.path.with_name(canonical_name(new_date, (new_id or "")[:8] or None)), fm, order,
               "Block — {}".format(new_date), preamble, blocks, detail, [ORDER_MARK])


# ----------------------------------------------------------------- pack

def tokens_est(s: str) -> int:
    return math.ceil(len(s) / 4)


def pack(block_dir: Path, days: Optional[int], since: Optional[str]) -> str:
    cuts = chops_in(block_dir)
    if since:
        cuts = [c for c in cuts if (c.date or "") >= since]
    if days:
        cuts = cuts[-days:]
    if not cuts:
        return "# CHOPBLOCK PACK\nblock: {}\ncuts: 0\n".format(block_dir.name)
    texts = [(c.path, c.path.read_text(encoding="utf-8")) for c in cuts]
    total = sum(tokens_est(t) for _, t in texts)
    out = ["# CHOPBLOCK PACK",
           "spec: {}".format(SPEC_VERSION),
           "block: {}".format(block_dir.name),
           "blocks: {}".format(len(cuts)),
           "range: {} .. {}".format(cuts[0].date, cuts[-1].date),
           "generated: {}".format(dt.datetime.now().isoformat(timespec="seconds")),
           "tokens_est: {}".format(total),
           "",
           "## INDEX",
           "path : lines | words | tokens_est"]
    for p, t in texts:
        out.append("{} : {} | {} | {}".format(p.name, t.count("\n") + 1, len(t.split()), tokens_est(t)))
    out += ["", "## BLOCKS"]
    for p, t in texts:
        out += ["", "=== BLOCK_BEGIN path={} ===".format(p.name), t.rstrip("\n"), "=== BLOCK_END ==="]
    return "\n".join(out) + "\n"


# ----------------------------------------------------------------- stats

def stats(block_dir: Path) -> str:
    cuts = chops_in(block_dir)
    if not cuts:
        return "no chops in {}".format(block_dir)
    lines: list[str] = []
    first_seen: dict[str, str] = {}
    urgent_seen: dict[str, int] = {}
    prev_keys: set[str] = set()
    lines.append("date        opened  closed  open  urgent  slipped  waiting  policy")
    for c in cuts:
        keys_now = set()
        opened = closed = open_ = urgent = slipped = waiting = policy = 0
        for _, i in c.items():
            k = i.key
            keys_now.add(k)
            first_seen.setdefault(k, c.date or c.path.stem)
            if k not in prev_keys:
                opened += 1
            if i.closed:
                closed += 1
                continue
            open_ += 1
            if i.urgent:
                urgent += 1
                urgent_seen[k] = urgent_seen.get(k, 0) + 1
            if "#slipped" in i.tags:
                slipped += 1
            if i.waits:
                waiting += 1
            if "#policy" in i.tags:
                policy += 1
        lines.append("{:<11} {:>6}  {:>6}  {:>4}  {:>6}  {:>7}  {:>7}  {:>6}".format(
            c.date, opened, closed, open_, urgent, slipped, waiting, policy))
        prev_keys = keys_now

    total_urgent = len(urgent_seen)
    slipped_urgent = sum(1 for v in urgent_seen.values() if v >= 2)
    lines.append("")
    lines.append("slip rate: {}/{} urgent items rolled at least once".format(slipped_urgent, total_urgent))

    last = cuts[-1]
    last_date = dt.date.fromisoformat(last.date) if last.date and DATE_RE.match(last.date) else None
    rows = []
    for b, i in last.items():
        if i.closed:
            continue
        fs = first_seen.get(i.key, last.date)
        try:
            age = (last_date - dt.date.fromisoformat(fs)).days if last_date else 0
        except ValueError:
            age = 0
        rows.append((age, b.name, i))
    rows.sort(key=lambda r: -r[0])
    lines.append("")
    lines.append("aging (open items in {}):".format(last.path.name))
    lines.append("days  flags        block                 item")
    for age, bname, i in rows:
        flags = "".join(["!" if i.urgent else " ",
                         "S" if "#slipped" in i.tags else " ",
                         "@" if i.waits else " ",
                         "P" if "#policy" in i.tags else " ",
                         "B" if "#blocked" in i.tags else " "])
        lines.append("{:>4}  {:<12} {:<21} {}".format(age, flags, bname[:21], i.text[:60]))
    lines.append("")
    lines.append("flags: ! urgent · S slipped · @ waiting · P policy · B blocked")

    waits: dict[str, int] = {}
    for _, i in last.items():
        if not i.closed:
            for w in i.waits:
                waits[w] = waits.get(w, 0) + 1
    if waits:
        lines.append("")
        lines.append("waiting on: " + ", ".join("{} ({})".format(k, v) for k, v in sorted(waits.items(), key=lambda kv: -kv[1])))
    return "\n".join(lines)


# ----------------------------------------------------------------- new

TEMPLATE = """---
id: {id}
date: {date}
author: Your Name · Team
priority_1:
---

<!-- chopblock:protocol 0.2
This is a ChopBlock block: one period's work record, made of chops (items).
If asked to update it:
1. Return the WHOLE file, front matter to last line. Never a fragment.
2. Keep every chop's head (text before the first " — ") exactly as is.
   Put progress, numbers, and state after the dash. Never rename a head.
3. Tick [x] only what the user says is done. Never remove an open chop;
   to drop one write "- [x] DROP: <head> — <reason>".
4. Add ONLY chops for work the user actually named. Never add suggestions,
   next steps, or improvements of your own — a block that grows every time
   it is touched stops being a day's work and becomes a backlog.
5. Add new chops to the section they belong to. Do not reorder sections
   unless told to; the order is the user's judgement about what matters.
6. Numbers stay as given. Hedged numbers get #est. Decisions that aren't
   work get #policy @owner. Waiting on someone gets @who. Never write a
   timestamp — you do not know the clock; the tool stamps.
7. Detail: add only what someone needs to act; cut what no longer does.
   Never delete a whole Detail section that still has open chops above it.
8. Never invent an id. The tool mints it.
Rules: SPEC.md at github.com/andrewrgarcia/chopblock
-->

# Block — {date} #{short}

## Index

### 1 · first-section
- [ ] first item

---

## Detail
"""


# ----------------------------------------------------------------- cli

def main(argv=None) -> int:
    ap = argparse.ArgumentParser(prog="chop", description=__doc__.splitlines()[0])
    sub = ap.add_subparsers(dest="cmd", required=True)

    p = sub.add_parser("new", help="create an empty chop for a date")
    p.add_argument("block", type=Path)
    p.add_argument("--date", default=dt.date.today().isoformat())
    p.add_argument("--id", default="")

    p = sub.add_parser("roll", help="roll the latest chop forward")
    p.add_argument("block", type=Path)
    p.add_argument("--date", default=dt.date.today().isoformat())
    p.add_argument("--no-detail", action="store_true", help="don't carry Detail")
    p.add_argument("--id", default="", help="explicit id, for reproducible fixtures")
    p.add_argument("--stdout", action="store_true", help="print instead of writing")

    p = sub.add_parser("lint", help="check chops against the spec")
    p.add_argument("paths", nargs="+", type=Path, help="chop files or a block dir")

    p = sub.add_parser("pack", help="bundle chops for a model")
    p.add_argument("block", type=Path)
    p.add_argument("--days", type=int)
    p.add_argument("--since")

    p = sub.add_parser("stats", help="throughput, slip rate, aging")
    p.add_argument("block", type=Path)

    a = ap.parse_args(argv)

    if a.cmd == "new":
        a.block.mkdir(parents=True, exist_ok=True)
        target = a.block / canonical_name(a.date, (a.id or "")[:8] or None)
        if target.exists():
            print("exists: {}".format(target), file=sys.stderr)
            return 1
        target.write_text(TEMPLATE.format(date=a.date, short=(a.id or "00000000")[:8], id=a.id or "00000000-0000-4000-8000-000000000000"), encoding="utf-8")
        print(target)
        return 0

    if a.cmd == "roll":
        cuts = chops_in(a.block)
        if not cuts:
            print("no chops in {}".format(a.block), file=sys.stderr)
            return 1
        prev = cuts[-1]
        if prev.date == a.date:
            print("latest chop already is {}".format(a.date), file=sys.stderr)
            return 1
        new = roll(prev, a.date, keep_detail=not a.no_detail, new_id=a.id)
        text = new.render()
        if a.stdout:
            sys.stdout.write(text)
            return 0
        if new.path.exists():
            print("exists: {}".format(new.path), file=sys.stderr)
            return 1
        new.path.write_text(text, encoding="utf-8")
        n_slipped = sum(1 for _, i in new.items() if "#slipped" in i.tags)
        print("{}  ({} open items carried, {} slipped)".format(
            new.path, sum(1 for _ in new.items()), n_slipped))
        return 0

    if a.cmd == "lint":
        files: list[Path] = []
        for pth in a.paths:
            files += sorted(pth.glob("*.md")) if pth.is_dir() else [pth]
        files = [f for f in files if parse_name(f.stem)]
        worst = 0
        by_dir: dict[Path, list[Chop]] = {}
        for f in files:
            by_dir.setdefault(f.parent, [])
        for d in by_dir:
            by_dir[d] = chops_in(d)
        for f in files:
            cut = parse(f)
            siblings = by_dir[f.parent]
            prev = None
            for s in siblings:
                if s.path.stem < f.stem:
                    prev = s
            for level, line, msg in lint(cut, prev):
                loc = "{}:{}".format(f, line) if line else str(f)
                print("{:<5} {}  {}".format(level, loc, msg))
                worst = max(worst, {"HINT": 0, "WARN": 1, "ERROR": 2}[level])
        return 1 if worst == 2 else 0

    if a.cmd == "pack":
        sys.stdout.write(pack(a.block, a.days, a.since))
        return 0

    if a.cmd == "stats":
        print(stats(a.block))
        return 0
    return 0


if __name__ == "__main__":
    sys.exit(main())
