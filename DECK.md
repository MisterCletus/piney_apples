# Piney Deck preview 1

An independent, experimental branch of [Toyz/piney_apples](https://github.com/Toyz/piney_apples) for testing presentation on Steam Deck. The development branch starts at [ac6d185](https://github.com/Toyz/piney_apples/commit/ac6d185cf6528984ca873741ae09b4d3d7108baf), the same revision used for our baseline and GPU measurements. Toyz wrote the Modern renderer. This branch adds a choice of detail, pacing, render-only poses, timing logs and separate launch scripts. Existing licensing and attribution apply. Use your own game data.

## Get the Deck code

This fork keeps the preview on the `deck` branch. Choose it in GitHub's branch selector to browse the changes. The default branch tracks a different revision. This is a source checkout. If you have the prebuilt preview, follow the [first-run instructions](deck/START-HERE.txt).

To work on the code, run these commands in a terminal with Git installed.

```sh
git clone --branch deck https://github.com/MisterCletus/piney_apples.git
cd piney_apples
git status
git log --oneline -6
git diff --stat ac6d185cf6528984ca873741ae09b4d3d7108baf..HEAD
```

A commit records a checkpoint. A branch gives you a named place to make changes. For a first experiment, run `git switch -c my-experiment` before editing. Use `git diff` to review your changes. Keep game data, saves, logs and compiled binaries outside Git. Sending a pull request to Toyz is a separate step.

## How the experiment works

- In the earlier 3× Mac Anu test, Modern with the original district models had a median draw-through-idle time of 13.83 ms, against 15.08 ms with full detail and 20.67 ms with Classic. The scripts select the original models by default. Those offscreen numbers exclude the simulation step and display. They do not predict sustained 60 FPS.
- `--deck-rate 30` schedules a field redraw every two 59.94 Hz slots. Modes already running at the higher rate retain that cadence. `--deck-rate 60` schedules one redraw per slot. Both use absolute deadlines so rendering cost does not get added to each interval. Old presentation slots are skipped during stalls. The native simulation accumulator still consumes the elapsed time. Without the flags, the upstream pacing remains available.
- In eligible field scenes the first slot draws a temporary midpoint using the previous and new 3D transforms and bone matrices. The next slot draws the exact new pose. The original frame remains available for saves and feedback. Input, events, physics, audio and combat only advance on real game steps. A moving pose can trail the newest simulation state by roughly 16.7 ms. Physics stays at the original rate.
- Matching uses mesh identity, material indices, projected origin and mutual nearest neighbours. Large jumps, invalid transforms, ambiguous repeated models and many scene changes fall back to the game pose. The interpolation is linear in homogeneous matrices and can shorten fast rotations. UI primitives, shadows, particle geometry, morph weights and animated textures retain native timing. Menus, movies, feedback, fast-forward and rewind are excluded from smoothing. Some modes simply repeat pictures at the faster cadence.
- `--deck-original-detail` clears the higher-detail model hint in the draw list. `PINEY_REDRAW_CSV` selects a new file for up to one minute of host timings. The script's summary skips startup, counts submitted intermediate draws and reports missed slots. A successful presentation call cannot tell us what Gamescope actually displayed.
- The isolated trials use no card, turn off R3 fast-forward and keep keyboard fast-forward on Space. Regular play uses a separate persistent card. Every shortcut selects US Infection. They do not modify the installed launcher.

## Rebuilding

Use the Linux dependencies in the upstream [README](README.md) and a recent stable Rust toolchain. The preview was built using Rust 1.100.1. From the repository root run the following. Building directly on the Deck is optional.

```sh
export LIBWEBP_SYS_STATIC=1
cargo build --locked --release -p piney-game --bin piney-game
cargo fmt --all -- --check
cargo clippy --locked --release -p piney-game -p piney-render --lib --bins --tests --no-deps -- -D warnings
cargo test --locked --release --lib -p piney-game -p piney-render
cargo test --locked --release -p piney-render-modern --test same_picture
install -m 755 target/release/piney-game deck/lib/piney-game
./deck/Check.sh
```

For a source-tree run, point to your existing game folder with `PINEY_GAME_DIR="/path/to/piney-apples-data/game" ./deck/Try60.sh`. Check the number of intermediate poses during a moving shot. Compare it with Try30 at the same scale. The synthetic clock and pose tests do not require game data. Some upstream tests skip their checks without the original discs. Testing on-device is still required for performance and visual quality.
