# CHOPBLOCK PACK
spec: 0.1
block: examples
blocks: 2
range: 2026-03-09 .. 2026-03-10
tokens_est: 3959

## INDEX
path : lines | words | tokens_est
BLOCK-20260309-7c1e9a04.md : 100 | 996 | 1327
BLOCK-20260310-4d0f8b27.md : 149 | 1927 | 2632

## BLOCKS

=== BLOCK_BEGIN path=BLOCK-20260309-7c1e9a04.md ===
---
id: 7c1e9a04-3b52-4d18-8f6a-2e91c4d70b83
date: 2026-03-09
author: Marisol Vega · Sous
team: line
priority_1: spring-menu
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

# Block — 2026-03-09 #7c1e9a04

## Index

### 1 · spring-menu
- [ ] ! Cost the spring menu — chef asked for it directly (see detail)
- [x] Write the tasting notes chef asked for — sent to chef, cc the GM
- [ ] Confirm whether the POS already counts plates — don't tally by hand
- [ ] Allergen card from the chef — is it per dish or per station? Where does the card live? @chef
- [ ] Garnish spec for the halibut — check if Dani already answered before reopening

### 2 · walk-in
- [x] Temp log at open — OK, 2 °C on both probes
- [x] Chef receiving the morning delivery himself
- [ ] Sporadic warm spells — cause unknown

### 3 · prep-line
- [x] Par-level sheet for the cold station — the count nobody was doing → evidence/2026-03-09-par-cold.txt
- [x] Recovered the veal stock — 7.3 L pot left on full boil, 130 minutes unattended (see detail) → evidence/2026-03-09-stock.txt
- [x] Brought the pastry cooler onto the temp log (probe 8)
- [ ] ! Veal stock losing 1.6 L/h on the range — get a lid on it TODAY; without it we are short for Friday
- [ ] ! 21 containers with no date label — start with the reach-in: 5 nobody claims (see detail)
- [ ] The master recipe binder lives on the pass — one spill erases it
- [x] Meeting with the GM — second prep fridge approved in principle; she backed a phased kitchen reset
- [ ] ! Send the GM the specs of the line we run today — she cannot size the fridge without them @gm
- [ ] Photo log of the plate-ups — without it a new cook has nothing to match
- [ ] Side-by-side the new supplier's butter against ours

---

## Detail

### 1 · spring-menu

```
order in → mise → fire → plate → pass
```

**Costing does not need the wine list.** Scope it before someone asks for more.

New allergen rule from chef for certain dishes and stations; Dani would keep the card current. Where it lives is undecided — if it stays a photo on someone's phone, it is not auditable and the health inspector will say so.

Plate counts (how many went out, of what) may already be in the POS — check before tallying dockets by hand for a week.

### 3 · prep-line — what the walk-through turned up

The par-level sheet asks the question nobody was asking: *there are four containers of confit on the cold station — who made them, and when?* It counts by shelf, not by memory.

| | |
|---|---|
| Containers checked | 68 |
| No date label | **21** |
| Oldest unlabelled | 4.8 days |

**Do not follow the sanitizer card taped inside the dish pit.** It gives the dilution for the old concentrate; the drum we buy now is three times stronger. Mixed to that card it is out of spec for food contact, and we have been rinsing boards in it.

**The reach-in:** 12 unlabelled containers, 5 that nobody on the roster will claim. If the rotation is what I think it is, some of those are being pulled for service. Need Dani's prep list from last week.

### 3 · The veal stock — recovered, and the loss measured

The pot had been left on full boil after the morning handover. No timer set: it reached the right colour, and then kept going for another two hours. The culprit was the burner nobody turns down — the back-left runs hotter than the dial says, and the handover never mentions it.

Skimmed, strained and re-covered: 7.3 L recovered, colour fine, salt high but usable for braises rather than sauce.

**The loss is faster than we thought.** The pot went from 7.3 L, started at 11:40 → **~1.6 L/h**, against ~400 mL/h measured on 03-04 #est. Four times faster. Twenty minutes after the lid went on it was holding steady.

Immediate: lid on and a timer on the rail. That is a tourniquet, not a fix: at 1.6 L/h a full pot is gone by service. Give the times to chef — the pattern is the burner, not the recipe.

