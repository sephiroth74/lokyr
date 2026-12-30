// The formulas that a color of the interface can have, as the app's rules
// read them, and what can go where the caret is in one: the names of the
// colors, the formulas, the percentages. It touches no page, which
// `completion.mjs` and `cheatsheet.mjs` show it in.

import { titled } from "./elements.mjs";

/** What the parts of the formulas are, but the colors. */
const PERCENT = "percent";
const RATIO = "ratio";

/** The formulas, each its `name`, an `example`, whole and of the terminal's
 * colors alone, which every token may name, what it does, `about`, and its
 * `parts`: how each `shows`, its `key` where it is written, what it is,
 * `about`, and its `kind` where it is no color. Its `sample` tells how to show
 * the example: the colors that it is `of`, and the background that they are
 * read `on`, if it is of a text. */
export const FORMULAS = [
  {
    name: "/",
    example: "foreground / 50%",
    about: "The color at an opacity: what is behind it shows through.",
    sample: { of: ["foreground"] },
    parts: [
      { shows: "X", about: "the color" },
      { shows: "N%", kind: PERCENT, about: "its opacity: 0% is clear, 100% hides what is behind" },
    ],
  },
  {
    name: "mix",
    example: "mix(background, foreground, 10%)",
    about: "The first color, moved toward the second. It hides what is behind it.",
    sample: { of: ["background", "foreground"] },
    parts: [
      { shows: "X", about: "the color to start from" },
      { shows: "Y", about: "the color to move toward" },
      { shows: "N%", kind: PERCENT, about: "how far: 0% is all X, 100% all Y" },
    ],
  },
  {
    name: "readable",
    example: "readable(bright-black, on: background)",
    about: "The color, made lighter or darker only as much as it takes to read it on another.",
    sample: { of: ["bright-black"], on: "background" },
    parts: [
      { shows: "X", about: "the color to read" },
      { shows: "on: Y", key: "on", about: "the background that it is read on" },
    ],
  },
  {
    name: "contrasting",
    example: "contrasting(blue)",
    about: "White or black, whichever reads better on the color.",
    sample: { of: [], on: "blue" },
    parts: [{ shows: "X", about: "the background to read on" }],
  },
  {
    name: "first",
    example: "first(black, blue, foreground, on: background, at: 3)",
    about: "The first of the colors that stands out enough from a background, or the last.",
    sample: { of: ["black", "blue", "foreground"], on: "background" },
    parts: [
      { shows: "X", about: "the color to try first" },
      { shows: "Y", about: "the color to try next" },
      { shows: "…", about: "more colors to try, or none" },
      { shows: "on: Z", key: "on", about: "the background to stand out from" },
      { shows: "at: R", key: "at", kind: RATIO, about: "how much, a contrast from 1 to 21; 4.5 is enough for text" },
    ],
  },
];

/** A formula of another, as `FORMULAS` has them. */
export const NESTED = {
  example: "mix(yellow, red, 50%) / 60%",
  about: "Another formula, one within the other, as here:",
  sample: { of: ["yellow", "red"] },
};

/** The formulas that are functions. */
const FUNCTIONS = FORMULAS.filter(({ name }) => name !== "/");

/** `formula` as it is written, in pieces: its parts, each of its number, and
 * what stands between them. */
export function written({ name, parts }) {
  const pieces = parts.flatMap(({ shows }, at) => [{ text: shows, part: at }, { text: ", " }]);
  return name === "/"
    ? [pieces[0], { text: " / " }, pieces[2]]
    : [{ text: `${name}(` }, ...pieces.slice(0, -1), { text: ")" }];
}

/** What puts a color at an opacity, after it. */
const FADE = "/ 50%";

/** The percentages that are offered, and the contrasts, each what it is good
 * for. */
const PERCENTS = [5, 10, 20, 30, 40, 50, 60, 80];
const RATIOS = [
  ["3", "enough for large text and signs"],
  ["4.5", "enough for text"],
  ["7", "enough for small text"],
];

