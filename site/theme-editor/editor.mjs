// The Theme Editor's page: the app's themes, each edited in the fields and
// drawn in the preview. A theme's texts, its name among them, go into the
// page as text alone.

import { Edited } from "./edit.mjs";
import { Fields } from "./fields.mjs";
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

  // Each theme that was shown, as its edits left it, by its name in the list.
  const edits = new Map();
  const preview = element("editor-preview");
  const reset = element("editor-reset");
  const fields = new Fields({
    rooms: {
      name: element("editor-name"),
      variants: [...document.querySelectorAll('input[name="variant"]')],
      terminal: element("editor-terminal"),
      palette: element("editor-palette"),
      groups: element("editor-groups"),
    },
    tokens: themes.tokens(),
    on: (edited) => {
      for (const [property, color] of properties(edited.theme)) {
        preview.style.setProperty(property, color);
      }
      const { isChanged } = edited;
      reset.hidden = !isChanged;
      const item = list.selectedOptions[0];
      item.textContent = isChanged ? `${item.value} (edited)` : item.value;
    },
  });
  const show = (name) => {
    if (!edits.has(name)) {
      edits.set(name, new Edited(themes, texts.get(name)));
    }
    fields.edit(edits.get(name));
  };
  reset.addEventListener("click", () => {
    if (confirm("Put every color of this theme back as it was?")) {
      const edited = edits.get(list.value);
      edited.resetAll();
      fields.edit(edited);
      list.focus();
    }
  });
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
