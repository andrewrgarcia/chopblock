# ChopBlock — Protocol

The format is in [SPEC.md](SPEC.md). This is how you *use* it: the daily loop, the weekly audit, and the brief. Every step has a manual path and a model path; both produce the same artifact.

---

## The daily loop

```
   open ──▶ work ──▶ close
     ▲                  │
     └───── roll ◀──────┘
```

### Open (5 min, start of day)

1. Roll yesterday's block: `chop roll` — or hand a model the packet with `chop print --mode roll --copy` and take the reply back.
2. **Reorder the blocks.** This is the one thing the roll can't do for you. Ask: what does the person I report to want to see first today? That's block 1. Put `priority_1` in the front matter.
3. Read every `#slipped`. Each one is a question: *do it today, drop it with a reason, or admit it isn't urgent and remove the `!`.* Leaving it tagged and untouched is the one thing the protocol forbids.
4. Delete carried detail that no longer changes what anyone does.

### Work (the day)

- Tick items as you close them. Add items as they arrive — into the right block, at the right position.
- When you learn a number, write the number. When you make a decision that isn't code, tag it `#policy` and name who owns it.
- When something is waiting on someone, `@` them. This is not blame; it's the record of where the time went.
- Dictate if that's faster. Raw notes become items when you say "update my list" — `prompts/update.md` tells the model how to ingest them. Don't polish during the day.

### Close (10 min, end of day)

1. Every `[x]` that made a claim gets an evidence pointer. Save the log, the screenshot, the query output into `evidence/` with today's date prefix.
2. Run `chop lint`. Fix what it flags or consciously ignore it.
3. Read the Index top to bottom once, as your manager would. If the order wouldn't survive that reading, fix it now, not tomorrow.

That's the whole loop. It costs about fifteen minutes a day and produces a record that answers "what have you been doing" for any window you choose.

---

## The weekly audit (Friday, 20 min)

`chop pack board --days 7 > week.md`, then `prompts/audit.md`.

The audit scores the week on five things, all computable from the blocks:

| measure | what it tells you |
|---|---|
| **throughput** | items closed / items opened. Under 1 for many weeks means the block is growing faster than you. |
| **slip rate** | urgent chops that rolled at least once / urgent chops. High = you're marking things urgent that aren't, or you're being interrupted. Both are worth knowing. |
| **evidence ratio** | closed chops with `→` / closed chops that made a numeric or factual claim. Low = the record is assertions. |
| **measured ratio** | numbers without hedge words / all numbers. |
| **wait share** | open chops with `@` / open chops. High = your throughput is capped by other people, and the record shows exactly who. |

Plus the **aging table**: every open item, the date it first appeared, days open. Three items over ten days old is a conversation with whoever set the priorities — and the table *is* the conversation.

The audit is not a performance review. It's the instrument panel. Read it, adjust, move on.

---

## The brief (on demand)

When someone needs a summary — a manager, a review, a handover — `chop pack` the period and use `prompts/brief.md`. The brief is one page: what closed (with evidence), what's open and why, what's waiting on whom, and the three numbers that matter. It is generated from the record, so it can't say more than the record supports. That's the point: it's defensible because it's derived, not written.

---

## For managers

You don't need to run anything. Read the Index of each block, top to bottom:

- **Section order** tells you what the person believes you want. If it's wrong, that's a five-second correction.
- **`!` items** tell you what they think is on fire.
- **`#slipped`** tells you what's been on fire for more than a day. If you see the same item slipped three days running, either it isn't urgent or something is blocking it — ask which.
- **`@` tags** tell you where their time is waiting on someone else. Often that someone is you.
- **`#policy`** items are decisions someone above the author has to make. They're sitting there waiting.

A weekly audit across a team's blocks is the standup you don't have to hold.

---

## Adoption

Start alone. One block, one block a day, for two weeks. Don't tell anyone. At the end of two weeks run `stats` and read the aging table. If it changed how you ordered your day, keep going. If it didn't, the format isn't for you, and you've lost nothing.

Only after it's working for you: show one block to the person you report to. Not the tool — the block. Let the artifact make the case.
