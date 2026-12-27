// A theme being edited: its text, which the module of `themes.mjs` edits as
// the app does, what it comes to, and the theme that it was at first. It
// touches no page, which `fields.mjs` shows it in.

import { opaque } from "./preview.mjs";
import { ThemeError } from "./themes.mjs";

/** The names of the terminal's 8 colors, each of a bright one too. */
export const NAMES = ["black", "red", "green", "yellow", "blue", "magenta", "cyan", "white"];

/** The 16 colors of the palette, as a theme names them, in its order. */
export const PALETTE = [...NAMES, ...NAMES.map((name) => `bright-${name}`)];

/** The terminal's other colors that show, each what it colors and, where a
 * theme may leave it out, the color that takes its place. Those that a theme
 * may give and that Lokyr does not draw yet are not here: its text keeps
 * them. */
export const TERMINAL = [
  { name: "background", about: "Background" },
  { name: "foreground", about: "Text" },
  { name: "cursor", about: "Cursor", rule: "foreground" },
  { name: "selection", about: "Selection", rule: "field.selection" },
  { name: "selection-text", about: "Selected text", rule: "its own color" },
];

/** The interface's tokens in groups, each its title and its tokens, in the
 * order of the preview. */
export const GROUPS = [
  [
    "Tabs and status bar",
    [
      "tabs.bar.bg",
      "tabs.track.bg",
      "tabs.active.bg",
      "tabs.active.fg",
      "tabs.active.border",
      "tabs.active.shadow",
      "tabs.inactive.bg",
      "tabs.inactive.fg",
      "tabs.hover.bg",
      "tabs.seamless.line",
      "tabs.seamless.veil",
      "status-bar.bg",
    ],
  ],
  [
    "Panes",
    [
      "pane.gap",
      "pane.card.border",
      "pane.card.focus",
      "pane.card.outline",
      "pane.card.bg.inactive",
      "pane.divider",
      "pane.drop",
      "broadcast.ring",
      "terminal.bg",
      "terminal.fg",
    ],
  ],
  [
    "Commands",
    [
      "gutter.running",
      "gutter.succeeded",
      "gutter.failed",
      "blocks.divider",
      "blocks.selected.bg",
      "blocks.failed",
    ],
  ],
  [
    "Marks over the text",
    [
      "search.match",
      "search.match.current",
      "cursor.guide",
      "hints.label.bg",
      "hints.label.fg",
      "trigger.highlight",
      "trigger.mark",
      "annotation",
    ],
  ],
  [
    "Scroll bar",
    [
      "scrollbar",
      "scrollbar.hover",
      "scrollbar.track",
      "scrollbar.mark",
      "scrollbar.mark.current",
    ],
  ],
  ["Accent and texts", ["accent", "text", "text.secondary", "text.disabled", "text.success", "text.warning"]],
  ["Panels and boxes", ["panel.bg", "panel.border", "shadow", "separator", "group.bg", "group.separator"]],
  ["Text fields", ["field.bg", "field.border", "field.focus", "field.selection", "focus.ring"]],
  [
    "Buttons",
    [
      "button.bg",
      "button.hover.bg",
      "button.pressed.bg",
      "button.default.bg",
      "button.default.pressed.bg",
      "button.default.fg",
      "button.destructive.fg",
      "toggle.on.bg",
      "toggle.on.fg",
    ],
  ],
  [
    "Checkboxes and switches",
    [
      "check.off.bg",
      "check.off.pressed.bg",
      "check.on.bg",
      "check.on.pressed.bg",
      "check.mark",
      "switch.off.bg",
      "switch.on.bg",
      "switch.knob.bg",
      "switch.knob.shadow",
    ],
  ],
  [
    "Lists and segmented controls",
    [
      "list.selection.bg",
      "list.selection.fg",
      "list.selection.inactive.bg",
      "segments.bg",
      "segments.chosen.bg",
      "segments.chosen.fg",
      "segments.box.bg",
      "segments.box.border",
    ],
  ],
  ["Progress", ["progress.track", "progress.normal", "progress.error", "progress.paused"]],
  [
    "Callouts, tags and keys",
    [
      "callout.info.bg",
      "callout.info.fg",
      "callout.success.bg",
      "callout.success.fg",
      "callout.warning.bg",
      "callout.warning.fg",
      "callout.error.bg",
      "callout.error.fg",
      "keycap.bg",
      "keycap.fg",
    ],
  ],
  ["Tooltips", ["tooltip.bg", "tooltip.fg", "tooltip.border"]],
];

