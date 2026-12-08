"""Prints what is needed to judge one place of a piece as text.

usage: uv run tools/inspection/place.py WORK_DIR PIECE_ID TIME [BEFORE AFTER]

TIME is in quarter notes from the start of the piece, as `harmo inspect` prints it; BEFORE and
AFTER (5 and 8 by default) set the stretch shown around it. It prints, for that stretch:
- each analyst's labels beside the top reading's, as `harmo inspect` gives them;
- the notes that begin on each beat, from the lowest up;
- the top reading's spans, each with the readings offered there and the rival key if the key is open;
- what the listener held for TIME after each slice at which that changed;
- for the readings offered at TIME, the rules that separate each from the first.
"""

import sys

import corpus
import score_notes


def print_labels(work, pieces, pid, low, high):
    for analyst in pieces[pid]["analyses"]:
        print(f"--- expert ({analyst}) | engine")
        for line in corpus.inspect_text(work, pid, analyst).splitlines():
            match = corpus.ROW.match(line)
            if match and low <= float(match.group(2)) <= high:
                print(line)


def print_notes(pieces, pid, low, high):
    print("--- notes beginning on each beat (~ tied over)")
    beat, line = None, []
    for (onset, number), names in score_notes.notes_by_onset(corpus.DATA / pieces[pid]["score"]).items():
        if not low <= onset <= high:
            continue
        if int(onset) != beat:
            if line:
                print("  " + " | ".join(line))
            beat, line = int(onset), []
        where = f"m{number} {onset:g}" if not line else f"+{onset - beat:g}"
        line.append(f"{where}: {' '.join(names)}")
    if line:
        print("  " + " | ".join(line))


def print_spans(document, low, high):
    print("--- spans of the top reading, with the readings offered and the rival key")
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
    work, pid, time = sys.argv[1], sys.argv[2], float(sys.argv[3])
    before, after = (float(value) for value in sys.argv[4:6]) if len(sys.argv) > 5 else (5.0, 8.0)
    pieces = corpus.manifest()
    document = corpus.analysis(pid, pieces)
    print(f"=== {pid} around {time:g}")
    print_labels(work, pieces, pid, time - before, time + after)
    print_notes(pieces, pid, time - before, time + after)
    print_spans(document, time - before, time + after)
    print_held(document, time)
    print_rules(document, time)


main()
