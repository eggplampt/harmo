import type { FoundNote, Reading, RuleFinding } from "../analysisDocument";
import { bassOf, chordPhrase, isBassOf } from "./chordSymbol";
import { capitalized, listWords } from "./grammar";
import { conditionWords, noteFigure, oneFindingEachNote } from "./explanationFigures";
import {
  atWords,
  distinctNotes,
  noteWords,
  onsetsWords,
  pitchName,
  readingName,
} from "./explanationNotes";
import { beatsAtWords, needsMeasure, stretchOf } from "./explanationPlaces";
import { manyNonchordSentences, soundingSummary } from "./explanationLongSpan";
import {
  type ExplanationInput,
  type ExplanationSection,
  type Located,
  type Sentence,
  because,
  findingsOf,
  followingFindingsOf,
  sentence,
} from "./explanationTypes";

const MEMBERS = ["root", "third", "fifth", "seventh"];

export { stretchOf };

/** A chord as one reading hears it within the stretch: the reading's own chord, or one that follows it. */
export interface Hearing {
  reading: Reading;
  span: [number, number];
  sounding: Located[];
  nonchord: Located[];
  bass: Located[];
}

/** Returns the chords an offer hears within the stretch: its own, then those that follow it there. */
export function hearingsOf(input: ExplanationInput, offer: number): Hearing[] {
  const [, end] = stretchOf(input);
  const own = input.offers[offer]!;
  const first: Hearing = {
    reading: own.reading,
    span: own.span ?? [0, 0],
    sounding: findingsOf(input, offer, "chord.compatibility", "slice_notes"),
    nonchord: findingsOf(input, offer, "chord.ornamental_dissonance", "nonchord_tone"),
    bass: findingsOf(input, offer, "chord.bass_note", "bass"),
  };
  const later = (own.following ?? []).flatMap((segment, index) => {
    if (segment.span[0] >= end - 1e-6) return [];
    const of = (rule: string, kind: string) =>
      followingFindingsOf(input, offer, rule, kind).filter(
        (l) => l.source.kind === "finding" && l.source.following === index,
      );
    return [
      {
        reading: segment.reading,
        span: segment.span,
        sounding: of("chord.compatibility", "slice_notes"),
        nonchord: of("chord.ornamental_dissonance", "nonchord_tone"),
        bass: of("chord.bass_note", "bass"),
      },
    ];
  });
  return [first, ...later];
}

/** Reports whether a finding's slice falls within a stretch of time, where the input knows slice times. */
export function within(
  input: ExplanationInput,
  finding: RuleFinding,
  [start, end]: [number, number],
): boolean {
  const time = input.timeOf?.(finding.slice ?? -1);
  return time === undefined || (time >= start - 1e-6 && time < end - 1e-6);
}

function notesOf(
  input: ExplanationInput,
  found: Located[],
  stretch: [number, number],
): FoundNote[] {
  return distinctNotes(
    found
      .filter((l) => within(input, l.finding, stretch))
      .flatMap((l) => l.finding.found_notes ?? []),
  );
}

/**
 * Writes the section on what sounds over the stretch the readings share, and which notes form the chord.
 * A note of the pitch `asked` is left to the question about it, where the inspected chord hears it outside.
 */
export function chordSection(input: ExplanationInput, asked?: string): ExplanationSection | null {
  const stretch = stretchOf(input);
  const hearings = hearingsOf(input, input.inspected);
  if (hearings[0]!.sounding.length === 0) return null;
  const everyone = input.offers.flatMap((_, offer) =>
    hearingsOf(input, offer).flatMap((h) => h.sounding),
  );
  const heard = notesOf(input, everyone, stretch);
  const sentences: Sentence[] = soundingSummary(input, everyone, heard) ?? [
    ...soundingSentences(input, everyone, heard, stretch[0]),
  ];
  hearings.forEach((hearing, index) => {
    const span: [number, number] = [
      Math.max(hearing.span[0], stretch[0]),
      Math.min(hearing.span[1], stretch[1]),
    ];
    const notes = notesOf(input, hearing.sounding, span);
    const members = membersSentence(input, hearing, notes, index > 0 ? span[0] : undefined);
    if (members) sentences.push(members);
    sentences.push(...nonchordSentences(input, hearing, span, index === 0 ? asked : undefined));
  });
  sentences.push(...endingSentences(input, hearings.length > 1));
  return { title: "The chord", sentences };
}

