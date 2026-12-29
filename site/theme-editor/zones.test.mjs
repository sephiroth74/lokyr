// The parts of the preview against `page.html`, in a page of the few parts of
// a browser's that they take.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

import { Element, parsed } from "./dom.test.mjs";
import { COLORS } from "./edit.mjs";
import { elementsOf, PARTS, zoneAt, Zones } from "./zones.mjs";

const written = readFileSync(new URL("page.html", import.meta.url), "utf8");
const [figures] = written.match(/<figure>.*<\/figure>/s);

/** The preview of the page and its zones, and what they told. */
function page() {
  const preview = parsed(figures);
  const room = new Element("div");
  const chosen = [];
  const zones = new Zones({
    preview,
    room,
    on: {
      about: (name) => `about ${name}`,
      color: () => "#010203",
      choose: (name) => chosen.push(name),
    },
  });
  /** The first element of `classes`. */
  const find = (classes) =>
    preview.all.find((each) => classes.split(" ").every((name) => each.classList.contains(name)));
  const click = (target) => preview.tell("click", { target, clientX: 3, clientY: 4 });
  const frames = () => preview.all.filter((each) => each.getAttribute("class") === "z-frame");
  const over = () => find("z-frame over");
  return { preview, zones, list: room.children[0], chosen, find, click, frames, over };
}

test("every color of a theme is a part's, and every part is in the preview", () => {
  const { preview } = page();
  const colors = new Set(PARTS.flatMap(({ colors }) => colors));
  assert.deepEqual([...colors].sort(), [...COLORS].sort());
  // Each is some element's own, which no part before it takes.
  const found = new Set(preview.all.map((each) => zoneAt(each, preview)?.colors));
  for (const { classes, colors } of PARTS) {
    assert.ok(found.has(colors), `no element of ${classes}`);
    assert.equal(new Set(colors).size, colors.length, `${classes}`);
  }
  for (const name of COLORS) {
    assert.ok(elementsOf(name, preview).length, name);
  }
});

test("a click goes to the color of the part, or asks which of several", () => {
  const { list, chosen, find, click } = page();
  click(find("c5"));
  assert.deepEqual([chosen, list.isOpen], [["magenta"], false]);
  // A label within a link.
  click(find("p-hint"));
  assert.deepEqual([chosen.length, list.isOpen], [1, true]);
  assert.deepEqual(
    list.children.map((item) => item.textContent),
    ["about hints.label.bghints.label.bg", "about hints.label.fghints.label.fg"],
  );
  assert.equal(document.focused, list.children[0]);
  const press = (key, target) => list.tell("keydown", { key, target, preventDefault: () => {} });
  press("ArrowDown", document.focused);
  assert.equal(document.focused, list.children[1]);
  press("ArrowDown", document.focused);
  assert.equal(document.focused, list.children[0]);
  press("End", document.focused);
  document.focused.tell("click");
  assert.deepEqual([chosen, list.isOpen], [["magenta", "hints.label.fg"], false]);
  // Between the parts, and out of every one.
  click(find("p-row guide"));
  assert.deepEqual([chosen.length, list.children.length], [2, 3]);
  click(find("p-window").parent);
  assert.equal(chosen.length, 2);
});

test("the part under the pointer is framed, and those of the color in use", () => {
  const { preview, zones, find, frames, over } = page();
  assert.equal(over().hidden, true);
  preview.tell("pointermove", { target: find("p-tab active"), pointerType: "mouse" });
  assert.equal(over().hidden, false);
  preview.tell("pointermove", { target: preview, pointerType: "mouse" });
  assert.equal(over().hidden, true);
  zones.light("magenta");
  // Of the text and of the background, and of each prompt.
  assert.equal(frames().length, 6);
  // Where it stands out alone, though more parts have it.
  assert.deepEqual(elementsOf("scrollbar.hover", preview), [find("thumb hover")]);
  assert.deepEqual(elementsOf("panel.border", preview), [find("p-find"), find("p-panel")]);
  // The outermost: the terminal, not each command's rows in it.
  assert.deepEqual(elementsOf("background", preview), [find("p-terminal")]);
  zones.light(null);
  assert.equal(frames().length, 0);
});
