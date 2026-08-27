# ChopBlock — instructions for agents

This repository (or this folder) is a **block**: a directory of `YYYY-MM-DD.md` files, one per day, called **chops**. A chop is a work record with a grammar. Full rules in `SPEC.md`.

When you work in a block:

1. **Read the chop for today before anything else.** It says what the person is working on and in what order. Block 1 is the highest priority; the order is deliberate.
2. **The head is the identity.** An item reads `<head> — <today's state>`. Never change the text before the first ` — `. Put progress, numbers, and new state after the dash.
3. **Never remove an open item.** Tick it `[x]` when the person says it's done, or write `- [x] DROP: <head> — <reason>`. An item that vanishes is a lint Error.
4. **Never write a timestamp.** You don't know the clock. The tool stamps.
5. **Numbers are measured.** Record what the person said, verbatim, with units. If it's a guess, tag `#est`. Decisions that aren't code get `#policy @owner`. Waiting on someone gets `@who`.
6. **Detail is evidence.** Add what someone needs in order to act; cut what no longer changes anyone's next move. Never delete a whole Detail section that still has open items above it.
7. **Run `chop lint` after every edit** and fix anything at ERROR level before moving on.
8. **Never write tomorrow's chop by hand** — run `chop roll`, which drops closed items and tags urgent survivors `#slipped`.
9. **At the end of a working session, ask whether to update the chop.** That is the moment the record is cheapest to keep accurate.

If `chop` is not on PATH, edit the file directly following the rules above; the protocol block inside each chop repeats them.
