// The Theme Editor's page: the app's themes, each drawn in the preview. A
// theme's texts, its name among them, go into the page as text alone.

import { open } from "./themes.mjs";
import { properties } from "./preview.mjs";

const element = (id) => document.getElementById(id);
const state = element("editor-state");

/** Tells `text` in the page's line of its state, or nothing of none. */
function tell(text) {
  state.textContent = text;
  state.hidden = !text;
}

/** What the page loads from its folder, `name`, as `read` reads it. */
async function load(name, read) {
  const answer = await fetch(new URL(name, import.meta.url));
  if (!answer.ok) {
    throw new Error(`${name}: ${answer.status}`);
  }
  return read(answer);
}

/** An item of the themes' list for each of `names`. */
function items(names) {
  return names.map((name) => new Option(name, name));
}

async function start() {
  tell("Loading the themes…");
  const themes = await open(await load("themes.wasm", (answer) => answer.arrayBuffer()));
  const texts = new Map(themes.builtins().map(({ name, text }) => [name, text]));
  const list = element("editor-theme");
  element("editor-builtins").replaceChildren(...items([...texts.keys()]));

  const show = (name) => {
    const theme = themes.resolve(texts.get(name));
    const preview = element("editor-preview");
    for (const [property, color] of properties(theme)) {
      preview.style.setProperty(property, color);
    }
    element("editor-about").textContent =
      theme.variant === "light" ? "A light theme." : "A dark theme.";
  };
  // The dark one first, as the site is; the browser may have kept another
  // choice of a page before.
  const first = [...texts.keys()].at(-1);
  list.value = first;
  list.addEventListener("change", () => show(list.value));
  show(first);
  element("editor").hidden = false;

  const collection = element("editor-collection");
  collection.disabled = true;
  try {
    const held = await load("themes.json", (answer) => answer.json());
    for (const [name, text] of Object.entries(held)) {
      texts.set(name, text);
    }
    collection.replaceChildren(...items(Object.keys(held)));
    collection.disabled = false;
    tell("");
  } catch (error) {
    console.error(error);
    tell("The themes of the collection did not load. Reload the page to try again.");
  }
}

start().catch((error) => {
  console.error(error);
  tell("The Theme Editor did not start. Reload the page, or try a newer browser.");
});
