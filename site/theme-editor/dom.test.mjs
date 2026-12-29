// The few parts of a browser's page that the Theme Editor's scripts take, for
// their tests: no test of its own.

/** An element of a page: its attributes, its children and what it hears. */
export class Element {
  children = [];
  parent = null;
  attributes = new Map();
  heard = new Map();
  hidden = false;
  value = "";
  properties = new Map();
  style = { setProperty: (name, value) => this.properties.set(name, value) };
  #classes = new Set();
  classList = {
    add: (name) => this.#classes.add(name),
    remove: (name) => this.#classes.delete(name),
    contains: (name) => this.#classes.has(name),
  };

  constructor(tag) {
    this.tag = tag;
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
  addEventListener(name, listener) {
    this.heard.set(name, listener);
  }
  focus() {
    document.focused = this;
  }
  /** Clicks it, as a script does: what is clicked last, `document.clicked`. */
  click() {
    document.clicked = this;
  }
  select() {}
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
  /** Hears `name`, as a browser tells it. */
  tell(name, event = {}) {
    this.heard.get(name)(event);
  }
}

globalThis.document = {
  focused: null,
  clicked: null,
  createElement: (tag) => new Element(tag),
  createElementNS: (_, tag) => new Element(tag),
};
