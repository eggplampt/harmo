import type { LabelRoom } from "./labelRoom";
import type { TimemapEntry } from "./verovio";

/** A note or rest of the score after which the music must leave room, in pixels, before the next mark. */
export interface RoomMark {
  noteId: string;
  width: number;
}

/**
 * The width of one character of a mark as the engraver draws it at the viewer's scale, in pixels,
 * and how far the engraver lets a mark reach under the mark after it.
 */
const CHARACTER_WIDTH = 10.8;
const OVERLAP_ALLOWED = 16;

const HARMONY_MARKS = /<harm [^>]*?(\/>|>[\s\S]*?<\/harm>)/g;

/** The steps in a quarter note to which times are rounded when they are compared. */
const TIME_STEPS = 4096;

/**
 * Pairs each room that labels need with the note or rest that begins at its time.
 * `times` gives harmo's time for each timemap entry. A room where nothing begins is left out.
 */
export function roomMarks(
  timemap: TimemapEntry[],
  times: number[],
  rooms: LabelRoom[],
): RoomMark[] {
  const idAt = new Map<number, string>();
  timemap.forEach((entry, index) => {
    const id = entry.on?.[0] ?? entry.restsOn?.[0];
    const key = Math.round(times[index]! * TIME_STEPS);
    if (id !== undefined && (!idAt.has(key) || entry.on?.[0])) idAt.set(key, id);
  });
  return rooms.flatMap((room) => {
    const noteId = idAt.get(Math.round(room.time * TIME_STEPS));
    return noteId === undefined ? [] : [{ noteId, width: room.width }];
  });
}

/** Removes the chord symbols and analysis labels from a score in MEI. */
export function withoutHarmonyMarks(mei: string): string {
  return mei.includes("<harm ") ? mei.replace(HARMONY_MARKS, "") : mei;
}

/**
 * Adds to a score in MEI a line of text under each marked note, as wide as the room asked for.
 * The engraver keeps such texts from running into each other, so it spaces the notes that carry them apart.
 * The viewer does not show the texts: its own labels take the room.
 */
export function withRoomMarks(mei: string, marks: RoomMark[]): string {
  const staff = lastStaff(mei);
  const insertions = marks
    .flatMap((mark) => {
      const note = mei.indexOf(`xml:id="${mark.noteId}"`);
      const measureEnd = note < 0 ? -1 : mei.indexOf("</measure>", note);
      return measureEnd < 0 ? [] : [{ at: measureEnd, text: markText(mark, staff) }];
    })
    .sort((a, b) => a.at - b.at);
  let result = "";
  let from = 0;
  for (const insertion of insertions) {
    result += mei.slice(from, insertion.at) + insertion.text;
    from = insertion.at;
  }
  return result + mei.slice(from);
}

function markText(mark: RoomMark, staff: string): string {
  const characters = Math.ceil((mark.width + OVERLAP_ALLOWED) / CHARACTER_WIDTH);
  const text = "0".repeat(Math.max(1, characters));
  return `<harm startid="#${mark.noteId}" staff="${staff}" place="below"><rend halign="left">${text}</rend></harm>`;
}

/** Returns the number of the lowest staff, under which the marks go. */
function lastStaff(mei: string): string {
  const numbers = [...mei.matchAll(/<staffDef\b[^>]*?\bn="(\d+)"/g)].map((match) =>
    Number(match[1]),
  );
  return String(Math.max(1, ...numbers));
}
