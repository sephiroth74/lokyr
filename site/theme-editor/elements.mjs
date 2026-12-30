// The elements that the Theme Editor's scripts make of texts: a theme's
// texts, its name among them, go into the page as text alone.

/** `text` of a capital first letter. */
export const titled = (text) => text[0].toUpperCase() + text.slice(1);

/** An element of `tag`, of its `attributes` and its `children`, elements and
 * texts. */
export function make(tag, attributes = {}, ...children) {
  const element = document.createElement(tag);
  for (const [name, value] of Object.entries(attributes)) {
    element.setAttribute(name, value);
  }
  element.append(...children);
  return element;
}

/** A sign of 16 points, of the lines of `path`. */
export function sign(path) {
  const [icon, lines] = ["svg", "path"].map((tag) =>
    document.createElementNS("http://www.w3.org/2000/svg", tag),
  );
  icon.setAttribute("viewBox", "0 0 16 16");
  icon.setAttribute("aria-hidden", "true");
  lines.setAttribute("d", path);
  icon.append(lines);
  return icon;
}

/** `text` in its parts, those between backticks as code. */
export function worded(text) {
  return text
    .split("`")
    .map((part, at) => (at % 2 ? make("code", {}, part) : part))
    .filter((part) => part !== "");
}
