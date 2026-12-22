# The Core Rulebook certification

Which rule of the Core Rulebook was checked against the game, what came of it, and which code it rests on, so the next audit can skip every rule
whose code has not changed. The page to read is `INTEGRATION__CORE_CERTIFICATION.md` (made from this folder).

## The next audit, in five steps

1. `python tools/rules_cert.py --rules DIR` (DIR: a clone of the private rules library; without it only the code is compared). About two seconds.
2. Check again every rule under **RECHECK**: its own code or its summary text changed. Read the changed code against the rule's record.
3. Look at each rule under **LOOK**: something its code calls, who calls it, or its test changed. Usually a glance at the diff settles it.
4. Correct the entry in `core/<chapter>.json` if needed, then `--stamp ID [ID ...] --rules DIR` (or `--stamp all` when everything listed was looked at).
5. `--verify`, `--render`, commit.

Every other rule can be skipped, but read "What the script cannot catch" first.

Before changing a piece of code: `python tools/rules_cert.py --code piloting_rolls.rs::fall_damage` lists the rules that rest on it.
When something missing is built or a gap is closed: find its rules by the gap's name, check them, change the status, name the code, stamp them. A rule
with no code (missing, not applicable) never comes up by itself.

## The files

| File | What it is |
|---|---|
| `core/<chapter>.json` | one entry for every rule of the library's Core summary, in book order |
| `gaps.json` | what does not match the book, in groups; a rule's `gap` names its entry here |
| `snapshots/<date>-<commit>.json` | the fingerprint of every named piece of code on that day. `at` in an entry says which one it was certified against |

An entry: `id`, `name`, `page`; `status` (correct, wrong, missing, partial, ruling, na, unsure); `proof` (`tested`: a test shows it; `run`: a table
compared cell by cell by a script; `read`: the code was read against the rule); `code` (what it rests on, shared helpers included, as
`file.rs::function`, `web/file.js::function`, `equipment#row`, `setting#NAME`; never line numbers); `tests`; `note`; `gap`; `at`; `record` (a
fingerprint of the rule's summary text, whose words are private). Notes are in our own words: no text of the book belongs in this repo.

## The evidence

- `engine/core/tests/core_cert.rs`: `cargo test --profile checks -p btsim_core --test core_cert`. Not part of the normal checks. A test named `gap_...`
  passes while the gap is there; when it fails, the gap was closed: turn the test round and certify the rule again.
- The weapon tables: the rules library's own `weapons_table_check.py` (in its newest BattleROM audit folder) compares every row with `mechsim/equipment.json`.
- The Cluster Hits, Hit Location and skill multiplier tables were compared cell by cell with the library's summary.

## What the script cannot catch

- **New code that breaks a rule from outside.** A new step between two phases that changes a unit's state, say. If it neither changes nor calls nor is
  called by code a rule names, nothing comes up. A new feature needs its own check of the rules around it.
- **The order of things in code no rule names**, and what happens far down the chain of calls. Those changes are counted at the end of the answer and
  listed with `--deep`; nearly half the rules sit above some busy helper, so the list is long after any large change.
- **Calls it cannot follow:** a method with a common name (`next`, `get`, `push`), more than three methods of one name, a function passed as a value.
- **Data other than the equipment table and the default settings:** unit files, maps, and the pictures and layout of the page.
- **What a computer player does:** the bots' files are left out of "who calls this" on purpose.
- **A mistake in the certification itself.** "Correct" with proof `read` means one careful reading. A test is stronger; add one where a rule matters.

`python tools/rules_cert_selftest.py` changes one thing at a time in a copy of the code and checks that the right rules come up. Run it after changing the script.
