"""The releases' charts, as SVG files that a Markdown page shows: trends of
each measure over the releases, a panel each, of their budgets and the
best of the other terminals. Each chart follows the reader's light or dark
appearance, and tells each mark's value as the pointer rests on it, where
the browser shows the SVG itself. A chart carries its panels', releases'
and values' data, of which the documentation's site, which puts it into
its page, marks a release under the pointer and tells its values. The
comparisons' charts are ttybench's, of its style file.

The colors: the accent blue for the releases, an orange for a second
series beside the blue, a gray for what recedes; text, grid and axes in
their own grays.
"""
from html import escape
import math

# Each class's paint in the light and the dark appearance.
PAINTS = [
    ("surface", "fill", "#fcfcfb", "#1a1a19"),
    ("primary", "fill", "#0b0b0b", "#f0efec"),
    ("secondary", "fill", "#52514e", "#c3c2b7"),
    ("muted", "fill", "#898781", "#898781"),
    ("grid", "stroke", "#e1e0d9", "#2c2c2a"),
    ("base", "stroke", "#c3c2b7", "#383835"),
    ("accent", "fill", "#2a78d6", "#3987e5"),
    ("context", "fill", "#898781", "#6f6e69"),
    ("accent-line", "stroke", "#2a78d6", "#3987e5"),
    ("context-line", "stroke", "#898781", "#6f6e69"),
    ("second", "fill", "#eb6834", "#d95926"),
    ("second-line", "stroke", "#eb6834", "#d95926"),
    ("ring", "stroke", "#fcfcfb", "#1a1a19"),
    ("budget", "stroke", "#52514e", "#c3c2b7"),
]


def paints(scope, dark):
    """The rules of every class's paint under `scope`."""
    rules = [f"{scope} .{name} {{ {kind}: {d if dark else l}; }}" for name, kind, l, d in PAINTS]
    # A release's column under the pointer, of the accent, faint.
    accent = "#3987e5" if dark else "#2a78d6"
    rules.append(f"{scope} .column.on {{ fill: {accent}; fill-opacity: {0.16 if dark else 0.08}; }}")
    return rules


# The rules of a chart, each of its class, `chart`: the light appearance's,
# the dark one's as the reader's appearance asks for it, or as a page that
# shows the chart in its own colors names it, `chart dark`; a series turned
# off of the page's legend, `hide-0` or `hide-1`.
STYLE = "\n".join([
    "<style>",
    *("  " + rule for rule in paints(".chart", False)),
    '  .chart text { font-family: system-ui, -apple-system, "Segoe UI", sans-serif; }',
    "  .chart .tick { font-variant-numeric: tabular-nums; }",
    "  .chart .column { fill: transparent; }",
    "  .chart.hide-0 .s0, .chart.hide-1 .s1 { display: none; }",
    '  .chart.hide-0 .legend-item[data-series="0"], .chart.hide-1 .legend-item[data-series="1"] { opacity: 0.4; }',
    "  @media (prefers-color-scheme: dark) {",
    *("    " + rule for rule in paints(".chart", True)),
    "  }",
    *("  " + rule for rule in paints(".chart.dark", True)),
    "</style>",
])

WIDTH = 680
TOP = 62


def nice_ticks(top, count=5):
    """Round ticks from 0 past `top`."""
    if top <= 0:
        return [0, 1]
    raw = top / count
    power = 10 ** math.floor(math.log10(raw))
    step = min((s for s in (1, 2, 2.5, 5, 10) if s * power >= raw), default=10) * power
    ticks = [0.0]
    while ticks[-1] < top:
        ticks.append(round(ticks[-1] + step, 10))
    return ticks


def number(value, digits):
    """`value` with `digits` decimals, its halves rounded away from
    zero."""
    scaled = math.floor(abs(value) * 10 ** digits + 0.5) / 10 ** digits
    return f"{math.copysign(scaled, value):,.{digits}f}"


