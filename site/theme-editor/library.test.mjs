// The page's themes and their links, against the module that `cargo xtask
// check-theme-editor` makes in the folder that LOKYR_THEME_EDITOR names; and
// the themes that the page makes, which this writes into its `made` folder
// for the app to resolve.
import assert from "node:assert/strict";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";

import { COLORS } from "./edit.mjs";
import { fileName, Library, MOST_BYTES, MOST_LINK } from "./library.mjs";
import { open, ThemeError } from "./themes.mjs";

const folder = process.env.LOKYR_THEME_EDITOR;
assert.ok(folder, "run by `cargo xtask check-theme-editor`");
const themes = await open(readFileSync(join(folder, "themes.wasm")));
const held = JSON.parse(readFileSync(join(folder, "themes.json"), "utf8"));

/** The page's themes, as it starts. */
function library() {
  const made = new Library(themes);
  made.hold(held);
  return made;
}

const toml = (name, text) => new File([text], `${name}.toml`);
const extending = (name, base, more = "") => `[theme]\nname = "${name}"\nextends = "${base}"\n${more}`;

/** An `.itermcolors` file of each of `suffixes`, as ` (Light)`. */
function itermcolors(suffixes = [""]) {
  const color = (at) =>
    ["Red", "Green", "Blue"]
      .map((part, by) => `<key>${part} Component</key><real>${((at * 5 + by * 3) % 16) / 15}</real>`)
      .join("");
  const names = [...Array(16).keys()].map((at) => `Ansi ${at}`);
  const keys = suffixes.flatMap((suffix) =>
    [...names, "Background", "Foreground"].map(
      (name, at) => `<key>${name} Color${suffix}</key><dict>${color(at)}</dict>`,
    ),
  );
  return `<?xml version="1.0" encoding="UTF-8"?>\n<plist version="1.0"><dict>${keys.join("")}</dict></plist>`;
}

/** Opens `files`, none of which is refused. */
async function opened(page, ...files) {
  const { opened, refused } = await page.open(files);
  assert.deepEqual(refused, []);
  return opened;
}

/** Why the one file of `file` is refused. */
async function refusal(page, file) {
  const before = page.entries;
  const { opened, refused } = await page.open([file]);
  assert.deepEqual([opened, refused.length, refused[0].name], [[], 1, file.name]);
  assert.equal(page.entries, before);
  assert.ok(refused[0].error instanceof ThemeError);
  return refused[0].error.message;
}

test("the page holds Lokyr's themes and the collection's, in groups", () => {
  const page = library();
  assert.deepEqual([...new Set(page.entries.map(({ group }) => group))].sort(), ["Dark", "Light", "Lokyr"]);
  const own = page.entries.filter(({ group }) => group === "Lokyr").map(({ name }) => name);
  assert.deepEqual(own, ["Lokyr Light", "Lokyr Dark"]);
  assert.equal(page.held("Dracula").group, "Dark");
  assert.equal(page.held("Dracula").isEdited, false);
});

test("a file opens as the reader's, of its own name or of its file's", async () => {
  const page = library();
  const [dracula] = await opened(page, toml("anything", held.Dracula));
  assert.deepEqual([dracula.name, dracula.group, dracula.isOwn], ["Dracula", "Yours", true]);
  assert.notEqual(page.held("Dracula"), dracula);
  const unnamed = `${held.Dracula.replace(/^name = .*\n/m, "")}\n[nowhere]\nbg = "nowhere"\n`;
  const [mine] = await opened(page, toml("Mine — 你好", unnamed));
  assert.deepEqual([mine.name, mine.theme.name], ["Mine — 你好", "Mine — 你好"]);
  // A problem's line is the file's.
  const line = unnamed.split("\n").indexOf('bg = "nowhere"') + 1;
  assert.deepEqual(mine.problems.map((each) => each.line), [line]);
  const [one] = await opened(page, new File([itermcolors()], "Harbor.itermcolors"));
  assert.deepEqual([one.name, one.group], ["Harbor", "Yours"]);
  const both = await opened(page, new File([itermcolors([" (Light)", " (Dark)"])], "Pair.ITERMCOLORS"));
  assert.deepEqual(both.map(({ name }) => name), ["Pair (Light)", "Pair (Dark)"]);
});

