import { el } from "../dom/element";
import { type KeyHelpGroup, type KeyHelpLine, keyHelp } from "../keys/keyHelp";

/** The list of keys, which opens over the viewer. */
export interface KeysHelp {
  element: HTMLDialogElement;
  /** The button in the top bar that opens the list. */
  button: HTMLElement;
  isOpen(): boolean;
  toggle(): void;
}

export function keysHelpView(hasPlayhead: boolean): KeysHelp {
  const close = el("button", "keys-help-close", "Close", { type: "submit" });
  const element = el("dialog", "keys-help", [
    el("h2", "", "Keys"),
    ...keyHelp(hasPlayhead).flatMap(groupView),
    hasPlayhead
      ? el("p", "keys-help-note", "A capital letter is its key pressed with Shift.")
      : null,
    el("form", "", [close], { method: "dialog" }),
  ]);
  element.setAttribute("aria-label", "Keys");
  const button = el("button", "keys-button", ["Keys ", el("kbd", "", "?")], {
    type: "button",
    title: "Show the keys that move the playhead and open the inspector",
    "aria-haspopup": "dialog",
  });
  const toggle = () => (element.open ? element.close() : element.showModal());
  button.addEventListener("click", toggle);
  return { element, button, isOpen: () => element.open, toggle };
}

function groupView(group: KeyHelpGroup): HTMLElement[] {
  return [el("h3", "", group.title), el("dl", "", group.lines.flatMap(lineView))];
}

function lineView(line: KeyHelpLine): HTMLElement[] {
  const keys = line.keys.map((key) => el("kbd", "", key));
  return [el("dt", "", keys), el("dd", "", line.does)];
}
