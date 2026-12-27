// The themes that the page holds: Lokyr's own, the collection's and the
// reader's, of a file or of a link; each as its edits left it; and the link
// that carries one, in the address's part that a browser sends to no server.
// It touches no page, which `list.mjs` and `editor.mjs` show it in. What a
// file or a link carries is read by the module alone, within a bound.

import { Edited, extended, isSameFile, refuseItself } from "./edit.mjs";
import { ThemeError } from "./themes.mjs";

/** The most bytes of a theme's file, as the app's, and of what a part of a
 * link unpacks to. */
export const MOST_BYTES = 1024 * 1024;

/** The most characters of a link's part that carries a theme. */
export const MOST_LINK = 32 * 1024;

/** The name that the module gives a theme whose text gives it none. */
const UNTITLED = "Untitled";

/** The groups of the themes, in the list's order. */
export const GROUPS = ["Yours", "Lokyr", "Dark", "Light"];

/** A theme that the page holds. */
class Entry {
  #themes;
  #place;
  #theme;
  #edited;

  /** The theme `name`, of its `text` at first, of its `file`'s name without
   * its extension, which Lokyr knows it by, and of the texts of the themes
   * that it extends, `bases`; `problems` what colors nothing in its file, and
   * `place` its group where its variant does not tell it. */
  constructor(themes, { name, text, file = name, bases = {}, problems = [], place }) {
    this.#themes = themes;
    this.#place = place;
    this.name = name;
    this.file = file;
    this.text = text;
    this.bases = bases;
    this.problems = problems;
  }

  /** Whether it is the reader's, of a file or of a link. */
  get isOwn() {
    return this.#place === "Yours";
  }

  /** The theme that it was at first, as `Themes.resolve` tells it. */
  get first() {
    this.#theme ??= this.#themes.resolve(this.text, this.bases);
    return this.#theme;
  }

  /** The theme as its edits left it. */
  get theme() {
    return this.#edited?.theme ?? this.first;
  }

  /** Its group in the list. */
  get group() {
    return this.#place ?? (this.first.variant === "light" ? "Light" : "Dark");
  }

  /** The theme being edited. */
  get edited() {
    if (!this.#edited) {
      this.take(this.text);
    }
    return this.#edited;
  }

  /** Whether its edits left it other than it was at first. */
  get isEdited() {
    return this.#edited?.isChanged ?? false;
  }

  /** Takes `text` as what its edits left of it. */
  take(text) {
    const { bases, file } = this;
    this.#edited = new Edited(this.#themes, this.text, { bases, now: text, file });
  }
}

/** The themes that the page holds, of `themes`, the module's. */
export class Library {
  #themes;
  /** The themes, in the order that they came in: another list once one comes
   * in or goes. */
  entries;

  constructor(themes) {
    this.#themes = themes;
    this.entries = themes
      .builtins()
      .map(({ name, text }) => new Entry(themes, { name, text, place: "Lokyr" }));
  }

