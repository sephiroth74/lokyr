// The fields against the module that `cargo xtask check-theme-editor` makes
// in the folder that LOKYR_THEME_EDITOR names, in a page of the few parts of
// a browser's that the fields take.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { beforeEach, mock, test } from "node:test";

import { COLORS, Edited } from "./edit.mjs";
import { Fields } from "./fields.mjs";
import { open } from "./themes.mjs";

const folder = process.env.LOKYR_THEME_EDITOR;
assert.ok(folder, "run by `cargo xtask check-theme-editor`");
const themes = await open(readFileSync(join(folder, "themes.wasm")));
const held = JSON.parse(readFileSync(join(folder, "themes.json"), "utf8"));

/** An element of a page: its attributes, its children and what it hears. */
class Element {
  children = [];
  parent = null;
  attributes = new Map();
  heard = new Map();
  hidden = false;
  value = "";
  properties = new Map();
  style = { setProperty: (name, value) => this.properties.set(name, value) };

  constructor(tag) {
    this.tag = tag;
  }
  setAttribute(name, value) {
    this.attributes.set(name, String(value));
    if (name === "value") {
      this.value = value;
    }
  }
  removeAttribute(name) {
    this.attributes.delete(name);
  }
  getAttribute(name) {
    return this.attributes.get(name) ?? null;
  }
  append(...children) {
    for (const child of children) {
      if (child instanceof Element) {
        child.parent = this;
      }
      this.children.push(child);
    }
  }
  remove() {
    this.parent.children = this.parent.children.filter((child) => child !== this);
  }
  addEventListener(name, listener) {
    this.heard.set(name, listener);
  }
  focus() {
    document.focused = this;
  }
  get textContent() {
    return this.children.map((child) => child.textContent ?? child).join("");
  }
  set textContent(text) {
    this.children = [text];
  }
  /** Every element within, itself first. */
  get all() {
    return [this, ...this.children.flatMap((child) => (child instanceof Element ? child.all : []))];
  }
  /** Hears `name`, as a browser tells it. */
  tell(name, event = {}) {
    this.heard.get(name)(event);
  }
}

globalThis.document = {
  focused: null,
  createElement: (tag) => new Element(tag),
  createElementNS: (_, tag) => new Element(tag),
};

/** The page's rooms and its fields, of Dracula, and the theme edited. */
function page() {
  const room = () => new Element("div");
  const variants = ["light", "dark"].map((variant) => {
    const radio = new Element("input");
    radio.setAttribute("value", variant);
    return radio;
  });
  const rooms = { name: room(), variants, terminal: room(), palette: room(), groups: room() };
  const told = [];
  const fields = new Fields({ rooms, tokens: themes.tokens(), on: (edited) => told.push(edited) });
  const edited = new Edited(themes, held.Dracula);
  fields.edit(edited);
  const all = [rooms.name, rooms.terminal, rooms.palette, rooms.groups].flatMap((each) => each.all);
  const find = (name, value) => all.find((each) => each.getAttribute(name) === value);
  /** Types `text` in the field `id`, and leaves it where it is `done`. */
  const type = (id, text, done = true) => {
    const input = find("id", id);
    input.value = text;
    input.tell("input");
    if (done) {
      input.tell("change");
    }
    return input;
  };
  /** The problem told of the field `id`, or `null`. */
  const problem = (id) => {
    const at = find("id", id).getAttribute("aria-describedby");
    const rows = [rooms.name, rooms.terminal, rooms.palette, rooms.groups];
    return at && rows.flatMap((each) => each.all).find((each) => each.getAttribute("id") === at).textContent;
  };
  return { rooms, fields, edited, told, all, find, type, problem };
}

beforeEach(() => {
  mock.timers.reset();
  mock.timers.enable({ apis: ["setTimeout"] });
});

