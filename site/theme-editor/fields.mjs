// The fields of a theme being edited: its name, its appearance, and a row of
// each color, of what it colors, a swatch that opens the browser's color
// input, the value as the theme writes it, and the button that puts it back
// where it is not the one that it was at first. A theme's texts go into the
// page as text alone.

import { COLORS, GROUPS, NAMES, TERMINAL } from "./edit.mjs";
import { ThemeError } from "./themes.mjs";

/** How long typing pauses before a value that cannot be tells why, so that
 * one half typed is left alone. */
const PAUSE = 900;

/** `text` of a capital first letter. */
const titled = (text) => text[0].toUpperCase() + text.slice(1);

/** An element of `tag`, of its `attributes` and its `children`, elements and
 * texts. */
function make(tag, attributes = {}, ...children) {
  const element = document.createElement(tag);
  for (const [name, value] of Object.entries(attributes)) {
    element.setAttribute(name, value);
  }
  element.append(...children);
  return element;
}

/** `text` in its parts, those between backticks as code. */
function worded(text) {
  return text
    .split("`")
    .map((part, at) => (at % 2 ? make("code", {}, part) : part))
    .filter((part) => part !== "");
}

/** The sign of what puts a value back, an arrow that turns. */
function arrow() {
  const [icon, path] = ["svg", "path"].map((tag) =>
    document.createElementNS("http://www.w3.org/2000/svg", tag),
  );
  icon.setAttribute("viewBox", "0 0 16 16");
  icon.setAttribute("aria-hidden", "true");
  path.setAttribute("d", "M4 5.6a5 5 0 1 1-.9 3.6M3.4 2.6v3.4h3.4");
  icon.append(path);
  return icon;
}

/** A text field of a value of the theme, which takes it as it is typed. One
 * that cannot be stays in the field, told under it, and the theme as it was. */
class Field {
  #on;
  #room;
  #timer;
  #typing = false;
  /** Why what the field holds cannot be, or `null` where it is the theme's. */
  #refused = null;
  #told = null;

  /** The field of `id`, named `label`, in whose `room`, an element, it tells
   * what cannot be; `on` what it does: `read()` its value, `set(text)` and
   * `reset()` it, tell whether it is `changed()`, and hear that it was
   * `edited()`. */
  constructor({ id, label, room, on }) {
    this.#on = on;
    this.#room = room;
    this.input = make("input", {
      id,
      type: "text",
      autocomplete: "off",
      autocapitalize: "off",
      autocorrect: "off",
      spellcheck: "false",
    });
    this.reset = make(
      "button",
      { type: "button", class: "f-reset", title: "Reset", "aria-label": `Reset ${label}` },
      arrow(),
    );
    this.box = make("span", { class: "f-box" }, this.input, this.reset);
    this.input.addEventListener("input", () => this.take(() => on.set(this.input.value), false));
    this.input.addEventListener("change", () => this.take(() => on.set(this.input.value)));
    this.input.addEventListener("keydown", (event) => {
      if (event.key === "Escape" && this.#refused !== null) {
        this.renew();
      }
    });
    this.reset.addEventListener("click", (event) => {
      this.take(() => on.reset());
      // The button hides, and the focus of a press from the keyboard with it.
      if (event.detail === 0) {
        this.input.focus();
      }
    });
  }

  /** Does `edit`, and tells what cannot be: at once where it is `done`, once
   * typing pauses where it is not. */
  take(edit, done = true) {
    clearTimeout(this.#timer);
    this.#typing = !done;
    try {
      edit();
      this.#refused = null;
      this.#tell(null);
      this.#on.edited();
    } catch (error) {
      if (!(error instanceof ThemeError)) {
        throw error;
      }
      this.#refused = error.message;
      if (done || this.#told) {
        this.#tell(error.message);
      } else {
        this.#timer = setTimeout(() => this.#tell(error.message), PAUSE);
      }
      this.show();
    } finally {
      this.#typing = false;
    }
  }

  /** Shows the theme's value, but where one is being typed or cannot be. */
  show() {
    if (this.#refused === null && !this.#typing) {
      this.input.value = this.#on.read();
    }
    this.reset.hidden = this.#refused === null && !this.#on.changed();
  }

  /** Shows the theme's value in place of one that cannot be. */
  renew() {
    clearTimeout(this.#timer);
    this.#refused = null;
    this.#tell(null);
    this.show();
  }

  /** Tells `problem` in the field's room, or no more of `null`. */
  #tell(problem) {
    this.#told?.remove();
    this.#told = null;
    this.input.removeAttribute("aria-invalid");
    this.input.removeAttribute("aria-describedby");
    if (problem !== null) {
      const id = `${this.input.id}-problem`;
      this.#told = make("p", { id, class: "f-problem", role: "alert" }, ...worded(titled(problem)));
      this.#room.append(this.#told);
      this.input.setAttribute("aria-invalid", "true");
      this.input.setAttribute("aria-describedby", id);
    }
  }
}

/** The field of a color beside its swatch, over which lies the browser's
 * color input. */
class Color {
  #name;
  #edited;
  #picker;
  #swatch;

