"""Prints what is needed to judge one place of a piece as text.

usage: uv run tools/inspection/place.py [--no-engine] WORK_DIR PIECE_ID TIME [BEFORE AFTER]

TIME is in quarter notes from the start of the piece, as `harmo inspect` prints it; BEFORE and
AFTER (5 and 8 by default) set the stretch shown around it. It prints, for that stretch:
- each analyst's labels beside the reading ranked first at the end, as `harmo inspect` gives them;
- at each onset, the notes struck there and the notes still sounding, from the lowest up;
- the spans of the reading ranked first at the end, each with the readings offered there and the rival key if the key is open;
- what the listener held for TIME after each slice at which that changed;
- for the readings offered at TIME, the rules that separate each from the first.

With --no-engine it prints only the analysts' labels and the notes: nothing of the engine's view.
"""

import sys

import corpus
import score_notes


def print_labels(work, pieces, pid, low, high, engine=True):
    for analyst in pieces[pid]["analyses"]:
        print(f"--- expert ({analyst})" + (" | engine" if engine else ""))
        last = None
        for line in corpus.inspect_text(work, pid, analyst).splitlines():
            match = corpus.ROW.match(line)
            if match and low <= float(match.group(2)) <= high:
                if engine:
                    print(line)
                    continue
                # Without the engine's column, a row where only the engine's label changed repeats the last.
                label = expert_only(match)
                if label.split(maxsplit=2)[2] != last:
                    print(label)
                last = label.split(maxsplit=2)[2]


def expert_only(row):
    """Returns a row of `harmo inspect` with the expert's label alone."""
    labels = corpus.LABELS.match(row.group(3))
    expert = f"{labels.group(2)}: {labels.group(3)} [{labels.group(4)}]" if labels else "?"
    return f"m{row.group(1):<7} {float(row.group(2)):>7.2f}   {expert}"


def print_notes(pieces, pid, low, high):
    print("--- notes at each onset: the notes struck there, then in brackets those still sounding from before")
    for onset, number, struck, held in score_notes.sounding_by_onset(corpus.DATA / pieces[pid]["score"]):
        if low <= onset <= high:
            still = f" [{' '.join(held)}]" if held else ""
            print(f"  m{number} {onset:g}: {' '.join(struck)}{still}")


def print_spans(document, low, high):
    print("--- spans of the reading ranked first at the end, with the readings offered and the rival key")
    for span in document["segments"]:
        if span["end"] <= low or span["start"] > high:
            continue
        status = span["key_status"]
        rival = status.get("rival")
        held = f"held at the moment {corpus.label(status['leading_reading'])}"
        against = (
            f", rival {corpus.label(rival['reading'])} {rival['score_gap']:.2f} behind ({rival['rivalry']})"
            if rival
            else ""
        )
        print(
            f"  {span['start']:7.2f}-{span['end']:7.2f} m{span['measure']} {corpus.label(span['reading'])}; {held}{against}"
        )
        offers = (
            f"{corpus.label(offer['reading'])} -{offer['score_gap']:.2f}"
            for offer in span["offered"]["joint"]
        )
        print("       offered: " + "; ".join(offers))


def print_held(document, time):
    print(f"--- what the listener held for {time:g} after each slice at which it changed")
    segments, last = [], None
    for piece_slice, moment in zip(document["slices"], document["moments"]):
        if moment["segments"]:
            first = moment["segments"][0]["start"]
            segments = [segment for segment in segments if segment["start"] < first] + moment["segments"]
        held = corpus.label(corpus.reading_at(segments, time))
        if piece_slice["end"] > time and held != last:
            print(f"  after the slice ending {piece_slice['end']:.2f} (m{piece_slice['measure']}): {held}")
            last = held


def rule_sums(trace):
    sums = {}
    for entry in trace:
        sums[entry["rule"]] = sums.get(entry["rule"], 0) + entry["weighted"]
    return sums


def print_rules(document, time):
    span = next((span for span in document["segments"] if span["start"] <= time < span["end"]), None)
    if span is None:
        return
    print("--- rules that separate the readings offered there (this segment's scores only)")
    first, *others = span["offered"]["joint"]
    for other in others:
        ours, theirs = rule_sums(first["trace"]), rule_sums(other["trace"])
        gaps = {rule: ours.get(rule, 0) - theirs.get(rule, 0) for rule in set(ours) | set(theirs)}
        largest = sorted(gaps.items(), key=lambda gap: -abs(gap[1]))[:8]
        shown = ", ".join(f"{rule} {gap:+.2f}" for rule, gap in largest if abs(gap) > 0.05)
        print(f"  {corpus.label(first['reading'])} over {corpus.label(other['reading'])}: {shown}")
    rival = span["key_status"].get("rival")
    if rival:
        evidence = ", ".join(f"{entry['rule']} {entry['amount']:+.2f}" for entry in rival["evidence"][:8])
        print(f"  the key against its rival since they parted: {evidence}")


def main():
    engine = "--no-engine" not in sys.argv
    args = [arg for arg in sys.argv[1:] if arg != "--no-engine"]
    work, pid, time = args[0], args[1], float(args[2])
    before, after = (float(value) for value in args[3:5]) if len(args) > 4 else (5.0, 8.0)
    pieces = corpus.manifest()
    document = corpus.analysis(pid, pieces)
    print(f"=== {pid} around {time:g}")
    print_labels(work, pieces, pid, time - before, time + after, engine)
    print_notes(pieces, pid, time - before, time + after)
    if not engine:
        return
    print_spans(document, time - before, time + after)
    print_held(document, time)
    print_rules(document, time)


main()
