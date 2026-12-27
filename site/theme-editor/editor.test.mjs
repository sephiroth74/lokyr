// The page as a whole: its script on the elements of `page.html`, in a window
// of the few parts of a browser's that it takes, against the module that
// `cargo xtask check-theme-editor` makes in the folder that
// LOKYR_THEME_EDITOR names.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { beforeEach, mock, test } from "node:test";

import { Element } from "./dom.test.mjs";

const folder = process.env.LOKYR_THEME_EDITOR;
assert.ok(folder, "run by `cargo xtask check-theme-editor`");
const held = JSON.parse(readFileSync(join(folder, "themes.json"), "utf8"));
const written = readFileSync(new URL("page.html", import.meta.url), "utf8");

const SITE = "https://lokyr.dev/theme-editor/";

/** The pages that the tests loaded, each the script anew. */
let loads = 0;

/** A window of a browser at `hash`: its history, and the page in it. */
class Window {
  #entries;
  #at = 0;
  /** The addresses that the page wrote. */
  written = [];

  constructor(hash = "") {
    this.#entries = [{ href: SITE + hash, state: null }];
    const at = () => this.#entries[this.#at];
    this.location = {
      get href() {
        return at().href;
      },
      get hash() {
        return new URL(at().href).hash;
      },
      pathname: new URL(SITE).pathname,
    };
    const address = (to) => {
      this.written.push(to);
      return new URL(to, at().href).href;
    };
    this.history = {
      get state() {
        return at().state;
      },
      replaceState: (state, _, to) => (this.#entries[this.#at] = { href: address(to), state }),
      pushState: (state, _, to) => this.#add({ href: address(to), state }),
    };
  }

  #add(entry) {
    this.#entries = [...this.#entries.slice(0, this.#at + 1), entry];
    this.#at += 1;
  }

  /** The hash of the address. */
  get hash() {
    return this.location.hash;
  }

  /** How many addresses the history holds. */
  get length() {
    return this.#entries.length;
  }

  /** Opens `hash`, as a link of the page or an address that is pasted. */
  open(hash) {
    this.#add({ href: SITE + hash, state: null });
    this.heard.get("hashchange")();
  }

  /** Goes `by` addresses forward in the history, or back. */
  go(by) {
    this.#at += by;
    this.heard.get("hashchange")();
  }

  /** Whether the page asks before it is left. */
  get asks() {
    let asks = false;
    this.heard.get("beforeunload")({ preventDefault: () => (asks = true) });
    return asks;
  }

  /** Loads the page, or loads it again: another script, of the history as it
   * is; the collection's themes once `collection` is there. */
  async load({ collection } = {}) {
    this.heard = new Map();
    const elements = new Map(
      [...written.matchAll(/<(\w+)[^>]* id="([^"]+)"[^>]*>/g)].map(([whole, tag, id]) => {
        const element = new Element(tag);
        element.setAttribute("id", id);
        element.hidden = / hidden[ >]/.test(whole);
        return [id, element];
      }),
    );
    this.elements = elements;
    const variants = ["light", "dark"].map((variant) => {
      const radio = new Element("input");
      radio.setAttribute("value", variant);
      return radio;
    });
    document.getElementById = (id) => elements.get(id) ?? null;
    document.querySelectorAll = () => variants;
    const globals = {
      location: this.location,
      history: this.history,
      confirm: () => true,
      addEventListener: (name, listener) => this.heard.set(name, listener),
      fetch: async (url) => {
        const name = new URL(url).pathname.split("/").at(-1);
        if (name === "themes.json") {
          await collection;
        }
        const bytes = readFileSync(join(folder, name));
        return { ok: true, arrayBuffer: async () => bytes, json: async () => JSON.parse(bytes) };
      },
    };
    for (const [name, value] of Object.entries(globals)) {
      Object.defineProperty(globalThis, name, { value, configurable: true });
    }
    loads += 1;
    await import(`./editor.mjs?${loads}`);
  }

  /** Loads the page, until the theme shows and every theme is there. */
  async start() {
    await this.load();
    await until(() => !this.element("editor").hidden && this.themes > 200);
    this.element("editor-theme").tell("blur");
  }

  /** The element of `id`, of the page or of its script. */
  element(id) {
    const made = () => [...this.elements.values()].flatMap((element) => element.all);
    return this.elements.get(id) ?? made().find((element) => element.id === id);
  }

  /** The name of the theme that the page edits. */
  get theme() {
    return this.element("editor-theme").value;
  }

  /** How many themes the list holds, opened for it. */
  get themes() {
    const input = this.element("editor-theme");
    input.tell("input");
    return this.#items.length;
  }

  get #items() {
    return this.element("editor-themes").all.filter((each) => each.getAttribute("role") === "option");
  }

  /** Chooses the theme `name` of the list, the last of that name. */
  choose(name) {
    this.element("editor-theme").tell("click");
    const named = (item) =>
      item.all.some((part) => part.getAttribute("class") === "l-name" && part.textContent === name);
    this.#items.findLast(named).tell("click");
  }

  /** Types `text` in the field of the color `name`. */
  type(name, text) {
    const input = this.element(`color-${name}`);
    input.value = text;
    input.tell("input");
    input.tell("change");
  }

  /** What the field of the color `name` holds. */
  value(name) {
    return this.element(`color-${name}`).value;
  }

  /** What the page answers. */
  get answer() {
    return this.element("editor-answer").textContent;
  }

  /** Opens `files`, as dropped on the page. */
  drop(...files) {
    const dataTransfer = { types: ["Files"], files };
    this.heard.get("drop")({ dataTransfer, preventDefault: () => {} });
  }
}