def compact(value):
    if value >= 10000:
        return f"{value / 1000:.0f}K"
    if value >= 1000:
        return f"{value / 1000:.1f}K".replace(".0K", "K")
    return f"{value:g}"


# A subtitle's line, and its height, which a longer subtitle wraps at.
SUBTITLE_SIZE = 12
SUBTITLE_LINE = 16


def text_width(text, size):
    """About the width of `text` at `size` points in the system's sans
    serif, of its characters' kinds: no font's metrics, but wide enough
    that a line of it fits where this says it does."""
    width = 0.0
    for char in text:
        if char in "iljI.,:;'|!()[] ":
            width += 0.29
        elif char in "frt":
            width += 0.36
        elif char in "mwMW":
            width += 0.82
        elif char.isupper() or char in "×%&@":
            width += 0.66
        elif char.isdigit():
            width += 0.57
        else:
            width += 0.53
    return width * size


def subtitle_lines(subtitle):
    """`subtitle` in lines that each fit the chart's width, broken at its
    spaces, of a margin, as the fonts of other systems than the Mac's, which
    GitHub's pages take, run wider."""
    lines, line = [], ""
    for word in subtitle.split(" "):
        wider = f"{line} {word}" if line else word
        if line and text_width(wider, SUBTITLE_SIZE) * 1.1 > WIDTH - 40:
            lines.append(line)
            line = word
        else:
            line = wider
    return lines + [line]


def top_of(subtitle):
    """Where a chart's content starts under its title and `subtitle`: `TOP`
    for a subtitle of one line, a line lower for each more."""
    return TOP + SUBTITLE_LINE * (len(subtitle_lines(subtitle)) - 1)


def header(title, subtitle, height, kind=None):
    data = f' data-chart="{kind}"' if kind else ""
    parts = [
        f'<svg xmlns="http://www.w3.org/2000/svg" class="chart"{data} width="{WIDTH}" height="{height}" '
        f'viewBox="0 0 {WIDTH} {height}" role="img" aria-label="{escape(title)}">',
        STYLE,
        f'<rect class="surface" width="{WIDTH}" height="{height}" rx="8"/>',
        f'<text class="primary" x="16" y="26" font-size="15" font-weight="600">{escape(title)}</text>',
    ]
    for index, line in enumerate(subtitle_lines(subtitle)):
        parts.append(f'<text class="secondary" x="16" y="{45 + SUBTITLE_LINE * index}" '
                     f'font-size="{SUBTITLE_SIZE}">{escape(line)}</text>')
    return parts


PANEL_GAP = 28
PANEL_HEIGHT = 166
PLOT_TOP = 44
PLOT_HEIGHT = 90
PLOT_LEFT = 38
PLOT_RIGHT = 46
SERIES = ("accent", "second")


