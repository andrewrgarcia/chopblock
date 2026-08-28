# ChopBlock — instructions for agents

This repository (or this folder) is a **board**: a directory of `BLOCK-YYYYMMDD-<shortid>.md` files called **blocks**, one per period, usually a day. Each line item in a block is a **chop**; each `###` group is a **section**. Full rules in `SPEC.md`.

When you work in a board:

1. **Read today's block before anything else.** It says what the person is working on and in what order. Section 1 is the highest priority; the order is deliberate.
2. **The head is the identity.** A chop reads `<head> — <today's state>`. Never change the text before the first ` — `. Put progress, numbers, and new state after the dash.
3. **Never remove an open chop.** Tick it `[x]` when the person says it's done, or write `- [x] DROP: <head> — <reason>`. A chop that vanishes is a lint Error.
4. **Never write a timestamp.** You don't know the clock. The tool stamps.
5. **Numbers are measured.** Record what the person said, verbatim, with units. If it's a guess, tag `#est`. Decisions that aren't code get `#policy @owner`. Waiting on someone gets `@who`.
6. **Detail is evidence.** Add what someone needs in order to act; cut what no longer changes anyone's next move. Never delete a whole Detail section that still has open items above it.
7. **Run `chop lint` after every edit** and fix anything at ERROR level before moving on.
8. **Never write tomorrow's block by hand** — run `chop roll`, which drops closed chops, tags urgent survivors `#slipped`, and mints the new id.

9. **Add only what the person named.** No suggestions, no next steps of your own. The block has a `budget` (default 20 open chops); if your edit would exceed it, say so rather than growing the block quietly. You are the clerk, not the planner.
10. **At the end of a working session, ask whether to update the block.** That is the moment the record is cheapest to keep accurate.

If `chop` is not on PATH, edit the file directly following the rules above; the protocol block inside each block repeats them.
