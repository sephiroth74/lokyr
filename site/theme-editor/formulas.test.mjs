// The formulas against the module that `cargo xtask check-theme-editor` makes
// in the folder that LOKYR_THEME_EDITOR names, and what can go at a caret.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";

import "./dom.test.mjs";
import { Edited } from "./edit.mjs";
import { complete, FORMULAS, NESTED, nextArgument, placed, written } from "./formulas.mjs";
import { open } from "./themes.mjs";

const folder = process.env.LOKYR_THEME_EDITOR;
assert.ok(folder, "run by `cargo xtask check-theme-editor`");
const themes = await open(readFileSync(join(folder, "themes.wasm")));
const dark = () => new Edited(themes, themes.builtins()[1].text);

const NAMES = [
  ...["background", "foreground", "red", "blue", "bright-blue"].map((name) => ({
    name,
    about: `The terminal's ${name}`,
  })),
  { name: "accent", about: "What is chosen", isToken: true },
  { name: "tabs.active.bg", about: "The tab that shows", isToken: true },
];

/** `text` of its caret `|`, or of a selection between two, and that place. */
function marked(text) {
  const [before, chosen, after] = text.split("|");
  return after === undefined
    ? [before + chosen, before.length, before.length]
    : [before + chosen + after, before.length, before.length + chosen.length];
}

/** The options at the caret of `text`, each how it shows and the text that it
 * makes, marked as `marked` reads it. */
function options(text) {
  const { at, options, best } = complete(...marked(text), NAMES);
  const makes = ({ text, select }) =>
    select ? `${text.slice(0, select[0])}|${text.slice(...select)}|${text.slice(select[1])}` : text;
  return {
    at: at && `${at.formula.name} ${at.formula.parts[at.part].shows}`,
    shown: options.map(({ shows }) => shows),
    made: options.map(makes),
    best: best === null ? null : options[best].shows,
  };
}

