# BattleROM sound list: every event that should have a sound, and candidates to pick from

The owner, 2026-12-21: "we should probably remove weapon sounds. Keeping AE explosions still. The missile and energy weapon sounds are just too bad. Probably
time for you to give me another list of things that need sound, and a list to pick from for each one."

NOTHING IN THIS LIST IS BUILT until the owner picks. Each event has lettered candidates (a sentence on how each would sound and how it is made: all are made in
the browser, `play_sound.js`, no sound files). Reply with the letters, e.g. "1a 2c 3 none". "none" is always a choice, and a sound the owner likes can be
used for several events with a pitch change.

**Sounds the game has now (kept):** menu click, select, reselect, press, toggle on / off, footstep, facing tick, jump landing, jump launch rumble, the three
explosions (big blast, ripple, mine). The weapon-fire sounds were removed 2026-12-21.

**HOW A SOUND IS SWAPPED (2026-12-21, the owner: "Swapping out one sound file for another shouldn't really require full checks"):** every event below has an entry in
`engine/lab/web/sounds/sounds.json` (its number is the entry's `list`). Put the clip in that folder (short, mono, MP3 or WAV, under 300 KB), set the entry's `file`
(and `gain`, `rate`), and name its source in `CREDITS.md`. A change that touches only that folder runs `tests/check_sounds.py` and nothing else; it still has to be
PUBLISHED to reach the site. Most entries point at `blank.wav`, a 30 ms silence, until a real clip is chosen. An entry with `"wired": false` has no hook in the code
yet (the code has no one place that knows that moment); one with `on` plays when the engine writes that record (`INTEGRATION__EVENTS.md`).

## A. Movement
| # | Event | Candidates |
|---|---|---|
| 1 | Walk step | a) now: soft low thump. b) heavier: thump with a metal clank. c) hydraulic: thump plus a short servo whine. |
| 2 | Run step (faster, heavier) | a) the step, quicker and louder. b) double thump (two feet). c) same as walk, pitch up. |
| 3 | Fall / knocked prone | a) long crash: low boom, scrape noise. b) metal clatter, then thud. c) now's landing thump, bigger. |
| 4 | Stand up | a) servo whine rising, then a thump. b) grinding creak, thump. c) none. |
| 5 | Backing up | a) the step with a lower pitch. b) step plus a short beep. c) same as walking. |
| 6 | Water wading | a) splash on each step. b) low wash. c) none. |

## B. Weapons firing (all removed now; pick per family, or "none" for all)
| # | Event | Candidates |
|---|---|---|
| 7 | Laser (small, medium, large, pulse) | a) short electric zap. b) rising whine, then a pop. c) low hum that cuts off. d) none. |
| 8 | PPC | a) crackling bolt, thunder tail. b) deep thrum then a sharp crack. c) none. |
| 9 | Flamer | a) steady hiss and roar. b) whoosh burst. c) none. |
| 10 | Autocannon | a) deep thud with a metal ring. b) rapid knocks by class (more for ultra / rotary). c) cannon boom only. d) none. |
| 11 | Gauss rifle | a) coil whump then a sharp crack. b) low magnetic hum, loud snap. c) none. |
| 12 | Machine gun / array | a) rattle of short knocks. b) tearing burst. c) none. |
| 13 | LRM / SRM / missile pods | a) whoosh of many small hisses, staggered. b) launch thumps then rising hiss. c) one soft pop per rack. d) none. |
| 14 | Streak / ATM / MML | a) the missile sound with a lock-on beep first. b) same as missiles. c) none. |
| 15 | Artillery launch (Arrow IV and others) | a) heavy tube thump with a long whistle rising away. b) thump only. c) none. (The impact sound is locked in.) |
| 16 | Mortar / small area weapons | a) hollow "bloop" pop. b) the ripple's small pops. c) none. |
| 17 | Narc / TAG / designator | a) soft rising ping for TAG, thunk for a Narc pod. b) one beep each. c) none. |

## C. Hits and damage
| # | Event | Candidates |
|---|---|---|
| 18 | Armor hit (by size: small, medium, big) | a) metal tink, clang, bang by damage. b) one crunch pitched by damage. c) none. |
| 19 | Miss | a) whiz past. b) none. |
| 20 | Structure hit (armor gone) | a) deeper crunch with a tearing noise. b) the armor hit, lower. |
| 21 | Critical hit | a) sharp crack and a short spark fizz. b) low bang and an alarm blip. c) none. |
| 22 | Location destroyed / limb blown off | a) heavy rip and a clatter of falling metal. b) big crunch and a thud. |
| 23 | Ammunition explosion | a) chain of cracks growing to a boom. b) the big blast, louder and longer. |
| 24 | Head hit / pilot damage | a) sharp impact and a short alarm tone. b) dull thump and a gasp-like noise. c) none. |
| 25 | Unit destroyed | a) long collapsing groan then a boom. b) reactor whine dying down, boom. c) the big blast alone. |
| 26 | Engine / gyro / cockpit destroyed | a) distinct alarm sting each. b) one sting for all. c) none. |

## D. Physical attacks
| # | Event | Candidates |
|---|---|---|
| 27 | Punch / hatchet / club | a) heavy whoosh and a metal smack. b) smack only. |
| 28 | Kick | a) whoosh and a thudding smack. b) smack only. |
| 29 | Charge / death from above | a) rising roar into a huge crash. b) crash only. |
| 30 | Push | a) grinding shove, scrape. b) smack. |

## E. Heat and systems
| # | Event | Candidates |
|---|---|---|
| 31 | Heat reaches a danger level | a) soft warning beep, faster at higher heat. b) rising tone. c) none. |
| 32 | Shutdown | a) power-down whine falling to silence. b) clunk and fade. |
| 33 | Restart | a) power-up whine rising, clunk. b) none. |
| 34 | Ammunition about to explode warning | a) urgent double beep. b) none. |
| 35 | ECM / Active Probe switched on | a) low electronic pulse. b) a ping. c) none. |
| 36 | Chaff burst / smoke launch | a) pop and a soft hiss. b) pop only. |

## F. Ground and world
| # | Event | Candidates |
|---|---|---|
| 37 | Fire starts | a) crackle that fades. b) whoosh. c) none. |
| 38 | Mine placed / minefield cleared | a) soft clunk / a short rattle. b) none. |
| 39 | Building hit / collapse | a) crunching crash with a long rubble tail. b) big blast with a rumble. |
| 40 | Ice breaks / water splash | a) crack and splash. b) splash only. |
| 41 | Booby trap armed | a) arming click and beep. b) none. |

## G. Game flow
| # | Event | Candidates |
|---|---|---|
| 42 | Your turn to act | a) soft chime. b) two-note ping. c) none (you see the prompt). |
| 43 | A phase begins (movement, weapons, physical, heat) | a) a different short tone per phase. b) one tick. c) none. |
| 44 | A new turn begins | a) low drum tap. b) chime. c) none. |
| 45 | Initiative result | a) dice rattle. b) none. |
| 46 | Dice roll (to-hit, damage rolls shown) | a) dice tumble. b) tick. c) none. |
| 47 | Battle won | a) rising fanfare. b) low horn. c) none. |
| 48 | Battle lost | a) falling tones. b) low drone. c) none. |
| 49 | A friend or an enemy spots | a) soft radar ping. b) none. |
| 50 | Online: opponent's turn ends / reconnect | a) soft chime. b) none. |
