// The sheet of the formulas: how each is written, what it does and what its
// parts are, with an example in the colors of the theme edited, which a click
// puts in the field of the interface that was last in use.

import { make, sign, titled } from "./elements.mjs";
import { FORMULAS, NESTED, written } from "./formulas.mjs";
import { openAt, popup, settle } from "./popup.mjs";

/** The token that an example's color is resolved for: any, as an example
 * names the terminal's colors alone. */
const ANY = "accent";

const code = (text) => make("code", {}, text);

export class Cheatsheet {
  #element;
  #how = make("p", {});
  /** The examples, each its `button`, and its `samples`, each what shows it
   * and the values of its colors. */
  #examples = [];
  /** What it is open with, as `open` takes it, or `null` while it is
   * closed. */
  #of = null;
  #put;

  /** The sheet, closed, in `room`; `put(formula)` puts an example where the
   * reader edits. */
  constructor({ room, put }) {
    this.#put = put;
    const close = make(
      "button",
      { type: "button", class: "s-close", title: "Close", "aria-label": "Close" },
      sign("m4 4 8 8m0-8-8 8"),
    );
    close.addEventListener("click", () => this.#element.hidePopover());
    const formulas = make(
      "div",
      { class: "s-formulas" },
      ...FORMULAS.map((formula) => this.#formula(formula)),
      make(
        "section",
        {},
        make("h3", {}, "What a color can be"),
        make(
          "ul",
          {},
          make("li", {}, code("#4c9bff"), ", or ", code("#4c9bff80"), " with its opacity, or ", code("transparent")),
          make(
            "li",
            {},
            "One of the terminal, by its name: ",
            ...["background", "foreground", "cursor", "selection"].flatMap((name) => [code(name), ", "]),
            code("red"),
            ", ",
            code("bright-red"),
            " and the others",
          ),
          make("li", {}, "One of the interface, by the name under what it colors, such as ", code("accent")),
          make("li", {}, NESTED.about),
        ),
        this.#example(NESTED),
      ),
    );
    this.#element = popup(
      room,
      { class: "s-sheet", role: "dialog", "aria-label": "Formulas", tabindex: "-1" },
      close,
      make("h2", {}, "Formulas"),
      this.#how,
      formulas,
    );
    this.#element.addEventListener("beforetoggle", ({ newState }) => {
      if (newState === "closed") {
        this.#of = null;
      }
    });
  }

  get isOpen() {
    return this.#of !== null;
  }

  /** Opens it under `box`, a rectangle of the window, with the theme that
   * `edited()` gives; the examples go in the token `name`, or nowhere of
   * `null`. */
  open({ box, edited, name }) {
    this.#of = { edited, name };
    this.#how.replaceChildren(
      "A formula makes a color of others, and follows them as they change. ",
      ...(name
        ? ["Click an example to put it in ", code(name), "."]
        : ["Go to a color of the interface first to put an example there."]),
    );
    for (const { button } of this.#examples) {
      button.disabled = !name;
    }
    this.show();
    openAt(this.#element, box);
    settle(this.#element);
  }

  /** Shows the examples in the colors of the theme as it is now, where it is
   * open. */
  show() {
    if (!this.#of) {
      return;
    }
    const edited = this.#of.edited();
    for (const { samples } of this.#examples) {
      for (const { element, color, on } of samples) {
        element.style.setProperty("--color", edited.tried(ANY, color));
        if (on) {
          element.style.setProperty("--on", edited.tried(ANY, on));
        }
      }
    }
  }

  /** The part of `formula`: how it is written, what it does, its parts and
   * its example. */
  #formula(formula) {
    return make(
      "section",
      {},
      make("h3", {}, code(written(formula).map(({ text }) => text).join(""))),
      make("p", {}, formula.about),
      make(
        "dl",
        {},
        ...formula.parts.flatMap(({ shows, about }) => [
          make("dt", {}, code(shows)),
          make("dd", {}, titled(about)),
        ]),
      ),
      this.#example(formula),
    );
  }

  /** The button of the example of `formula`, and beside it the colors that it
   * is of, then the one that it gives. */
  #example(formula) {
    const { example, sample } = formula;
    const samples = [...sample.of, example].map((color) => ({
      element: sample.on ? make("i", { class: "s-text" }, "Aa") : make("i", { class: "swatch" }),
      color,
      on: sample.on,
    }));
    const elements = samples.map(({ element }) => element);
    const result = elements.pop();
    const shown = make("span", { class: "s-samples", "aria-hidden": "true" }, ...elements);
    shown.append(...(elements.length ? ["→"] : []), result);
    const button = make("button", { type: "button", class: "s-example" }, code(example), shown);
    button.addEventListener("click", () => {
      this.#element.hidePopover();
      this.#put(formula);
    });
    this.#examples.push({ button, samples });
    return button;
  }
}
