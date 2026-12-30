import type { KeyboardEvent } from "react";

/** Keys that other layouts use for letters: plain and with Shift. */
const symbols: Record<string, string> = {
  Digit1: "1!",
  Digit2: "2@",
  Digit3: "3#",
  Digit4: "4$",
  Digit5: "5%",
  Digit6: "6^",
  Digit7: "7&",
  Digit8: "8*",
  Digit9: "9(",
  Digit0: "0)",
  Minus: "-_",
  Equal: "=+",
  BracketLeft: "[{",
  BracketRight: "]}",
  Semicolon: ";:",
  Quote: "'\"",
  Comma: ",<",
  Period: ".>",
  Slash: "/?",
  Backslash: "\\|",
  Backquote: "`~",
};

/** What the key types on an English keyboard, whatever layout is active. */
function latinFor(event: KeyboardEvent): string | undefined {
  if (event.ctrlKey || event.altKey || event.metaKey) return undefined;
  const letter = /^Key([A-Z])$/.exec(event.code)?.[1];
  if (letter) {
    return event.shiftKey === event.getModifierState("CapsLock") ? letter.toLowerCase() : letter;
  }
  return symbols[event.code]?.[event.shiftKey ? 1 : 0];
}

/** Types as on an English keyboard, for people who have no such layout. */
export function typeLatin(event: KeyboardEvent) {
  const text = latinFor(event);
  if (!text) return;
  event.preventDefault();
  // Deprecated, but the only way that keeps undo and the length limit.
  document.execCommand("insertText", false, text);
}
