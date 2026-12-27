// The list of the themes to start from: a field that shows the theme's name,
// takes the words of another's and opens the list under itself, a combobox.
// Each theme that the arrows come to, or the first that the words find, is
// drawn in the preview; Return takes it, and Escape goes back.

import { make } from "./elements.mjs";
import { GROUPS } from "./library.mjs";
import { opaque } from "./preview.mjs";

/** The keys that move in the list, and by how many themes. */
const MOVES = { ArrowDown: 1, ArrowUp: -1, PageDown: 8, PageUp: -8 };

/** The colors of a theme that its item shows. */
const chip = ({ background, foreground, palette }) => [
  background,
  foreground,
  ...[1, 2, 3, 4, 5, 6].map((at) => palette[at]),
];

/** The words of `text`, whatever their case. */
const words = (text) => text.toLocaleLowerCase().split(/\s+/).filter(Boolean);

export class List {
  #input;
  #popup;
  #room;
  #none;
  #library;
  #on;
  /** The library's themes that the items were made of. */
  #entries = null;
  /** The items, each its theme's `entry`, its `element`, the `edited` mark
   * and the `room` of its group. */
  #items = [];
  #current = null;
  #active = null;
  /** The text that finds themes, none until one is typed. */
  #typed = "";

  /** The list of `library`'s themes, in `popup`, of the field `input`: the
   * themes in its `room`, and in `none`, which a screen reader hears of, that
   * the words find none; `on` hears of the theme that it comes to, `look(entry)`, `null` of none any
   * more, and of the one taken, `choose(entry)`. */
  constructor({ input, popup, room, none, library, on }) {
    this.#input = input;
    this.#popup = popup;
    this.#room = room;
    this.#none = none;
    this.#library = library;
    this.#on = on;
    // What is typed once the list opens takes the name's place.
    const press = () => {
      this.#open();
      input.select();
    };
    input.addEventListener("click", () => {
      if (popup.hidden) {
        press();
      }
    });
    input.addEventListener("mousedown", (event) => {
      // A click on a text that is selected puts the caret in it past the
      // event: such a press is the list's alone.
      if (popup.hidden && document.activeElement === input) {
        event.preventDefault();
        press();
      }
    });
    input.addEventListener("input", () => {
      this.#open();
      this.#typed = input.value;
      this.#filter();
      this.#find();
    });
    input.addEventListener("keydown", (event) => this.#key(event));
    input.addEventListener("blur", () => this.close());
    // A press on the list leaves the focus in the field.
    popup.addEventListener("mousedown", (event) => event.preventDefault());
  }

  /** Shows `entry` as the theme that the page edits. */
  show(entry) {
    this.#current = entry;
    this.close();
  }

  /** Shows the library's themes of now, where the list is open. */
  renew() {
    if (!this.#popup.hidden) {
      this.#fill();
      this.#find();
    }
  }

  /** Closes the list, on the theme that the page edits. */
  close() {
    this.#activate(null);
    this.#popup.hidden = true;
    this.#input.setAttribute("aria-expanded", "false");
    this.#input.value = this.#current?.name ?? "";
    if (document.activeElement === this.#input) {
      this.#input.select();
    }
  }

  /** The items that the words left. */
  get #shown() {
    return this.#items.filter(({ element }) => !element.hidden);
  }

