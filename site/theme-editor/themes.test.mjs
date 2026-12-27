// The module against the app: `cargo xtask check-theme-editor` makes it, the
// themes that the page starts from and, of the app's own resolution of each,
// every token's color, in the folder that LOKYR_THEME_EDITOR names.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";

import { open, ThemeError } from "./themes.mjs";

const folder = process.env.LOKYR_THEME_EDITOR;
assert.ok(folder, "run by `cargo xtask check-theme-editor`");
const read = (name) => JSON.parse(readFileSync(join(folder, name), "utf8"));
const themes = await open(readFileSync(join(folder, "themes.wasm")));

/** A color of the app's, its components from 0 to 1, as the page writes it:
 * in single precision, as the app computes, where a component halfway between
 * two bytes is rounded as the app's is. */
function written(components) {
  const bytes = components.map((each) =>
    Math.round(Math.fround(Math.min(Math.max(each, 0), 1) * 255))
      .toString(16)
      .padStart(2, "0"),
  );
  return `#${(bytes[3] === "ff" ? bytes.slice(0, 3) : bytes).join("")}`;
}

test("every theme resolves in the page as in the app", () => {
  const texts = new Map(themes.builtins().map(({ name, text }) => [name, text]));
  for (const [name, text] of Object.entries(read("themes.json"))) {
    texts.set(name, text);
  }
  const expected = read("expected.json");
  assert.deepEqual([...texts.keys()].sort(), Object.keys(expected).sort());
  assert.ok(texts.size > 200, `${texts.size} themes`);
  const wrong = [];
  for (const [name, text] of texts) {
    const shown = themes.resolve(text);
    assert.equal(shown.name, name);
    assert.equal(shown.variant, expected[name].variant, name);
    assert.deepEqual(shown.problems, [], name);
    const tokens = Object.entries(expected[name].tokens);
    assert.ok(tokens.length > 90, `${tokens.length} tokens of ${name}`);
    assert.equal(Object.keys(shown.tokens).length, tokens.length, name);
    for (const [token, color] of tokens) {
      if (shown.tokens[token] !== written(color)) {
        wrong.push(`${name}: ${token} ${shown.tokens[token]}, not ${written(color)}`);
      }
    }
  }
  assert.deepEqual(wrong, []);
});

test("a key is set and taken away in the text", () => {
  const [, { text }] = themes.builtins();
  const edited = themes.set(text, "tabs.bar.bg", "red / 50%");
  assert.match(edited, /tabs\.bar\.bg" = "red \/ 50%"/);
  assert.equal(
    themes.resolve(edited).tokens["tabs.bar.bg"],
    `${themes.resolve(text).terminal.palette[1]}80`,
  );
  assert.doesNotMatch(themes.unset(edited, "tabs.bar.bg"), /tabs\.bar\.bg" =/);
});

test("a text of a theme that the page holds tells which", () => {
  const text = '[theme]\nname = "Mine — 你好"\nextends = "Dracula"\n';
  assert.equal(themes.extended(text), "Dracula");
  assert.throws(() => themes.resolve(text), /there is no theme `Dracula`/);
  const dracula = read("themes.json").Dracula;
  const shown = themes.resolve(text, { Dracula: dracula });
  assert.equal(shown.name, "Mine — 你好");
  assert.deepEqual(shown.tokens, themes.resolve(dracula).tokens);
});

test("an error tells its place", () => {
  assert.throws(
    () => themes.resolve('[terminal]\nbackground = "red"\n'),
    (error) => error instanceof ThemeError && error.line === 2 && error.column === 14,
  );
  assert.throws(() => themes.itermcolors(new Uint8Array([1, 2, 3]), "Mine"), ThemeError);
});

test("the module goes on after a trap, of a memory of its own", () => {
  const { Instance } = WebAssembly;
  let started = 0;
  WebAssembly.Instance = class extends Instance {
    constructor(module) {
      super(module);
      started += 1;
    }
  };
  try {
    // More bytes than its memory holds.
    assert.throws(() => themes.itermcolors({ length: 0xffffffff }, "Mine"), WebAssembly.RuntimeError);
  } finally {
    WebAssembly.Instance = Instance;
  }
  assert.equal(started, 1);
  assert.equal(themes.builtins().length, 2);
});
