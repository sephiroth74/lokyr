// The preview's colors: the custom properties that `editor.css` draws the
// window and the panel of `page.html` with, of a theme as `themes.mjs`
// resolves it. A token `tabs.active.bg` is `--theme-tabs-active-bg`, and the
// terminal's colors are `--terminal-0` to `--terminal-15` and
// `--terminal-background` to `--terminal-selection-text`.

/** The property of the interface's token `name`. */
export function property(name) {
  return `--theme-${name.replaceAll(".", "-")}`;
}

/** A `color` of the terminal's text, background, cursor or palette, which the
 * app draws opaque whatever its opacity. */
export const opaque = (color) => color.slice(0, 7);

/** The properties of `theme`, each its name and its color, as the app draws
 * it: a color of the terminal that the theme does not give is the one that
 * takes its place, selected text reads on its selection, and the cursor
 * stands apart from what is under it. */
export function properties(theme) {
  const { terminal, tokens } = theme;
  const [background, foreground, cursor] = [
    terminal.background,
    terminal.foreground,
    terminal.cursor ?? terminal.foreground,
  ].map(opaque);
  const selection = terminal.selection ?? tokens["field.selection"];
  const colors = Object.entries(tokens).map(([name, color]) => [property(name), color]);
  colors.push(...terminal.palette.map((color, at) => [`--terminal-${at}`, opaque(color)]));
  // The cursor's cell, on the cursor guide's row: its text takes the color
  // under the cursor.
  const guide = over(tokens["cursor.guide"], background);
  colors.push(
    ["--terminal-background", background],
    ["--terminal-foreground", foreground],
    ["--terminal-cursor", apart(cursor, foreground, guide)],
    ["--terminal-cursor-text", guide],
    ["--terminal-selection", selection],
    [
      "--terminal-selection-text",
      terminal["selection-text"] ?? readable(foreground, selection, background),
    ],
  );
  return colors;
}

/** The contrast that selected text keeps its color of: less, and it takes the
 * default text's or the background's, whichever reads better. */
const SELECTED_CONTRAST = 3;

function readable(text, selection, background) {
  const own = contrast(text, selection);
  return own >= SELECTED_CONTRAST || own >= contrast(background, selection) ? text : background;
}

/** The least contrast of the cursor on what is under it. */
const CURSOR_CONTRAST = 1.5;

/** The cursor's own color where it stands apart from `under`, else the text's
 * where that does, else black or white. */
function apart(own, text, under) {
  const found = [own, text].find((color) => contrast(color, under) >= CURSOR_CONTRAST);
  return found ?? (luminance(under) > 0.18 ? "#000000" : "#ffffff");
}

/** `color`, maybe translucent, over the opaque `under`. */
export function over(color, under) {
  const alpha = color.length > 7 ? parseInt(color.slice(7), 16) / 255 : 1;
  const parts = [1, 3, 5].map((at) => {
    const [top, bottom] = [color, under].map((each) => parseInt(each.slice(at, at + 2), 16));
    return Math.round(bottom + (top - bottom) * alpha)
      .toString(16)
      .padStart(2, "0");
  });
  return `#${parts.join("")}`;
}

/** The contrast ratio of two colors, as WCAG 2 defines it, from 1 to 21. */
export function contrast(a, b) {
  const [dark, light] = [luminance(a), luminance(b)].sort((x, y) => x - y);
  return (light + 0.05) / (dark + 0.05);
}

function luminance(color) {
  const [red, green, blue] = [1, 3, 5].map((at) => {
    const part = parseInt(color.slice(at, at + 2), 16) / 255;
    return part <= 0.04045 ? part / 12.92 : ((part + 0.055) / 1.055) ** 2.4;
  });
  return 0.2126 * red + 0.7152 * green + 0.0722 * blue;
}
