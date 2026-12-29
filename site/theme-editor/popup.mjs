// What opens over the page at a place of it: the browser's popover, in its
// top layer, which a press elsewhere and Escape close, the focus back where
// it was.

import { make } from "./elements.mjs";

/** The room left at the window's edges, and between a popup and what it is
 * of. */
const EDGE = 12;
const GAP = 6;

/** A popup of `attributes` and `children` in `room`, closed. */
export function popup(room, attributes, ...children) {
  const element = make("div", { popover: "auto", ...attributes }, ...children);
  room.append(element);
  return element;
}

/** Opens `element` under `box`, a rectangle of the window, or above it where
 * there alone it fits; it goes with the page as that scrolls. */
export function openAt(element, box) {
  element.showPopover();
  const { width, height } = element.getBoundingClientRect();
  const { clientWidth, clientHeight } = document.documentElement;
  const [below, above] = [box.bottom + GAP, box.top - GAP - height];
  const last = clientHeight - EDGE - height;
  const top = below <= last ? below : above >= EDGE ? above : Math.max(EDGE, last);
  const left = Math.max(EDGE, Math.min(box.left, clientWidth - EDGE - width));
  element.style.setProperty("top", `${top + scrollY}px`);
  element.style.setProperty("left", `${left + scrollX}px`);
}

/** The keys that move through a popup's items, and where to, of the item `at`
 * and the `last` one. */
const MOVES = {
  ArrowDown: (at, last) => (at === last ? 0 : at + 1),
  ArrowUp: (at, last) => (at === 0 ? last : at - 1),
  Home: () => 0,
  End: (_, last) => last,
};

/** Moves the focus through `items`, a list of buttons, by the arrows, Home
 * and End, as `event` tells the key at the item that has it. */
export function moveThrough(items, event) {
  const move = MOVES[event.key];
  if (move) {
    event.preventDefault();
    items[move(items.indexOf(event.target), items.length - 1)].focus();
  }
}
