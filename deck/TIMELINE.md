# Steam Deck progress

**December 25, 2026 · US .hack//Infection · 3× render scale**

[Test camera return](stride/RETURN.md) · [Run Stride](stride/README.md) · [Scenery measurements](stride/FINDINGS.md) · [Pivot measurements](shadow/PIVOT.md) · [Earlier experiments](../DECK.md) · [Development principles](../PHILOSOPHY.md)

The first Deck photo showed **20 FPS and 49.2 ms** in Mac Anu. Dropping from 3× to 1× looked worse and felt about the same. The Stride Control run had **zero missed presentation slots in normal-speed field play**, yet the tester could still see occasional judder. The photo measured Gamescope output. The traces measure the application's submissions. They answer different questions.

## What we kept

| Current status | What that means in the two Stride kit Play launchers |
|---|---|
| **Shared since Paced** | Toyz’s Modern renderer at 3× by default, original district detail, FIFO, guarded in-between poses and a timed handoff to the display. The game keeps its own simulation rate. |
| **Shared since Clock** | Camera arcs for matched scenery, steady deadlines through fixed-speed fast-forward and recovery, and interpolation for supported snow. |
| **Shared for comparison** | The 1 GiB extra texture cache limit and Pivot camera retry are on in both. Their individual benefits are still under study. |
| **Shared since Scenery** | Shadow reconstruction and animated-model recovery are on in both modes. Keep fast-forward markers from Shadow and light and camera measurements from Scenery. |
| **New in Stride** | Both record root and joint rejections plus running dust. Only PlayStride moves a held skeleton when a blend fails safely. Both leave the partial scenery retry off. |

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
| Dec 24–25 | [PlayShadow](shadow/README.md) | Shadows followed the characters more closely at the original resolution. The marked run changed geometry in 97.6% of comparable pairs after warmup. | **Carry forward** with animated matching. |
| Dec 25 | [Scenery / Control](stride/FINDINGS.md) | Little visible difference. All three extra scenery selections were in the opening seconds. Running showed repeated matrix rejections about every 0.5 s. | **Experimental.** Preserve the probes and isolate the running hitch. |
| Dec 25 | [Stride / Control](stride/README.md) | Includes Toyz through 4e45080, including a shadow volume optimization. Separate root, joint and footstep dust measurements. | **Both tested.** Smoother steps and good combat reported with the Control upload. Stride used 284 eligible joint fallbacks. Visual benefit still open. |

## Current experiment · December 25

[Return 1](stride/RETURN.md) keeps the PlayStride movement fallback in both modes for comparison. Nine of ten marker windows involved stationary turns. Six included a large outward camera release. Neither Play run missed a normal-speed gameplay slot after warmup. Compare the original release with a brief draw-time adjustment and track which outdoor ground pieces change. The Stride 1.1 builder-specific data fix carries forward.

## What would count as a win?

For Return, look for fewer abrupt zoom-outs after a pillar or wall clears. Compare distant terrain on a separate straight run. Check adjusted steps and tile changes before interpreting a tie.

### Still open for Stride

Repeat the same straight run. Compare the player's movement against the feet and shadow. Look for less pulsing without sliding, stretched limbs or new timing spikes. Check the number of eligible fallbacks before interpreting a tie.

**Up next** — Isolate paced presentation for upstream review. Investigate lighting and display waits separately. Keep shadow resolution, 16:10, higher-detail characters and area preloading for later.

## Future quality of life

**In-game message log · proposed December 25, 2026.** Add a player-accessible **Log** menu inspired by Final Fantasy XIV’s chat history. Let players scroll back through messages, dialogue, chat bubbles and system notices in the order they appeared, with a simulated in-world timestamp and the speaker or source when available. Include brief text that disappears before the player can finish reading it.

Decide later how the clock behaves during fast-forward and whether history carries across play sessions. This is a separate idea for after the frame-pacing work.
