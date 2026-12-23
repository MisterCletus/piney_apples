# Piney Deck preview 1

An independent, experimental branch of [Toyz/piney_apples](https://github.com/Toyz/piney_apples) for testing presentation on Steam Deck. The development branch starts at [ac6d185](https://github.com/Toyz/piney_apples/commit/ac6d185cf6528984ca873741ae09b4d3d7108baf), the same revision used for our baseline and GPU measurements. Toyz wrote the Modern renderer. This branch adds a choice of detail, pacing, render-only poses, timing logs and separate launch scripts. Existing licensing and attribution apply. Use your own game data.

If you just want to play, use the prebuilt Linux archive and its [first-run instructions](deck/START-HERE.txt). The source archive is for working on the project. You can ignore it until you are ready.

## Your first Git repository

Think of the repository as the code and its history. A commit is a checkpoint. A branch gives you a named place to make changes. The included local branch is called `deck`. It contains our checkpoints starting with the verified upstream base. The source package is a shallow repository, so older history is omitted to keep it small.

Extract the source archive into a writable location. Open a terminal in the folder containing this file. These commands only inspect the code.

```sh
git status
git log --oneline --decorate -6
git diff --stat deck-base..deck
```

For a small first edit, run `git switch -c my-notes`, add a note about your test to a new file called `NOTES.md` and run `git status`. If you want to keep it, use `git add NOTES.md` and `git commit -m "Record my first Deck test"`. Git might ask for your author name and email. A GitHub-provided no-reply address is fine. Once the commit is saved, `git switch deck` returns to the original preview branch. Your note stays on `my-notes`.

## Optional GitHub fork

Nothing has been published. GitHub is optional for running and editing locally. To host your own copy later, sign in and open [Create a fork](https://github.com/Toyz/piney_apples/fork). Choose your own account, keep the repository name piney_apples and create the fork. Check its visibility before publishing changes. The website starts with Toyz's code. The local `deck` branch contains the modifications.

To connect this local copy, replace YOUR-USERNAME below with the owner of your fork. The packaged repository has no push destination. Check the destination before the final command, which publishes your branch. That command leaves the fork's default branch alone. GitHub may prompt you to authenticate.

```sh
git remote add origin https://github.com/YOUR-USERNAME/piney_apples.git
git remote -v
git status
git push -u origin deck
```

Select the `deck` branch on GitHub to see the changes. You can stop there. Sending Toyz a pull request is a separate choice. Keep game data, saves, local logs and build artifacts outside the repository. If you want the earlier history, add the upstream remote once and fetch it with `git remote add upstream https://github.com/Toyz/piney_apples.git` followed by `git fetch --unshallow upstream`. See [GitHub's guide](https://docs.github.com/en/pull-requests/how-tos/work-with-forks/fork-a-repo).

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
