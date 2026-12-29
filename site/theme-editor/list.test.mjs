// The themes' list against the module that `cargo xtask check-theme-editor`
// makes in the folder that LOKYR_THEME_EDITOR names, in a page of the few
// parts of a browser's that it takes.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";

import { Element } from "./dom.test.mjs";
import { Library } from "./library.mjs";
import { List } from "./list.mjs";
import { open } from "./themes.mjs";

const folder = process.env.LOKYR_THEME_EDITOR;
assert.ok(folder, "run by `cargo xtask check-theme-editor`");
const themes = await open(readFileSync(join(folder, "themes.wasm")));
const held = JSON.parse(readFileSync(join(folder, "themes.json"), "utf8"));

/** The parts of the page that the list takes. */
function parts() {
  const [input, popup, room, none] = ["input", "div", "div", "p"].map((tag) => new Element(tag));
  popup.append(room, none);
  popup.hidden = true;
  return { input, popup, room, none };
}

/** The list on Nord, and what it told. */
function page() {
  const library = new Library(themes);
  library.hold(held);
  const { input, popup, room, none } = parts();
  const looked = [];
  const chosen = [];
  const list = new List({
    input,
    popup,
    room,
    none,
    library,
    on: {
      look: (entry) => looked.push(entry?.name ?? null),
      choose: (entry) => {
        chosen.push(entry.name);
        list.show(entry);
      },
    },
  });
  list.show(library.held("Nord"));
  const items = () => popup.all.filter((each) => each.getAttribute("role") === "option");
  const shown = () => items().filter((each) => !each.hidden);
  const names = () => shown().map((each) => each.all.find((part) => part.getAttribute("class") === "l-name").textContent);
  const press = (key, more = {}) => {
    let taken = false;
    input.tell("keydown", { key, preventDefault: () => (taken = true), ...more });
    return taken;
  };
  const type = (text) => {
    input.value = text;
    input.tell("input");
  };
  return { library, list, input, popup, none, looked, chosen, items, shown, names, press, type };
}

test("the list opens under its field, every theme once in its group", () => {
  const { library, input, popup, items, names } = page();
  assert.deepEqual([input.value, popup.hidden], ["Nord", true]);
  input.tell("click");
  assert.deepEqual([popup.hidden, input.getAttribute("aria-expanded")], [false, "true"]);
  assert.equal(names().length, library.entries.length);
  assert.equal(new Set(items().map(({ id }) => id)).size, items().length);
  const groups = popup.all.filter((each) => each.getAttribute("role") === "group");
  const titles = groups.map((group) => popup.all.find(({ id }) => id === group.getAttribute("aria-labelledby")));
  assert.deepEqual(titles.map((title) => title.textContent), ["Lokyr", "Dark", "Light"]);
  const selected = items().filter((each) => each.getAttribute("aria-selected") === "true");
  assert.equal(selected.length, 1);
  assert.match(selected[0].textContent, /^Nord/);
  input.tell("blur");
  assert.deepEqual([popup.hidden, input.getAttribute("aria-expanded")], [true, "false"]);
});

test("words find themes, the first drawn, and Return takes it", () => {
  const { input, popup, looked, chosen, names, press, type } = page();
  type("DARK gruv");
  assert.ok(names().length > 1 && names().every((name) => /gruv/i.test(name) && /dark/i.test(name)));
  const [first, second] = names();
  assert.deepEqual(looked, [first]);
  assert.ok(press("ArrowDown"));
  assert.deepEqual(looked, [first, second]);
  assert.ok(press("ArrowUp") && press("ArrowUp"));
  assert.deepEqual(looked, [first, second, first]);
  const active = popup.all.find(({ id }) => id === input.getAttribute("aria-activedescendant"));
  assert.ok(active.classList.contains("active") && active.textContent.includes(first));
  assert.ok(press("Enter"));
  assert.deepEqual([chosen, input.value, popup.hidden, looked.at(-1)], [[first], first, true, null]);
  assert.equal(input.getAttribute("aria-activedescendant"), null);
});

test("Escape goes back to the theme that the page edits", () => {
  const { input, popup, looked, chosen, press, type } = page();
  type("solar");
  assert.ok(press("Escape"));
  assert.deepEqual([input.value, popup.hidden, looked.at(-1), chosen], ["Nord", true, null, []]);
  // A key of a closed list is the field's.
  assert.ok(!press("Escape") && !press("Enter"));
});

test("no theme of the words is told, and Return takes none", () => {
  const { popup, none, chosen, names, press, type, input, looked } = page();
  type("no such theme");
  assert.deepEqual([names(), looked], [[], []]);
  assert.match(none.textContent, /^No theme/);
  assert.ok(press("ArrowDown") && press("Enter"));
  assert.deepEqual([chosen, input.value, popup.hidden], [[], "Nord", true]);
  type("nord");
  assert.equal(none.textContent, "");
  assert.ok(!press("Enter", { isComposing: true }));
});

test("the arrows open the list and go on from the theme that the page edits", () => {
  const { popup, looked, names, press } = page();
  assert.ok(press("ArrowDown"));
  assert.deepEqual([popup.hidden, looked], [false, []]);
  press("ArrowDown");
  assert.deepEqual(looked, [names()[names().indexOf("Nord") + 1]]);
  for (let at = 0; at < 100; at += 1) {
    press("PageDown");
  }
  assert.equal(looked.at(-1), names().at(-1));
});

test("a list opened before the collection came takes its themes", () => {
  const library = new Library(themes);
  const { input, popup, room, none } = parts();
  const looked = [];
  const on = { look: (entry) => looked.push(entry?.name ?? null), choose: () => {} };
  const list = new List({ input, popup, room, none, library, on });
  list.show(library.entries[1]);
  list.renew();
  assert.deepEqual([popup.hidden, room.children], [true, []]);
  input.value = "dracula";
  input.tell("input");
  const shown = () => popup.all.filter((each) => each.getAttribute("role") === "option" && !each.hidden);
  assert.equal(shown().length, 0);
  library.hold(held);
  list.renew();
  assert.ok(shown().length > 0 && shown().every((each) => /dracula/i.test(each.textContent)));
  assert.deepEqual([input.value, looked.length], ["dracula", 1]);
  assert.match(looked[0], /dracula/i);
});

test("the reader's themes and the edited ones show as they are", async () => {
  const { library, input, items, names, list } = page();
  input.tell("click");
  library.held("Dracula").edited.set("accent", "red");
  const file = new File(['[theme]\nname = "<i>Mine"\nextends = "Nord"\n'], "a.toml");
  const [mine] = (await library.open([file])).opened;
  list.show(mine);
  input.tell("click");
  assert.deepEqual([input.value, names()[0]], ["<i>Mine", "<i>Mine"]);
  const marks = items().flatMap((each) => each.all.filter((part) => part.getAttribute("class") === "l-edited" && !part.hidden));
  assert.equal(marks.length, 1);
  assert.match(marks[0].parent.textContent, /^Dracula/);
});
