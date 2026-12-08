# Improving the engine

The engine is improved by repeating four steps. Both the engine and the ways of measuring it change as the work goes on, so this describes only the method. [commands.md](commands.md) and [measures.md](measures.md) describe the tools and measures as they stand.

1. **Find where the analysis falls short.** Use the measures to find where the engine differs most from the experts, or behaves least like a listener.
2. **Compare with the experts.** Read those passages beside the expert analyses and work out what causes the difference. The cause can lie anywhere: in a rule or a weight, in the search, in what the model can represent, in how readings are offered, or in the expert labels themselves. Errors in the labels are corrected in the corpus, not in the engine.
   - **Look at the places, not only the figures.** Open a sample of the places the measures point to, and some chosen at random, in the viewer (`harmo view --expert`), which shows the engine's analysis under the score beside the experts'. Listen to each place as a musician and as a listener: what is heard, at which moment the reading the listener holds goes wrong, and which rule decided it. Hypotheses come from what the places show; the measures then test them.
3. **Change the engine.** Address the cause one change at a time, so that each change's effect can be measured. Before building a large change, test cheaply whether it could pay off.
4. **Evaluate the change.** Judge it by the measures it aims to improve, and by the [current checks](measures.md#keeping-a-change). The checks can be revised when they stop suiting the kind of change being made. Record what was rejected and why, since a negative result is also a finding about the model.

**Keep the listener causal.** A change to anything that runs after the search (the cadence detector, the phrase reader, key changes and pivots, offered readings, or what `analyze` reports for each moment) must pass the prefix-invariance test on a whole set, not only on the pieces `cargo test` reads: `HARMO_PREFIX_SET=tune cargo test --release --test prefix_invariance_test`. A new report of what is heard at a moment is added to the test's list. [engine.md](engine.md#keeping-the-readers-after-the-search-causal) describes the test. A causality fix is made whatever it costs in accuracy, and its cost is reported.

Find faults and tune on `tune`. Use `test` only to report results, by regenerating RESULTS.md with `harmo results`.