test("a file of a name there already takes the place of one that no edit changed", async () => {
  const page = library();
  const [first] = await opened(page, toml("Mine", extending("Mine", "Dracula")));
  const [second] = await opened(page, toml("Mine", extending("Mine", "Nord")));
  assert.ok(!page.entries.includes(first));
  second.edited.set("accent", "red");
  const [third] = await opened(page, toml("Mine", extending("Mine", "Dracula")));
  assert.ok(page.entries.includes(second) && page.entries.includes(third));
});

test("a file that is no theme, or too large, is refused, and nothing changes", async () => {
  const page = library();
  assert.match(await refusal(page, new File(["a"], "notes.txt")), /`\.toml` or an `\.itermcolors`/);
  assert.match(await refusal(page, new File(["a"], ".toml")), /`\.toml` or an `\.itermcolors`/);
  assert.match(await refusal(page, toml("Mine", "[terminal]\nbackground = 1\n")), /a color is a string/);
  assert.match(await refusal(page, toml("Mine", new Uint8Array([0x61, 0xff]))), /UTF-8/);
  assert.match(await refusal(page, new File(["<plist>"], "Mine.itermcolors")), /./);
  assert.match(await refusal(page, toml("Mine", extending("Mine", "Nowhere"))), /`Nowhere`.*open that/);
  assert.match(await refusal(page, toml("Mine", extending("Mine", "Mine"))), /`Mine`/);
  // One past the bound is not read.
  const large = { name: "Large.toml", size: MOST_BYTES + 1, arrayBuffer: () => assert.fail("read") };
  assert.match(await refusal(page, large), /1024 KiB at most/);
  const gone = { name: "Gone.toml", size: 1, arrayBuffer: () => Promise.reject(new Error("gone")) };
  assert.match(await refusal(page, gone), /cannot be read/);
});

test("files that extend one another open in any order", async () => {
  const page = library();
  const files = [
    toml("C", `${extending("C", "B")}\n[interface]\naccent = "#010203"\n`),
    toml("Lost", extending("Lost", "Nowhere")),
    toml("B", extending("B", "A")),
    toml("A", held.Nord.replace('name = "Nord"', 'name = "A"')),
  ];
  const { opened, refused } = await page.open(files);
  assert.deepEqual(opened.map(({ name }) => name), ["A", "B", "C"]);
  assert.deepEqual(refused.map(({ name }) => name), ["Lost.toml"]);
  assert.deepEqual(opened[2].theme.terminal, page.held("Nord").theme.terminal);
  assert.deepEqual(page.extendedBy(opened[2]), ["B", "A"]);
  // One of a held theme needs no other file.
  const [mine] = (await page.open([toml("Mine", extending("Mine", "Nord"))])).opened;
  assert.deepEqual([Object.keys(mine.bases), page.extendedBy(mine)], [["Nord"], []]);
});

test("a theme is known by its file's name, whatever its own", async () => {
  const page = library();
  const night = held.Nord.replace('name = "Nord"', 'name = "Harbor at Night"');
  const files = [
    toml("over", extending("Over", "harbor")),
    toml("harbor", night),
    toml("lost", extending("Lost", "Harbor at Night")),
  ];
  const { opened: found, refused } = await page.open(files);
  assert.deepEqual(found.map(({ name }) => name), ["Harbor at Night", "Over"]);
  assert.deepEqual(refused.map(({ name }) => name), ["lost.toml"]);
  assert.deepEqual(page.extendedBy(found[1]), ["harbor"]);

  // A copy of another file's name, which the theme that it extends has.
  const text = extending("Nord", "Nord", '[terminal]\ncursor = "#ff0000"\n');
  const [mine] = await opened(page, toml("my-nord", text));
  assert.deepEqual([mine.name, mine.theme.terminal.cursor], ["Nord", "#ff0000"]);
  assert.deepEqual([mine.edited.file, page.extendedBy(mine)], ["my-nord", []]);
  const link = await page.link(mine);
  assert.match(link, /^file=my-nord&toml=[\w-]+$/);
  const theirs = await library().follow(link);
  assert.deepEqual([theirs.edited.file, theirs.theme], ["my-nord", mine.theme]);
  assert.throws(() => mine.edited.rename("nord "), ThemeError);
  // Of no edit but the case of its name, which is another file's name no more.
  assert.deepEqual([mine.edited.isChanged, mine.edited.file], [false, "my-nord"]);
  mine.edited.rename("Mine");
  assert.equal(mine.edited.file, "Mine");
  mine.edited.reset("name");
  assert.deepEqual([mine.name, mine.edited.file], ["Nord", "my-nord"]);
});

