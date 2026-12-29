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
 * there alone it fits, within the window always; it goes with the page as that
 * scrolls. */
export function openAt(element, box) {
  element.showPopover();
  const { width, height } = element.getBoundingClientRect();
  const { clientWidth, clientHeight } = document.documentElement;
  const [below, above] = [box.bottom + GAP, box.top - GAP - height];
  const last = clientHeight - EDGE - height;
  const top = Math.max(EDGE, Math.min(below > last && above >= EDGE ? above : below, last));
  const left = Math.max(EDGE, Math.min(box.left, clientWidth - EDGE - width));
  element.style.setProperty("top", `${top + scrollY}px`);
  element.style.setProperty("left", `${left + scrollX}px`);
}

/** Gives the focus to `element` of a popup that opened, without the mark that
 * the keyboard's has, and the page still. */
export const settle = (element) => element.focus({ focusVisible: false, preventScroll: true });

/** Does `open` as `button` is clicked. A press on the button of what it opened
 * closes that, as `isOpen()` tells, before the click that would open it
 * again. */
export function opens(button, isOpen, open) {
  let closes = false;
  button.addEventListener("pointerdown", () => (closes = isOpen()));
  button.addEventListener("click", () => {
    if (!closes) {
      open();
    }
    closes = false;
  });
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
