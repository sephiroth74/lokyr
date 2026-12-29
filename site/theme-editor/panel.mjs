// The panel that a color's swatch opens: the theme's own colors, which a
// token takes by name, any other of the browser's color input, and the
// opacity.

import { PALETTE } from "./edit.mjs";
import { make } from "./elements.mjs";
import { openAt, popup } from "./popup.mjs";

/** The theme's colors that the panel offers, in rows of 8. */
const OFFERED = [
  "background",
  "foreground",
  "cursor",
  "selection",
  "accent",
  "text",
  "text.secondary",
  "panel.bg",
  ...PALETTE,
];

export class Panel {
  #element;
  #about;
  #title = make("p", { class: "c-title" });
  #offered;
  #told = make("code", { class: "c-told" });
  #how = make("p", { class: "c-how" });
  #picker = make("input", { type: "color", "aria-label": "Pick any color" });
  #any;
  #slider = make("input", { type: "range", min: "0", max: "100", "aria-label": "Opacity" });
  #percent = make("output", {});
  #opacity;
  /** The color that it is of, as `open` takes it, or `null` while it is
   * closed. */
  #of = null;

  /** The panel, closed, in `room`; `about(name)` tells what a color is, and
   * `closed()` hears that it closed. */
  constructor({ room, about, closed }) {
    this.#about = about;
    this.#offered = OFFERED.map((name) => {
      const swatch = make("i", { class: "swatch" });
      const button = make(
        "button",
        { type: "button", class: "c-color", "aria-label": name.replace("-", " "), title: about(name) },
        swatch,
      );
      button.addEventListener("click", () => this.#take((edited, of) => edited.take(of, name)));
      for (const event of ["pointerenter", "focus"]) {
        button.addEventListener(event, () => this.#tell(name));
      }
      for (const event of ["pointerleave", "blur"]) {
        button.addEventListener(event, () => this.#tell());
      }
      return { name, swatch, button };
    });
    this.#picker.addEventListener("input", () =>
      this.#take((edited, of) => edited.pick(of, this.#picker.value)),
    );
    this.#any = make("label", { class: "c-any" }, make("i", { class: "swatch" }, this.#picker), "Pick any color…");
    this.#slider.addEventListener("input", () =>
      this.#take((edited, of) => edited.fade(of, Number(this.#slider.value))),
    );
    this.#opacity = make("label", { class: "c-opacity" }, "Opacity", this.#slider, this.#percent);
    this.#element = popup(
      room,
      { class: "c-panel", role: "dialog" },
      this.#title,
      make("div", { class: "c-colors" }, ...this.#offered.map(({ button }) => button)),
      make("p", { class: "c-line" }, this.#told),
      this.#any,
      this.#opacity,
      this.#how,
    );
    this.#element.addEventListener("beforetoggle", ({ newState }) => {
      if (newState === "closed") {
        this.#of = null;
        closed();
      }
    });
  }

  /** The name of the color that it is open for, or `null`. */
  get name() {
    return this.#of?.name ?? null;
  }

  /** Opens it under `swatch`, for the color `name`, `label` for a reader of
   * the screen, of the theme that `edited()` gives; `take(edit)` does an edit
   * on it. */
  open({ swatch, name, label, edited, take }) {
    this.#of = { name, edited, take };
    this.#element.setAttribute("aria-label", `The color of ${label}`);
    this.#title.textContent = this.#about(name);
    this.show();
    openAt(this.#element, swatch.getBoundingClientRect());
    this.#picker.focus({ focusVisible: false });
  }

  /** Shows the theme as it is now, where it is open. */
  show() {
    if (!this.#of) {
      return;
    }
    const { name, edited } = this.#of;
    const theme = edited();
    const followers = theme.isToken(name) ? theme.followers(name) : new Set();
    for (const { name: offered, swatch, button } of this.#offered) {
      swatch.style.setProperty("--color", theme.color(offered));
      button.disabled = offered === name || followers.has(offered);
      button.setAttribute("aria-pressed", offered === this.#base(theme));
    }
    const color = theme.color(name);
    this.#any.children[0].style.setProperty("--color", color);
    this.#picker.value = color.slice(0, 7);
    this.#opacity.hidden = !theme.fades(name);
    this.#slider.value = theme.opacity(name);
    this.#percent.textContent = `${theme.opacity(name)}%`;
    this.#how.textContent = theme.isToken(name)
      ? "A color of the theme goes in by its name: change it, and this one follows."
      : "A color of the theme goes in as it is now.";
    this.#tell();
  }

  /** The color of the theme that the token alone is, whatever its opacity, or
   * `null`. */
  #base(theme) {
    const { name } = this.#of;
    return theme.isToken(name) ? theme.expression(name).split("/")[0].trim() : null;
  }

  /** Does `edit` on the theme and the name of the color. */
  #take(edit) {
    const { name, edited, take } = this.#of;
    take(() => edit(edited(), name));
  }

  /** Tells the name of the color `offered`, or the value as it is now. */
  #tell(offered) {
    if (this.#of) {
      const { name, edited } = this.#of;
      const theme = edited();
      this.#told.textContent =
        offered ?? (theme.isToken(name) ? theme.expression(name) : theme.color(name));
    }
  }
}
