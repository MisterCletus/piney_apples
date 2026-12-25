# Steam Deck progress

**December 24, 2026 · US .hack//Infection · 3× render scale**

[Run the current test](shadow/README.md) · [Pivot measurements](shadow/PIVOT.md) · [Earlier experiments](../DECK.md) · [Development principles](../PHILOSOPHY.md)

The first Deck photo showed **20 FPS and 49.2 ms** in Mac Anu. Dropping from 3× to 1× looked worse and felt about the same. The latest Pivot run had **zero missed presentation slots in normal-speed field play**, yet the tester could still see occasional judder. The photo measured Gamescope output. The traces measure the application's submissions. They answer different questions.

## What we kept

| Current status | What that means in the four Shadow kit Play launchers |
|---|---|
| **Shared since Paced** | Toyz’s Modern renderer at 3× by default, original district detail, FIFO, guarded in-between poses and a timed handoff to the display. The game keeps its own simulation rate. |
| **Shared since Clock** | Camera arcs for matched scenery, steady deadlines through fixed-speed fast-forward and recovery, and interpolation for supported snow. |
| **Shared for comparison** | The 1 GiB extra texture cache limit and Pivot camera retry are on in all four. Their individual benefits are still under study. |
| **New in Shadow** | All four log fast-forward press markers. Only two enable shadow interpolation and only two enable the extra animated-model match. [See the switch table](shadow/README.md#choose-a-run). |

“Shared” applies to the current Deck comparison kit. Older shortcuts preserve earlier choices. A regular upstream launch does not enable these experiments.

## How we got here

| When | Build | What we saw | Decision |
|---|---|---|---|
| Dec 22–23 | Starting build | Login was smooth. Zooming out in town made movement choppy. Lowering resolution barely helped. | Use the same bridge, three NPCs and camera turn as a repeatable test. |
| Dec 23 | [Modern benchmark](../DECK.md#how-the-experiment-works) | At 3× the median offscreen draw through GPU idle took 20.67 ms with Classic, 15.08 ms with Modern full detail and 13.83 ms with Modern original detail. | **Keep** Modern with original district detail. These timings exclude simulation and display. |
| Dec 23 | Play30 / Play60 | Play30 was the first favorite. Play60 smoothed character movement, while fast pans still looked uneven. | **Keep Play30** as a fallback. Work on presentation timing before adding detail. |
| Dec 23 | Sync / Direct / TryCamera | FIFO and direct scheduling helped narrow the problem. The bridge turn still caught, especially when facing down the street. | Retain guarded camera matching. Move on from the unpaced Camera variant. |
| Dec 23 | [TryPaced](../FIELD-NOTES.md) | The first 60-target version preferred over Play30. Alternating median app finish gaps changed from 22.08 / 11.30 ms in Camera to 16.66 / 16.70 ms in Paced. | **Adopt paced presentation** for subsequent play tests. |
| Dec 23–24 | PlaySnow | Snow improved in Sleepy / Solitary / Holy Ground. Remaining judder was easiest to see while walking and turning. | **Carry snow forward** and compare it again under Clock. |
| Dec 24 | PlayClock / Reference | Snow looked smoother in Clock. Spell effects looked good in both. NPC passes and shadows still stood out. | **Adopt Clock** for the next comparisons. Preserve authored combat and animation timing. |
| Dec 24 | [PlayCache / Baseline](cache/README.md) | Rotation felt better with Cache. The extra reserve peaked at 7 MiB of 1,024 MiB. All 24 low-match events followed camera steps over 350 units. | **Hold the budget constant.** Defer area preloading and investigate the matching rule. |
| Dec 24 | [PlayPivot / Strict](shadow/PIVOT.md) | Pivot felt smoother. It lost one midpoint versus seven in Strict. Pivot selected zero retries in that run. Strict identified four opportunities. | **Use Pivot as the comparison build.** Repeat the test before attributing the improvement to retries. |
| Dec 24 | [PlayShadow](shadow/README.md) | Earlier logs showed identical shadow packets across every comparable midpoint and exact pair. Some animated draws also missed their partners. | **Awaiting Deck playtest.** Test both changes together, then isolate either if necessary. |

## What would count as a win?

During the same turn, watch the roofline, the characters’ feet and their shadows. A useful change keeps them moving together without a new hitch, stretched shadow or swapped character. Compare the five seconds before each double tap against Pivot and check the cost of rebuilding shadows. A higher match count alone is insufficient.

**Parked for later** — dungeon glow and world labels, shadow resolution, true 16:10, optional higher-detail characters and launcher settings. Revisit area preloading if a trace connects first-use work to a visible hitch.

For the next entry, record the date, tested revision, route, player verdict, relevant timings and the decision to keep, revise or retire the change.
