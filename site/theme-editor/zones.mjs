// The parts of the preview and the colors that each shows: a click on one
// goes to its color's field, or asks which of its colors in a list beside
// the pointer; and the parts that show the color of the field that has the
// keyboard are framed.

import { PALETTE } from "./edit.mjs";
import { make } from "./elements.mjs";
import { moveThrough, openAt, popup } from "./popup.mjs";

/** The parts of the preview, each the classes that its elements have in
 * `page.html` and its colors, the one that stands out first. An element is of
 * the first part whose classes it has, and one of none of the part around
 * it. */
export const PARTS = [
  ["p-tab active", "tabs.active.bg", "tabs.active.fg", "tabs.active.border", "tabs.active.shadow"],
  ["p-tab hover", "tabs.hover.bg", "tabs.inactive.fg"],
  ["p-tab veiled", "tabs.seamless.veil", "tabs.inactive.fg"],
  ["p-tab", "tabs.inactive.bg", "tabs.inactive.fg", "tabs.hover.bg"],
  ["p-track", "tabs.track.bg"],
  ["p-tabs", "tabs.bar.bg", "tabs.seamless.line"],
  ["p-status", "status-bar.bg", "text.secondary"],
  ["p-window", "pane.gap"],

  ["p-pane focused", "pane.card.focus", "pane.card.outline", "background"],
  [
    "p-pane broadcast",
    "broadcast.ring",
    "pane.card.bg.inactive",
    "pane.card.border",
    "pane.card.outline",
  ],
  ["p-pane", "pane.card.bg.inactive", "pane.card.border", "pane.card.outline"],
  ["p-half lit", "pane.drop", "terminal.fg"],
  ["p-half divided", "terminal.fg", "pane.card.bg.inactive", "pane.divider"],
  ["p-half", "terminal.fg", "pane.card.bg.inactive"],

  ["p-bar running", "gutter.running"],
  ["p-bar succeeded", "gutter.succeeded"],
  ["p-bar failed", "gutter.failed"],
  ["p-bar marked", "trigger.mark"],
  ["p-hint", "hints.label.bg", "hints.label.fg"],
  ["cursor", "cursor"],
  ["selection", "selection", "selection-text"],
  ["match current", "search.match.current"],
  ["match", "search.match"],
  ["trigger", "trigger.highlight"],
  ["note", "annotation"],
  ...PALETTE.flatMap((name, at) => [
    [`c${at}`, name],
    [`b${at}`, name],
  ]),
  ["p-row guide", "cursor.guide", "foreground", "background"],
  ["p-block selected", "blocks.selected.bg", "foreground", "background", "blocks.divider"],
  ["p-block failed", "blocks.failed", "foreground", "background", "blocks.divider"],
  ["p-block", "background", "foreground", "blocks.divider"],
  ["p-terminal", "background", "foreground"],

  ["thumb hover", "scrollbar.hover"],
  ["thumb", "scrollbar", "scrollbar.hover"],
  ["mark current", "scrollbar.mark.current"],
  ["mark", "scrollbar.mark"],
  ["p-scroll", "scrollbar.track"],

  ["p-tool on", "toggle.on.bg", "toggle.on.fg"],
  ["p-tool", "text", "button.hover.bg", "button.pressed.bg"],
  ["p-text", "text"],
  ["p-count", "text.secondary"],
  ["p-query", "field.bg", "field.border"],
  ["p-find", "panel.bg", "panel.border", "shadow"],

  ["p-over", "terminal.bg"],
  ["p-title", "text"],
  ["p-separator", "separator"],
  ["p-picked", "field.selection", "text"],
  ["p-field focused", "field.focus", "field.bg", "focus.ring", "text"],
  ["p-ring", "focus.ring"],
  ["p-field", "field.bg", "field.border", "text.secondary"],
  ["p-button on", "toggle.on.bg", "toggle.on.fg"],
  [
    "p-button default",
    "button.default.bg",
    "button.default.fg",
    "button.default.pressed.bg",
  ],
  ["p-button destructive", "button.destructive.fg", "button.bg"],
  ["p-button", "button.bg", "text", "button.hover.bg", "button.pressed.bg"],
  ["p-link", "accent"],
  ["p-check on", "check.on.bg", "check.mark", "check.on.pressed.bg", "text"],
  ["p-check", "check.off.bg", "check.off.pressed.bg", "text"],
  ["p-switch on", "switch.on.bg", "switch.knob.bg", "switch.knob.shadow"],
  ["p-switch", "switch.off.bg", "switch.knob.bg", "switch.knob.shadow"],
  ["p-group", "group.bg", "group.separator", "text"],
  ["chosen", "segments.chosen.bg", "segments.chosen.fg"],
  ["p-segments", "segments.bg", "text", "separator"],
  ["p-list selected", "list.selection.bg", "list.selection.fg"],
  ["p-list inactive", "list.selection.inactive.bg", "text"],
  ["p-box", "segments.box.bg", "segments.box.border", "text"],
  ["p-fill normal", "progress.normal", "progress.track"],
  ["p-fill paused", "progress.paused", "progress.track"],
  ["p-fill error", "progress.error", "progress.track"],
  ["p-progress", "text.secondary"],
  ["p-callout", "callout.warning.bg", "callout.warning.fg", "text"],
  ["p-keys", "keycap.bg", "keycap.fg"],
  ["p-tag info", "callout.info.bg", "callout.info.fg"],
  ["p-tag success", "callout.success.bg", "callout.success.fg"],
  ["p-tag warning", "callout.warning.bg", "callout.warning.fg"],
  ["p-tag error", "callout.error.bg", "callout.error.fg"],
  ["p-tooltip", "tooltip.bg", "tooltip.fg", "tooltip.border"],
  ["secondary", "text.secondary"],
  ["disabled", "text.disabled"],
  ["success", "text.success"],
  ["warning", "text.warning"],
  ["p-panel", "panel.bg", "panel.border", "shadow"],
].map(([classes, ...colors]) => ({ classes: classes.split(" "), colors }));

