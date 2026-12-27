// The preview's colors, against the styles that draw them: `cargo xtask
// check-theme-editor` runs them, of the folder of the module and the themes,
// which `LOKYR_THEME_EDITOR` names.

import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { join } from "node:path";
import { test } from "node:test";

import { contrast, over, properties } from "./preview.mjs";
import { open } from "./themes.mjs";

const folder = process.env.LOKYR_THEME_EDITOR;
assert.ok(folder, "LOKYR_THEME_EDITOR names the folder of the module and the themes");
const themes = await open(await readFile(join(folder, "themes.wasm")));
const [light, dark] = themes.builtins();
const theme = themes.resolve(dark.text);

test("every color of a theme shows in the preview, and the preview names no other", async () => {
  const styles = await readFile(new URL("editor.css", import.meta.url), "utf8");
  const drawn = new Set(styles.match(/--(?:theme|terminal)-[a-z0-9-]+(?=\))/g));
  const given = new Set(properties(theme).map(([name]) => name));
  assert.deepEqual([...given].filter((name) => !drawn.has(name)), [], "colors that show nowhere");
  assert.deepEqual([...drawn].filter((name) => !given.has(name)), [], "colors of no theme");
});

test("a color of the terminal that a theme does not give is the app's in its place", () => {
  const { terminal, tokens } = theme;
  const [background, foreground] = [terminal.background, terminal.foreground];
  const { palette } = terminal;
  const bare = new Map(properties({ terminal: { background, foreground, palette }, tokens }));
  assert.equal(bare.get("--terminal-cursor"), foreground);
  assert.equal(bare.get("--terminal-selection"), tokens["field.selection"]);
  assert.equal(bare.get("--terminal-7"), palette[7]);

  const own = new Map(
    properties({
      terminal: {
        background,
        foreground,
        palette,
        cursor: "#f1f2f3",
        selection: "#070809",
        "selection-text": "#0a0b0c",
      },
      tokens,
    }),
  );
  assert.equal(own.get("--terminal-cursor"), "#f1f2f3");
  assert.equal(own.get("--terminal-selection"), "#070809");
  assert.equal(own.get("--terminal-selection-text"), "#0a0b0c");
});

test("the terminal's colors are drawn opaque, but the selection's", () => {
  const { tokens } = theme;
  const palette = theme.terminal.palette.map(() => "#10203040");
  const terminal = {
    background: "#01020304",
    foreground: "#f0f0f040",
    cursor: "#ff880000",
    selection: "#30303080",
    palette,
  };
  const colors = new Map(properties({ terminal, tokens }));
  const drawn = ["background", "foreground", "cursor", "selection", "15"];
  assert.deepEqual(
    drawn.map((name) => colors.get(`--terminal-${name}`)),
    ["#010203", "#f0f0f0", "#ff8800", "#30303080", "#102030"],
  );
});

test("the cursor stands apart from its row, whose color its text takes", () => {
  const cursor = (cursor, foreground, guide) => {
    const selection = "#303030";
    const terminal = { background: "#101010", foreground, palette: [], cursor, selection };
    const colors = new Map(properties({ terminal, tokens: { "cursor.guide": guide } }));
    return [colors.get("--terminal-cursor"), colors.get("--terminal-cursor-text")];
  };
  assert.deepEqual(cursor("#ff8800", "#eeeeee", "#ffffff00"), ["#ff8800", "#101010"]);
  // As its row: the text's color, or black where that is as near.
  assert.deepEqual(cursor("#f0bb6d", "#202020", "#f0bb6d"), ["#202020", "#f0bb6d"]);
  assert.deepEqual(cursor("#f0bb6d", "#c5e6ac", "#f0bb6d"), ["#000000", "#f0bb6d"]);
  assert.equal(over("#ffffff80", "#000000"), "#808080");
});

test("selected text keeps its color where it reads on the selection", () => {
  const { palette } = theme.terminal;
  const text = (foreground, background, selection) => {
    const terminal = { background, foreground, palette, selection };
    const tokens = { "cursor.guide": "#00000000" };
    return new Map(properties({ terminal, tokens })).get("--terminal-selection-text");
  };
  assert.equal(contrast("#000000", "#ffffff"), 21);
  assert.equal(text("#ffffff", "#000000", "#333333"), "#ffffff");
  assert.equal(text("#ffffff", "#000000", "#eeeeee"), "#000000");
  // On both sides of a contrast of 3.
  assert.equal(text("#888888", "#000000", "#ffffff"), "#888888");
  assert.equal(text("#999999", "#000000", "#ffffff"), "#000000");
  // Neither reads: whichever reads better.
  assert.equal(text("#999999", "#777777", "#707070"), "#999999");
  assert.equal(text("#999999", "#777777", "#909090"), "#777777");
});

test("every theme held gives each color of the preview", async () => {
  const held = JSON.parse(await readFile(join(folder, "themes.json"), "utf8"));
  for (const text of [light.text, ...Object.values(held)]) {
    for (const [name, color] of properties(themes.resolve(text))) {
      assert.match(color, /^#(?:[0-9a-f]{6}|[0-9a-f]{8})$/, name);
    }
  }
});