/** The characters of a word, a name, a color or a number. */
const WORD = /[\w#%.-]/;
const LEXEMES = /[a-z][\w.-]*|#\w*|\d[\d.]*%?|[(),/:]/gi;

/** A color or a name, whole, that a caret at its end comes after. */
const isColor = (word) => /^(#([0-9a-f]{6}|[0-9a-f]{8})|\)|[a-z][\w.-]*)$/i.test(word);

/** Where the end of `text` is: the innermost function that it is in, its
 * `name`, the number `at` of its argument and the argument's `key`, or `null`
 * of none; whether it `wants` a color, an opacity after `/`, or comes `after`
 * a value, `last`. */
function walk(text) {
  const calls = [];
  let wants = "color";
  let last = "";
  for (const [lexeme] of text.matchAll(LEXEMES)) {
    const call = calls.at(-1);
    if (lexeme === "(") {
      calls.push({ name: last, at: 0, key: null });
    } else if (lexeme === ")") {
      calls.pop();
    } else if (lexeme === "," && call) {
      call.at += 1;
      call.key = null;
    } else if (lexeme === ":" && call) {
      call.key = last;
    }
    wants = lexeme === "/" ? "opacity" : /^[(,:]$/.test(lexeme) ? "color" : "after";
    last = lexeme;
  }
  return { call: calls.at(-1) ?? null, wants, last };
}

/** The part of its function that `call` is at, its formula and its number, or
 * `null` of no function of the rules or past its parts. */
function partOf(call) {
  const formula = FUNCTIONS.find(({ name }) => name === call?.name);
  if (!formula) {
    return null;
  }
  const { parts } = formula;
  const free = parts.filter(({ key }) => !key).length;
  const more = formula.name === "first" ? free - 1 : parts.length;
  const part = call.key ? parts.findIndex(({ key }) => key === call.key) : Math.min(call.at, more);
  return part in parts ? { formula, part } : null;
}

/** The arguments of an example, between its parentheses. */
const argumentsOf = ({ example }) => example.slice(example.indexOf("(") + 1, -1);

/** The place of the argument after `at` in `text`, without its key, of the
 * function that `at` is in or of one around it, or `null`. */
export function nextArgument(text, at) {
  let depth = 0;
  let from = null;
  for (let i = at; i <= text.length; i++) {
    const c = text[i];
    if (from !== null && depth === 0 && (c === "," || c === ")" || c === undefined)) {
      const [key] = /^\s*(?:[a-z]+:)?\s*/.exec(text.slice(from, i));
      return [from + key.length, i];
    }
    if (c === "(") {
      depth += 1;
    } else if (c === ")") {
      depth = Math.max(0, depth - 1);
    } else if (c === "," && depth === 0) {
      from = i + 1;
    }
  }
  return null;
}

/** How well `query` finds the color or the formula `name`, of what it is,
 * `about`: from 0, its beginning, or `null` where it does not. */
function found(query, name, about) {
  if (name.startsWith(query)) {
    return 0;
  }
  if (name.split(/[.-]/).some((word) => word.startsWith(query))) {
    return 1;
  }
  const said = query.length > 2 && about.toLowerCase().split(/[^a-z]+/);
  return said && said.some((word) => word.startsWith(query)) ? 2 : null;
}

/** What can go at the place from `start` to `end`, a selection or a caret, of
 * the formula `text`; `names` the colors that it may name, each its `name`,
 * what it is, `about`, and whether it is one of the interface's, `isToken`.
 * Gives:
 *
 * - `at`, the formula that the place is in and the number of its `part`, or
 *   `null`;
 * - `options`, what can go there, each how it `shows`, what it is, `about`,
 *   the `color` that it names, if it is one's name, the whole `text` with it
 *   and the place to `select` in it, `null` where nothing is left to fill;
 * - `best`, the number of the option that Return takes, or `null` of none. */
export function complete(text, start, end, names) {
  let [from, to] = [start, end];
  if (start === end) {
    while (from > 0 && WORD.test(text[from - 1])) {
      from -= 1;
    }
    while (to < text.length && WORD.test(text[to])) {
      to += 1;
    }
  }
  const query = text.slice(from, start).toLowerCase();
  const chosen = text.slice(start, end);
  const { call, wants, last } = walk(text.slice(0, from));
  const opacity = { formula: FORMULAS[0], part: 1 };
  const at = wants === "opacity" ? opacity : partOf(call);
  const kind = at?.formula.parts[at.part].kind;

  /** The option of `insert` from `begin` to `until`, `select` the place in it
   * to fill next, or the argument after it. */
  const option = ({ shows, about = "", color = null, insert = shows, begin = from, until = to, select }) => {
    const whole = text.slice(0, begin) + insert + text.slice(until);
    const next = select
      ? select.map((each) => begin + each)
      : nextArgument(whole, begin + insert.length);
    return { shows, about, color, text: whole, select: next };
  };
  /** The option of `insert`, whose place to fill is `part` of it. */
  const filled = (shows, about, insert, part, more = {}) => {
    const first = insert.indexOf(part);
    return option({ shows, about, insert, select: [first, first + part.length], ...more });
  };

  /** What can come after a color that ends at `end`: an opacity, or what is
   * left of the function. */
  const after = (end, value) => {
    const place = { begin: end, until: Math.max(end, from) };
    const options = [];
    if (isColor(value) && !/^\s*\//.test(text.slice(end))) {
      options.push(filled(FADE, FORMULAS[0].about, ` ${FADE}`, "50%", place));
    }
    // Where nothing follows it.
    if (at && wants !== "opacity" && !text.slice(end).trim()) {
      const { formula } = at;
      const rest = argumentsOf(formula)
        .split(", ")
        .slice(formula.name === "first" ? Math.max(at.part + 1, 3) : at.part + 1);
      const insert = `${rest.map((each) => `, ${each}`).join("")})`;
      const about = rest.length ? `The rest of ${formula.name}` : `The end of ${formula.name}`;
      const part = rest[0]?.replace(/^\w+: /, "");
      options.push(part ? filled(insert, about, insert, part, place) : option({ shows: insert, about, ...place }));
    }
    return options;
  };

  if (wants === "after") {
    const space = /\s*$/.exec(text.slice(0, from))[0].length;
    return { at, options: query ? [] : after(from - space, last), best: null };
  }
  if (wants === "opacity" || kind === PERCENT) {
    const typed = /^(\d{1,3})$/.exec(query)?.[1];
    const offered = typed ? [typed, `${typed}0`].filter((each) => Number(each) <= 100) : PERCENTS;
    if (query && !typed) {
      return { at, options: query.endsWith("%") ? after(to, query) : [], best: null };
    }
    const options = offered.map((each) => option({ shows: `${each}%` }));
    return { at, options, best: bestOf(options, chosen, query) };
  }
  if (kind === RATIO) {
    const ratios = RATIOS.filter(([ratio]) => ratio.startsWith(query));
    if (ratios.some(([ratio]) => ratio === query)) {
      return { at, options: after(to, query), best: null };
    }
    const options = ratios.map(([ratio, about]) => option({ shows: ratio, about: `A contrast ${about}` }));
    return { at, options, best: bestOf(options, chosen, query) };
  }

  // A key that is missing where one goes.
  const { parts = [], example = "" } = at?.formula ?? {};
  const keyed = call && !call.key ? parts.filter(({ key }) => key && call.at > 0) : [];
  const keys = keyed.map(({ key, about }) => {
    const [insert, value] = new RegExp(`${key}: ([\\w.-]+)`).exec(example);
    return { name: `${key}:`, about, make: () => filled(insert, titled(about), insert, value) };
  });
  const functions = FUNCTIONS.map((formula) => {
    const { name, about, example } = formula;
    const [first] = argumentsOf(formula).split(", ");
    return { name, about, make: () => filled(example, about, example, first) };
  });
  const [tokens, terminal] = [true, false].map((isToken) =>
    names
      .filter((each) => Boolean(each.isToken) === isToken)
      .map(({ name, about }) => ({
        name,
        about,
        make: () => option({ shows: name, about, color: name }),
      })),
  );
  // Nothing but its key where one is missing, and the formulas first where
  // nothing is typed yet.
  const isKeyed = parts[at?.part]?.key && !call.key;
  const others =
    call || query
      ? [...terminal, ...functions, ...tokens]
      : [...functions, ...terminal, ...tokens];
  const offered = isKeyed ? keys : [...keys, ...others];
  const ranked = offered
    .map((each) => ({ ...each, rank: found(query, each.name, each.about) }))
    .filter(({ rank }) => rank !== null)
    .sort((one, other) => one.rank - other.rank);
  const options = ranked.map(({ make }) => make());
  const isWhole = isColor(query) && (query.startsWith("#") || names.some(({ name }) => name === query));
  if (isWhole) {
    // Whole already: Return leaves it as it is.
    return { at, options: [...after(to, query), ...options.filter(({ shows }) => shows !== query)], best: null };
  }
  return { at, options, best: bestOf(options, chosen, query) };
}

/** The option that puts the example of `formula` in `text`, as `complete`
 * takes it: at its place from `start` to `end` where it can go there, or
 * after the color there where it is an opacity; else alone, in place of all
 * of the text, its first color to fill. */
export function placed({ name, example }, text, start, end, names) {
  const isFade = name === FORMULAS[0].name;
  const shown = isFade ? FADE : example;
  const { options } = complete(text, isFade ? end : start, end, names);
  const first = /[a-z][\w-]*(?![\w-]*\()/.exec(example);
  return (
    options.find(({ shows }) => shows === shown) ?? {
      text: example,
      select: [first.index, first.index + first[0].length],
    }
  );
}

/** The number of the option that Return takes of `options`: the one that is
 * `chosen`, a selection, or the first that a `query` finds. */
function bestOf(options, chosen, query) {
  const same = chosen ? options.findIndex(({ shows }) => shows === chosen) : -1;
  return same >= 0 ? same : query && options.length ? 0 : null;
}