/** Says what the melody holds and what sounds below it, beat by beat. */
function soundingSentences(
  input: ExplanationInput,
  from: Located[],
  notes: FoundNote[],
  start: number,
): Sentence[] {
  const melody = notes.filter((note) => note.melody);
  const below = notes.filter((note) => !note.melody);
  const held = melody
    .filter((note) => note.onset < start - 1e-6)
    .map((note) => noteWords(note.name));
  const struck = struckWords(
    input,
    melody.filter((note) => note.onset >= start - 1e-6),
  );
  const melodyWords = [
    held.length > 0 ? `holds ${listWords(held)}` : "",
    struck ? `has${struck.startsWith("in m.") ? ", " : " "}${struck}` : "",
  ].filter(Boolean);
  const cited = from.slice(0, 1);
  const sentences: Sentence[] = [];
  if (melody.length > 0)
    sentences.push(sentence(`The melody ${melodyWords.join(", then ")}.`, cited, melody));
  const beats = groupByBeat(input, below, start);
  if (beats.length > 0) {
    const lead = melody.length > 0 ? "Below it" : "The music sounds";
    sentences.push(sentence(`${lead}: ${beats.join("; ")}.`, cited, below));
  }
  return sentences;
}

/** Names notes with where each is struck, measure by measure: "B4 on beat 1 and D5 on beat 2; in m. 16, C5 on beat 1". */
function struckWords(input: ExplanationInput, notes: FoundNote[]): string {
  const byMeasure = new Map<string, string[]>();
  for (const note of notes) {
    const measure = input.beatOf(note.onset)?.measure ?? "";
    const words = `${noteWords(note.name)} ${beatsAtWords(input, [note.onset])}`;
    byMeasure.set(measure, [...(byMeasure.get(measure) ?? []), words]);
  }
  return [...byMeasure.entries()]
    .map(([measure, items]) =>
      needsMeasure(input, measure) ? `in m. ${measure}, ${listWords(items)}` : listWords(items),
    )
    .join("; ");
}

/** Writes the lower notes beat by beat: "A3–D4–B3–D4 on beat 2". Notes struck together are joined by spaces. */
function groupByBeat(input: ExplanationInput, notes: FoundNote[], start: number): string[] {
  const groups = new Map<string, Map<number, FoundNote[]>>();
  for (const note of notes) {
    const onset = Math.max(note.onset, start);
    const place = input.beatOf(onset);
    const beatKey = place ? `${place.measure}:${Math.floor(place.beat)}` : "";
    const group = groups.get(beatKey) ?? new Map<number, FoundNote[]>();
    group.set(onset, [...(group.get(onset) ?? []), note]);
    groups.set(beatKey, group);
  }
  let lastMeasure: string | undefined;
  return [...groups.entries()].map(([beatKey, byOnset]) => {
    const line = [...byOnset.values()].map((struck) =>
      struck.map((n) => noteWords(n.name)).join(" "),
    );
    const [measure = "", beat] = beatKey.split(":");
    const named = measure !== lastMeasure && needsMeasure(input, measure);
    lastMeasure = measure;
    return `${named ? `in m. ${measure}, ` : ""}${line.join("–")} on beat ${beat}`;
  });
}

/** Names the chord members that sound and the chord they form, and why its bass names its position. */
function membersSentence(
  input: ExplanationInput,
  hearing: Hearing,
  notes: FoundNote[],
  changesAt: number | undefined,
): Sentence | null {
  const members = MEMBERS.flatMap((member) => {
    const note = notes.find((n) => n.role === member);
    return note ? [noteWords(pitchName(note.name))] : [];
  });
  if (members.length === 0) return null;
  const bassNote = hearing.bass[0]?.finding.found_notes?.[0];
  const verb = members.length > 1 ? "form" : "forms";
  const bass = !bassNote
    ? ""
    : isBassOf(hearing.reading, bassNote.name)
      ? `, with ${noteWords(pitchName(bassNote.name))} in the bass`
      : `, with ${noteWords(bassOf(hearing.reading)!)} in the bass, as heard at the beat`;
  const unheard = MEMBERS.slice(0, (hearing.reading.quality ?? "").includes("7") ? 4 : 3).filter(
    (member) => !notes.some((n) => n.role === member),
  );
  const what = `${listWords(members)} ${verb} ${chordPhrase(hearing.reading)}${bass}${missingWords(hearing.reading, unheard)}`;
  const text =
    changesAt === undefined
      ? `${what}.`
      : `${capitalized(atWords(input, [changesAt]))} the chord changes: ${what} (${readingName(hearing.reading)}).`;
  return sentence(
    text,
    [...hearing.sounding.slice(0, 1), ...hearing.bass],
    notes.filter((note) => note.role !== "nonchord"),
  );
}