test("the formulas are the app's, and each example is a color of every token", () => {
  const edited = dark();
  let told;
  try {
    edited.set("accent", "nothing(red)");
  } catch (error) {
    told = [...error.message.matchAll(/`(\w+)`/g)].map(([, name]) => name).slice(1);
  }
  assert.deepEqual(["/", ...told], FORMULAS.map(({ name }) => name));
  for (const { example, about, parts = [], sample } of [...FORMULAS, NESTED]) {
    for (const token of themes.tokens()) {
      assert.match(edited.tried(token.name, example) ?? "", /^#/, `${token.name} of ${example}`);
    }
    assert.ok(about && parts.every((part) => part.about), example);
    // It shows the colors that it is of.
    const { of, on = [] } = sample;
    assert.ok(of.concat(on).every((name) => example.includes(name)), example);
  }
  assert.deepEqual(
    FORMULAS.map((formula) => written(formula).map(({ text }) => text).join("")),
    ["X / N%", "mix(X, Y, N%)", "readable(X, on: Y)", "contrasting(X)", "first(X, Y, …, on: Z, at: R)"],
  );
});

test("a word finds the colors and the formulas that it begins, or that say it", () => {
  assert.deepEqual(options("|").shown.slice(0, 5), [
    ...FORMULAS.slice(1).map(({ example }) => example),
    "background",
  ]);
  assert.equal(options("|").best, null);
  assert.deepEqual(options("bl|"), {
    at: null,
    shown: ["blue", "bright-blue"],
    made: ["blue", "bright-blue"],
    best: "blue",
  });
  assert.deepEqual(options("Act|").shown, ["tabs.active.bg"]);
  assert.deepEqual(options("shows|").shown, ["tabs.active.bg"]);
  assert.deepEqual(options("re|").shown, ["red", "readable(bright-black, on: background)"]);
  // A word is taken whole, and one that is whole stays as it is.
  assert.deepEqual(options("mix(acc|zz, red, 5%)").made, ["mix(accent, |red|, 5%)"]);
  assert.deepEqual(options("blue|"), {
    at: null,
    shown: ["/ 50%", "bright-blue"],
    made: ["blue / |50%|", "bright-blue"],
    best: null,
  });
  assert.deepEqual(options("#ff8800|").made, ["#ff8800 / |50%|"]);
  assert.deepEqual([options("#ff|").shown, options("nowhere|").shown], [[], []]);
});

test("a formula goes in whole, and each part of it is chosen in turn", () => {
  const step = (text, shows) => {
    const { shown, made } = options(text);
    assert.ok(shown.includes(shows), `${shows} at ${text}: ${shown}`);
    return made[shown.indexOf(shows)];
  };
  let text = step("m|", "mix(background, foreground, 10%)");
  assert.equal(text, "mix(|background|, foreground, 10%)");
  // Return leaves what is there, and goes on.
  assert.deepEqual([options(text).best, options(text).at], ["background", "mix X"]);
  text = step(text, "accent");
  assert.equal(text, "mix(accent, |foreground|, 10%)");
  assert.equal(options(text).at, "mix Y");
  text = step(text, "red");
  assert.equal(text, "mix(accent, red, |10%|)");
  assert.deepEqual([options(text).best, options(text).at], ["10%", "mix N%"]);
  assert.equal(step(text, "40%"), "mix(accent, red, 40%)");

  text = step("|", FORMULAS[4].example);
  for (const [at, shows] of [
    ["first X", "red"],
    ["first Y", "accent"],
    ["first …", "foreground"],
    ["first on: Z", "background"],
    ["first at: R", "4.5"],
  ]) {
    assert.equal(options(text).at, at);
    text = step(text, shows);
  }
  assert.equal(text, "first(red, accent, foreground, on: background, at: 4.5)");
  // One within another goes on to the one around it.
  assert.equal(step("mix(mix(red, blue, |10%|), red, 5%)", "20%"), "mix(mix(red, blue, 20%), |red|, 5%)");
});

test("one typed by hand is ended, and an opacity goes after a color", () => {
  assert.deepEqual(options("mix(red|").made.slice(0, 2), ["mix(red / |50%|", "mix(red, |foreground|, 10%)"]);
  assert.deepEqual(options("mix(red, blue, 4|"), {
    at: "mix N%",
    shown: ["4%", "40%"],
    made: ["mix(red, blue, 4%", "mix(red, blue, 40%"],
    best: "4%",
  });
  assert.deepEqual(options("mix(red, blue, 40%|").made, ["mix(red, blue, 40%)"]);
  assert.deepEqual(options("mix(red, blue, 40%) |").made, ["mix(red, blue, 40%) / |50%|"]);
  assert.deepEqual(options("readable(red, |").made, ["readable(red, on: |background|"]);
  assert.ok(options("readable(red, on: |").shown.includes("accent"));
  assert.deepEqual(options("first(red, |").made.slice(0, 2), ["first(red, on: |background|", "first(red, at: |3|"]);
  assert.deepEqual(options("first(red, on: blue, at: 3|").made, ["first(red, on: blue, at: 3)"]);
  assert.equal(options("red / |").at, "/ N%");
  assert.deepEqual(options("red / 90|").shown, ["90%"]);
  // Nothing after an opacity, nor in what no formula reads.
  assert.deepEqual([options("red / 50% |").shown, options("mix(red| / 5%, blue, 1%)").made], [[], []]);
  assert.equal(options("nope(|").at, null);
  assert.equal(options("mix(red, blue, 10%, |").at, null);
});

test("an example goes where the caret is if it can, or in place of all", () => {
  const [fade, mix, readable] = FORMULAS;
  const put = (formula, text) => {
    const { text: whole, select } = placed(formula, ...marked(text), NAMES);
    return `${whole.slice(0, select[0])}|${whole.slice(...select)}|${whole.slice(select[1])}`;
  };
  assert.equal(put(mix, "|"), "mix(|background|, foreground, 10%)");
  assert.equal(put(mix, "|accent|"), "mix(|background|, foreground, 10%)");
  assert.equal(put(mix, "accent|"), "mix(|background|, foreground, 10%)");
  assert.equal(
    put(readable, "mix(red, |blue|, 10%)"),
    "mix(red, readable(|bright-black|, on: background), 10%)",
  );
  assert.equal(put(readable, "mix(red, |"), "mix(red, readable(|bright-black|, on: background)");
  assert.equal(put(NESTED, "red|"), "mix(|yellow|, red, 50%) / 60%");
  // An opacity goes after the color that is there.
  assert.equal(put(fade, "|accent|"), "accent / |50%|");
  assert.equal(put(fade, "mix(red|, blue, 10%)"), "mix(red / |50%|, blue, 10%)");
  assert.equal(put(fade, "|"), "|foreground| / 50%");
  assert.equal(put(fade, "red / 20%|"), "|foreground| / 50%");
});

test("the next argument is found past the functions within", () => {
  const next = (text) => {
    const [whole, at] = marked(text);
    const place = nextArgument(whole, at);
    return place && whole.slice(...place);
  };
  assert.equal(next("mix(red|, mix(a, b, 1%), 10%)"), "mix(a, b, 1%)");
  assert.equal(next("readable(red|, on: blue)"), "blue");
  assert.equal(next("mix(red, blue, 10%|)"), null);
  assert.equal(next("mix(re|d"), null);
});
