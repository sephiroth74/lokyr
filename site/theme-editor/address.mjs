// The page's address as the link of the theme that shows: written anew as its
// edits pause, and another of the browser's history once another theme shows,
// so that a reload shows the theme as its edits left it, and going back the
// one before.

/** How long the edits pause before the address becomes the theme's link: a
 * browser takes so many addresses a second. */
const PAUSE = 300;

export class Address {
  #library;
  /** The theme that shows. */
  #shown = null;
  #pausing;
  /** The writes under way, one after the other. */
  #writing = Promise.resolve();
  /** The text that the edits of each theme left, as last kept. */
  #kept = new WeakMap();
  /** What tells the addresses of this page in the history from those of the
   * page before a reload, and the themes that they are of, by their places. */
  #page = Math.random();
  #themes = [];

  /** The address of the themes of `library`. */
  constructor(library) {
    this.#library = library;
  }

  /** The theme that the address carries, as it was there, or `null` of none.
   * Throws a `ThemeError` of one that does not read. */
  async follow() {
    const { state } = history;
    const known = state?.page === this.#page ? this.#themes[state.theme] : null;
    return (await this.#library.follow(location.hash.slice(1), known)) ?? known;
  }

  /** Takes `entry` as the theme that shows, and leaves the address as it is
   * until an edit. */
  show(entry) {
    clearTimeout(this.#pausing);
    this.#shown = entry;
  }

  /** Takes `entry` as the theme that shows, of an address after the one of
   * the theme before, as its edits left it. */
  go(entry) {
    if (this.#shown) {
      this.write();
    }
    if (entry !== this.#shown) {
      this.show(entry);
      this.#write(entry, "pushState");
    }
  }

  /** Hears that the theme that shows was edited, and writes its link once
   * the edits pause. */
  edited() {
    clearTimeout(this.#pausing);
    this.#pausing = setTimeout(() => this.write(), PAUSE);
  }

  /** Makes the address the link of the theme that shows, and returns it, or
   * `null` of a theme too large for a link, whose address carries none. */
  write() {
    clearTimeout(this.#pausing);
    return this.#write(this.#shown, "replaceState");
  }

  /** Hears that the reader has the edits of `entry`, in a file. */
  keep(entry) {
    this.#kept.set(entry, entry.edited.text);
  }

  /** Whether every edit is in an address or a file, so that leaving the page
   * loses none. */
  get isKept() {
    const { entries } = this.#library;
    return entries.every((entry) => !entry.isEdited || this.#kept.get(entry) === entry.edited.text);
  }

  /** Writes the link of `entry` once those before are written, `how` the
   * history takes it. */
  #write(entry, how) {
    const write = async () => {
      const { href } = location;
      const { text } = entry.edited;
      const link = await this.#library.link(entry);
      const address = link === null ? null : new URL(`#${link}`, href).href;
      // The reader may have gone to another address meanwhile.
      if (location.href === href) {
        history[how](this.#state(entry), "", address ?? location.pathname);
        if (address !== null) {
          this.#kept.set(entry, text);
        }
      }
      return address;
    };
    const written = this.#writing.then(write);
    this.#writing = written.catch(() => {});
    return written;
  }

  /** What the history holds beside the address of `entry`. */
  #state(entry) {
    let theme = this.#themes.indexOf(entry);
    if (theme < 0) {
      theme = this.#themes.push(entry) - 1;
    }
    return { page: this.#page, theme };
  }
}