  /** The color `name`, `label` for a reader of the screen, in `room`;
   * `edited` gives the theme, and `on` hears that it was edited. */
  constructor({ name, label, room, edited, on }) {
    this.#name = name;
    this.#edited = edited;
    this.field = new Field({
      id: `color-${name.replaceAll(".", "-")}`,
      label,
      room,
      on: {
        read: () => edited().value(name) ?? "",
        set: (text) => edited().set(name, text),
        reset: () => edited().reset(name),
        changed: () => edited().changed(name),
        edited: on,
      },
    });
    this.#picker = make("input", { type: "color", "aria-label": `Pick ${label}` });
    this.#picker.addEventListener("input", () =>
      this.field.take(() => edited().pick(name, this.#picker.value)),
    );
    this.#swatch = make("span", { class: "f-swatch" }, this.#picker);
    this.parts = [this.#swatch, this.field.box];
  }

  /** Shows the color, and `rule`, the one that it takes of no value. */
  show(rule) {
    const color = this.#edited().color(this.#name);
    this.#swatch.style.setProperty("--color", color);
    this.#picker.value = color.slice(0, 7);
    this.field.input.placeholder = rule ?? "";
    this.field.show();
  }
}

/** The fields of the theme being edited, in the page's rooms. */
export class Fields {
  #edited;
  #colors = new Map();
  #rules;
  #groups = [];
  #name;
  #variants;
  #on;

  /** Fields in `rooms`, elements of the page: the `name`'s, the two
   * `variants`' radio buttons, the `terminal`'s colors', the `palette`'s and
   * the interface's `groups`'; `tokens` as the module tells them, and `on`
   * hears of each edit. */
  constructor({ rooms, tokens, on }) {
    this.#on = on;
    this.#rules = new Map(tokens.map((token) => [token.name, token]));
    this.#name = new Field({
      id: "theme-name",
      label: "the name",
      room: rooms.name,
      on: {
        read: () => this.#edited.theme.name,
        set: (text) => this.#edited.rename(text),
        reset: () => this.#edited.reset("name"),
        changed: () => this.#edited.changed("name"),
        edited: () => this.#shown(),
      },
    });
    rooms.name.append(make("label", { for: "theme-name" }, "Name"), this.#name.box);
    this.#variants = rooms.variants;
    for (const radio of rooms.variants) {
      radio.addEventListener("change", () => {
        this.#edited.vary(radio.value);
        this.#shown();
      });
    }
    rooms.terminal.append(...TERMINAL.map(({ name, about }) => this.#row(name, about)));
    rooms.palette.append(...NAMES.flatMap((name) => this.#pair(name)));
    rooms.groups.append(...GROUPS.map(([title, names]) => this.#group(title, names)));
  }

  /** Shows `edited`, a theme being edited, in place of the one before. */
  edit(edited) {
    this.#edited = edited;
    for (const field of [this.#name, ...[...this.#colors.values()].map(({ field }) => field)]) {
      field.renew();
    }
    this.#shown();
  }

  /** Shows the theme as an edit left it, and tells it. */
  #shown() {
    const { theme } = this.#edited;
    this.#name.show();
    for (const radio of this.#variants) {
      radio.checked = radio.value === theme.variant;
    }
    const rules = new Map(TERMINAL.map(({ name, rule }) => [name, rule]));
    for (const name of COLORS) {
      const rule = this.#rules.get(name)?.[theme.dark ? "dark" : "light"];
      this.#colors.get(name).show(rules.get(name) ?? rule);
    }
    for (const { count, names } of this.#groups) {
      const changed = names.filter((name) => this.#edited.changed(name)).length;
      count.textContent = changed ? `${changed} changed` : "";
    }
    this.#on(this.#edited);
  }

  /** The field and the swatch of the color `name`, as a list, `label` for a
   * reader of the screen, whose problems go in `room`. */
  #color(name, label, room) {
    const color = new Color({
      name,
      label,
      room,
      edited: () => this.#edited,
      on: () => this.#shown(),
    });
    this.#colors.set(name, color);
    return color.parts;
  }

  /** The row of the color `name`, of what it colors, `about`, and of its
   * token's name where it is one. */
  #row(name, about) {
    const row = make("div", { class: "f-row" });
    const token = this.#rules.has(name) ? [make("code", {}, name)] : [];
    const label = make("label", { for: `color-${name.replaceAll(".", "-")}` }, about, ...token);
    row.append(label, ...this.#color(name, token.length ? name : `terminal ${about.toLowerCase()}`, row));
    return row;
  }

  /** The row of the palette's color `name` and of its bright one. */
  #pair(name) {
    const row = make("div", { class: "f-pair" }, make("span", { "aria-hidden": "true" }, titled(name)));
    for (const each of [name, `bright-${name}`]) {
      const label = each.replace("-", " ");
      const parts = this.#color(each, label, row);
      this.#colors.get(each).field.input.setAttribute("aria-label", titled(label));
      row.append(...parts);
    }
    return row;
  }

  /** The group `title` of the tokens `names`, closed. */
  #group(title, names) {
    const count = make("span", { class: "f-count" });
    this.#groups.push({ count, names });
    return make(
      "details",
      { class: "f-group" },
      make("summary", {}, title, count),
      ...names.map((name) => this.#row(name, this.#rules.get(name).about)),
    );
  }
}
