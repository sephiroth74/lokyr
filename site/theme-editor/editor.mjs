// The Theme Editor's page: the themes to start from and the reader's own, of
// files and of links; the one being edited in the fields and drawn in the
// preview; its link, which `address.mjs` makes the page's address, and its
// file. A theme's texts go into the page as text alone.

import { Address } from "./address.mjs";
import { abouts } from "./edit.mjs";
import { make, titled, worded } from "./elements.mjs";
import { Fields } from "./fields.mjs";
import { fileName, Library } from "./library.mjs";
import { List } from "./list.mjs";
import { properties } from "./preview.mjs";
import { open, ThemeError } from "./themes.mjs";
import { Zones } from "./zones.mjs";

const element = (id) => document.getElementById(id);

/** The most problems of a file that the page tells, one a line. */
const MOST_PROBLEMS = 5;

/** A paragraph of `parts`, texts and elements. */
const paragraph = (...parts) => make("p", {}, ...parts);

/** `text` told apart in a paragraph, as a name that the reader gave. */
const named = (text) => make("b", {}, text);

/** Tells `text` in the page's line of its state, or nothing of none. */
function tell(text) {
  element("editor-state").textContent = text;
  element("editor-state").hidden = !text;
}

/** Tells `parts`, elements, of what the reader asked for, or no more. */
function answer(...parts) {
  element("editor-answer").replaceChildren(...parts);
}

/** `message` of its `line`, if it is of one. */
const placed = ({ message, line }) =>
  worded(line === undefined ? titled(message) : `Line ${line}: ${message}`);

/** What the page loads from its folder, `name`, as `read` reads it. */
async function load(name, read) {
  const got = await fetch(new URL(name, import.meta.url));
  if (!got.ok) {
    throw new Error(`${name}: ${got.status}`);
  }
  return read(got);
}