  #open() {
    if (!this.#popup.hidden) {
      return;
    }
    this.#typed = "";
    this.#fill();
    this.#popup.hidden = false;
    this.#input.setAttribute("aria-expanded", "true");
    // The theme in the middle of the list, the page where it is.
    const current = this.#items.find(({ entry }) => entry === this.#current)?.element;
    if (current) {
      const { clientHeight } = this.#popup;
      this.#popup.scrollTop = current.offsetTop - (clientHeight - current.offsetHeight) / 2;
    }
  }

  /** Shows the library's themes that the typed words find. */
  #fill() {
    if (this.#entries !== this.#library.entries) {
      this.#activate(null);
      this.#make();
    }
    for (const { entry, element, edited } of this.#items) {
      element.setAttribute("aria-selected", String(entry === this.#current));
      edited.hidden = !entry.isEdited;
    }
    this.#filter();
  }

  /** Comes to the first theme that the typed words find, or to none. */
  #find() {
    this.#activate(words(this.#typed).length ? this.#shown[0] : null);
  }

  #key(event) {
    const { key } = event;
    if (event.isComposing || event.metaKey || event.ctrlKey) {
      return;
    }
    if (key in MOVES) {
      event.preventDefault();
      if (this.#popup.hidden) {
        this.#open();
        this.#input.select();
      } else {
        this.#move(MOVES[key]);
      }
    } else if (key === "Enter" && !this.#popup.hidden) {
      event.preventDefault();
      if (this.#active) {
        this.#on.choose(this.#active.entry);
      } else {
        this.close();
      }
    } else if (key === "Escape" && !this.#popup.hidden) {
      event.preventDefault();
      this.close();
    }
  }

  /** Comes to the theme `by` after the one that it is at, or that the page
   * edits. */
  #move(by) {
    const shown = this.#shown;
    if (!shown.length) {
      return;
    }
    const from = this.#active ?? shown.find(({ entry }) => entry === this.#current);
    const to = from ? shown.indexOf(from) + by : by > 0 ? 0 : shown.length - 1;
    this.#activate(shown[Math.min(Math.max(to, 0), shown.length - 1)]);
  }

  /** Comes to the theme of `item`, or to none of `null`. */
  #activate(item) {
    const active = item ?? null;
    if (active === this.#active) {
      return;
    }
    this.#active?.element.classList.remove("active");
    this.#active = active;
    if (active) {
      active.element.classList.add("active");
      active.element.scrollIntoView({ block: "nearest" });
      this.#input.setAttribute("aria-activedescendant", active.element.id);
    } else {
      this.#input.removeAttribute("aria-activedescendant");
    }
    this.#on.look(active?.entry ?? null);
  }

  /** Shows the themes whose names hold every word that is typed. */
  #filter() {
    const typed = words(this.#typed);
    for (const { entry, element } of this.#items) {
      const name = entry.name.toLocaleLowerCase();
      element.hidden = !typed.every((word) => name.includes(word));
    }
    const shown = this.#shown;
    for (const room of new Set(this.#items.map((item) => item.room))) {
      room.hidden = !shown.some((item) => item.room === room);
    }
    this.#none.textContent = shown.length ? "" : "No theme has these words in its name.";
  }

  /** Makes the items of the library's themes. */
  #make() {
    this.#entries = this.#library.entries;
    this.#items = [];
    const rooms = GROUPS.flatMap((group, at) => {
      const entries = this.#entries.filter((entry) => entry.group === group);
      if (!entries.length) {
        return [];
      }
      const title = make("div", { id: `themes-${at}`, class: "l-title" }, group);
      const room = make("div", { role: "group", "aria-labelledby": `themes-${at}` }, title);
      room.append(...entries.map((entry) => this.#item(entry, room)));
      return [room];
    });
    this.#room.replaceChildren(...rooms);
  }

  #item(entry, room) {
    const stripes = chip(entry.first.terminal).map((color) => {
      const stripe = make("i");
      stripe.style.setProperty("background", opaque(color));
      return stripe;
    });
    const edited = make("span", { class: "l-edited" }, "edited");
    const element = make(
      "div",
      { id: `theme-${this.#items.length}`, class: "l-theme", role: "option" },
      make("span", { class: "l-chip", "aria-hidden": "true" }, ...stripes),
      make("span", { class: "l-name" }, entry.name),
      edited,
    );
    element.addEventListener("click", () => this.#on.choose(entry));
    this.#items.push({ entry, element, edited, room });
    return element;
  }
}
