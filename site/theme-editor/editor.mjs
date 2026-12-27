// The Theme Editor's page: the themes to start from and the reader's own, of
// files and of links; the one being edited in the fields and drawn in the
// preview; its link, which the address becomes as it is edited, so that a
// reload loses nothing, and its file. A theme's texts go into the page as
// text alone.

import { make, titled, worded } from "./elements.mjs";
import { Fields } from "./fields.mjs";
import { fileName, Library } from "./library.mjs";
import { List } from "./list.mjs";
import { properties } from "./preview.mjs";
import { open, ThemeError } from "./themes.mjs";

const element = (id) => document.getElementById(id);

/** How long the edits pause before the address becomes the theme's link: a
 * browser takes so many addresses a second. */
const PAUSE = 300;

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
  tell("Loading the themes…");
  const themes = await open(await load("themes.wasm", (got) => got.arrayBuffer()));
  const library = new Library(themes);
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

  // The address becomes the theme's link once the edits pause, the last of
  // the links under way alone.
  let writing;
  let last = 0;
  const write = async () => {
    clearTimeout(writing);
    const turn = ++last;
    const link = await library.link(current);
    const address = link === null ? null : new URL(`#${link}`, location.href).href;
    if (turn === last) {
      history.replaceState(null, "", address ?? location.pathname);
    }
    return address;
  };

  const fields = new Fields({
    rooms: {
      name: element("editor-name"),
      variants: [...document.querySelectorAll('input[name="variant"]')],
      terminal: element("editor-terminal"),
      palette: element("editor-palette"),
      groups: element("editor-groups"),
    },
    tokens: themes.tokens(),
    on: ({ theme, isChanged }) => {
      draw(theme);
      reset.hidden = !isChanged;
      clearTimeout(writing);
      writing = setTimeout(write, PAUSE);
    },
  });
  const show = (entry) => {
    current = entry;
    list.show(entry);
    fields.edit(entry.edited);
    clearTimeout(writing);
  };
  const list = new List({
    input,
    popup: element("editor-themes"),
    library,
    on: {
      look: (entry) => draw((entry ?? current).theme),
      choose: (entry) => {
        answer();
        show(entry);
        write();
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
    const { opened, refused } = await library.open(files);
    if (opened.length) {
      show(opened.at(-1));
      write();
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
    const file = fileName(theme.name);
    const address = URL.createObjectURL(new Blob([text], { type: "application/toml" }));
    make("a", { href: address, download: file }).click();
    setTimeout(() => URL.revokeObjectURL(address), 60_000);
    const notes = [paragraph("Your browser saves it as ", named(file), ".")];
    if (library.held(theme.name)) {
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
    const link = write();
    try {
      // A promise of the text, as some browsers copy during the press alone.
      const text = link.then((address) => {
        if (address === null) {
          throw new Error("the theme is too large for a link");
        }
        return new Blob([address], { type: "text/plain" });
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

  /** Shows the theme that the address carries, or the one before of none,
   * the dark built-in one at first, as the site is. */
  const follow = async () => {
    let entry = null;
    answer();
    try {
      entry = await library.follow(location.hash.slice(1));
    } catch (error) {
      if (!(error instanceof ThemeError)) {
        throw error;
      }
      const why = ["The link's theme did not open. ", ...placed(error), "."];
      answer(make("p", { class: "e-failed" }, ...why));
    }
    show(entry ?? current ?? library.entries[1]);
    if (entry) {
      write();
    }
  };

  const reached = () => {
    element("editor").hidden = false;
    tell("");
  };
  if (!location.hash) {
    await follow();
    reached();
  }
  let missing = "";
  try {
    library.hold(await load("themes.json", (got) => got.json()));
    list.renew();
  } catch (error) {
    console.error(error);
    missing = "The themes of the collection did not load. Reload the page to try again.";
  }
  if (!current) {
    await follow();
    reached();
  }
  tell(missing);
  addEventListener("hashchange", follow);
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
