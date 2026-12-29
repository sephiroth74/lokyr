// Lokyr's themes in the page: the app's own parser, edits and rules, of the
// module `themes.wasm`, which `crates/themes-web` makes and tells of. Each
// call passes its texts in rooms of the module's memory and reads its answer
// there, in JSON.

/** What is wrong in a theme's text or file, and where, if at a place of it. */
export class ThemeError extends Error {
  constructor({ message, line, column }) {
    super(message);
    this.name = "ThemeError";
    /** The line, from 1, or `undefined` of no place. */
    this.line = line;
    /** The column in characters, from 1, or `undefined` of no place. */
    this.column = column;
  }
}

/** `bases` as the module takes them. */
const written = (bases) => (Object.keys(bases).length ? JSON.stringify(bases) : "");

/** The module's themes, of its bytes, `themes.wasm`'s. */
export async function open(bytes) {
  return new Themes(await WebAssembly.compile(bytes));
}

/** The themes of a compiled module. A theme's text is of Lokyr's format; its
 * `bases` are the texts of the themes that it extends, by their names, but
 * the built-in ones': `extended` tells the name of the first. */
class Themes {
  #module;
  #exports;
  #tokens;

  constructor(module) {
    this.#module = module;
    this.#start();
  }

  /** The built-in themes, the light one first, each its `name` and `text`. */
  builtins() {
    return this.#call("lokyr_builtins");
  }

  /** Lokyr's tokens, each its `name`, what it colors, `about`, and its rule
   * in a `light` theme and in a `dark` one. */
  tokens() {
    return (this.#tokens ??= this.#call("lokyr_tokens"));
  }

  /** The theme of `text`: its `name`, its `variant`, `terminal`'s colors,
   * the color of each of its `tokens`, `#rrggbb` or `#rrggbbaa`, the `values`
   * that it gives of them, as it writes them, whether its rules are the
   * `dark` ones, and its `problems`, each a `message` at a `line` and a
   * `column`, which color nothing. */
  resolve(text, bases = {}) {
    return this.#call("lokyr_resolve", text, written(bases));
  }

  /** The name of the theme that `text` extends, or `null`. */
  extended(text) {
    return this.#call("lokyr_extended", text);
  }

  /** `text` of the key `name`, as `background`, `red` or `tabs.active.bg`,
   * set to `value`, a color or, of a token, an expression; refused of one
   * that does not read, or that names no color or itself. */
  set(text, name, value, bases = {}) {
    return this.#call("lokyr_set", text, written(bases), name, value);
  }

  /** `text` of the key `name` taken away, which takes its rule. */
  unset(text, name, bases = {}) {
    return this.#call("lokyr_unset", text, written(bases), name);
  }

  /** `text` of the name `name`, which a file can have. */
  name(text, name) {
    return this.#call("lokyr_name", text, name);
  }

  /** `text` of the appearance `variant`, `light` or `dark`. */
  variant(text, variant) {
    return this.#call("lokyr_variant", text, variant);
  }

  /** The themes of an `.itermcolors` file's `bytes`, of its `name` without
   * its extension: one, or two of a file of both appearances, each its `name`
   * and `text`. */
  itermcolors(bytes, name) {
    return this.#call("lokyr_itermcolors", bytes, name);
  }

  #start() {
    this.#exports = new WebAssembly.Instance(this.#module).exports;
  }

  /** The answer of the module's `name` of `passed`, texts or bytes. */
  #call(name, ...passed) {
    let answer;
    try {
      const rooms = passed.flatMap((each) => this.#room(each));
      const length = this.#exports[name](...rooms);
      const bytes = new Uint8Array(
        this.#exports.memory.buffer,
        this.#exports.lokyr_answer(),
        length,
      );
      answer = JSON.parse(new TextDecoder().decode(bytes));
    } catch (error) {
      // A trap leaves the module's memory as it was at it: a new one.
      this.#start();
      throw error;
    }
    if (answer?.error) {
      throw new ThemeError(answer.error);
    }
    return answer;
  }

  /** The address and the length of a room of `passed`, a text or bytes. */
  #room(passed) {
    const bytes = typeof passed === "string" ? new TextEncoder().encode(passed) : passed;
    const at = this.#exports.lokyr_room(bytes.length);
    // The memory may have grown, of a new buffer.
    new Uint8Array(this.#exports.memory.buffer, at, bytes.length).set(bytes);
    return [at, bytes.length];
  }
}
