# Where the listener-state search spends its time

*Status: a measurement, with one change tried and not kept. Nothing here is built.*

The search that holds a listener state (`--listener-state 1`) takes about 26 minutes for a quick run of `tune` (191 pieces), against under a minute for the default search. This note records where that time goes, and what the next attempt to shorten it should aim at.

## What the time is spent on

- **The slowest piece sets the time of a run.** A quick run takes as long as its slowest piece, Beethoven's Op. 34 variations at 1,551 seconds, since the other pieces finish long before it on 16 threads.
- **The search is nearly all of it, and the key layer most of the search.** Summed over the quick run's pieces, the search takes 18,035 of 20,043 CPU seconds: the key layer 14,194, the work shared by both layers 3,161, the chord layer 680. Offering the readings takes 1,080.
- **Within the key layer, choosing parents by state is the bulk.** A profile of one piece (the corpus's Bach chorale 312, about 12,000 samples) gives these shares of the search's time, counting each function with what it calls:

| function | share | on its own |
|---|---:|---:|
| `Exits::parents_by_state` (`listener_search/parents.rs`) | 81% | 15% |
| `sign_of` (`rules/key/sign.rs`) | 27% | 14% |
| `state_of` (`listener_search/state.rs`) | 14% | 1% |
| `KeyPlay::after` (`memory/key/play.rs`) | 13% | 1% |
| `Exits::lead_in` | 10% | 3% |
| `sounds_foreign_members` (`rules/key/sign.rs`) | 9% | 9% |
| `Keeping::keep` | 8% | |
| the chain of keys read as held (`KeyExit::keys_read`) | | 7% |
| finding what the history alone settles (`SettledSigns`) | | 5% |

## The sign test is asked too often, not too slowly

`parents_by_state` asks, for every opening of a slice and every group of histories that read the same keys as held and the same last reading (`SignClasses`), whether a sign brings the opening's key into play, once for each key the group reads as held. On the 40 pieces of the trial below, that is **302,279,951 questions**, of which 41% repeat one already asked at the same slice.

**Remembering each answer for the slice was tried and is slower.** A table on `Exits`, keyed by all that `sign_of` reads apart from the slice (the key held, the reading before, the reading opened and its bass), answers the repeated questions. With the same readings offered at every frame, the search took 253 CPU seconds on the 40 pieces against 168 without it: one question costs about as much to look up as to answer, and three in five are new.

## Where a faster search would come from

Each question is cheap; there are too many. A faster search asks fewer, which needs a decision about the search's design rather than a cache. Two directions the profile suggests, neither tried:

- **Ask what depends on the history once for each history, and the rest once for each opening.** Of what `sign_of` tests, only the tonic after a dominant reads the reading before. Whether the chord's notes foreign to the key held sound, whether the chord points from the key held to the new key, the tonic six-four and the common chord before an accidental read only the key held and the opening, so they could be found once for each key held and opening, and shared by every group that holds that key.
- **Leave out the groups that cannot open the reading before asking.** The groups that the history alone settles, and those that `may_open` refuses, are known before the notes are searched for a sign.

## Profiling on Windows

`samply` records with Windows' event tracing, but does not read the PDB of a Rust build, so the engine's own functions are named from the map the linker writes:

```sh
CARGO_TARGET_DIR=target/prof CARGO_PROFILE_RELEASE_DEBUG=limited RUSTFLAGS="-C link-arg=/MAP:$PWD/target/prof/harmo.map" \
  cargo build --release -p harmo-cli
samply record --save-only --unstable-presymbolicate -o prof.json.gz -- \
  target/prof/release/harmo bench --set tune --pieces one-piece.txt --listener-state 1 --label prof
node tools/profile/hot.mjs prof.json.gz 30 "" target/prof/harmo.map
```

The last command prints the functions of the busiest thread by their own share of the samples and by their share with what they call.
