// The fields of a theme being edited: its name, its appearance, and a row of
// each color, of what it colors, a swatch that opens its panel, the value as
// the theme writes it, and the button that puts it back where it is not the
// one that it was at first. A theme's texts go into the page as text alone.

import { Cheatsheet } from "./cheatsheet.mjs";
import { Completion } from "./completion.mjs";
import { abouts, COLORS, GROUPS, NAMES, PALETTE, TERMINAL } from "./edit.mjs";
import { make, sign, titled, worded } from "./elements.mjs";
import { Panel } from "./panel.mjs";
import { opens } from "./popup.mjs";
import { ThemeError } from "./themes.mjs";

/** How long typing pauses before a value that cannot be tells why, so that
 * one half typed is left alone. */
const PAUSE = 900;

/** The colors that an expression can name, but the tokens. */
const NAMED = ["background", "foreground", "cursor", "selection", ...PALETTE, "transparent"];

/** The sign of what puts a value back, an arrow that turns. */
const ARROW = "M4 5.6a5 5 0 1 1-.9 3.6M3.4 2.6v3.4h3.4";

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
   * `reset()` it, tell whether it is `changed()`, hear that it was `edited()`,
   * and that it has the focus or no more, `look(focused)`. */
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
      sign(ARROW),
    );
    this.box = make("span", { class: "f-box" }, this.input, this.reset);
    this.input.addEventListener("input", () => this.take(() => on.set(this.input.value), false));
    this.input.addEventListener("change", () => this.take(() => on.set(this.input.value)));
    this.input.addEventListener("focus", () => on.look?.(true));
    this.input.addEventListener("blur", () => on.look?.(false));
    this.input.addEventListener("keydown", (event) => {
      if (event.key === "Escape" && this.#refused !== null && !event.defaultPrevented) {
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

/** The field of a color beside its swatch, a button that opens the panel. */
class Color {
  #name;
  #edited;
  #swatch;

  /** The color `name`, `label` for a reader of the screen, in `room`;
   * `edited` gives the theme, and `on` hears that it was `edited()`, that its
   * field has the focus or no more, `look(focused)`, and that its swatch asks
   * for the panel, `open(swatch, take)`, whose edits `take` does; `isOpen()`
   * tells whether it is open for it. A `completion` serves the field, or
   * none. */
  constructor({ name, label, room, edited, completion, on }) {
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
        ...on,
      },
    });
    const { input, box } = this.field;
    completion?.serve({
      input,
      box,
      name,
      edited,
      take: (done) => this.field.take(() => edited().set(name, input.value), done),
    });
    this.#swatch = make("button", {
      type: "button",
      class: "f-swatch",
      title: "Pick a color",
      "aria-label": `Pick ${label}`,
      "aria-haspopup": "dialog",
    });
    opens(this.#swatch, on.isOpen, () => on.open(this.#swatch, (edit) => this.field.take(edit)));
    this.parts = [this.#swatch, this.field.box];
  }

  /** Shows the color, and `rule`, the one that it takes of no value. */
  show(rule) {
    this.#swatch.style.setProperty("--color", this.#edited().color(this.#name));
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
  #panel;
  #completion;
  #sheet;
  /** The color whose field has the focus, or `null`. */
  #focused = null;
  /** The color of the interface last in use, which a formula goes in, or
   * `null`. */
  #last = null;
  #on;

  /** Fields in `rooms`, elements of the page: the `name`'s, the two
   * `variants`' radio buttons, the `terminal`'s colors', the `palette`'s, the
   * interface's `groups`', the one that what opens over the page, `over`, is
   * put in, and the button of the `formulas`; `tokens` as the module tells
   * them. `on` hears of each edit,
   * `edited(theme)`, and of the color in use, of its field or of the panel,
   * `look(name)`, `null` of none any more. */
  constructor({ rooms, tokens, on }) {
    this.#on = on;
    this.#rules = new Map(tokens.map((token) => [token.name, token]));
    const about = abouts(tokens);
    this.#panel = new Panel({
      room: rooms.over,
      about: (name) => about.get(name),
      closed: () => this.#look(),
    });
    this.#completion = new Completion(
      [...NAMED, ...GROUPS.flatMap(([, names]) => names)].map((name) => ({
        name,
        about: about.get(name) ?? "Clear: nothing shows",
        isToken: this.#rules.has(name),
      })),
      () => this.#formulas(this.#colors.get(this.#last).field.box),
    );
    this.#sheet = new Cheatsheet({ room: rooms.over, put: (formula) => this.#put(formula) });
    opens(rooms.formulas, () => this.#sheet.isOpen, () => this.#formulas(rooms.formulas));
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

  /** Goes to the field of the color `name`, its group opened. */
  go(name) {
    const { input } = this.#colors.get(name).field;
    const group = this.#groups.find(({ names }) => names.includes(name));
    if (group) {
      group.element.open = true;
    }
    input.scrollIntoView({ block: "center" });
    input.focus({ preventScroll: true });
    input.select();
  }

  /** Opens the sheet of the formulas under `element`. */
  #formulas(element) {
    this.#sheet.open({
      box: element.getBoundingClientRect(),
      edited: () => this.#edited,
      name: this.#last,
    });
  }

  /** Puts the example of `formula` in the color of the interface last in use,
   * where the caret was in it. */
  #put(formula) {
    const { input } = this.#colors.get(this.#last).field;
    const place = [input.selectionStart, input.selectionEnd];
    this.go(this.#last);
    input.setSelectionRange(...place);
    this.#completion.put(formula);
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
    this.#panel.show();
    this.#sheet.show();
    this.#on.edited(this.#edited);
  }

  /** Tells the color in use. */
  #look() {
    this.#on.look(this.#panel.name ?? this.#focused);
  }

  /** Hears that the color `name` is in use. */
  #use(name) {
    if (this.#rules.has(name)) {
      this.#last = name;
    }
  }

  /** The field and the swatch of the color `name`, as a list, `label` for a
   * reader of the screen, whose problems go in `room`. */
  #color(name, label, room) {
    const color = new Color({
      name,
      label,
      room,
      edited: () => this.#edited,
      completion: this.#rules.has(name) ? this.#completion : null,
      on: {
        edited: () => this.#shown(),
        look: (focused) => {
          this.#focused = focused ? name : null;
          this.#use(name);
          this.#look();
        },
        isOpen: () => this.#panel.name === name,
        open: (swatch, take) => {
          this.#use(name);
          this.#panel.open({ swatch, name, label, edited: () => this.#edited, take });
          this.#look();
        },
      },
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
    const element = make(
      "details",
      { class: "f-group" },
      make("summary", {}, title, count),
      ...names.map((name) => this.#row(name, this.#rules.get(name).about)),
    );
    this.#groups.push({ element, count, names });
    return element;
  }
}