async function start() {
  if (!globalThis.CompressionStream) {
    throw new Error("the browser compresses no text, which a theme's link takes");
  }
  tell("Loading the themes…");
  const themes = await open(await load("themes.wasm", (got) => got.arrayBuffer()));
  const library = new Library(themes);
  const address = new Address(library);
  // The collection's themes come after the page: what needs one waits.
  let missing = "";
  const collection = load("themes.json", (got) => got.json())
    .then((texts) => {
      library.hold(texts);
      list.renew();
    })
    .catch((error) => {
      console.error(error);
      missing = "The themes of the collection did not load. Reload the page to try again.";
    });
  const preview = element("editor-preview");
  const reset = element("editor-reset");
  const input = element("editor-theme");
  /** The theme that the page edits. */
  let current;

  const draw = (theme) => {
    for (const [property, color] of properties(theme)) {
      preview.style.setProperty(property, color);
    }
  };

  const tokens = themes.tokens();
  const about = abouts(tokens);
  const zones = new Zones({
    preview,
    room: element("editor"),
    on: {
      about: (name) => about.get(name),
      color: (name) => current.edited.color(name),
      choose: (name) => fields.go(name),
    },
  });
  const fields = new Fields({
    rooms: {
      name: element("editor-name"),
      variants: [...document.querySelectorAll('input[name="variant"]')],
      terminal: element("editor-terminal"),
      palette: element("editor-palette"),
      groups: element("editor-groups"),
      over: element("editor"),
      formulas: element("editor-formulas"),
    },
    tokens,
    on: {
      edited: ({ theme, isChanged }) => {
        draw(theme);
        reset.hidden = !isChanged;
        address.edited();
      },
      look: (name) => zones.light(name),
    },
  });
  const show = (entry) => {
    current = entry;
    list.show(entry);
    fields.edit(entry.edited);
    address.show(entry);
  };
  const go = (entry) => {
    address.go(entry);
    show(entry);
  };
  const list = new List({
    input,
    popup: element("editor-popup"),
    room: element("editor-themes"),
    none: element("editor-none"),
    library,
    on: {
      look: (entry) => draw((entry ?? current).theme),
      choose: (entry) => {
        answer();
        go(entry);
      },
    },
  });
  reset.addEventListener("click", () => {
    if (confirm("Put every color of this theme back as it was?")) {
      current.edited.resetAll();
      fields.edit(current.edited);
      input.focus();
    }
  });

  // The reader's files, of the button or dropped on the page.
  const take = async (files) => {
    // A file may extend a theme of the collection.
    await Promise.all([ready, collection]);
    const { opened, refused } = await library.open(files);
    if (opened.length) {
      go(opened.at(-1));
    }
    answer(
      ...refused.flatMap(({ name, error }) => [
        make("p", { class: "e-failed" }, named(name), " did not open. ", ...placed(error), "."),
      ]),
      ...opened.flatMap(problems),
    );
  };
  const chooser = element("editor-file");
  element("editor-open").addEventListener("click", () => chooser.click());
  chooser.addEventListener("change", async () => {
    await take([...chooser.files]);
    // The same file again is a change too.
    chooser.value = "";
  });
  const ofFiles = (event) => event.dataTransfer?.types.includes("Files");
  const drop = element("editor-drop");
  addEventListener("dragover", (event) => {
    if (ofFiles(event)) {
      event.preventDefault();
      event.dataTransfer.dropEffect = "copy";
      drop.hidden = false;
    }
  });
  addEventListener("dragleave", (event) => {
    if (!event.relatedTarget) {
      drop.hidden = true;
    }
  });
  addEventListener("drop", (event) => {
    drop.hidden = true;
    if (ofFiles(event)) {
      event.preventDefault();
      take([...event.dataTransfer.files]);
    }
  });

  element("editor-download").addEventListener("click", () => {
    const { text, theme } = current.edited;
    const file = fileName(current.edited.file);
    const blob = URL.createObjectURL(new Blob([text], { type: "application/toml" }));
    make("a", { href: blob, download: file }).click();
    setTimeout(() => URL.revokeObjectURL(blob), 60_000);
    address.keep(current);
    const told = ["Your browser saves it as ", named(file), "."];
    if (file !== `${theme.name}.toml`) {
      told.push(" Lokyr calls a theme by its file's name.");
    }
    const notes = [paragraph(...told)];
    if (library.replaces(file)) {
      notes.push(
        paragraph(
          "Lokyr has a theme of this name, and yours takes its place once installed. To keep both, give yours another name.",
        ),
      );
    }
    for (const name of library.extendedBy(current)) {
      notes.push(paragraph("It extends ", named(name), ": install that theme's file too."));
    }
    answer(...notes);
  });
  element("editor-copy").addEventListener("click", async () => {
    const link = address.write();
    try {
      // A promise of the text, as some browsers copy during the press alone.
      const text = link.then((written) => {
        if (written === null) {
          throw new Error("the theme is too large for a link");
        }
        return new Blob([written], { type: "text/plain" });
      });
      await navigator.clipboard.write([new ClipboardItem({ "text/plain": text })]);
      answer(paragraph("Copied. The link holds the whole theme: it opens here as you left it."));
    } catch (error) {
      console.error(error);
      answer(
        paragraph(
          (await link) === null
            ? "This theme is too large for a link. Download it, and share its file."
            : "Your browser didn't copy the link. The page's address is the link: copy it from there.",
        ),
      );
    }
  });

  /** Shows the theme that the address carries. Of none, or of one that does
   * not open, the theme before stays, and the address is its own again; at
   * first it is the dark built-in one, as the site is. */
  let last = 0;
  const follow = async () => {
    const turn = ++last;
    let entry = null;
    let why = null;
    try {
      // A theme of the collection, or one that extends it.
      if (location.hash) {
        await collection;
      }
      entry = await address.follow();
    } catch (error) {
      if (!(error instanceof ThemeError)) {
        throw error;
      }
      why = error;
    }
    if (turn !== last) {
      return;
    }
    answer();
    if (why) {
      const told = ["The link's theme did not open. ", ...placed(why), "."];
      answer(make("p", { class: "e-failed" }, ...told));
    }
    const isFirst = !current;
    if (entry || isFirst) {
      show(entry ?? library.entries[1]);
    }
    if (entry || !isFirst) {
      address.write();
    }
    if (isFirst) {
      element("editor").hidden = false;
      tell("");
    }
  };
  addEventListener("hashchange", follow);
  addEventListener("beforeunload", (event) => {
    if (!address.isKept) {
      event.preventDefault();
    }
  });
  const ready = follow();
  await Promise.all([ready, collection]);
  tell(missing);
}

/** What colors nothing in the file of `entry`, a theme of the reader's. */
function problems({ name, problems: found }) {
  if (!found.length) {
    return [];
  }
  const told = found.slice(0, MOST_PROBLEMS).map((each) => make("li", {}, ...placed(each)));
  if (found.length > told.length) {
    told.push(make("li", {}, `And ${found.length - told.length} more`));
  }
  return [
    paragraph("Some of ", named(name), " colors nothing in Lokyr:"),
    make("ul", {}, ...told),
  ];
}

start().catch((error) => {
  console.error(error);
  tell("The Theme Editor did not start. Reload the page, or try a newer browser.");
});