  /** Holds the collection's themes, `texts` by their names. */
  hold(texts) {
    const held = Object.entries(texts).map(([name, text]) => new Entry(this.#themes, { name, text }));
    this.entries = [...this.entries, ...held];
  }

  /** The theme `name` of Lokyr's or of the collection, or `undefined`. */
  held(name) {
    return this.entries.find((entry) => !entry.isOwn && entry.name === name);
  }

  /** Whether a theme's file of the name `file`, as `fileName` gives it, takes
   * the place of a theme of Lokyr's or of the collection. */
  replaces(file) {
    return this.entries.some((entry) => !entry.isOwn && isSameFile(`${entry.name}.toml`, file));
  }

  /** The themes of `files`, a browser's `File`s, opened, and those `refused`,
   * each its file's `name` and its `error`. One that extends another of them
   * opens whichever comes first. */
  async open(files) {
    const opened = [];
    const refused = [];
    let left = [];
    for (const file of files) {
      try {
        left.push([file.name, await contents(file)]);
      } catch (error) {
        refused.push({ name: file.name, error });
      }
    }
    for (let before = Infinity; left.length && left.length < before; ) {
      before = left.length;
      left = left.filter(([name, bytes]) => {
        try {
          opened.push(...this.#open(name, bytes));
          return false;
        } catch (error) {
          if (!(error instanceof ThemeError)) {
            throw error;
          }
          refused.push({ name, error });
          return true;
        }
      });
      // What a later one lets open is told no more; the rest is tried again.
      if (left.length && left.length < before) {
        refused.splice(refused.length - left.length);
      }
    }
    return { opened, refused };
  }

  /** The themes of a file, of its `name` and its `bytes`: one, or two of an
   * `.itermcolors` file of both appearances. */
  #open(name, bytes) {
    const at = name.lastIndexOf(".");
    const stem = name.slice(0, at);
    const extension = at > 0 ? name.slice(at + 1).toLowerCase() : "";
    if (extension === "itermcolors") {
      return this.#themes.itermcolors(bytes, stem).map((theme) => this.#own(theme));
    }
    if (extension !== "toml") {
      throw new ThemeError({ message: "a theme's file is a `.toml` or an `.itermcolors` one" });
    }
    const text = decoded(bytes);
    if (text === null) {
      throw new ThemeError({ message: "it is no UTF-8 text" });
    }
    return [this.#read(text, stem)];
  }

  /** The reader's theme of `text`, of its `file`'s name, which names it where
   * it gives itself no name, or `null` of none; and of `given`, the texts of
   * themes that it may extend, by their names, before the page's own. */
  #read(text, file, given = {}) {
    const bases = this.#basesOf(text, given, file);
    const { name, problems } = this.#themes.resolve(text, bases);
    if (file === null) {
      refuseItself(name, extended(this.#themes, text, bases));
    }
    return file !== null && name === UNTITLED && file !== UNTITLED
      ? this.#own({ name: file, text: this.#themes.name(text, file), bases, problems })
      : this.#own({ name, text, file: file ?? name, bases, problems });
  }

  /** Holds a theme as the reader's, in place of one of its name and of its
   * file's that no edit changed. Throws a `ThemeError` of one that is no
   * theme. */
  #own(theme) {
    const own = new Entry(this.#themes, { ...theme, place: "Yours" });
    own.take(own.text);
    const isSame = ({ name, file }) => name === own.name && file === own.file;
    const stays = (entry) => !entry.isOwn || !isSame(entry) || entry.isEdited;
    this.entries = [...this.entries.filter(stays), own];
    return own;
  }

  /** The texts of the themes that `text`, of its `file`'s name if it has one,
   * extends, by the names of their files, each of `given` or of the page's,
   * the reader's first; none of the built-in ones, which the module has. */
  #basesOf(text, given, file) {
    const bases = Object.create(null);
    for (
      let name = this.#themes.extended(text);
      name !== null && !(name in bases);
      name = this.#themes.extended(bases[name])
    ) {
      if (file !== null) {
        refuseItself(file, [name]);
      }
      const own = this.entries.findLast((entry) => entry.isOwn && entry.file === name);
      const base = Object.hasOwn(given, name) ? { text: given[name] } : (own ?? this.held(name));
      if (base === undefined) {
        throw new ThemeError({
          message: `it extends \`${name}\`, which this page doesn't have: open that theme's file too`,
        });
      }
      if (base.group === "Lokyr") {
        break;
      }
      bases[name] = base.text;
    }
    return bases;
  }

  /** The names of the reader's themes that `entry` extends, which Lokyr takes
   * the files of beside its own. */
  extendedBy(entry) {
    return Object.keys(entry.bases).filter((name) => this.held(name)?.text !== entry.bases[name]);
  }

  /** The part of the address that carries `entry` as its edits left it: the
   * name of one that the page holds, or the name of the file of one's own
   * where it is not the theme's, and its text where the name alone does not
   * give it; or `null` of one too large for a link. */
  async link(entry) {
    const link = new URLSearchParams();
    const { file, theme } = entry.edited;
    if (!entry.isOwn) {
      link.set("theme", entry.name);
    } else if (file !== theme.name) {
      link.set("file", file);
    }
    if (entry.isOwn || entry.isEdited) {
      link.set("toml", await packed(entry.edited.text));
      const own = this.extendedBy(entry).map((name) => [name, entry.bases[name]]);
      if (own.length) {
        link.set("bases", await packed(JSON.stringify(Object.fromEntries(own))));
      }
    }
    const text = link.toString();
    return text.length > MOST_LINK ? null : text;
  }

  /** The theme that `link` carries, a part of an address that `link()` made,
   * or `null` where it carries none; `known` the one that the link was made
   * of, where this page made it. Throws a `ThemeError` of one that does not
   * read. */
  async follow(link, known = null) {
    const parts = new URLSearchParams(link);
    const name = parts.get("theme");
    const toml = parts.get("toml");
    if (name === null && toml === null) {
      return null;
    }
    const entry = this.held(name);
    if (toml === null) {
      if (!entry) {
        throw new ThemeError({ message: `this page has no theme \`${name}\`` });
      }
      entry.take(entry.text);
      return entry;
    }
    const text = await unpacked(toml);
    const taken = entry ?? (this.entries.includes(known) ? known : null);
    if (taken) {
      taken.take(text);
      return taken;
    }
    const bases = parts.get("bases");
    const given = bases === null ? {} : texts(await unpacked(bases));
    return this.#read(text, parts.get("file"), given);
  }
}

/** The bytes of `file`, within the bound. */
async function contents(file) {
  if (file.size > MOST_BYTES) {
    throw new ThemeError({ message: `a theme's file is ${MOST_BYTES / 1024} KiB at most` });
  }
  try {
    return new Uint8Array(await file.arrayBuffer());
  } catch {
    // A folder, or a file that went away since.
    throw new ThemeError({ message: "it cannot be read" });
  }
}

/** What a link that does not read is refused with. */
const broken = () => new ThemeError({ message: "it is cut short, or it is no theme's" });

/** The texts by their names of `json`, a link's. */
function texts(json) {
  let read;
  try {
    read = JSON.parse(json);
  } catch {
    throw broken();
  }
  if (read === null || !Object.values(read).every((each) => typeof each === "string")) {
    throw broken();
  }
  return read;
}

/** The text of `bytes`, or `null` where they are no UTF-8. */
function decoded(bytes) {
  try {
    return new TextDecoder("utf-8", { fatal: true }).decode(bytes);
  } catch {
    return null;
  }
}

/** `text` compressed, in characters that an address takes as they are. */
async function packed(text) {
  const stream = new Blob([text]).stream().pipeThrough(new CompressionStream("deflate-raw"));
  let binary = "";
  for (const byte of new Uint8Array(await new Response(stream).arrayBuffer())) {
    binary += String.fromCharCode(byte);
  }
  return btoa(binary).replaceAll("+", "-").replaceAll("/", "_").replaceAll("=", "");
}

/** The text that `packed` made `data` of, unpacked no further than the bound,
 * whatever the few bytes of a link would come to. */
async function unpacked(data) {
  const parts = [];
  try {
    const binary = atob(data.replaceAll("-", "+").replaceAll("_", "/"));
    const reader = new Blob([Uint8Array.from(binary, (each) => each.charCodeAt(0))])
      .stream()
      .pipeThrough(new DecompressionStream("deflate-raw"))
      .getReader();
    let length = 0;
    for (let part = await reader.read(); !part.done; part = await reader.read()) {
      length += part.value.length;
      if (length > MOST_BYTES) {
        await reader.cancel();
        throw broken();
      }
      parts.push(part.value);
    }
  } catch {
    throw broken();
  }
  const text = decoded(await new Blob(parts).arrayBuffer());
  if (text === null) {
    throw broken();
  }
  return text;
}

/** The name of the file that a theme is saved in as `name`, without what a
 * file's name cannot have or would not show, nor what a browser puts another
 * character in place of. */
export function fileName(name) {
  const safe = name
    .replace(/[/\\:*?"<>|~]/g, "-")
    .replace(/\p{C}/gu, "")
    .replace(/^[.\s]+/, "")
    .trimEnd();
  return `${[...safe].slice(0, 100).join("") || UNTITLED}.toml`;
}