Dependency note: the Friday braise takes from this pot. While the stock was over-reducing, the braise was being seasoned against something twice as salty as the recipe assumes.
=== BLOCK_END ===

=== BLOCK_BEGIN path=BLOCK-20260310-4d0f8b27.md ===
---
id: 4d0f8b27-91ac-4e63-b5d2-6a83f10c4e97
date: 2026-03-10
author: Marisol Vega · Sous
team: line
from: 7c1e9a04-3b52-4d18-8f6a-2e91c4d70b83
priority_1: spring-menu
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

# Block — 2026-03-10 #4d0f8b27

## Index

### 1 · spring-menu
- [ ] ! **Cost the spring menu** — **first pass done on 14 of 19 dishes**, missing the three desserts (see detail) #slipped
- [ ] **Plate-count board** — the numbers work end to end, it still has to go up by the pass (see detail)
- [ ] **Decide the cut-off for the board** — counting only **confirmed covers**, **11 of 38** services show a number. Policy, not kitchen #policy @gm
- [x] Email the two pastry cooks who own the dessert recipes — sent, cc chef; asked for their yield sheets
- [x] Verify the POS export opens on the office laptop — it does → evidence/2026-03-10-pos-export.txt
- [x] Confirm whether the POS already counts plates — **it does.** The covers report; nothing to tally
- [ ] Map the shared prep items for the handover @chef
- [ ] Allergen card from the chef — per dish or per station? Where does the card live? @chef
- [ ] Garnish spec for the halibut — did Dani answer?

### 2 · walk-in
- [ ] Sporadic warm spells — start logging them. **Compressor ruled out** (see detail)

### 3 · equipment
- [x] ! Send the GM the specs of the line we run today — sent → evidence/2026-03-10-line-specs.txt
- [ ] Decide target: second fridge vs a reach-in on the line — depends on who owns the reset, us or the GM #policy
- [ ] Trial the prep-sheet template on the cold station

### 4 · prep-line
- [x] ! Veal stock losing 1.6 L/h on the range — lid on, timer on the rail. Overnight loss **1.6 → 0.2 L/h** → evidence/2026-03-10-stock.txt
- [ ] ! 21 containers with no date label — **21 → 12** today, nothing binned. Left: the reach-in (11) plus one stray; needs a look at the dry store #slipped → evidence/2026-03-10-labels.txt
- [x] The master recipe binder lives on the pass — chef told; moving it is his call
- [x] Line specs — **the back-left burner is domestic, on a commercial rota**
- [x] Rewrite or bin the sanitizer card in the dish pit — **as written today it is dangerous** (see detail)
- [ ] Time the pass on Friday service

### 5 · supplier trial
- [ ] Side-by-side the new supplier's butter against ours
- [ ] Photo log of the plate-ups — without it a new cook has nothing to match
- [ ] Ask the supplier for fat content and churn date before we switch @supplier #blocked

---

## Detail

### 1 · spring-menu

Yesterday's tasting notes are closed. What they leave open is what chef wants to see now: **a costed menu, dish by dish**. The other items in this block are not parallel to the costing — they are its inputs:

- The allergen card decides which substitutions are legal. Without the scope resolved (per dish or per station) the costing assumes and gets redone.
- The garnish spec decides what actually goes on the plate, and therefore what it costs.
- Plate counts were already in the POS — **verified today, see below**.

**What we cannot cost without the pastry section.** Three desserts: the chocolate tart (the most opaque — the ganache is made by feel, and nobody has weighed the trim), the poached pear, and the sorbet plate. Asked both pastry cooks for their yield sheets. The argument in the email: the new menu keeps the same portions and the same plates, so their numbers carry over — it is a costing, not a rewrite.

**Deliberate debt — left out of the email on purpose.** Portion weights differ between the printed recipe and what the line actually plates (the recipe says 140 g, the line runs closer to 160 g). Proposal on the table; **not decided.** Kept out to avoid opening that argument on top of the request.

**Handover.** Enumerate the shared prep items *before* the meeting with chef. "There aren't many" only works with the list in hand.

### 1b · The plate-count board — the extra piece

Idea from chef: the board by the pass shows **how many of each dish have left the kitchen tonight**. Lets the line pace itself: if two dishes are both at zero, the last portion of halibut goes to the one the floor is actually selling.

**Measured today** against the POS export:

