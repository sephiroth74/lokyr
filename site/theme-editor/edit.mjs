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

/** What each color is, by its name: a token as the module's `tokens` tell it,
 * the terminal's as the page names them. */
export function abouts(tokens) {
  return new Map([
    ...TERMINAL.map(({ name, about }) => [name, `The terminal's ${about.toLowerCase()}`]),
    ...PALETTE.map((name) => [name, `The terminal's ${name.replace("-", " ")}`]),
    ...tokens.map(({ name, about }) => [name, about]),
  ]);
}

/** The colors that a theme always gives. */
const NEEDED = ["background", "foreground", ...PALETTE];

/** The colors that the app draws opaque, whatever opacity a theme gives
 * them. */
const OPAQUE = [...NEEDED, "cursor"];

/** The opacity that ends an expression, whose rest is the color it is of. */
const FADED = /^(.*?)\s*\/\s*([\d.]+)%\s*$/s;

/** `percent` as the last two digits of a `#rrggbbaa`, none of a whole one. */
const inHex = (percent) =>
  percent === 100
    ? ""
    : Math.round((percent * 255) / 100)
        .toString(16)
        .padStart(2, "0");

/** Every color that the page edits. */
export const COLORS = [
  ...TERMINAL.map(({ name }) => name),
  ...PALETTE,
  ...GROUPS.flatMap(([, tokens]) => tokens),
];

/** The names of an `expression`, those of its functions and of their arguments
 * too. */
const namesIn = (expression) => expression.match(/(?<![#\w])[a-z][a-z0-9.-]*/g) ?? [];

/** What `theme` gives of the color `name`, as it writes it, or `null` of a
 * color left to its rule. */
function given({ terminal, values }, name) {
  if (PALETTE.includes(name)) {
    return terminal.palette[PALETTE.indexOf(name)];
  }
  return (TERMINAL.some((each) => each.name === name) ? terminal[name] : values[name]) ?? null;
}

/** The names of the themes that `text` extends, one after the other, of
 * `bases`, their texts by their names. */
export function extended(themes, text, bases) {
  const names = [];
  let name = themes.extended(text);
  while (name !== null) {
    names.push(name);
    name = Object.hasOwn(bases, name) ? themes.extended(bases[name]) : null;
  }
  return names;
}

/** Whether `one` and `other` name one file, on a Mac's disk. */
export const isSameFile = (one, other) => one.toLowerCase() === other.toLowerCase();

/** Throws where `file`, a theme's, has the name of one of those that it
 * extends, `names`: Lokyr knows a theme by its file's name. */
export function refuseItself(file, names) {
  const same = names.find((name) => isSameFile(name, file));
  if (same !== undefined) {
    throw new ThemeError({
      message: `a theme's file can't have the name of one that it extends, \`${same}\``,
    });
  }
}

/** A theme being edited, of `themes`, the module's: of `text` at first, and of
 * `now` where it was edited before; `bases` the texts of the themes that it
 * extends, as the module takes them, and `file` its file's name at first,
 * without its extension, or none where it is the theme's name. */
export class Edited {
  #themes;
  #bases;
  #first;
  #rules;

  constructor(themes, text, { bases = {}, now = text, file } = {}) {
    this.#themes = themes;
    this.#bases = bases;
    this.#rules = new Map(themes.tokens().map((token) => [token.name, token]));
    this.#take(text);
    this.#first = { text: this.text, theme: this.theme, file: file ?? this.theme.name };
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

  /** The color `name` as it comes out, `#rrggbb` or `#rrggbbaa`; the one that
   * an expression names `transparent` too. */
  color(name) {
    if (name === "transparent") {
      return "#00000000";
    }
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

  /** Whether the color `name` is a token of the interface, which an
   * expression can give, and not one of the terminal's colors. */
  isToken(name) {
    return Object.hasOwn(this.theme.tokens, name);
  }

  /** Whether the color `name` may be translucent. */
  fades(name) {
    return !OPAQUE.includes(name);
  }

  /** The expression that the token `name` has, of the theme or of its rule. */
  expression(name) {
    return this.value(name) ?? this.#rules.get(name)[this.theme.dark ? "dark" : "light"];
  }

  /** The opacity of the color `name`, from 0 to 100. */
  opacity(name) {
    const written = this.isToken(name) && FADED.exec(this.expression(name));
    const alpha = parseInt(this.color(name).slice(7) || "ff", 16);
    return written ? Number(written[2]) : Math.round(alpha / 2.55);
  }

  /** Sets the color `name` to the theme's color `other`: a token by its name,
   * so that it follows it, and one of the terminal's as `other` is now; of
   * the opacity that it has, as `pick` does. */
  take(name, other) {
    if (!this.isToken(name)) {
      this.pick(name, opaque(this.color(other)));
      return;
    }
    const opacity = this.opacity(name);
    this.set(name, opacity % 100 ? `${other} / ${opacity}%` : other);
  }

  /** Sets the opacity of the color `name` to `percent`, from 0 to 100, and
   * leaves the color, or the expression that it is of. */
  fade(name, percent) {
    const written = this.isToken(name) ? this.expression(name) : this.color(name);
    let base = written;
    for (let found; (found = FADED.exec(base)); ) {
      base = found[1];
    }
    if (base === "transparent" || base.startsWith("#")) {
      this.set(name, (base === "transparent" ? "#000000" : opaque(base)) + inHex(percent));
      return;
    }
    this.set(name, percent === 100 ? base : `${base} / ${percent}%`);
    if (percent === 100 && this.opacity(name) < 100) {
      // The color that it is of is translucent itself.
      this.set(name, `${base} / 100%`);
    }
  }

  /** The color that the token `name` would have of `value`, or `null` of one
   * that cannot be. */
  tried(name, value) {
    try {
      const text = this.#themes.set(this.text, name, value, this.#bases);
      return this.#themes.resolve(text, this.#bases).tokens[name];
    } catch (error) {
      if (error instanceof ThemeError) {
        return null;
      }
      throw error;
    }
  }

  /** The colors that the token `name` cannot name: itself, and those that take
   * their color from it. */
  followers(name) {
    const known = new Map([[name, true]]);
    const follows = (each) => {
      if (!known.has(each)) {
        known.set(each, false);
        known.set(each, this.#names(each).some(follows));
      }
      return known.get(each);
    };
    return new Set([...Object.keys(this.theme.tokens), "selection"].filter(follows));
  }

  /** The names that the color `name` takes its own from. */
  #names(name) {
    if (name === "selection") {
      return this.theme.terminal.selection ? [] : ["field.selection"];
    }
    return this.isToken(name) ? namesIn(this.expression(name)) : [];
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

  /** The name that its file takes, without its extension: the one that it had,
   * or the theme's own once it is another. */
  get file() {
    const { theme, file } = this.#first;
    return this.theme.name === theme.name ? file : this.theme.name;
  }

  /** Names the theme `name`, and its file with it. */
  rename(name) {
    const named = name.trim();
    if (named !== this.#first.theme.name) {
      refuseItself(named, extended(this.#themes, this.text, this.#bases));
    }
    this.#take(this.#themes.name(this.text, named));
  }

  /** Makes it a theme of the appearance `variant`, `light` or `dark`. */
  vary(variant) {
    this.#take(this.#themes.variant(this.text, variant));
  }
}
