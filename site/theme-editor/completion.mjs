// What the field of a color of the interface can hold, told under it as it is
// typed: the part of the formula that the caret is in, and what can go there,
// each of the color that it gives. The arrows move through it, Return and Tab
// take it, and the next part of a formula is then selected, to choose in
// turn.

import { make } from "./elements.mjs";
import { complete, placed, written } from "./formulas.mjs";

/** The keys that move in the list, and by how many options. */
const MOVES = { ArrowDown: 1, ArrowUp: -1, PageDown: 8, PageUp: -8 };

/** The keys that move the caret, whose place may be of another part. */
const CARET = ["ArrowLeft", "ArrowRight", "Home", "End"];

export class Completion {
  #names;
  #now = make("p", { class: "k-now" });
  #list = make("div", { id: "color-options", role: "listbox", "aria-label": "What can go here" });
  // Out of the Tab key's way, which takes an option: the page has a button of
  // its own for the same.
  #all = make("button", { type: "button", class: "k-all", tabindex: "-1" }, "All the formulas…");
  #popup = make("div", { class: "l-popup k-popup" }, this.#now, this.#list, this.#all);
  /** The field that it is under, as `serve` takes it, or `null`. */
  #of = null;
  /** The options that it shows, each its `element`, and the number of the one
   * that the keys are at, or `null`. */
  #options = [];
  #active = null;

  /** Of `names`, the colors that a formula can name, as `complete` takes
   * them; `formulas()` hears that the reader asks for all the formulas. */
  constructor(names, formulas) {
    this.#names = names;
    this.#all.addEventListener("click", formulas);
    this.#popup.hidden = true;
    // A press on the list leaves the focus in the field.
    this.#popup.addEventListener("mousedown", (event) => event.preventDefault());
  }

  /** Serves the field `input`, in the element `box`, of the token `name`, of
   * the theme that `edited()` gives; `take(done)` takes what the field holds,
   * `done` where nothing of it is left to fill. */
  serve({ input, box, name, edited, take }) {
    for (const [attribute, value] of [
      ["role", "combobox"],
      ["aria-autocomplete", "list"],
      ["aria-controls", "color-options"],
      ["aria-expanded", "false"],
    ]) {
      input.setAttribute(attribute, value);
    }
    input.addEventListener("focus", () => (this.#of = { input, box, name, edited, take }));
    input.addEventListener("blur", () => {
      this.#close();
      this.#of = null;
    });
    input.addEventListener("input", () => this.#show());
    // Before the field hears of an Escape that closes the list alone.
    input.addEventListener("keydown", (event) => this.#key(event), { capture: true });
    const follow = () => {
      if (!this.#popup.hidden) {
        this.#show();
      }
    };
    input.addEventListener("click", follow);
    input.addEventListener("keyup", ({ key }) => {
      if (CARET.includes(key)) {
        follow();
      }
    });
  }

  #close() {
    this.#popup.hidden = true;
    this.#activate(null);
    this.#of?.input.setAttribute("aria-expanded", "false");
  }

  /** Puts the example of `formula` in the field that has the focus. */
  put(formula) {
    const { value, selectionStart, selectionEnd } = this.#of.input;
    this.#take(placed(formula, value, selectionStart, selectionEnd, this.#names));
  }

  /** Shows what can go where the caret is, or closes where nothing can. */
  #show() {
    // A text dropped on a field changes it without the focus.
    if (!this.#of) {
      return;
    }
    const { input, box, name, edited } = this.#of;
    const followers = edited().followers(name);
    const { at, options, best } = complete(
      input.value,
      input.selectionStart,
      input.selectionEnd,
      this.#names.filter((each) => !followers.has(each.name)),
    );
    if (!at && !options.length) {
      this.#close();
      return;
    }
    this.#tell(at);
    this.#activate(null);
    this.#options = options.map((option, number) => this.#option(option, number));
    this.#list.replaceChildren(...this.#options.map(({ element }) => element));
    if (this.#popup.parentElement !== box) {
      box.append(this.#popup);
    }
    this.#popup.hidden = false;
    input.setAttribute("aria-expanded", "true");
    this.#list.scrollTop = 0;
    this.#popup.scrollIntoView({ block: "nearest" });
    this.#activate(best);
  }

  /** Tells the part of a formula that the caret is in, or nothing of none. */
  #tell(at) {
    this.#now.hidden = !at;
    if (at) {
      const { shows, about } = at.formula.parts[at.part];
      const pieces = written(at.formula).map(({ text, part }) =>
        part === at.part ? make("b", {}, text) : text,
      );
      this.#now.replaceChildren(make("code", {}, ...pieces), ` ${shows} is ${about}.`);
    }
  }

  /** `option` as it shows, the one of `number`. */
  #option(option, number) {
    const { name, edited } = this.#of;
    const swatch = make("i", { class: "swatch" });
    const color = option.color ? edited().color(option.color) : edited().tried(name, option.text);
    swatch.style.setProperty("--color", color ?? "transparent");
    const told = make("span", {}, make("code", {}, option.shows));
    if (option.about) {
      told.append(make("span", { class: "k-about" }, option.about));
    }
    const element = make(
      "div",
      { id: `color-option-${number}`, class: "l-theme k-option", role: "option" },
      swatch,
      told,
    );
    element.addEventListener("click", () => this.#take(option));
    return { ...option, element };
  }

  #key(event) {
    const { key } = event;
    if (event.isComposing || event.metaKey || event.ctrlKey || event.altKey || event.shiftKey) {
      return;
    }
    const isOpen = !this.#popup.hidden;
    if (key in MOVES) {
      event.preventDefault();
      if (isOpen) {
        this.#move(MOVES[key]);
      } else {
        this.#show();
      }
    } else if (key === "Escape" && isOpen) {
      event.preventDefault();
      this.#close();
    } else if ((key === "Enter" || key === "Tab") && isOpen) {
      if (this.#active === null) {
        this.#close();
      } else {
        event.preventDefault();
        this.#take(this.#options[this.#active]);
      }
    }
  }

  /** Comes to the option `by` after the one that it is at. */
  #move(by) {
    const last = this.#options.length - 1;
    if (last >= 0) {
      const to = this.#active === null ? (by > 0 ? 0 : last) : this.#active + by;
      this.#activate(Math.min(Math.max(to, 0), last));
    }
  }

  /** Comes to the option of `number`, or to none of `null`. */
  #activate(number) {
    this.#options[this.#active]?.element.classList.remove("active");
    this.#active = number;
    const active = this.#options[number]?.element;
    if (active) {
      active.classList.add("active");
      active.scrollIntoView({ block: "nearest" });
      this.#of.input.setAttribute("aria-activedescendant", active.id);
    } else {
      this.#of?.input.removeAttribute("aria-activedescendant");
    }
  }

  /** Takes `option`: its text in the field, what is to fill next selected. */
  #take({ text, select }) {
    const { input, take } = this.#of;
    const place = select ?? [text.length, text.length];
    input.value = text;
    input.setSelectionRange(...place);
    // Whole, but where a function is still open: an opacity after the color
    // leaves nothing to add.
    const { at } = complete(text, ...place, []);
    const isInside = text.slice(0, place[0]).split("(").length > text.slice(0, place[0]).split(")").length;
    const isDone = !select && !(at && isInside);
    take(isDone);
    if (isDone) {
      this.#close();
    } else {
      this.#show();
    }
  }
}
