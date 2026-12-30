// The few parts of a browser's page that the Theme Editor's scripts take, for
// their tests: no test of its own.

import assert from "node:assert/strict";

/** An element of a page: its attributes, its children and what it hears. */
export class Element {
  children = [];
  parent = null;
  attributes = new Map();
  /** What it hears, by its event, and each listener of it. */
  heard = new Map();
  hidden = false;
  selectionStart = 0;
  selectionEnd = 0;
  #value = "";
  /** Whether it shows, of a popover. */
  isOpen = false;
  properties = new Map();
  style = { setProperty: (name, value) => this.properties.set(name, value) };
  classList = {
    add: (name) => this.#class((names) => names.add(name)),
    remove: (name) => this.#class((names) => names.delete(name)),
    contains: (name) => this.#class((names) => names.has(name)),
  };

  constructor(tag) {
    this.tag = tag;
  }
  /** Does `edit` on the set of its classes, which its attribute holds. */
  #class(edit) {
    const names = new Set(this.getAttribute("class")?.split(" "));
    const done = edit(names);
    this.setAttribute("class", [...names].join(" "));
    return done;
  }
  get value() {
    return this.#value;
  }
  /** What a field holds, of the caret at its end. */
  set value(value) {
    this.#value = String(value);
    this.setSelectionRange(this.#value.length, this.#value.length);
  }
  setSelectionRange(start, end) {
    this.selectionStart = start;
    this.selectionEnd = end;
  }
  get id() {
    return this.getAttribute("id");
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
  replaceChildren(...children) {
    this.children = [];
    this.append(...children);
  }
  remove() {
    this.parent.children = this.parent.children.filter((child) => child !== this);
  }
  addEventListener(name, listener, { capture = false } = {}) {
    const heard = this.heard.get(name) ?? [];
    this.heard.set(name, capture ? [listener, ...heard] : [...heard, listener]);
  }
  focus() {
    document.focused = this;
    this.#told("focus");
  }
  /** Clicks it, as a script does: what is clicked last, `document.clicked`. */
  click() {
    document.clicked = this;
  }
  select() {
    this.setSelectionRange(0, this.#value.length);
  }
  scrollIntoView() {}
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
  get parentElement() {
    return this.parent;
  }
  contains(other) {
    return this.all.includes(other);
  }
  /** Every element within, of the selector of all alone. */
  querySelectorAll(selector) {
    assert.equal(selector, "*");
    return this.all.slice(1);
  }
  getBoundingClientRect() {
    return { left: 0, top: 0, right: 0, bottom: 0, width: 0, height: 0 };
  }
  showPopover() {
    this.isOpen = true;
  }
  hidePopover() {
    this.#told("beforetoggle", { newState: "closed" });
    this.isOpen = false;
  }
  /** Hears `name`, as a browser tells it; a test of one that nothing hears
   * fails. */
  tell(name, event = {}) {
    assert.ok(this.heard.has(name), `nothing hears ${name}`);
    this.#told(name, event);
  }
  #told(name, event = {}) {
    for (const listener of this.heard.get(name) ?? []) {
      listener(event);
    }
  }
}

/** The elements that `html` writes, in one, of elements and texts alone. */
export function parsed(html) {
  const root = new Element("div");
  let at = root;
  for (const [, close, tag, attributes, single, text] of html.matchAll(
    /<(\/?)(\w+)([^>]*?)(\/?)>|([^<]+)/g,
  )) {
    if (text) {
      at.append(text);
    } else if (close) {
      assert.equal(at.tag, tag, "an element that another's end closes");
      at = at.parent;
    } else {
      const element = new Element(tag);
      for (const [, name, value] of attributes.matchAll(/([\w-]+)="([^"]*)"/g)) {
        element.setAttribute(name, value);
      }
      at.append(element);
      at = single ? at : element;
    }
  }
  assert.equal(at, root, "an element of no end");
  return root;
}

globalThis.getComputedStyle = () => ({ borderTopLeftRadius: "0px" });
globalThis.scrollX = 0;
globalThis.scrollY = 0;
globalThis.ResizeObserver = class {
  observe() {}
};
globalThis.document = {
  focused: null,
  clicked: null,
  documentElement: { clientWidth: 1440, clientHeight: 900 },
  createElement: (tag) => new Element(tag),
  createElementNS: (_, tag) => new Element(tag),
};