/** The colors that a theme always gives. */
const NEEDED = ["background", "foreground", ...PALETTE];

/** The colors that the app draws opaque, whatever opacity a theme gives
 * them. */
const OPAQUE = [...NEEDED, "cursor"];

/** Every color that the page edits. */
export const COLORS = [
  ...TERMINAL.map(({ name }) => name),
  ...PALETTE,
  ...GROUPS.flatMap(([, tokens]) => tokens),
];

/** What `theme` gives of the color `name`, as it writes it, or `null` of a
 * color left to its rule. */
function given({ terminal, values }, name) {
  if (PALETTE.includes(name)) {
    return terminal.palette[PALETTE.indexOf(name)];
  }
  return (TERMINAL.some((each) => each.name === name) ? terminal[name] : values[name]) ?? null;
}

/** A theme being edited, of `themes`, the module's: of `text` at first, and of
 * `now` where it was edited before; `bases` the texts of the themes that it
 * extends, as the module takes them. */
export class Edited {
  #themes;
  #bases;
  #first;

  constructor(themes, text, bases = {}, now = text) {
    this.#themes = themes;
    this.#bases = bases;
    this.#take(text);
    this.#first = { text: this.text, theme: this.theme };
    if (now !== text) {
      this.#take(now);
    }
  }

  /** Takes `text`, or throws of one that is no theme, and stays as it is. */
  #take(text) {
    /** What the text comes to, as `Themes.resolve` tells it. */
    this.theme = this.#themes.resolve(text, this.#bases);
    this.text = text;
  }

  /** The value of the color `name` as the theme writes it, or `null`. */
  value(name) {
    return given(this.theme, name);
  }

  /** The color `name` as it comes out, `#rrggbb` or `#rrggbbaa`. */
  color(name) {
    const { terminal, tokens } = this.theme;
    const rule = name === "selection" ? tokens["field.selection"] : terminal.foreground;
    const color = tokens[name] ?? given(this.theme, name) ?? rule;
    return OPAQUE.includes(name) ? opaque(color) : color;
  }

  /** Sets the color `name` to `typed`, a color or, of a token, an expression;
   * of nothing typed, leaves it to its rule. A color's `#` may be left out.
   * Throws a `ThemeError` of what cannot be, and changes nothing. */
  set(name, typed) {
    const value = typed.trim();
    if (value) {
      const color = /^([0-9a-f]{6}|[0-9a-f]{8})$/i.test(value) ? `#${value}` : value;
      this.#take(this.#themes.set(this.text, name, color, this.#bases));
    } else if (NEEDED.includes(name)) {
      throw new ThemeError({ message: "A theme always gives this color." });
    } else {
      this.#take(this.#themes.unset(this.text, name, this.#bases));
    }
  }

  /** Sets the color `name` to the one that a color input gives, `#rrggbb`, of
   * the opacity that it has, which such an input tells nothing of; a clear
   * one becomes opaque, as it would not show otherwise. */
  pick(name, color) {
    const opacity = this.color(name).slice(7);
    this.set(name, color + (opacity === "00" ? "" : opacity));
  }

  /** Whether the color `name`, or the `name` or the `variant` of the theme,
   * is not as it was at first. */
  changed(name) {
    const first = this.#first.theme;
    return name === "name" || name === "variant"
      ? this.theme[name] !== first[name]
      : this.value(name) !== given(first, name);
  }

  /** Whether anything is not as it was at first. */
  get isChanged() {
    return ["name", "variant", ...COLORS].some((name) => this.changed(name));
  }

  /** Puts the color `name`, or the theme's `name`, back as it was at first. */
  reset(name) {
    if (name === "name") {
      this.rename(this.#first.theme.name);
    } else {
      this.set(name, given(this.#first.theme, name) ?? "");
    }
  }

  /** Puts everything back as it was at first. */
  resetAll() {
    this.#take(this.#first.text);
  }

  /** Names the theme `name`. */
  rename(name) {
    this.#take(this.#themes.name(this.text, name.trim()));
  }

  /** Makes it a theme of the appearance `variant`, `light` or `dark`. */
  vary(variant) {
    this.#take(this.#themes.variant(this.text, variant));
  }
}