/** Says which members of a chord do not sound: "though the G itself does not sound", "though its seventh does not sound". */
function missingWords(reading: Reading, unheard: string[]): string {
  if (unheard.length === 0) return "";
  const named = unheard.map((member) =>
    member === "root" && reading.root ? `the ${noteWords(reading.root)} itself` : `its ${member}`,
  );
  return `, though ${listWords(named)} ${unheard.length > 1 ? "do" : "does"} not sound`;
}

/** Explains each note heard outside the chord, one figure to a sentence: how it moves and why it is heard so. */
function nonchordSentences(
  input: ExplanationInput,
  hearing: Hearing,
  span: [number, number],
  asked?: string,
): Sentence[] {
  const found = oneFindingEachNote(hearing.nonchord.filter((l) => within(input, l.finding, span)));
  const summed = manyNonchordSentences(input, found, asked);
  if (summed) return summed;
  const groups = new Map<string, Located[]>();
  for (const located of found) {
    const note = located.finding.found_notes?.find((n) => n.role === "nonchord");
    if (!note || pitchName(note.name) === asked) continue;
    const figure = noteFigure(located.finding);
    const key = `${pitchName(note.name)} ${figure.words} ${figure.argument.concessions.map((c) => c.name)}`;
    groups.set(key, [...(groups.get(key) ?? []), located]);
  }
  return [...groups.values()].map((group) => {
    const notes = distinctNotes(
      group.flatMap((l) => (l.finding.found_notes ?? []).filter((n) => n.role === "nonchord")),
    );
    const figure = noteFigure(group[0]!.finding);
    const pitch = noteWords(pitchName(notes[0]!.name));
    const subject = `The ${pitch} ${atWords(
      input,
      notes.map((n) => n.onset),
    )}`;
    const concessions = figure.argument.concessions
      .map((c) => conditionWords(c.name))
      .filter((words): words is string => words !== undefined);
    const although = concessions.length > 0 ? `, although it ${listWords(concessions)}` : "";
    const each = new Set(notes.map((n) => n.onset)).size > 1 ? "each time it" : "it";
    const text = `${subject} is heard outside the chord: ${each} ${figure.words}${although}.`;
    const made = sentence(text, group, [
      ...notes,
      ...group.flatMap((l) => (l.finding.found_notes ?? []).filter((n) => n.role !== "nonchord")),
    ]);
    return {
      ...because(input, made, "chord.ornamental_dissonance", figure.about),
      argument: figure.argument,
    };
  });
}

/** Says where other readings hear the chord end earlier or go on later than the inspected one. */
function endingSentences(input: ExplanationInput, changeSaid: boolean): Sentence[] {
  const ownEnd = input.offers[input.inspected]!.span?.[1] ?? 0;
  const [, end] = stretchOf(input);
  const byEnd = new Map<number, number[]>();
  input.offers.forEach((offer, index) => {
    if (index === input.inspected || !offer.span) return;
    if (Math.abs(offer.span[1] - ownEnd) < 1e-6) return;
    byEnd.set(offer.span[1], [...(byEnd.get(offer.span[1]) ?? []), index]);
  });
  return [...byEnd.entries()].flatMap(([time, offers]) => {
    const names = listWords(offers.map((offer) => readingName(input.offers[offer]!.reading)));
    if (time > ownEnd + 1e-6) {
      const own = findingsOf(input, offers[0]!, "chord.compatibility", "slice_notes").slice(0, 1);
      return [
        sentence(
          changeSaid
            ? `Heard as ${names}, the chord does not change there.`
            : `Heard as ${names}, the chord goes on past ${onsetsWords(input, [ownEnd])}.`,
          own,
        ),
      ];
    }
    if (time >= end - 1e-6) return [];
    const next = input.offers[offers[0]!]!.following?.[0];
    const bass = followingFindingsOf(input, offers[0]!, "chord.bass_note", "bass").filter(
      (l) => l.source.kind === "finding" && l.source.following === 0,
    );
    const bassNote = bass[0]?.finding.found_notes?.[0];
    if (!next) return [];
    const nexts = offers.map((offer) => input.offers[offer]!.following?.[0]?.reading);
    const nextNames = listWords(
      nexts.flatMap((reading) => (reading ? [readingName(reading)] : [])),
    );
    const over = bassNote ? ` over ${noteWords(pitchName(bassNote.name))}` : "";
    const root = next.reading.root ? `${noteWords(next.reading.root)} chord` : "chord";
    const article = /^[AEF]/.test(root) ? "an" : "a";
    return [
      sentence(
        `${capitalized(`heard as ${names}`)}, the chord ends at ${onsetsWords(input, [time])}, where ${article} ${root}${over} begins (${nextNames}).`,
        bass,
        bassNote ? [bassNote] : [],
      ),
    ];
  });
}