- 78 service rows across 5 weeks
- 3 of 5 weeks with a full set of dockets
- deepest gap: **week 11, with 23 services missing a close-out**

That 23 is why every count declares what it rests on. Tonight's number rests on tonight's dockets; a week's average rests on twenty-three services that were never closed out properly. The board carries the date range and the number of services behind it, so nobody reads an average as a fact.

**The cut-off.** The board only means something if the service was actually counted, and that is the close-out field on the POS export. Two findings that cost the day:

1. **The close-out field is cleared after the till is cashed up.** Of 40 services in the last fortnight only one keeps a value. Read alone, those blanks look like "no covers" when they mean the opposite: the service happened and was reconciled. Fixed by reading the docket count too.
2. **The export is a working window, not the whole book**: 237 rows. A service that is not there is not an error — it is outside the range the POS keeps.

**What is left to decide is the GM's, not the kitchen's.** Counting only confirmed covers, of **38 services**, **11** have a number:

| close-out | services |
|---|---|
| Confirmed | 11 |
| Cashed, not confirmed | 6 |
| Open tab | 3 |
| (no value) | 18 |

Nearly half with nothing recorded. If the board shows 11 numbers out of 38, the line will read the other 27 blanks as "the board is broken", not "that service was never counted". Three ways out: widen the cut-off to include cashed services, show the blank with the reason beside it, or find out why 18 services close with no value — probably the right question, and it goes to @gm.

**State of it.** The counting is done and checked: 8 hand-worked services against the export, no till, no guessing. Left: get it on the board by the pass, next to the allergen card that is already there.

### 2 · Compressor ruled out on the walk-in

The compressor was the suspect, because the unit is the generation that fails early. **Ruled out:** it was replaced well after the recall, and the temp log shows zero door-open alarms in the last 200 entries. The warm spells are on the shelves, not in the machine — look at how the deliveries are stacked in front of the fan.

Pulling the door to and hoping is still a daily habit: count how many times a week before deciding whether to re-stack or to call the engineer.

### 3 · Where the equipment plan is going

The GM proposed a reach-in on the line instead of a second walk-in fridge, and she is right. What decides everything is one question: **does the kitchen own the reset, or does it go through the GM's contractor?** If it goes through the contractor, the bottleneck stops being me and becomes his schedule — worse, not better.

The real problem is not the fridge; it is that **every prep decision goes through my hands**. The prep-sheet template was the attempt at fixing that, and it has one author — and it fails exactly on the days I am off.

Direction: **the prep sheet on the cold station first**, printed and filled by whoever opens. No new equipment (the printer is already there), nothing that needs the GM's sign-off, and everything that touches allergens stays on paper the inspector can read. Ruled out the tablet app the rep pitched — it needs a login nobody on the line has, and it puts the same single author behind a nicer screen.

Card kept for if she objects that paper gets wet: a laminated board and a wax pencil, kept by the pass. Do not mention it before the objection comes.

It can be trialled this week on the cold station without asking anyone, and I can walk into the meeting with a week of filled sheets instead of a proposal.

### 4 · prep-line — what closed today

**Stock loss contained.** The pot was going at 1.6 L/h — more than half the batch before service. Lid on, timer on the rail, and the back-left burner marked. Overnight it held at **0.2 L/h**. The lid is high-effort on purpose: on that burner, every uncovered pot is a coin toss against the same problem, and watching it hourly would cost a prep cook all morning.

**Labels 21 → 12.** Three containers of 5.8 and 4.7 days gone, one shelf got its rotation back, and the four unclaimed tubs were traced one by one. Nothing edible binned: 77 of 77 accounted for.

**The line is not a pro line:** the back-left burner is a domestic unit on a commercial rota. We are not asking for the fridge because we are short of space — there is plenty — but because the equipment is being run harder than it was built for.

**The sanitizer card — dangerous, confirmed by measurement, not by feel:**

- the card gives the dilution for the **old** concentrate
- the drum we buy now is **three times** stronger
- mixed to the card it tests out of spec for food contact → **we have been rinsing boards in it**

The wrong mixes are not one-offs: three were made in the same shift, which matches the "everything tastes of chlorine" complaint from 03-08. Mixing is safe *if* the strength is read off the drum. Card rewritten to require it; note left with the opening checklist.
=== BLOCK_END ===