test("a theme that extends one of its own file's name is refused", async () => {
  const page = library();
  assert.match(await refusal(page, toml("nord", extending("Mine", "Nord"))), /can't have the name.*`Nord`/);
  await opened(page, toml("B", extending("B", "Nord")));
  const [a] = await opened(page, toml("A", extending("A", "B")));
  assert.match(await refusal(page, toml("Nord", extending("C", "A"))), /can't have the name.*`Nord`/);
  assert.throws(() => a.edited.rename("B"), /can't have the name/);
  // So is one of a link that tells no file's name but the theme's.
  const [mine] = await opened(page, toml("my-nord", extending("Nord", "Nord")));
  const link = new URLSearchParams(await page.link(mine));
  link.delete("file");
  await assert.rejects(library().follow(`${link}`), /can't have the name.*`Nord`/);
});

test("a theme of the reader's comes before the page's own of its name", async () => {
  const page = library();
  const [nord] = await opened(page, toml("Nord", held.Nord.replace(/^cursor = .*$/m, 'cursor = "#ff0000"')));
  const [mine] = await opened(page, toml("Mine", extending("Mine", "Nord")));
  assert.equal(mine.theme.terminal.cursor, "#ff0000");
  assert.deepEqual([mine.bases.Nord, page.extendedBy(mine)], [nord.text, ["Nord"]]);
  assert.ok(page.replaces("Nord.toml") && page.replaces("lokyr dark.toml"));
  assert.ok(!page.replaces("Mine.toml") && !page.replaces("Nord"));
});

test("a link gives the theme back as its edits left it", async () => {
  const page = library();
  const nord = page.held("Nord");
  assert.equal(await page.link(nord), "theme=Nord");
  assert.equal(await page.follow("theme=Nord"), nord);
  assert.equal(await page.follow(""), null);
  nord.edited.set("accent", "red / 40%");
  nord.edited.rename("<b>Mine & yours — 你好");
  const link = await page.link(nord);
  assert.match(link, /^theme=Nord&toml=[\w-]+$/);

  // On another page, whose Reset is the held theme's.
  const other = library();
  const got = await other.follow(link);
  assert.equal(got, other.held("Nord"));
  assert.deepEqual([got.edited.text, got.isEdited], [nord.edited.text, true]);
  got.edited.resetAll();
  assert.equal(got.edited.text, held.Nord);

  // One's own, with those of one's own that it extends.
  const files = [toml("A", extending("A", "Nord")), toml("B", extending("B", "A"))];
  const [, mine] = await opened(page, ...files);
  mine.edited.set("text", "#112233");
  const own = await page.link(mine);
  assert.match(own, /^toml=[\w-]+&bases=[\w-]+$/);
  const theirs = await library().follow(own);
  assert.deepEqual([theirs.name, theirs.group, theirs.theme], ["B", "Yours", mine.theme]);
  // Its own alone, of a theme that the page has.
  assert.match(await page.link((await opened(page, toml("C", extending("C", "Nord"))))[0]), /^toml=[\w-]+$/);
});

test("a link cut short, of no theme or past the bounds is refused", async () => {
  const page = library();
  const pack = async (text) => {
    const stream = new Blob([text]).stream().pipeThrough(new CompressionStream("deflate-raw"));
    return Buffer.from(await new Response(stream).arrayBuffer()).toString("base64url");
  };
  const before = page.entries;
  const edited = library();
  edited.held("Nord").edited.set("accent", "red");
  const link = await edited.link(edited.held("Nord"));
  for (const [each, why] of [
    [link.slice(0, -20), /cut short/],
    ["toml=%%%", /cut short/],
    ["toml=", /./],
    [`toml=${await pack(new Uint8Array([0xff]))}`, /cut short/],
    [`toml=${await pack(" ".repeat(MOST_BYTES + 1))}`, /cut short/],
    [`toml=${await pack("[theme]\nname = 1\n")}`, /name/],
    [`theme=Nord&toml=${await pack(extending("Nord", "Nowhere"))}`, /Nowhere/],
    ["theme=Nowhere", /no theme `Nowhere`/],
    [`toml=${await pack(extending("A", "B"))}&bases=${await pack("[1]")}`, /cut short/],
    [`toml=${await pack(extending("A", "B"))}&bases=${await pack("{")}`, /cut short/],
    [`toml=${await pack(extending("A", "__proto__"))}&bases=${await pack("{}")}`, /__proto__/],
  ]) {
    await assert.rejects(page.follow(each), (error) => {
      assert.ok(error instanceof ThemeError, `${each}: ${error.stack}`);
      assert.match(error.message, why, each);
      return true;
    });
  }
  assert.equal(page.entries, before);
  assert.equal(page.held("Nord").isEdited, false);
});

test("a theme too large for a link has none", async () => {
  const page = library();
  const comments = Array.from({ length: 9000 }, (_, at) => `# ${Math.sin(at)}`).join("\n");
  const [large] = await opened(page, toml("Large", `${held.Nord}\n${comments}`));
  assert.equal(await page.link(large), null);
  // Every color edited of a theme is far within.
  const { edited } = page.held("Lokyr Dark");
  for (const [at, name] of COLORS.entries()) {
    edited.set(name, `#${(at * 7919 + 0x102030).toString(16).padStart(6, "0")}80`);
  }
  assert.ok((await page.link(page.held("Lokyr Dark"))).length < MOST_LINK / 4);
});

test("a theme's file has a name that shows", () => {
  for (const [name, file] of [
    ["Dracula", "Dracula.toml"],
    ["Mine — 你好", "Mine — 你好.toml"],
    ["../../a\\b:c", "-..-a-b-c.toml"],
    ['*what?* <"a|b">~', "-what-- --a-b---.toml"],
    ["\u202Etxt.\u0000x", "txt.x.toml"],
    [" . ", "Untitled.toml"],
    ["🎨".repeat(200), `${"🎨".repeat(100)}.toml`],
  ]) {
    assert.equal(fileName(name), file);
  }
});

test("the themes that the page makes are written for the app to resolve", async () => {
  const page = library();
  const made = new Map();
  const make = ({ edited }) => {
    const { variant, terminal, tokens } = edited.theme;
    const file = fileName(edited.file);
    assert.ok(!made.has(file), file);
    // The app names a theme by its file.
    const name = file.replace(/\.toml$/, "");
    made.set(file, { name, variant, terminal, tokens });
    writeFileSync(join(folder, "made", file), edited.text);
  };
  mkdirSync(join(folder, "made"), { recursive: true });

  // Every color given, one by one, of a theme of each variant.
  for (const base of ["Lokyr Light", "Lokyr Dark", "Dracula", "Nord Light"]) {
    const entry = page.held(base);
    for (const [at, name] of COLORS.entries()) {
      entry.edited.set(name, `#${((at + 1) * 65_521).toString(16).padStart(6, "0").slice(-6)}`);
    }
    entry.edited.rename(`${base}, every color`);
    make(entry);
  }
  // Expressions, colors left to their rules, and the other appearance.
  const nord = page.held("Nord");
  nord.edited.set("accent", "mix(red, blue, 30%)");
  nord.edited.set("tabs.bar.bg", "accent / 40%");
  nord.edited.set("cursor", "");
  nord.edited.set("selection", "");
  nord.edited.vary("light");
  nord.edited.rename('Nord "你好" — 1');
  make(nord);
  // The reader's, that extend one another and a held one, and converted.
  const files = [toml("Base", extending("Base", "Dracula")), toml("Over", extending("Over", "Base"))];
  for (const [at, entry] of (await opened(page, ...files)).entries()) {
    entry.edited.set("accent", ["#aa5500", "#00aa55"][at]);
    entry.edited.set("text", "readable(accent, on: background)");
    // The app takes the file of the theme extended, not its edits in the page.
    if (entry.name === "Base") {
      entry.edited.resetAll();
    }
    make(entry);
  }
  for (const entry of await opened(page, new File([itermcolors([" (Light)", " (Dark)"])], "Pair.itermcolors"))) {
    make(entry);
  }
  // Files of other names than their themes'.
  const others = [
    toml("harbor", held.Nord.replace('name = "Nord"', 'name = "Harbor at Night"')),
    toml("over-harbor", extending("Harbor", "harbor", '[terminal]\ncursor = "#ff0000"\n')),
    toml("my-dracula", extending("Dracula", "Dracula", '[terminal]\ncursor = "#00ff00"\n')),
  ];
  for (const entry of await opened(page, ...others)) {
    make(entry);
  }
  // One carried by a link.
  const gruvbox = page.held("Gruvbox Dark");
  gruvbox.edited.set("bright-blue", "#123456");
  const carried = await library().follow(await page.link(gruvbox));
  carried.edited.rename("Carried");
  make(carried);
  writeFileSync(join(folder, "made.json"), JSON.stringify(Object.fromEntries(made)));
});
