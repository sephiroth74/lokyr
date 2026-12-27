// A theme being edited, against the module that `cargo xtask
// check-theme-editor` makes in the folder that LOKYR_THEME_EDITOR names.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";

import { COLORS, Edited, GROUPS, PALETTE, TERMINAL } from "./edit.mjs";
import { open, ThemeError } from "./themes.mjs";

const folder = process.env.LOKYR_THEME_EDITOR;
assert.ok(folder, "run by `cargo xtask check-theme-editor`");
const themes = await open(readFileSync(join(folder, "themes.wasm")));
const held = JSON.parse(readFileSync(join(folder, "themes.json"), "utf8"));
const dark = () => new Edited(themes, themes.builtins()[1].text);

test("every token is in one group, and tells what it colors and its rule", () => {
  const tokens = themes.tokens();
  const grouped = GROUPS.flatMap(([, names]) => names);
  assert.deepEqual([...grouped].sort(), tokens.map(({ name }) => name).sort());
  for (const { name, about, light, dark } of tokens) {
    assert.ok(about && light && dark, name);
  }
  assert.equal(new Set(COLORS).size, COLORS.length);
});

test("a color set shows, and what follows it does too", () => {
  const edited = new Edited(themes, held.Dracula);
  assert.equal(edited.isChanged, false);
  edited.set("accent", " ff8800 ");
  assert.equal(edited.value("accent"), "#ff8800");
  assert.equal(edited.color("accent"), "#ff8800");
  assert.equal(edited.color("list.selection.bg"), "#ff8800");
  assert.equal(edited.value("list.selection.bg"), null);
  edited.set("panel.bg", "mix(background, accent, 10%)");
  assert.equal(edited.value("panel.bg"), "mix(background, accent, 10%)");
  assert.match(edited.color("panel.bg"), /^#[0-9a-f]{6}$/);
  edited.set("bright-red", "#123456");
  assert.equal(edited.theme.terminal.palette[9], "#123456");
  assert.ok(edited.isChanged && edited.changed("accent") && !edited.changed("text"));
  assert.match(edited.text, /accent/);
});

test("a color left to its rule comes out of it", () => {
  const edited = new Edited(themes, held.Dracula);
  for (const name of COLORS) {
    assert.match(edited.color(name), /^#([0-9a-f]{6}|[0-9a-f]{8})$/, name);
  }
  assert.equal(edited.value("accent"), null);
  edited.set("cursor", "");
  assert.equal(edited.value("cursor"), null);
  assert.equal(edited.color("cursor"), edited.color("foreground"));
  edited.set("selection", "");
  assert.equal(edited.color("selection"), edited.color("field.selection"));
  for (const name of ["background", "foreground", ...PALETTE]) {
    assert.throws(() => edited.set(name, " "), /^ThemeError: A theme always gives this color/, name);
  }
  for (const { name, rule } of TERMINAL) {
    assert.equal(rule === undefined, name === "background" || name === "foreground", name);
  }
});

test("what cannot be changes nothing", () => {
  const edited = dark();
  edited.set("accent", "red");
  const { text } = edited;
  for (const [name, value, told] of [
    ["accent", "#ff", /is no color|names no color|`#ff`/],
    ["accent", "focus.ring", /name each other/],
    ["background", "red", /`red` is no color/],
    ["text", "nowhere", /`nowhere` names no color/],
  ]) {
    assert.throws(() => edited.set(name, value), told, `${name} of ${value}`);
    assert.equal(edited.text, text);
    assert.equal(edited.value("accent"), "red");
  }
  assert.throws(() => edited.rename("a/b"), ThemeError);
  assert.equal(edited.text, text);
});

test("a color picked keeps the opacity", () => {
  const edited = dark();
  edited.set("cursor.guide", "#11223344");
  edited.pick("cursor.guide", "#aabbcc");
  assert.equal(edited.value("cursor.guide"), "#aabbcc44");
  edited.set("focus.ring", "accent / 50%");
  edited.pick("focus.ring", "#aabbcc");
  assert.equal(edited.value("focus.ring"), "#aabbcc80");
  edited.pick("background", "#010203");
  assert.equal(edited.value("background"), "#010203");
  // A clear one shows, and one picked after it stays as it is.
  edited.set("pane.gap", "transparent");
  edited.pick("pane.gap", "#aabbcc");
  assert.equal(edited.value("pane.gap"), "#aabbcc");
  edited.pick("pane.gap", "#ddeeff");
  assert.equal(edited.value("pane.gap"), "#ddeeff");
});

test("the terminal's colors are opaque, whatever their opacity, but the selection's", () => {
  const edited = dark();
  for (const name of ["background", "foreground", "cursor", "bright-red", "selection", "selection-text"]) {
    edited.set(name, "#11223344");
    assert.equal(edited.color(name), name.startsWith("selection") ? "#11223344" : "#112233", name);
    assert.equal(edited.value(name), "#11223344");
  }
  // Which a color picked does not keep.
  edited.pick("background", "#445566");
  assert.equal(edited.value("background"), "#445566");
});

test("each color goes back as it was at first, and all of them", () => {
  for (const text of [themes.builtins()[0].text, held.Dracula, held["Gruvbox Dark"]]) {
    const edited = new Edited(themes, text);
    const first = COLORS.map((name) => [name, edited.value(name), edited.color(name)]);
    for (const name of COLORS) {
      edited.set(name, "#12345678");
    }
    edited.rename("Harbor — 你好");
    edited.vary(edited.theme.variant === "light" ? "dark" : "light");
    assert.ok(COLORS.every((name) => edited.changed(name)));
    assert.ok(edited.changed("name") && edited.changed("variant"));
    for (const name of [...COLORS, "name"]) {
      edited.reset(name);
      assert.ok(!edited.changed(name), name);
    }
    edited.vary(edited.theme.variant === "light" ? "dark" : "light");
    assert.equal(edited.isChanged, false);
    assert.deepEqual(COLORS.map((name) => [name, edited.value(name), edited.color(name)]), first);
    edited.set("red", "#000001");
    edited.resetAll();
    assert.equal(edited.text, text);
    assert.equal(edited.isChanged, false);
  }
});