/** The part that `element` is of itself, or `undefined`. */
const partOf = (element) =>
  PARTS.find(({ classes }) => classes.every((name) => element.classList.contains(name)));

/** The nearest element of a part from `element` up to `preview`, and the
 * part's colors, or `null` of none. */
export function zoneAt(element, preview) {
  for (let each = element; each && each !== preview; each = each.parentElement) {
    const part = partOf(each);
    if (part) {
      return { element: each, colors: part.colors };
    }
  }
  return null;
}

/** The elements of `preview` that show the color `name`: those where it
 * stands out, or every one that has it of none; the outermost of them. */
export function elementsOf(name, preview) {
  const zones = [...preview.querySelectorAll("*")]
    .map((element) => ({ element, colors: partOf(element)?.colors ?? [] }))
    .filter(({ colors }) => colors.includes(name));
  const first = zones.filter(({ colors }) => colors[0] === name);
  const found = (first.length ? first : zones).map(({ element }) => element);
  return found.filter((one) => !found.some((other) => other !== one && other.contains(one)));
}

/** How far a frame stands from what it frames. */
const APART = 2;

export class Zones {
  #preview;
  #on;
  /** The frame under the pointer, and those of the color `#lit`. */
  #over = make("i", { class: "z-frame over", "aria-hidden": "true" });
  #frames = [];
  #lit = null;
  #list;

  /** The zones of the `preview`, an element of the page; the list of a zone's
   * colors opens in `room`. `on` tells what a color is, `about(name)`, its
   * `color(name)` now, and hears of the one chosen, `choose(name)`. */
  constructor({ preview, room, on }) {
    this.#preview = preview;
    this.#on = on;
    this.#over.hidden = true;
    preview.append(this.#over);
    this.#list = popup(room, { class: "z-list", role: "menu", "aria-label": "Colors of this part" });
    this.#list.addEventListener("keydown", (event) => moveThrough([...this.#list.children], event));
    preview.addEventListener("pointermove", (event) => {
      // A finger's press shows what it chose once it is up.
      if (event.pointerType !== "touch") {
        this.#point(zoneAt(event.target, preview));
      }
    });
    preview.addEventListener("pointerleave", () => this.#point(null));
    preview.addEventListener("click", (event) => {
      const zone = zoneAt(event.target, preview);
      if (zone?.colors.length === 1) {
        on.choose(zone.colors[0]);
      } else if (zone) {
        this.#ask(zone, event);
      }
    });
    // The parts move as the window's width changes.
    new ResizeObserver(() => this.#frame()).observe(preview);
  }

  /** Frames the parts that show the color `name`, or none of `null`. */
  light(name) {
    this.#lit = name;
    this.#frame();
    this.#reveal();
  }

  /** Frames `zone`, which the pointer is over, or none of `null`. */
  #point(zone) {
    this.#over.hidden = !zone;
    this.#preview.style.setProperty("cursor", zone ? "pointer" : "");
    if (zone) {
      this.#place(this.#over, zone.element);
    }
  }

  #frame() {
    for (const frame of this.#frames) {
      frame.remove();
    }
    const lit = this.#lit === null ? [] : elementsOf(this.#lit, this.#preview);
    this.#frames = lit.map((element) => {
      const frame = make("i", { class: "z-frame", "aria-hidden": "true" });
      this.#place(frame, element);
      this.#preview.append(frame);
      return frame;
    });
  }

  /** Puts `frame` round `element`, in the preview's own coordinates, which
   * scrolls where the window is short. */
  #place(frame, element) {
    const [box, room] = [element, this.#preview].map((each) => each.getBoundingClientRect());
    const { scrollTop, scrollLeft } = this.#preview;
    const radius = getComputedStyle(element).borderTopLeftRadius;
    for (const [property, value] of [
      ["top", box.top - room.top + scrollTop - APART],
      ["left", box.left - room.left + scrollLeft - APART],
      ["width", box.width + 2 * APART],
      ["height", box.height + 2 * APART],
    ]) {
      frame.style.setProperty(property, `${value}px`);
    }
    frame.style.setProperty("border-radius", `calc(${radius} + ${APART}px)`);
  }

  /** Scrolls the preview, not the page, to the first of its lit parts where
   * none is in sight. */
  #reveal() {
    const room = this.#preview.getBoundingClientRect();
    const boxes = this.#frames.map((frame) => frame.getBoundingClientRect());
    if (boxes.length && !boxes.some(({ top, bottom }) => bottom > room.top && top < room.bottom)) {
      this.#preview.scrollTop += boxes[0].top - room.top - room.height / 3;
    }
  }

  /** Asks which of the colors of `zone` to go to, beside the pointer. */
  #ask({ colors }, { clientX: x, clientY: y }) {
    this.#list.replaceChildren(
      ...colors.map((name) => {
        const swatch = make("i", { class: "swatch" });
        swatch.style.setProperty("--color", this.#on.color(name));
        const about = make("span", {}, this.#on.about(name), make("code", {}, name));
        const item = make("button", { type: "button", role: "menuitem" }, swatch, about);
        item.addEventListener("click", () => {
          this.#list.hidePopover();
          this.#on.choose(name);
        });
        return item;
      }),
    );
    openAt(this.#list, { left: x, top: y, bottom: y });
    this.#list.children[0].focus({ focusVisible: false });
  }
}