test("every color has a field and a color input, each of a name of its own", () => {
  const { all, find } = page();
  const inputs = all.filter(({ tag }) => tag === "input");
  const names = inputs.map((input) => {
    const label = all.find(({ tag, attributes }) => tag === "label" && attributes.get("for") === input.getAttribute("id"));
    return input.getAttribute("aria-label") ?? label?.textContent;
  });
  assert.ok(names.every(Boolean), "a field of no name");
  assert.equal(new Set(names).size, names.length);
  assert.equal(names.length, 1 + 2 * COLORS.length);
  const buttons = all.filter(({ tag }) => tag === "button").map((each) => each.getAttribute("aria-label"));
  assert.equal(new Set(buttons).size, 1 + COLORS.length);
  // A color of its rule shows it dimmed, and one of its own its value.
  assert.deepEqual([find("id", "color-accent").value, find("id", "color-text").placeholder], ["", "foreground"]);
  assert.equal(find("id", "color-bright-red").value, "#ff6e6e");
});

test("a value shows as it is typed, and is written as the theme has it once done", () => {
  const { edited, find, type, told } = page();
  const input = type("color-background", "ABCDEF", false);
  assert.deepEqual([edited.color("background"), input.value], ["#abcdef", "ABCDEF"]);
  assert.equal(told.length, 2);
  input.tell("change");
  assert.equal(input.value, "#abcdef");
  const reset = find("aria-label", "Reset terminal background");
  assert.equal(reset.hidden, false);
  reset.tell("click", { detail: 0 });
  assert.deepEqual([input.value, reset.hidden, document.focused], ["#282a36", true, input]);
});

test("a value that cannot be tells why once typing pauses, and leaves the theme", () => {
  const { edited, find, type, problem } = page();
  const input = type("color-accent", "nowhere / 40%", false);
  assert.equal(problem("color-accent"), null);
  mock.timers.tick(2000);
  assert.match(problem("color-accent"), /^nowhere names no color/);
  assert.equal(input.getAttribute("aria-invalid"), "true");
  assert.equal(edited.value("accent"), null);
  assert.equal(find("aria-label", "Reset accent").hidden, false);
  // Another color's edit leaves it as it is typed.
  type("color-red", "#112233");
  assert.equal(input.value, "nowhere / 40%");
  input.tell("keydown", { key: "Escape" });
  assert.deepEqual([input.value, problem("color-accent"), input.getAttribute("aria-invalid")], ["", null, null]);
  // One typed whole before the pause tells nothing.
  type("color-accent", "re", false);
  type("color-accent", "red", false);
  mock.timers.tick(2000);
  assert.deepEqual([problem("color-accent"), edited.value("accent")], [null, "red"]);
});

test("a color picked, the name and the appearance change the theme", () => {
  const { edited, find, type, rooms, problem } = page();
  const picker = find("aria-label", "Pick bright red");
  picker.value = "#00ff00";
  picker.tell("input");
  assert.deepEqual([edited.color("bright-red"), find("id", "color-bright-red").value], ["#00ff00", "#00ff00"]);
  type("theme-name", "a/b");
  assert.match(problem("theme-name"), /^A theme's name/);
  type("theme-name", "<b>Mine");
  assert.deepEqual([edited.theme.name, problem("theme-name")], ["<b>Mine", null]);
  rooms.variants[0].tell("change");
  assert.equal(edited.theme.variant, "light");
  assert.deepEqual(rooms.variants.map(({ checked }) => checked), [true, false]);
});

test("each group tells how many of its colors changed, and another theme takes its place", () => {
  const { fields, type, find, rooms, problem } = page();
  const counts = () => rooms.groups.all.filter((each) => each.getAttribute("class") === "f-count").map((each) => each.textContent);
  type("color-accent", "#010203");
  type("color-text", "#ffffff");
  type("color-text", "?");
  assert.deepEqual(counts().filter(Boolean), ["2 changed"]);
  assert.ok(problem("color-text"));
  fields.edit(new Edited(themes, held.Nord));
  assert.deepEqual(counts().filter(Boolean), []);
  assert.deepEqual([find("id", "color-text").value, problem("color-text")], ["", null]);
  assert.equal(find("id", "theme-name").value, "Nord");
});