def trends(title, subtitle, columns, panels, legend=None):
    """Small multiples of measures over releases, a panel each, two to a
    row: `columns`, `(label, is_build)` of each release, in their order,
    or `(label, is_build, report)` of its report's page;
    `panels`, each `{"title", "unit", "digits", "budget", "series"}`, and
    `better`, "lower" or "higher", of its budget,
    `series` one or two lists of a value for each release, or None where
    the release has none. Each panel has one scale from 0, its budget, if
    any, a dashed line, each release's value a dot, a build between
    releases a ring, and the last value written beside its dot; with a
    second series, `legend` names the two."""
    base = top_of(subtitle)
    rows = math.ceil(len(panels) / 2)
    top = base + 18
    height = top + rows * PANEL_HEIGHT + 6
    width = (WIDTH - 32 - PANEL_GAP) / 2
    parts = header(title, subtitle, height, "trends")
    # The legend: the series' colors where there are two, each an item that
    # the site turns its series off and on of, and the ring of a build
    # between releases.
    x = 16
    for index, name in enumerate(legend or []):
        parts.append(f'<g class="legend-item" data-series="{index}">'
                     f'<circle class="{SERIES[index]}" cx="{x + 5}" cy="{base + 2}" r="4"/>'
                     f'<text class="secondary" x="{x + 14}" y="{base + 6}" font-size="12">{escape(name)}</text></g>')
        x += 32 + 7 * len(name)
    parts.append(f'<circle class="surface context-line" cx="{x + 5}" cy="{base + 2}" r="4" stroke-width="2"/>')
    parts.append(f'<text class="secondary" x="{x + 14}" y="{base + 6}" font-size="12">'
                 'a build between releases</text>')
    for index, panel in enumerate(panels):
        left = 16 + (index % 2) * (width + PANEL_GAP)
        y0 = top + (index // 2) * PANEL_HEIGHT
        parts.extend(trend_panel(panel, columns, left, y0, width))
    parts.append("</svg>")
    return "\n".join(parts)


def trend_panel(panel, columns, left, y0, width):
    """The parts of a panel of `trends`, at `left` and `y0`, `width` wide:
    a group of its title, unit, digits, budget and series' names, as data."""
    digits, unit, budget = panel.get("digits", 1), panel.get("unit", ""), panel.get("budget")
    data = [f'data-title="{escape(panel["title"])}"', f'data-unit="{escape(unit)}"', f'data-digits="{digits}"']
    if budget is not None:
        data.append(f'data-budget="{budget:g}"')
        data.append(f'data-better="{escape(panel.get("better", "lower"))}"')
    names = [name for name in panel.get("names") or [] if name]
    if len(panel["series"]) > 1 and names:
        data.append(f'data-names="{escape("|".join(names))}"')
    parts = [f'<g class="panel" {" ".join(data)}>',
             f'<text class="primary" x="{left:.1f}" y="{y0 + 14}" font-size="12" '
             f'font-weight="600">{escape(panel["title"])}</text>']
    references = [r for r in panel.get("references", []) if r]
    values = [v for series in panel["series"] for v in series if v is not None]
    ticks = nice_ticks(max(values + ([budget] if budget else []) + [r["value"] for r in references]), 3)
    plot_left, plot_right = left + PLOT_LEFT, left + width - PLOT_RIGHT
    plot_top, plot_bottom = y0 + PLOT_TOP, y0 + PLOT_TOP + PLOT_HEIGHT
    ys = lambda value: plot_bottom - value / ticks[-1] * PLOT_HEIGHT
    step = (plot_right - plot_left) / max(len(columns) - 1, 1)
    xs = lambda index: plot_left + index * step
    for tick in ticks:
        y = ys(tick)
        parts.append(f'<line class="grid" x1="{plot_left:.1f}" y1="{y:.1f}" x2="{plot_right:.1f}" '
                     f'y2="{y:.1f}" stroke-width="1"/>')
        parts.append(f'<text class="muted tick" x="{plot_left - 6:.1f}" y="{y + 3.5:.1f}" font-size="10" '
                     f'text-anchor="end">{compact(tick)}</text>')
    for index, column in enumerate(columns):
        label, build = column[0], column[1]
        style = ' font-style="italic"' if build else ""
        parts.append(f'<text class="muted" x="{xs(index):.1f}" y="{plot_bottom + 15:.1f}" font-size="10" '
                     f'text-anchor="middle"{style}>{escape(label)}</text>')
    # Each release's column, under the marks, from its plot's top to its
    # label: what the site marks under the pointer, of the release's report.
    for index, column in enumerate(columns):
        report = f' data-report="{escape(column[2])}"' if len(column) > 2 and column[2] else ""
        x1 = max(xs(index) - step / 2, plot_left - 10)
        x2 = min(xs(index) + step / 2, plot_right + 10)
        parts.append(f'<rect class="column" x="{x1:.1f}" y="{plot_top - 6:.1f}" width="{x2 - x1:.1f}" '
                     f'height="{PLOT_HEIGHT + 26}" data-release="{escape(column[0])}" '
                     f'data-index="{index}"{report}/>')
    if budget is not None:
        y = ys(budget)
        label = panel.get("budget_label") or f"{budget:g}"
        parts.append(f'<line class="budget" x1="{plot_left:.1f}" y1="{y:.1f}" x2="{plot_right:.1f}" '
                     f'y2="{y:.1f}" stroke-width="1.5" stroke-dasharray="4 3">'
                     f'<title>budget: {escape(label)} {escape(unit)}</title></line>')
        # Its label on the side of the line away from the values.
        above = not values or sum(values) / len(values) <= budget
        ly = y - 5 if above else y + 12
        parts.append(f'<text class="secondary" x="{plot_right:.1f}" y="{ly:.1f}" font-size="10" '
                     f'text-anchor="end">budget {escape(label)}</text>')
    # The best of the other terminals, a dotted line of each series' tone,
    # and named under the panel's title, after a sample of the line.
    shown = [(which, r) for which, r in enumerate(panel.get("references", [])) if r]
    for which, reference in shown:
        y = ys(reference["value"])
        tone = "context" if len(panel["series"]) == 1 else SERIES[which]
        # Of its series' class, which the legend turns off with the series.
        parts.append(f'<line class="{tone}-line s{which}" x1="{plot_left:.1f}" y1="{y:.1f}" x2="{plot_right:.1f}" '
                     f'y2="{y:.1f}" stroke-width="1.5" stroke-dasharray="1 3" stroke-linecap="round">'
                     f'<title>{escape(reference["label"])} {escape(unit)}</title></line>')
    if shown:
        label = shown[0][1]["label"] if len(shown) == 1 else panel.get("reference_label", shown[0][1]["label"])
        parts.append(f'<line class="context-line" x1="{left:.1f}" y1="{y0 + 26:.1f}" x2="{left + 15:.1f}" '
                     f'y2="{y0 + 26:.1f}" stroke-width="1.5" stroke-dasharray="1 3" stroke-linecap="round"/>')
        parts.append(f'<text class="muted" x="{left + 21:.1f}" y="{y0 + 29.5}" font-size="10">'
                     f'{escape(label)}</text>')
    ends = []
    for which, series in enumerate(panel["series"]):
        tone = SERIES[which]
        points = [(xs(i), ys(v), v, columns[i]) for i, v in enumerate(series) if v is not None]
        # The line, through the releases that have a value, one after another.
        for (x1, y1, _, _), (x2, y2, _, _) in zip(points, points[1:]):
            parts.append(f'<line class="{tone}-line s{which}" x1="{x1:.1f}" y1="{y1:.1f}" x2="{x2:.1f}" '
                         f'y2="{y2:.1f}" stroke-width="2" stroke-linecap="round"/>')
        name = panel.get("names", [None, None])[which]
        for x, y, value, column in points:
            label, build = column[0], column[1]
            tip = f'{escape(label)}{", " + escape(name) if name else ""}: {number(value, digits)} {escape(unit)}'
            # A release's dot of its series' color in a ring of the surface; a
            # build's a ring of the color.
            style = f"surface {tone}-line" if build else f"{tone} ring"
            parts.append(f'<circle class="{style} s{which}" cx="{x:.1f}" cy="{y:.1f}" r="4" '
                         f'stroke-width="2" data-release="{escape(label)}" data-series="{which}" '
                         f'data-value="{value:g}"><title>{tip}</title></circle>')
        if points:
            ends.append((which, points[-1]))
    # The last value of each series beside its dot, but where two would meet,
    # the first series' alone, the legend and the tooltips telling the rest.
    if len(ends) == 2 and abs(ends[0][1][1] - ends[1][1][1]) < 13:
        ends = ends[:1]
    for which, (x, y, value, _) in ends:
        parts.append(f'<text class="primary tick s{which}" x="{x + 9:.1f}" y="{y + 4:.1f}" font-size="11" '
                     f'font-weight="600">{number(value, digits)}</text>')
    parts.append("</g>")
    return parts