/** Lets `turns` of what the page does go on. */
async function turns(turns) {
  for (let turn = 0; turn < turns; turn++) {
    await new Promise((done) => setImmediate(done));
  }
}

/** Waits until `holds`, as what the page does goes on. */
async function until(holds) {
  while (!holds()) {
    await turns(1);
  }
}

/** Waits until `window`'s address is a link that `pattern` finds. */
const reached = (window, pattern) => until(() => pattern.test(window.hash));

const EDITED = /^#theme=Nord&toml=[\w-]+$/;

beforeEach(() => {
  mock.timers.reset();
  mock.timers.enable({ apis: ["setTimeout"] });
});

/** A window of the page at `hash`, loaded. */
async function page(hash) {
  const window = new Window(hash);
  await window.start();
  return window;
}

test("a first visit shows the dark theme and leaves the address", async () => {
  const window = await page();
  assert.deepEqual([window.theme, window.hash, window.asks], ["Lokyr Dark", "", false]);
  mock.timers.tick(1000);
  await turns(100);
  window.type("accent", "red");
  mock.timers.tick(1000);
  await reached(window, /toml=/);
  assert.deepEqual([window.length, window.written.length], [1, 1]);
  assert.match(window.hash, /^#theme=Lokyr\+Dark&toml=/);
});

test("an edit is in the address once it pauses, and a reload gives it back", async () => {
  const window = await page("#theme=Nord");
  window.type("accent", "red / 40%");
  assert.equal(window.asks, true);
  mock.timers.tick(299);
  assert.equal(window.hash, "#theme=Nord");
  mock.timers.tick(1);
  await reached(window, EDITED);
  assert.deepEqual([window.asks, window.length], [false, 1]);
  await window.start();
  assert.deepEqual([window.theme, window.value("accent")], ["Nord", "red / 40%"]);
  assert.equal(window.element("editor-reset").hidden, false);
});

test("going back gives the theme before as its edits left it, after a reload too", async () => {
  const window = await page("#theme=Nord");
  // Chosen before the edit pauses.
  window.type("accent", "red");
  window.choose("Dracula");
  await reached(window, /^#theme=Dracula$/);
  assert.deepEqual([window.length, window.asks], [2, false]);
  window.go(-1);
  assert.match(window.hash, EDITED);
  await until(() => window.theme === "Nord");
  assert.equal(window.value("accent"), "red");
  window.go(1);
  await until(() => window.theme === "Dracula");
  await window.start();
  assert.equal(window.theme, "Dracula");
  window.go(-1);
  await until(() => window.theme === "Nord");
  assert.equal(window.value("accent"), "red");
});

test("going back twice at once comes to the theme of the second address", async () => {
  const window = await page("#theme=Nord");
  window.choose("Dracula");
  // Its link takes longer to read than the one before.
  window.type("accent", "red");
  window.choose("Gruvbox Dark");
  await reached(window, /Gruvbox/);
  window.go(-1);
  await turns(1);
  window.go(-1);
  await until(() => window.theme === "Nord");
  await turns(100);
  assert.deepEqual([window.theme, window.hash], ["Nord", "#theme=Nord"]);
});

test("one's own theme is the same one back in the history", async () => {
  const window = await page();
  window.drop(new File(['[theme]\nname = "Mine"\nextends = "Nord"\n'], "Mine.toml"));
  await until(() => window.theme === "Mine");
  window.type("accent", "red");
  window.choose("Nord");
  await reached(window, /^#theme=Nord$/);
  const { themes } = window;
  window.go(-1);
  await until(() => window.theme === "Mine");
  assert.deepEqual([window.value("accent"), window.themes], ["red", themes]);
  // What it was at first is known still.
  window.element("editor-reset").tell("click");
  assert.equal(window.value("accent"), "");
});

test("a link to a theme shows it as it is, whatever its edits", async () => {
  const window = await page("#theme=Nord");
  window.type("accent", "red");
  mock.timers.tick(300);
  await reached(window, EDITED);
  window.open("#theme=Nord");
  await until(() => window.value("accent") === "");
  window.go(-1);
  await until(() => window.value("accent") === "red");
});

test("an address of no theme gives way to the theme's own", async () => {
  const window = await page("#theme=Nord");
  window.type("accent", "red");
  mock.timers.tick(300);
  await reached(window, EDITED);
  window.open("#main");
  await reached(window, EDITED);
  assert.deepEqual([window.theme, window.value("accent"), window.answer], ["Nord", "red", ""]);
  window.open("#toml=%%%");
  await reached(window, EDITED);
  assert.match(window.answer, /^The link's theme did not open\. It is cut short/);
  assert.equal(window.value("accent"), "red");
});

test("a link that does not open at first stays in the address", async () => {
  const window = await page("#theme=Nowhere");
  assert.deepEqual([window.theme, window.hash], ["Lokyr Dark", "#theme=Nowhere"]);
  assert.match(window.answer, /no theme Nowhere/);
});

test("a link and a file wait for the themes of the collection", async () => {
  const window = new Window();
  let give;
  await window.load({ collection: new Promise((done) => (give = done)) });
  await until(() => !window.element("editor").hidden);
  window.open("#theme=Nord");
  window.drop(new File(['[theme]\nname = "Mine"\nextends = "Dracula"\n'], "Mine.toml"));
  assert.equal(window.theme, "Lokyr Dark");
  give();
  await until(() => window.theme === "Mine");
  assert.equal(window.answer, "");
  await reached(window, /^#toml=/);
  window.go(-1);
  await until(() => window.theme === "Nord");
});

test("leaving asks while an edit is in no address nor file", async () => {
  const window = await page();
  const comments = Array.from({ length: 9000 }, (_, at) => `# ${Math.sin(at)}`).join("\n");
  window.drop(new File([`${held.Nord.replace('"Nord"', '"Large"')}\n${comments}`], "Large.toml"));
  await until(() => window.theme === "Large");
  assert.equal(window.asks, false);
  // Too large for a link, which its address tells nothing of.
  window.type("accent", "red");
  window.choose("Nord");
  await reached(window, /^#theme=Nord$/);
  assert.equal(window.asks, true);
  window.go(-1);
  await until(() => window.theme === "Large");
  assert.deepEqual([window.hash, window.value("accent")], ["", "red"]);
  window.element("editor-download").tell("click");
  assert.equal(document.clicked.getAttribute("download"), "Large.toml");
  assert.equal(window.asks, false);
});

test("a download tells its file's name, and what Lokyr makes of it", async () => {
  const window = await page();
  const download = () => {
    window.element("editor-download").tell("click");
    return [document.clicked.getAttribute("download"), window.answer];
  };
  assert.match(download()[1], /Lokyr has a theme of this name/);
  window.drop(
    new File([held.Nord], "harbor.toml"),
    new File(['[theme]\nname = "Nord"\nextends = "harbor"\n'], "my-nord.toml"),
  );
  await until(() => window.theme === "Nord");
  const [file, answer] = download();
  assert.deepEqual([file, answer.includes("a theme of this name")], ["my-nord.toml", false]);
  assert.match(answer, /^Your browser saves it as my-nord\.toml\. Lokyr calls a theme by its file's name\.It extends harbor: /);
});

test("a browser that compresses no text tells so", async () => {
  const window = new Window();
  const { CompressionStream } = globalThis;
  mock.method(console, "error", () => {});
  delete globalThis.CompressionStream;
  try {
    await window.load();
    await until(() => window.element("editor-state").textContent.includes("did not start"));
  } finally {
    globalThis.CompressionStream = CompressionStream;
    mock.restoreAll();
  }
  assert.equal(window.element("editor").hidden, true);
});
