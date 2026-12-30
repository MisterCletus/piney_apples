# Beacon 2 • Linux test build

[Start here](START-HERE.txt) · [Fork roadmap](https://github.com/MisterCletus/piney_apples/blob/beacon-lab/deck/TIMELINE.md)

Based on Toyz v0.1.19, `728d1348a72bf567669c91de8858780a623d4b00`. The player provides US Infection data and an earlier test card. The first run copies the newest available test profile by kit generation, preferring Beacon 1. All three launchers share that new copy.

## Changes in the test build

- Recognize field flares from field_eff as well as town_z. Distinguish their source in the matching key. The six flare sprites represent sun glare. A field fixture may use different art.
- Allow matching overhead groups on consecutive ticks within the skill and item targeting page (65). Only the matching HUD moves. Skip page changes, feedback frames and target changes. The game keeps its targeting, damage, sound, controls and timing.
- Record menu_id in redraw.csv and beacon.csv to separate targeting from casting and pickup dialogs. Preserve the original simulation and stock speech generation. Keep Beacon bubble motion, both Prism canal improvements, owner matching and 2× shadows.
- PlayControl disables the experimental HUD, gate and field changes. NoHUD and NoFieldFX isolate the new paths. StockBubbles remains available.

## Beacon 1 trace review • December 30, 2026

Three 3× Wide runs covered the default 2× shadows, 4× shadows and original speech motion. The recordings measure application submissions and timed canvas work. The display, final audio playback and individual lines of dialogue were not recorded. Locations rely on the player's descriptions and scene context. Counters describe repeated samples, not distinct objects or messages.

| Observation | Evidence and interpretation |
| --- | --- |
| Long slowdowns | Wide at 192.26–333.02 s and Shadows4x in a menu at 367.44–379.49 s started 60.19 and 60.15 seconds after the last recorded fast-forward press. Median surface acquisition waits were 23.44 and 24.49 ms. The tester confirmed leaving Wide idle. The logs cannot identify an OS policy or confirm inactivity in the second run. |
| Mac Anu to field | At 115.17, 108.36 and 86.20 s the setup gaps were 187.65, 193.09 and 189.70 ms. The game step took 183.53, 188.93 and 185.15 ms. Profile setup, asset construction and event passes before changing arrival effects. Further setup stalls reached 225 ms. |
| Water | Two scrolling layers moved in 15,488 samples. The scene-sampled reflection changed coordinates in 20 of 7,744 observations. Only 2,443 passed the pairing checks. A static camera can legitimately give identical coordinates. Measure topology, coordinate jumps and quantization separately before loosening rejection. |
| Gate | StockBubbles had 89 midpoints and 89 exact frames in the first three seconds, with no missed slots. Its gate menu began at 79.2 s. The initial scene uses normal pose matching, so a startup-only ring problem is still open. |
| Chat | The journal captures text on open. Visibility is evaluated later. Across normal single-step field and menu rows, 1,989 slot checks lacked a projected screen position. Unlisted speakers and expiry are separate. A partial packet batch can also skip motion while still rendering text. |
| Field lights | The two 4× marker clusters near 174 and 184 s had no missed slots. Beacon 1 filtered all field flares out of its sprite matcher. Verify flare counters in Beacon 2, then isolate any remaining fixture-specific animation. |
| Pickup | Wide had 625 changes in 641 particle samples. The two 4× bursts had 519 of 526 and 343 of 419. No missed slots in those bursts. The traces cannot name the item. Check the start, dialog boundary and end rather than just the moving particles. |
| Skill and death effects | Two 4× casts at 381.8 and 386.5 s each had 51 menu steps alternating with 50 repeats. The 381–392.3 s interval had no missed slots and 14 feedback decisions. The last four presses came after the main death and spell effects. Preserve frame history when an effect reads it. |
| Enemies and selection | Matched models already receive intermediate transforms. Missing, discontinuous or ambiguous identities keep the game pose. At the final double pair 98 aim groups were observed and 95 moved in the 392.31–396.93 s interval. Ordinary menu frames lacked this path. Count per-actor coverage once stable draw keys are available. |
| Footsteps and chests | Animation notes 1 and 2 trigger footfall sounds on simulation ticks. A chest advances its main animation in box_main, with the opening effect on a separate path. The chest counters measure shadows. Audio drift and lid pose coverage need their own measurements. |

**Idle versus active play.** Of 4,095 normal-speed field slots missed in Wide, 4,088 fell within the sustained idle-related buffer wait. The remaining seven occurred on the first two recovery rows at 333.146 and 333.169 seconds. Outside that interval and recovery, the field missed zero slots. Both other runs also missed zero normal-speed field slots. This excludes setup and menus. The separate setup hitches and repeated poses are real even where field cadence is steady.

The normal 59.94 Hz presentation period is 16.683 ms and a two-blank game tick is 33.367 ms. In the three traces the largest timed canvas sample was 11.963 ms and the longest interpolation was 3.789 ms. These stages can overlap other work. Counting every interval above 16.67 ms as a miss would flag correctly paced frames.

## Upstream work stays separate

[PR 121](https://github.com/Toyz/piney_apples/pull/121) remains the overview. Two small source branches independently track upstream main. The rewind fix avoids a per-tick frame copy. The paced clock is a single default-off display setting. It does not add intermediate poses by itself. Neither change needs the kits, runtime flags, logs, journal or probes in this lab. The test kit uses the established Beacon scheduler to isolate the HUD and flare changes.

## Options

Use `bash PlayBeacon.sh Wide`. The enhanced and Control launches default to 3× rendering, a 60 Hz presentation target, the 1 GiB texture budget, the journal and 15 minutes of tracing. Control disables the three new motion experiments together. Append one or more switches to either launcher.

| Option | Effect |
| --- | --- |
| Shadows1x, Shadows2x, Shadows3x, Shadows4x | GPU shadow coverage scale per axis for buffers up to 256×256. At 256×256 the choices yield 256, 512, 768 or 1024 pixels per side. 2× is the enhanced default. FineShadows aliases 2×. Cost grows with area. |
| NoHUD, NoGate, NoFieldFX | Disable each new motion experiment independently. HUD stays visible. |
| StockBubbles | Keep original speech motion. Leave pickup and water changes enabled. |
| FineOnly, TimeOnly, StockWater | Use just the higher canal resolution, just reflection timing, or neither Prism addition. |
| OwnersOnly, SmokeOnly | Turn off Ember smoke or owner matching, respectively. |
| 1, 2, 3 | Set main render scale independently of shadows. |
| NoLog | Skip performance recording and the results ZIP. |

`bash PlayVanilla.sh` starts the same fork with the modern renderer, fullscreen and the shared Beacon profile, without Deck feature flags, cache overrides or performance capture. It still uses the selected render scale. This is a comparison preset. A persistent in-game selector is on the roadmap. Direct binary users may set PINEY_SHADOW_SCALE to 1–4 before launch. The binary defaults to native coverage unless overridden.

The ZIP contains summaries and counters. beacon.csv isolates single-step normal-speed field and menu samples. Compare seen, paired and changed within a category. A stationary match may need no change. Use redraw.csv for repeats, discontinuities and fast-forward. Compare the seconds before a marker and include a short description of what you saw.
