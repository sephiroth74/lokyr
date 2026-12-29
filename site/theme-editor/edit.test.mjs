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

test("a color of the theme taken goes in by its name, or as it is where names cannot", () => {
  const edited = dark();
  edited.take("tabs.bar.bg", "red");
  assert.equal(edited.value("tabs.bar.bg"), "red");
  // Of the opacity that it had, in its rule or in its color.
  edited.take("cursor.guide", "accent");
  assert.equal(edited.value("cursor.guide"), "accent / 10%");
  edited.set("panel.border", "#11223380");
  edited.take("panel.border", "blue");
  assert.equal(edited.value("panel.border"), "blue / 50%");
  // A clear one shows.
  edited.set("tabs.inactive.bg", "transparent");
  edited.take("tabs.inactive.bg", "green");
  assert.equal(edited.value("tabs.inactive.bg"), "green");
  edited.take("cursor", "accent");
  assert.equal(edited.value("cursor"), edited.color("accent"));
});

test("the opacity changes, and leaves what it is of", () => {
  const edited = dark();
  const faded = (value, percent) => {
    edited.set("annotation", value);
    edited.fade("annotation", percent);
    assert.equal(edited.opacity("annotation"), percent, `${value} at ${percent}%`);
    return edited.value("annotation");
  };
  assert.equal(faded("red", 40), "red / 40%");
  assert.equal(faded("red / 40%", 7), "red / 7%");
  assert.equal(faded("mix(red, blue, 10%) / 40% / 30%", 100), "mix(red, blue, 10%)");
  assert.equal(faded("mix(red / 50%, blue, 10%)", 0), "mix(red / 50%, blue, 10%) / 0%");
  assert.equal(faded("separator", 100), "separator / 100%");
  assert.equal(faded("#112233", 50), "#11223380");
  assert.equal(faded("#11223380", 100), "#112233");
  assert.equal(faded("#112233 / 20%", 60), "#11223399");
  assert.equal(faded("transparent", 30), "#0000004d");
  for (let percent = 0; percent <= 100; percent++) {
    faded("#445566", percent);
  }
  // Of its rule's expression, where it has no value of its own.
  assert.equal(edited.opacity("cursor.guide"), 10);
  edited.fade("cursor.guide", 25);
  assert.equal(edited.value("cursor.guide"), "foreground / 25%");
  edited.set("selection", "");
  edited.fade("selection", 50);
  assert.equal(edited.value("selection"), `${edited.color("field.selection")}80`);
  assert.deepEqual(COLORS.filter((name) => !edited.fades(name)), ["background", "foreground", "cursor", ...PALETTE]);
});

test("a token's followers are those that it cannot name", () => {
  const own = new Edited(themes, held.Dracula);
  const ruled = dark();
  ruled.set("selection", "");
  ruled.set("tabs.hover.bg", "first(red, tooltip.fg, on: annotation, at: 3)");
  for (const edited of [own, ruled]) {
    for (const name of ["accent", "text", "field.selection", "annotation", "button.default.bg", "keycap.fg"]) {
      const refused = COLORS.filter((other) => {
        const { text } = edited;
        const tried = new Edited(themes, text);
        try {
          tried.set(name, other);
          return false;
        } catch (error) {
          // The selected text's color has no name.
          return !/names no color/.test(error.message);
        }
      });
      assert.deepEqual([...edited.followers(name)].sort(), refused.sort(), name);
    }
  }
  assert.ok(own.followers("text").has("separator"));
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
