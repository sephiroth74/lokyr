//! The display list of a laid-out view tree: each node's box, of its
//! style's background, border, corners and shadow, whose colors the theme's
//! tokens give; its text's or its icon's glyphs, in the interface's face, in
//! its color or the nearest ancestor's; and the clips of the nodes that
//! clip their children; in the tree's order, a node over its parent and
//! over its siblings before it; and the ring of the keyboard's focus around
//! the node that has it, over them all, within its ancestors' clips.

use std::collections::{BTreeMap, BTreeSet};
use std::time::Instant;

use lokyr_plugin_sdk::view::{self, Hover, Kind, Style};
use lokyr_render_core::{Arc, Color, Item, Mark, PictureId, PlacedGlyph, Rect, Shadow, Shape};
use lokyr_text_core::FontBackend;

use crate::animation::Animations;
use crate::field::{self, FieldState, Fields};
use crate::font::Font;
use crate::layout::{Frame, Layout, Measure};
use crate::list::Lists;
use crate::theme::Tokens;
use crate::tree::{NodeId, Tree, Typeset};
use crate::{tabs, widget};

/// The width of the ring of the keyboard's focus, outside its node's box,
/// in points.
/// The inset of a menu's list's bands from its sides and from its rows'
/// edges, and their corners' radius, in points.
const MENU_INSET: f32 = 6.0;
const MENU_GAP: f32 = 2.0;
const MENU_RADIUS: f32 = 6.0;

const RING: f32 = 3.0;

/// The opacity of a disabled control, its box and its label alike, as macOS
/// dims one.
const DISABLED: f32 = 0.5;

/// The shadow of a switch's or a slider's knob, in points: how far down, and how far its
/// edge blurs.
const KNOB_SHADOW: (f32, f32) = (1.0, 2.0);

/// The top and the height of a clip across alone, a text's: down the whole
/// of any drawable, which the clips around it cut.
const ACROSS: (i32, u32) = (-(1 << 28), 1 << 29);

/// What a tree shows beside its nodes: its appearance, the node with the
/// keyboard's focus, its fields' text, caret and selection, and the nodes
/// that the pointer is over and presses, as its buttons show them.
#[derive(Clone, Copy, Debug)]
pub struct Shown<'a> {
    /// Whether the appearance is dark.
    pub dark: bool,
    /// The node with the keyboard's focus, if the tree has it.
    pub focused: Option<NodeId>,
    /// The tree's fields.
    pub fields: &'a Fields,
    /// The innermost node of a key that the pointer is over, if one.
    pub hovered: Option<NodeId>,
    /// The node that the primary button went down over, while the pointer
    /// is still over it, if one.
    pub pressed: Option<NodeId>,
    /// The slider that shows a value of its own rather than its render's,
    /// and the value, as while the pointer drags its knob, if one.
    pub slid: Option<(NodeId, f64)>,
    /// The tree's lists, their rows that show laid out.
    pub lists: &'a Lists,
    /// The transitions of its nodes, and the time to draw them at; `None`
    /// for none.
    pub motion: Option<(&'a Animations, Instant)>,
    /// Which fills of its progresses it draws, and which moving parts of
    /// the indeterminate ones, which the platform's window server draws
    /// otherwise, as `progress::fills` and `progress::sweeps` give them.
    pub fills: Fills<'a>,
    /// The pictures of its plugin's images, which its images' nodes draw.
    pub pictures: &'a Pictures,
    /// The colors of the themes that its themes' previews draw, by the
    /// themes' names.
    pub previews: &'a Previews,
}

/// The terminal's colors of a theme that a node's preview draws: its
/// background, its text's and its sixteen colors.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PreviewColors {
    /// The background.
    pub background: Color,
    /// The text's color.
    pub foreground: Color,
    /// The sixteen colors, black to bright white.
    pub palette: [Color; 16],
}

/// The colors of themes, by their names, which their previews draw: `None`
/// of a name of no theme, whose preview draws nothing; a name not there
/// yet, a placeholder; the theme in force's specimen, which a terminal's
/// specimen draws, none drawing nothing; and the themes of the views'
/// parts that name one, by their names, a part of a name not there drawn
/// of its window's own.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Previews {
    /// The themes' colors, by their names.
    pub themes: BTreeMap<String, Option<PreviewColors>>,
    /// The theme in force's specimen.
    pub specimen: Option<crate::specimen::Specimen>,
    /// The themes that the views' parts are drawn in, by their names.
    pub parts: BTreeMap<String, Themed>,
}

/// A theme that a view's part is drawn in: its tokens, whether it is a
/// dark one, and its terminal's specimen.
#[derive(Clone, Debug, PartialEq)]
pub struct Themed {
    /// Its tokens.
    pub tokens: Tokens,
    /// Whether it is dark, as its terminal's background is.
    pub dark: bool,
    /// What a terminal's specimen draws of it.
    pub specimen: crate::specimen::Specimen,
}

impl Previews {
    /// No theme's colors, no specimen, and no part's theme.
    pub const fn new() -> Self {
        Self {
            themes: BTreeMap::new(),
            specimen: None,
            parts: BTreeMap::new(),
        }
    }

    /// The tokens that the node `id` of `tree` and its children draw of:
    /// those of the theme that it names, if it is a part of one that is
    /// here, `tokens` otherwise, as those around it draw.
    pub fn tokens_of<'a>(&'a self, tree: &Tree, id: NodeId, tokens: &'a Tokens) -> &'a Tokens {
        match tree.kind(id) {
            Some(Kind::Themed(name)) => self.parts.get(name).map_or(tokens, |part| &part.tokens),
            _ => tokens,
        }
    }
}

impl std::ops::Deref for Previews {
    type Target = BTreeMap<String, Option<PreviewColors>>;

    fn deref(&self) -> &Self::Target {
        &self.themes
    }
}

impl std::ops::DerefMut for Previews {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.themes
    }
}

/// The colors of a view that shows no theme's preview.
pub static NO_PREVIEWS: Previews = Previews::new();

/// The size of a theme's preview's text, in points.
const PREVIEW_TEXT: f32 = 10.0;

/// The room inside a theme's preview's edges, in points.
const PREVIEW_PADDING: f32 = 8.0;

/// The height of each row of a theme's preview's sixteen colors, in
/// points.
const PREVIEW_SWATCH: f32 = 6.0;

/// A picture that the renderer holds of an image that a view's node shows:
/// its id, and its size in pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Picture {
    /// The renderer's picture.
    pub id: PictureId,
    /// Its width and its height, in pixels.
    pub size: (u32, u32),
}

/// The pictures of a plugin's images, by the images' ids.
pub type Pictures = BTreeMap<u64, Picture>;

/// The pictures of a view that shows no image.
pub static NO_PICTURES: Pictures = BTreeMap::new();

/// Which fills of a tree's progresses that are not indeterminate a paint
/// draws, and which moving parts of the indeterminate ones.
#[derive(Clone, Copy, Debug)]
pub enum Fills<'a> {
    /// Every fill, and no moving part: of a platform whose window server
    /// draws no fills, or of a picture of the tree.
    All,
    /// The fills and the moving parts of these progresses alone, which
    /// something drawn over them covers, as a node dragged among its
    /// siblings, a panel or a tooltip, while the platform's window server
    /// draws the others over the host's drawing: a moving part held still,
    /// as the window server holds it where the system reduces motion.
    Covered(&'a BTreeSet<NodeId>),
}

/// The display list of `tree`, laid out in `layout`, from `origin` in the
/// window's pixels: its colors of `tokens`, its texts and icons of `font`,
/// at the layout's scale, as `shown` has it: of the dark appearance or the
/// light one, the ring of the focus around its node, if it is the tree's,
/// and its fields' text, caret and selection.
pub fn paint<B: FontBackend>(
    tree: &Tree,
    layout: &Layout,
    font: &mut Font<B>,
    tokens: &Tokens,
    origin: (f32, f32),
    shown: Shown<'_>,
) -> Vec<Item> {
    let text = tokens.get("text").unwrap_or(Color::BLACK);
    paint_of(tree, layout, font, tokens, (origin, text), shown)
}

/// [`paint`], of `inherited` for the texts of the root that names no
/// color, as a list's row selected has the selection's.
fn paint_of<B: FontBackend>(
    tree: &Tree,
    layout: &Layout,
    font: &mut Font<B>,
    tokens: &Tokens,
    (origin, inherited): ((f32, f32), Color),
    shown: Shown<'_>,
) -> Vec<Item> {
    let mut painter = Painter {
        tree,
        layout,
        font,
        tokens,
        origin,
        dark: shown.dark,
        focused: shown.focused,
        fields: shown.fields,
        hovered: shown.hovered,
        pressed: shown.pressed,
        slid: shown.slid,
        lists: shown.lists,
        motion: shown.motion,
        fills: shown.fills,
        pictures: shown.pictures,
        previews: shown.previews,
        specimen: shown.previews.specimen.as_ref(),
        group: 0.0,
        clip: None,
        ring: None,
        holder: None,
        items: Vec::new(),
    };
    if let Some(root) = tree.root() {
        painter.node(root, inherited);
    }
    painter.font.set_typeset(Typeset::default());
    let mut items = painter.items;
    match painter.ring {
        Some((ring, Some(clip))) => {
            items.extend([
                Item::PushClip(clip),
                Item::Shapes(vec![ring]),
                Item::PopClip,
            ]);
        }
        Some((ring, None)) => match items.last_mut() {
            Some(Item::Shapes(shapes)) => shapes.push(ring),
            _ => items.push(Item::Shapes(vec![ring])),
        },
        None => {}
    }
    items
}

/// The room inside a tooltip's edges, in points: above and below its
/// text, and before and after it.
const TOOLTIP_PADDING: (f32, f32) = (3.0, 7.0);

/// A scroll's indicator, in points: its least height, its width, and its
/// room from its box's right edge.
const INDICATOR: (f32, f32, f32) = (24.0, 4.0, 2.0);

/// How far below the pointer's place a tooltip goes, in points, past the
/// arrow's tip.
const TOOLTIP_BELOW: f32 = 20.0;

/// The room that a tooltip keeps from its window's edges, in points.
const TOOLTIP_MARGIN: f32 = 4.0;

/// The box of a tooltip of `text`, as the pointer was at `at`, in the
/// window's pixels, of `font` at `scale`, as [`tooltip`] draws it: below
/// the pointer, or above it where the window's `room` has none below, and
/// within its edges.
pub fn tooltip_rect<B: FontBackend>(
    font: &mut Font<B>,
    text: &str,
    (at, room): ((f32, f32), (f32, f32)),
    scale: f32,
) -> Rect {
    let (down, across) = TOOLTIP_PADDING;
    let natural = Measure::text(&mut *font, text).0;
    let line = font.interface().line();
    let width = ((natural + 2.0 * across) * scale).ceil();
    let height = ((line + 2.0 * down) * scale).ceil();
    let margin = TOOLTIP_MARGIN * scale;
    let x = at.0.min(room.0 - width - margin).max(margin).round();
    let below = at.1 + TOOLTIP_BELOW * scale;
    let y = if below + height + margin <= room.1 {
        below
    } else {
        at.1 - height - margin
    }
    .max(margin)
    .round();
    Rect {
        x: x as i32,
        y: y as i32,
        width: width as u32,
        height: height as u32,
    }
}

/// The display list of a tooltip of `text`, as the pointer was at `at`, in
/// the window's pixels, of `font` at `scale` and `tokens`' colors: a box of
/// a border, rounded corners and a shadow, below the pointer, or above it
/// where the window's `room`, its width and height in pixels, has none
/// below, and within its edges.
pub fn tooltip<B: FontBackend>(
    font: &mut Font<B>,
    tokens: &Tokens,
    text: &str,
    (at, room): ((f32, f32), (f32, f32)),
    (scale, dark): (f32, bool),
) -> Vec<Item> {
    let (down, across) = TOOLTIP_PADDING;
    let boxed = tooltip_rect(font, text, (at, room), scale);
    let (x, y) = (boxed.x as f32, boxed.y as f32);
    let ascent = font.interface().ascent();
    let color = |token: &str, fallback| tokens.get(token).unwrap_or(fallback);
    let shape = Shape {
        rect: boxed,
        radius: 4.0 * scale,
        fill: color("tooltip.bg", Color::from_rgb8(255, 255, 255)),
        border: scale.round().max(1.0),
        border_color: color("tooltip.border", Color::CLEAR),
        shadow: tokens.get("shadow").map(|shadow| Shadow {
            x: 0.0,
            y: scale,
            blur: 3.0 * scale,
            color: shadow,
        }),
        arc: None,
        knockout: false,
        mark: None,
    };
    let baseline = y + (down * scale).round() + (ascent * scale).round();
    let (glyphs, _) = font.interface_text(
        text,
        (x + across * scale, baseline),
        color("tooltip.fg", Color::BLACK),
        dark,
    );
    let mut items = vec![Item::Shapes(vec![shape])];
    if !glyphs.is_empty() {
        items.push(Item::Glyphs(glyphs));
    }
    items
}

struct Painter<'a, B> {
    tree: &'a Tree,
    layout: &'a Layout,
    font: &'a mut Font<B>,
    tokens: &'a Tokens,
    origin: (f32, f32),
    dark: bool,
    focused: Option<NodeId>,
    fields: &'a Fields,
    hovered: Option<NodeId>,
    pressed: Option<NodeId>,
    slid: Option<(NodeId, f64)>,
    lists: &'a Lists,
    motion: Option<(&'a Animations, Instant)>,
    fills: Fills<'a>,
    pictures: &'a Pictures,
    previews: &'a Previews,
    /// What a terminal's specimen draws: the theme in force's, or that of
    /// the part of a theme around the node painted.
    specimen: Option<&'a crate::specimen::Specimen>,
    /// How far the hover of the nearest node of a key around the node
    /// painted shows, from 0 to 1, which its parent's hover takes.
    group: f32,
    /// The clips of the node painted, as one: `None` for none.
    clip: Option<Rect>,
    /// The ring of the focus, and the clips of its node.
    ring: Option<(Shape, Option<Rect>)>,
    /// The nearest node around the node painted that holds the ring of a
    /// focus inside it: its box, its style, and the clips around it.
    holder: Option<(Frame, Style, Option<Rect>)>,
    items: Vec<Item>,
}

impl<'a, B: FontBackend> Painter<'a, B> {
    /// Paints `id` and its children, of `inherited` for their text where
    /// they name no color: moved as its transition slides it, and of its
    /// opacity, as its transition fades it, of its children too.
    fn node(&mut self, id: NodeId, inherited: Color) {
        let own = self
            .tree
            .style(id)
            .and_then(|style| style.opacity)
            .unwrap_or(1.0);
        let (offset, mut opacity) = match (self.motion, self.tree.key(id)) {
            (Some((animations, now)), Some(key)) => (
                animations.offset(key, now),
                animations.opacity(key, own, now),
            ),
            _ => ((0.0, 0.0), own),
        };
        // Its hovers' opacity, as far as they show.
        for (hover, amount) in self.hovers(id) {
            if let Some(hovered) = hover.opacity {
                opacity += (hovered - opacity) * amount;
            }
        }
        // A disabled control dims whole, its box too.
        if self.tree.kind(id).is_some_and(Kind::disabled) {
            opacity *= DISABLED;
        }
        let (dx, dy) = (offset.0.round() as i32, offset.1.round() as i32);
        if (dx, dy) == (0, 0) && opacity >= 1.0 {
            self.node_itself(id, inherited);
            return;
        }
        // Its subtree's items apart, as the items before them would take
        // its first shapes and glyphs into theirs, which do not move.
        let before = std::mem::take(&mut self.items);
        let ringed = self.ring.is_some();
        self.node_itself(id, inherited);
        let mut own = std::mem::replace(&mut self.items, before);
        for item in &mut own {
            moved(item, (dx, dy), opacity);
        }
        self.items.extend(own);
        if !ringed && let Some((ring, _)) = &mut self.ring {
            moved_shape(ring, (dx, dy), opacity);
        }
    }

    /// Paints `id` and its children where they are: a part of a theme of a
    /// name in that theme's tokens, of its text's color for those of its
    /// children that name none, and of its terminal's specimen.
    fn node_itself(&mut self, id: NodeId, inherited: Color) {
        let part = match self.tree.kind(id) {
            Some(Kind::Themed(name)) => self.previews.parts.get(name),
            _ => None,
        };
        let Some(part) = part else {
            return self.node_within(id, inherited);
        };
        let around = (self.tokens, self.dark, self.specimen);
        self.tokens = &part.tokens;
        self.dark = part.dark;
        self.specimen = Some(&part.specimen);
        let text = part.tokens.get("text").unwrap_or(inherited);
        self.node_within(id, text);
        (self.tokens, self.dark, self.specimen) = around;
    }

    fn node_within(&mut self, id: NodeId, inherited: Color) {
        let tree = self.tree;
        let (Some(frame), Some(kind), Some(style)) =
            (self.layout.frame(tree, id), tree.kind(id), tree.style(id))
        else {
            return;
        };
        self.font.set_typeset(tree.typeset(id));
        let frame = Frame {
            x: frame.x + self.origin.0,
            y: frame.y + self.origin.1,
            ..frame
        };
        let mut color = style
            .color
            .as_ref()
            .and_then(|token| self.tokens.get(&token.0))
            .unwrap_or(inherited);
        let hovers = self.hovers(id);
        for (hover, amount) in &hovers {
            if let Some(hovered) = hover
                .color
                .as_ref()
                .and_then(|token| self.tokens.get(&token.0))
            {
                color = mixed(color, over(hovered, color), *amount);
            }
        }
        // A field, a button, a toggle and a separator of no box of their
        // own take theirs, a button's and a toggle's of their state; a
        // progress's background is its track's, which it draws itself.
        let boxed;
        let own = style.background.is_none() && style.border.is_none();
        let given = style;
        let style = match kind {
            Kind::Progress(_) => {
                boxed = Style {
                    background: None,
                    ..style.clone()
                };
                &boxed
            }
            Kind::Field(field) if own => {
                // A search field a capsule, as macOS's.
                boxed = if field.search && style.radius <= 0.0 {
                    Style {
                        radius: frame.height / self.layout.scale() / 2.0,
                        ..field_box(style)
                    }
                } else {
                    field_box(style)
                };
                &boxed
            }
            Kind::Button(_) | Kind::Toggle(_) | Kind::PopUp(_) if own => {
                let state = (self.hovered == Some(id), self.pressed == Some(id));
                boxed = widget_box(kind, style, state);
                &boxed
            }
            Kind::Separator if own => {
                boxed = Style {
                    background: Some(view::Token::from("separator")),
                    ..style.clone()
                };
                &boxed
            }
            // A group box a rounded fill, as macOS 27's.
            Kind::Group if own => {
                boxed = Style {
                    background: Some(view::Token::from("group.bg")),
                    radius: if style.radius > 0.0 {
                        style.radius
                    } else {
                        widget::GROUP_RADIUS
                    },
                    ..style.clone()
                };
                &boxed
            }
            _ => style,
        };
        if self.focused == Some(id) && !style.hides_ring {
            // A view of tabs' ring goes round its control, of a button's
            // corners, and a switch's round its track, of its own.
            let control = match kind {
                Kind::Tabs(_) => self
                    .layout
                    .control(tree, id)
                    .map(|control| Frame {
                        x: control.x + self.origin.0,
                        y: control.y + self.origin.1,
                        ..control
                    })
                    .map(|control| (control, widget::RADIUS)),
                Kind::Switch(switch) => Some((
                    self.switch_track(frame, switch.size),
                    widget::track(switch.size).1 / 2.0,
                )),
                // A checkbox's round its box, a group's round the circle of
                // its option chosen, or of its first that can be.
                Kind::Checkbox(checkbox) => Some((
                    self.check_box(frame, checkbox.size),
                    widget::check_side(checkbox.size) * widget::CHECK_ROUNDING,
                )),
                // A slider's round its knob.
                Kind::Slider(slider) => {
                    let (_, knob) = self.slider_parts(id, slider, frame);
                    Some((knob, widget::slider_knob(slider.size).1 / 2.0))
                }
                Kind::Radios(radios) => {
                    let at = radios
                        .chosen
                        .or_else(|| radios.options.iter().position(|option| !option.disabled))
                        .unwrap_or(0);
                    self.layout.options(tree, id).get(at).map(|option| {
                        let option = Frame {
                            x: option.x + self.origin.0,
                            y: option.y + self.origin.1,
                            ..*option
                        };
                        (
                            self.check_box(option, radios.size),
                            widget::check_side(radios.size) / 2.0,
                        )
                    })
                }
                _ => None,
            };
            let rounded = |radius| Style {
                radius,
                ..style.clone()
            };
            // A node around it that holds its ring takes it, round its own
            // box, within its own clips.
            self.ring = match (&self.holder, control) {
                (Some((around, held, clip)), _) => {
                    self.ring(*around, held).map(|ring| (ring, *clip))
                }
                (None, Some((control, radius))) => self
                    .ring(control, &rounded(radius))
                    .map(|ring| (ring, self.clip)),
                (None, None) => self.ring(frame, style).map(|ring| (ring, self.clip)),
            };
        }
        if let Some(shape) = self.hovered_shape(frame, style, &hovers) {
            self.push_shape(shape);
        }
        match kind {
            Kind::Text(text) => match tree.layout(id).and_then(|layout| layout.lines) {
                Some(most) if most != 1 => self.text_lines(text, frame, most, color),
                _ => {
                    let natural = self.layout.measured(id).map(|(width, _)| width);
                    self.text(text, frame, natural, color);
                }
            },
            Kind::Icon(name) => self.icon(name, frame, color),
            Kind::Keys(keys) => {
                // Of `keycap.fg`, but where the node names a color.
                let color = match &given.color {
                    Some(_) => color,
                    None => self.tokens.get("keycap.fg").unwrap_or(color),
                };
                self.keys(keys, frame, color, false);
            }
            Kind::Field(field) => self.field(id, field, (frame, style), color),
            Kind::Button(view::Button {
                label, icon, size, ..
            })
            | Kind::Toggle(view::Toggle {
                label, icon, size, ..
            }) => {
                let link = matches!(kind, Kind::Button(button) if button.link);
                let own = own && !link;
                let color = match kind {
                    Kind::Toggle(toggle) if toggle.on => {
                        self.tokens.get("toggle.on.fg").unwrap_or(color)
                    }
                    _ if link => self.tokens.get("accent").unwrap_or(color),
                    // A default or a destructive button of no box of its
                    // own, its label of its variant's color.
                    Kind::Button(button) if own => match button.variant {
                        view::ButtonVariant::Default => {
                            self.tokens.get("button.default.fg").unwrap_or(color)
                        }
                        view::ButtonVariant::Destructive => {
                            self.tokens.get("button.destructive.fg").unwrap_or(color)
                        }
                        view::ButtonVariant::Plain => color,
                    },
                    _ => color,
                };
                match kind {
                    // A label of key caps, in the middle of its box.
                    Kind::Button(button) if button.keycaps => {
                        let color = self.tokens.get("keycap.fg").unwrap_or(color);
                        self.keys(label, frame, color, true);
                    }
                    _ => self.widget((label, icon), (frame, *size), color, link),
                }
            }
            Kind::Switch(switch) => self.switch(id, switch, frame, color),
            Kind::Checkbox(checkbox) => self.checkbox(id, checkbox, frame, color),
            Kind::Radios(radios) => self.radios(id, radios, color),
            Kind::PopUp(pop_up) => self.pop_up(pop_up, frame, color),
            Kind::Slider(slider) => self.slider(id, slider, frame),
            Kind::List(list) => self.list(id, list, (frame, style), color),
            Kind::Progress(progress) => self.progress(id, progress, frame, given),
            Kind::Tabs(view) => self.tabs(id, view, frame, color),
            Kind::Image(image) => self.image(*image, frame),
            Kind::ThemePreview(name) => self.theme_preview(name, frame),
            Kind::TerminalSpecimen => self.terminal_specimen(frame),
            Kind::Group => self.group_lines(id),
            Kind::Container | Kind::Themed(_) | Kind::Spacer | Kind::Separator | Kind::Scroll => {}
        }
        let children = tree.children(id);
        if children.is_empty() {
            return;
        }
        // A scroll area clips its children, which its scroll moves.
        let clips = style.clip || matches!(kind, Kind::Scroll);
        let outer = self.clip;
        // A node that holds the ring of a focus inside it, for its
        // children.
        let outer_holder = style
            .holds_ring
            .then(|| self.holder.replace((frame, style.clone(), outer)));
        if clips {
            let inside = inside_border(rect(frame), style, self.layout.scale());
            self.items.push(Item::PushClip(inside));
            self.clip = Some(outer.map_or(inside, |outer| intersection(outer, inside)));
        }
        // Its children take its hover as their parent's, a node of a key
        // around them.
        let outer_group = self.group;
        if let (Some(key), Some((animations, now))) = (tree.key(id), self.motion) {
            self.group = animations.hover(key, now);
        }
        // A node dragged among its siblings shows over them.
        let raised = self
            .motion
            .and_then(|(animations, _)| animations.raised())
            .and_then(|key| tree.by_key(key))
            .filter(|raised| children.contains(raised));
        for &child in children.iter().filter(|&&child| Some(child) != raised) {
            self.node(child, color);
        }
        if let Some(raised) = raised {
            self.node(raised, color);
        }
        self.group = outer_group;
        if let Some(outer_holder) = outer_holder {
            self.holder = outer_holder;
        }
        if matches!(kind, Kind::Scroll) && !style.hides_indicator {
            let scale = self.layout.scale();
            let room = self.layout.scroll_room(tree, id) / scale;
            let scrolled = (self.layout.scrolled(id) / scale, room);
            let shown = self.indicator_shows(id);
            if crate::layout::across(tree, id) {
                self.indicator_across(frame, scrolled, shown);
            } else {
                self.indicator(frame, scrolled, shown);
            }
        }
        if clips {
            self.items.push(Item::PopClip);
            self.clip = outer;
        }
    }

    /// The view of tabs `id`, of `view`, at `frame`: its box, and its
    /// control inside it at its top, of its tabs side by side, a line
    /// between two of them that are not chosen, the chosen one tinted, a
    /// disabled one dimmed, the others' texts in `color`.
    fn tabs(&mut self, id: NodeId, view: &view::Tabs, frame: Frame, color: Color) {
        let scale = self.layout.scale();
        let origin = self.origin;
        let moved = |part: Frame| Frame {
            x: part.x + origin.0,
            y: part.y + origin.1,
            ..part
        };
        let Some(control) = self.layout.control(self.tree, id).map(moved) else {
            return;
        };
        let segments: Vec<Frame> = self
            .layout
            .segments(self.tree, id)
            .into_iter()
            .map(moved)
            .collect();
        // The box, of the whole view, its control inside it at its top.
        if let Some(fill) = self.tokens.get("segments.box.bg") {
            self.push_shape(Shape {
                radius: tabs::RADIUS * scale,
                border: scale.round().max(1.0),
                border_color: self
                    .tokens
                    .get("segments.box.border")
                    .unwrap_or(Color::CLEAR),
                ..Shape::filled(rect(frame), fill)
            });
        }
        let radius = widget::RADIUS * scale;
        if let Some(track) = self.tokens.get("segments.bg") {
            self.push_shape(Shape {
                radius,
                ..Shape::filled(rect(control), track)
            });
        }
        let line = self.tokens.get("separator");
        let thin = scale.round().max(1.0);
        for (at, (tab, segment)) in view.tabs.iter().zip(&segments).enumerate() {
            let chosen = at == view.chosen;
            if chosen && let Some(tint) = self.tokens.get("segments.chosen.bg") {
                self.push_shape(Shape {
                    radius,
                    ..Shape::filled(rect(*segment), tint)
                });
            }
            if at > 0
                && !chosen
                && at - 1 != view.chosen
                && let Some(line) = line
            {
                let height = (segment.height / 2.0).round();
                let between = Frame {
                    x: segment.x.round(),
                    y: (segment.y + (segment.height - height) / 2.0).round(),
                    width: thin,
                    height,
                };
                self.push_shape(Shape::filled(rect(between), line));
            }
            let text = if tab.disabled {
                self.tokens.get("text.disabled").unwrap_or(color)
            } else if chosen {
                self.tokens.get("segments.chosen.fg").unwrap_or(color)
            } else {
                color
            };
            self.widget((&tab.label, &tab.icon), (*segment, view.size), text, false);
        }
    }

    /// The list `id`'s rows that show, of `list`, within its box at
    /// `frame`, of `style`, inside its border: each of the selection's
    /// background where it is selected, of the accent's while the list has
    /// the keyboard's focus, its texts in `color`, or the selection's; and
    /// its scroll's indicator. A menu's list's selection is of the accent's
    /// always, and its row under the pointer hovered, each a band of
    /// rounded corners inset from its edges.
    fn list(
        &mut self,
        id: NodeId,
        list: &view::List,
        (frame, style): (Frame, &Style),
        color: Color,
    ) {
        let Some(state) = self.tree.key(id).and_then(|key| self.lists.state(key)) else {
            return;
        };
        let scale = self.layout.scale();
        let inside = inside_border(rect(frame), style, scale);
        self.items.push(Item::PushClip(inside));
        let focused = self.focused == Some(id) || list.menu;
        let hover = list
            .menu
            .then(|| self.tokens.get("list.selection.inactive.bg"))
            .flatten();
        let (selection, selected_color) = if focused {
            (
                self.tokens.get("list.selection.bg"),
                self.tokens.get("list.selection.fg").unwrap_or(color),
            )
        } else {
            (self.tokens.get("list.selection.inactive.bg"), color)
        };
        let fields = Fields::new();
        let lists = Lists::new();
        let divider = self.tokens.get("separator");
        for (index, top) in state.visible(list) {
            let y = frame.y + top * scale;
            // A line over the row of an item that starts a group, in the
            // room above its band, as wide as the bands.
            let starts_group = index
                .checked_sub(list.first)
                .and_then(|at| list.items.get(at))
                .is_some_and(|item| item.divider);
            if starts_group && let Some(line) = divider {
                let inset = if list.menu {
                    (MENU_INSET * scale).round()
                } else {
                    0.0
                };
                let above = Frame {
                    x: (frame.x + inset).round(),
                    y: y.round(),
                    width: (frame.width - 2.0 * inset).max(0.0).round(),
                    height: scale.round().max(1.0),
                };
                self.push_shape(Shape::filled(rect(above), line));
            }
            // A heading takes no band, as no selection nor pointer does.
            let titles = crate::list::heading(list, index);
            let selected = state.selected() == Some(index) && !titles;
            let hovered = state.hovered() == Some(index) && !titles;
            let fill = if selected {
                selection
            } else if hovered {
                hover
            } else {
                None
            };
            if let Some(fill) = fill {
                let height = state.height_of(list, index) * scale;
                let band = Rect {
                    x: frame.x.round() as i32,
                    y: y.round() as i32,
                    width: frame.width.round() as u32,
                    height: ((y + height).round() - y.round()).max(0.0) as u32,
                };
                if list.menu {
                    let (inset, gap) = ((MENU_INSET * scale).round(), (MENU_GAP * scale).round());
                    let band = Rect {
                        x: band.x + inset as i32,
                        y: band.y + gap as i32,
                        width: band.width.saturating_sub(2 * inset as u32),
                        height: band.height.saturating_sub(2 * gap as u32),
                    };
                    self.push_shape(Shape {
                        radius: (MENU_RADIUS * scale).round(),
                        ..Shape::filled(band, fill)
                    });
                } else {
                    self.push_shape(Shape::filled(band, fill));
                }
            }
            let Some(row) = state.row(index) else {
                continue;
            };
            let inherited = if selected { selected_color } else { color };
            // A row shorter than the list's rows' height, in the middle of
            // its own.
            let natural = row
                .tree()
                .root()
                .and_then(|root| row.layout().frame(row.tree(), root))
                .map_or(0.0, |root| root.height);
            let slot = state.height_of(list, index) * scale;
            // A heading's at the bottom of its own, over the items that it
            // titles.
            let room = (slot - natural).max(0.0);
            let top = y + if row.heading() { room } else { room / 2.0 }.round();
            let mut items = paint_of(
                row.tree(),
                row.layout(),
                &mut *self.font,
                self.tokens,
                ((frame.x, top), inherited),
                Shown {
                    dark: self.dark,
                    focused: None,
                    fields: &fields,
                    hovered: None,
                    pressed: None,
                    slid: None,
                    lists: &lists,
                    motion: None,
                    fills: self.fills,
                    pictures: self.pictures,
                    previews: self.previews,
                },
            );
            // On the accent's selection, every text of the row in its
            // color, a shortcut's of its own secondary color too, which
            // would not read on it.
            if selected && focused {
                for item in &mut items {
                    if let Item::Glyphs(glyphs) = item {
                        for glyph in glyphs.iter_mut() {
                            glyph.color = selected_color;
                        }
                    }
                }
            }
            self.items.extend(items);
        }
        let shown = self.indicator_shows(id);
        self.indicator(frame, state.extent(list), shown);
        self.items.push(Item::PopClip);
    }

    /// A progress, `id`, at `frame`, of `style`: its track, of the style's
    /// background or `progress.track`, and its fill as far as its value, of
    /// the style's color or its state's token, unless the window server
    /// draws it; a bar's from its left, of its corners' radius, a ring's
    /// clockwise from its top, of its line's thickness, an outline's from
    /// its left along its top and its bottom at once, of its line's
    /// thickness and its parent's corners' radius; the dots' lit as far as
    /// its value's thirds, of the window server's drawing none. An
    /// indeterminate one's track alone, as the window server moves its
    /// part over it.
    fn progress(&mut self, id: NodeId, progress: &view::Progress, frame: Frame, style: &Style) {
        let scale = self.layout.scale();
        let token = |token: Option<&view::Token>, fallback: &str| {
            token
                .and_then(|token| self.tokens.get(&token.0))
                .or_else(|| self.tokens.get(fallback))
        };
        let state = match progress.state {
            view::ProgressState::Normal | view::ProgressState::Indeterminate => "progress.normal",
            view::ProgressState::Error => "progress.error",
            view::ProgressState::Paused => "progress.paused",
        };
        let track = token(style.background.as_ref(), "progress.track");
        let fill = token(style.color.as_ref(), state);
        let indeterminate = progress.state == view::ProgressState::Indeterminate;
        let (all, covered) = match self.fills {
            Fills::All => (true, false),
            Fills::Covered(covered) => (false, covered.contains(&id)),
        };
        // An indeterminate one's moving part, covered, held still at its
        // start, of its share of the bar, the turn or the outline.
        let still = covered && indeterminate;
        let value = if still {
            progress.segment
        } else {
            progress.value
        }
        .clamp(0.0, 1.0);
        let filled = (still || (all || covered) && !indeterminate) && value > 0.0;
        match progress.shape {
            view::ProgressShape::Bar => {
                let bar = rect(frame);
                let radius = crate::progress::radius(progress, frame.height, scale);
                // A track of no color draws nothing.
                if let Some(track) = track.filter(|track| track.alpha > 0.0) {
                    self.push_shape(Shape {
                        radius,
                        ..Shape::filled(bar, track)
                    });
                }
                if let Some(fill) = fill.filter(|_| filled) {
                    let width = (bar.width as f32 * value).round() as u32;
                    self.push_shape(Shape {
                        radius,
                        ..Shape::filled(Rect { width, ..bar }, fill)
                    });
                }
            }
            view::ProgressShape::Ring => {
                let square = rect(crate::progress::ring_square(frame));
                let thickness = progress.thickness * scale;
                let arc = |span| Arc {
                    start: 0.0,
                    span,
                    thickness,
                };
                if let Some(track) = track.filter(|track| track.alpha > 0.0) {
                    self.push_shape(Shape {
                        arc: Some(arc(1.0)),
                        knockout: false,
                        ..Shape::filled(square, track)
                    });
                }
                if let Some(fill) = fill.filter(|_| filled) {
                    self.push_shape(Shape {
                        arc: Some(arc(value)),
                        knockout: false,
                        ..Shape::filled(square, fill)
                    });
                }
            }
            view::ProgressShape::Outline => {
                let outline = rect(frame);
                let line = |color| Shape {
                    radius: crate::progress::outline_radius(self.tree, id, progress, scale),
                    border: progress.thickness * scale,
                    border_color: color,
                    ..Shape::filled(outline, Color::CLEAR)
                };
                if let Some(track) = track.filter(|track| track.alpha > 0.0) {
                    let track = line(track);
                    self.push_shape(track);
                }
                // The line within its left part, as far as its value.
                if let Some(fill) = fill.filter(|_| filled) {
                    let fill = line(fill);
                    let width = (outline.width as f32 * value).round() as u32;
                    self.items.push(Item::PushClip(Rect { width, ..outline }));
                    self.push_shape(fill);
                    self.items.push(Item::PopClip);
                }
            }
            view::ProgressShape::Dots => {
                let square = crate::progress::ring_square(frame);
                let (centers, diameter) = crate::progress::dots(square.width);
                // Of a value, as many lit as its thirds, from the top; the
                // window server lights an indeterminate one's in turn.
                let lit = if still {
                    1
                } else if indeterminate {
                    0
                } else {
                    (value * 3.0).ceil() as usize
                };
                for (at, (x, y)) in centers.into_iter().enumerate() {
                    let color = if at < lit {
                        fill
                    } else {
                        track.filter(|track| track.alpha > 0.0)
                    };
                    let Some(color) = color else {
                        continue;
                    };
                    let dot = rect(Frame {
                        x: square.x + x - diameter / 2.0,
                        y: square.y + y - diameter / 2.0,
                        width: diameter,
                        height: diameter,
                    });
                    self.push_shape(Shape {
                        radius: dot.width.min(dot.height) as f32 / 2.0,
                        ..Shape::filled(dot, color)
                    });
                }
            }
        }
    }

    /// How much the scroll's indicator of the list or the scroll area
    /// `id` shows, as its view scrolled and the system shows its scroll
    /// bars: whole of a tree painted of no motion, as a picture of it.
    fn indicator_shows(&self, id: NodeId) -> f32 {
        self.motion.map_or(1.0, |(animations, now)| {
            animations.indicator(self.tree.key(id), now)
        })
    }

    /// The indicator of a scroll within `frame`, scrolled down `scrolled`
    /// points of `room`, at its right edge, of the opacity `shown`, as
    /// macOS's overlay scroll bars show it: none of a content that fits.
    fn indicator(&mut self, frame: Frame, (scrolled, room): (f32, f32), shown: f32) {
        let Some(color) = self.tokens.get("scrollbar") else {
            return;
        };
        if room <= 0.0 || shown <= 0.0 {
            return;
        }
        let color = color.with_alpha(color.alpha * shown.min(1.0));
        let scale = self.layout.scale();
        let view = frame.height;
        let total = view + room * scale;
        let height = (view * view / total).max(INDICATOR.0 * scale).min(view);
        let top = frame.y + (view - height) * (scrolled / room).clamp(0.0, 1.0);
        let (width, inset) = (INDICATOR.1 * scale, INDICATOR.2 * scale);
        self.push_shape(Shape {
            radius: width / 2.0,
            ..Shape::filled(
                Rect {
                    x: (frame.x + frame.width - width - inset).round() as i32,
                    y: top.round() as i32,
                    width: width.round() as u32,
                    height: height.round() as u32,
                },
                color,
            )
        });
    }

    /// The indicator of a scroll across `frame`, a row's, scrolled
    /// rightwards `scrolled` of `room`, in points, at its bottom edge, of
    /// the opacity `shown`, as [`Painter::indicator`] is at a column's
    /// right edge.
    fn indicator_across(&mut self, frame: Frame, (scrolled, room): (f32, f32), shown: f32) {
        let Some(color) = self.tokens.get("scrollbar") else {
            return;
        };
        if room <= 0.0 || shown <= 0.0 {
            return;
        }
        let color = color.with_alpha(color.alpha * shown.min(1.0));
        let scale = self.layout.scale();
        let view = frame.width;
        let total = view + room * scale;
        let width = (view * view / total).max(INDICATOR.0 * scale).min(view);
        let left = frame.x + (view - width) * (scrolled / room).clamp(0.0, 1.0);
        let (height, inset) = (INDICATOR.1 * scale, INDICATOR.2 * scale);
        self.push_shape(Shape {
            radius: height / 2.0,
            ..Shape::filled(
                Rect {
                    x: left.round() as i32,
                    y: (frame.y + frame.height - height - inset).round() as i32,
                    width: width.round() as u32,
                    height: height.round() as u32,
                },
                color,
            )
        });
    }

    /// The ring of the focus around a node's box at `frame`, of `style`:
    /// outside its edges, its corners round of the box's radius and its
    /// own width; `None` if the theme lacks its color.
    fn ring(&self, frame: Frame, style: &Style) -> Option<Shape> {
        let color = self.tokens.get("focus.ring")?;
        let scale = self.layout.scale();
        let width = (RING * scale).round().max(1.0);
        let inner = rect(frame);
        let outset = width as u32;
        Some(Shape {
            rect: Rect {
                x: inner.x.saturating_sub_unsigned(outset),
                y: inner.y.saturating_sub_unsigned(outset),
                width: inner.width.saturating_add(outset.saturating_mul(2)),
                height: inner.height.saturating_add(outset.saturating_mul(2)),
            },
            radius: style.radius * scale + width,
            fill: Color::CLEAR,
            border: width,
            border_color: color,
            shadow: None,
            arc: None,
            knockout: false,
            mark: None,
        })
    }

    /// The shape of a node's box at `frame`, of `style`: `None` for a box
    /// that draws nothing, of no width or height, or whose tokens the theme
    /// lacks.
    fn shape(&self, frame: Frame, style: &Style) -> Option<Shape> {
        let pixels = rect(frame);
        if pixels.width == 0 || pixels.height == 0 {
            return None;
        }
        let scale = self.layout.scale();
        let color = |token: &lokyr_plugin_sdk::view::Token| self.tokens.get(&token.0);
        let fill = style.background.as_ref().and_then(color);
        let border = style
            .border
            .as_ref()
            .and_then(|border| color(&border.color));
        let shadow = style.shadow.as_ref().and_then(|shadow| {
            Some(Shadow {
                x: shadow.x * scale,
                y: shadow.y * scale,
                blur: shadow.blur * scale,
                color: color(&shadow.color)?,
            })
        });
        if fill.is_none() && border.is_none() && shadow.is_none() {
            return None;
        }
        Some(Shape {
            rect: pixels,
            radius: style.radius * scale,
            fill: fill.unwrap_or(Color::CLEAR),
            border: border.map_or(0.0, |_| border_pixels(style, scale) as f32),
            border_color: border.unwrap_or(Color::CLEAR),
            shadow,
            arc: None,
            knockout: style
                .background
                .as_ref()
                .is_some_and(|token| self.tokens.knocks_out(&token.0)),
            mark: None,
        })
    }

    /// The hovers of `id` that show, each with how far: its own, as far as
    /// the pointer's hover of it, its parent's, as far as the hover of the
    /// nearest node of a key around it, and its press, over them.
    fn hovers(&self, id: NodeId) -> Vec<(&'a Hover, f32)> {
        let (Some(style), Some((animations, now))) = (self.tree.style(id), self.motion) else {
            return Vec::new();
        };
        let own = style.hover.as_ref().and_then(|hover| {
            let amount = animations.hover(self.tree.key(id)?, now);
            Some((hover, amount))
        });
        let parent = style.parent_hover.as_ref().map(|hover| (hover, self.group));
        // A press over its hover.
        let pressed = style.pressed.as_ref().and_then(|pressed| {
            let amount = animations.press(self.tree.key(id)?, now);
            Some((pressed, amount))
        });
        own.into_iter()
            .chain(parent)
            .chain(pressed)
            .filter(|(_, amount)| *amount > 0.0)
            .collect()
    }

    /// The box of `style` at `frame`, as [`Painter::shape`] gives it, of
    /// the background and the border of `hovers` over its own, each over
    /// the ones before, as far as they show: from a clear one where the
    /// style has none.
    fn hovered_shape(
        &self,
        frame: Frame,
        style: &Style,
        hovers: &[(&Hover, f32)],
    ) -> Option<Shape> {
        let mut shape = self.shape(frame, style);
        let scale = self.layout.scale();
        for &(hover, amount) in hovers {
            let fill = hover
                .background
                .as_ref()
                .and_then(|token| self.tokens.get(&token.0));
            let border = hover
                .border
                .as_ref()
                .and_then(|border| Some((self.tokens.get(&border.color.0)?, border.width)));
            if fill.is_none() && border.is_none() {
                continue;
            }
            let pixels = rect(frame);
            if pixels.width == 0 || pixels.height == 0 {
                continue;
            }
            let shown = shape.get_or_insert(Shape {
                rect: pixels,
                radius: style.radius * scale,
                fill: Color::CLEAR,
                border: 0.0,
                border_color: Color::CLEAR,
                shadow: None,
                arc: None,
                knockout: false,
                mark: None,
            });
            // Over the box's own colors, as its theme's veils are.
            if let Some(fill) = fill {
                shown.fill = mixed(shown.fill, over(fill, shown.fill), amount);
            }
            if let Some((color, width)) = border {
                let width = (width * scale).round().max(0.0);
                shown.border += (width - shown.border) * amount;
                shown.border_color =
                    mixed(shown.border_color, over(color, shown.border_color), amount);
            }
        }
        shape
    }

    /// The picture of the image `image` whole within `frame`, in its
    /// middle, of its own proportions; nothing of an image that the
    /// renderer holds no picture of.
    fn image(&mut self, image: u64, frame: Frame) {
        let Some(picture) = self.pictures.get(&image) else {
            return;
        };
        let (width, height) = (picture.size.0 as f32, picture.size.1 as f32);
        if width < 1.0 || height < 1.0 || frame.width < 1.0 || frame.height < 1.0 {
            return;
        }
        let fit = (frame.width / width).min(frame.height / height);
        let (shown_width, shown_height) = ((width * fit).round(), (height * fit).round());
        self.items.push(Item::Picture {
            rect: Rect {
                x: (frame.x + (frame.width - shown_width) / 2.0).round() as i32,
                y: (frame.y + (frame.height - shown_height) / 2.0).round() as i32,
                width: shown_width as u32,
                height: shown_height as u32,
            },
            picture: picture.id,
        });
    }

    /// The sample terminal of the theme `name` within `frame`, of its
    /// colors of the previews: its background, of rounded corners, a
    /// prompt, an `ls` and a line of colored words in the terminal's family
    /// at a small size, and the sixteen colors in two rows at its foot; a
    /// placeholder of the fields' background while the previews lack its
    /// colors, as they come off the main thread; nothing out of the clip,
    /// as of a card scrolled away, nor of a name of no theme.
    /// Paints a terminal's specimen of the theme in force within `frame`:
    /// its background, of rounded corners, and its cells from its top left
    /// corner, past its padding, as the panes draw theirs, the gutter's
    /// bars in the padding, clipped to the frame; nothing of no specimen.
    fn terminal_specimen(&mut self, frame: Frame) {
        let Some(specimen) = self.specimen else {
            return;
        };
        let scale = self.layout.scale();
        let background = Color::from_rgb8(
            specimen.colors.background.r,
            specimen.colors.background.g,
            specimen.colors.background.b,
        );
        self.push_shape(Shape {
            radius: 8.0 * scale,
            ..Shape::filled(rect(frame), background)
        });
        let padding = (crate::specimen::PADDING * scale).round();
        let origin = (
            (frame.x + padding).round() as i32,
            (frame.y + padding).round() as i32,
        );
        let cell = *self.font.cell();
        let (cells, bars) = crate::specimen::cells(
            specimen,
            &cell,
            origin,
            (padding as u32, f64::from(scale)),
            self.tokens,
            self.font,
        );
        self.items.push(Item::PushClip(rect(frame)));
        self.items.push(Item::Cells(cells));
        if !bars.is_empty() {
            self.items.push(Item::Shapes(bars));
        }
        self.items.push(Item::PopClip);
    }

    fn theme_preview(&mut self, name: &str, frame: Frame) {
        let shown = self.clip.is_none_or(|clip| {
            let (x, y) = (clip.x as f32, clip.y as f32);
            frame.x < x + clip.width as f32
                && x < frame.x + frame.width
                && frame.y < y + clip.height as f32
                && y < frame.y + frame.height
        });
        if !shown {
            return;
        }
        let scale = self.layout.scale();
        let colors = match self.previews.get(name) {
            Some(Some(colors)) => *colors,
            Some(None) => return,
            None => {
                let fill = self.tokens.get("field.bg").unwrap_or(Color::CLEAR);
                self.push_shape(Shape {
                    radius: 6.0 * scale,
                    ..Shape::filled(rect(frame), fill)
                });
                return;
            }
        };
        self.push_shape(Shape {
            radius: 6.0 * scale,
            ..Shape::filled(rect(frame), colors.background)
        });
        let padding = (PREVIEW_PADDING * scale).round();
        self.font.set_typeset(Typeset {
            size: view::TextSize::Small,
            points: Some(PREVIEW_TEXT),
            weight: view::FontWeight::Regular,
            family: view::FontFamily::Terminal,
        });
        let face = self.font.interface();
        let (line, ascent) = (face.line() * scale, face.ascent() * scale);
        let (text, palette) = (colors.foreground, colors.palette);
        let lines: [&[(&str, Color)]; 3] = [
            &[("~/lokyr", palette[4]), (" $", palette[5]), (" ls", text)],
            &[
                ("src", palette[12]),
                ("  docs", palette[12]),
                ("  build.sh", palette[10]),
                ("  README.md", text),
            ],
            &[
                ("ok", palette[2]),
                ("  warn", palette[3]),
                ("  fail", palette[1]),
            ],
        ];
        // The text within the preview, as a narrow one cuts its lines.
        self.items.push(Item::PushClip(rect(frame)));
        let mut top = frame.y + padding;
        for runs in lines {
            let baseline = (top + ascent).round();
            let mut x = frame.x + padding;
            for &(words, color) in runs {
                let (glyphs, end) = self.font.interface_text(words, (x, baseline), color, true);
                self.glyphs(glyphs);
                x = end;
            }
            top += line;
        }
        self.items.push(Item::PopClip);
        // The sixteen colors, in two rows at its foot.
        let side = ((frame.width - 2.0 * padding) / 8.0).floor().max(1.0);
        let height = (PREVIEW_SWATCH * scale).round().max(1.0);
        let bottom = frame.y + frame.height - padding;
        for (at, &color) in palette.iter().enumerate() {
            let (row, column) = ((at / 8) as f32, (at % 8) as f32);
            let swatch = Frame {
                x: frame.x + padding + column * side,
                y: bottom - (2.0 - row) * height,
                width: side,
                height,
            };
            self.push_shape(Shape::filled(rect(swatch), color));
        }
    }

    /// Adds `shape` to the shapes of the item before, if they are shapes.
    fn push_shape(&mut self, shape: Shape) {
        match self.items.last_mut() {
            Some(Item::Shapes(shapes)) => shapes.push(shape),
            _ => self.items.push(Item::Shapes(vec![shape])),
        }
    }

    /// The field `id` within its box at `frame`, of `style`, inside its
    /// border: its selection, behind its text, its text in `color` or its
    /// placeholder in the secondary text's, scrolled across as its state
    /// has it, and its caret, while it has the keyboard's focus; a search
    /// field's text between its magnifying glass, in `color`, and its clear
    /// button, of the secondary text's, while it holds text.
    fn field(
        &mut self,
        id: NodeId,
        field: &view::Field,
        (frame, style): (Frame, &Style),
        color: Color,
    ) {
        let scale = self.layout.scale();
        let state = self.tree.key(id).and_then(|key| self.fields.state(key));
        let showing = state.map(FieldState::showing);
        let text = showing.as_ref().map_or("", |showing| showing.text.as_ref());
        let focused = self.focused == Some(id);
        let face = self.font.interface();
        let (line, ascent) = (face.line() * scale, face.ascent() * scale);
        let top = (frame.y + (frame.height - line) / 2.0).round();
        let baseline = top + ascent.round();
        let scroll = state.map_or(0.0, FieldState::scroll);
        let (left, right) = field::insets(self.tree, id);
        let start = frame.x + left * scale - scroll * scale;
        let parts = field::search_parts(self.tree, self.layout, id).map(|(glass, clear)| {
            let moved = |part: Frame| Frame {
                x: part.x + self.origin.0,
                y: part.y + self.origin.1,
                ..part
            };
            (moved(glass), moved(clear))
        });
        if let Some((glass, clear)) = parts {
            let glyph = field::search_glyph(self.tree.typeset(id)) * scale;
            self.push_shape(Shape {
                mark: Some(Mark::Magnifier(glyph)),
                ..Shape::filled(rect(glass), color)
            });
            if !text.is_empty() {
                let secondary = self.tokens.get("text.secondary").unwrap_or(color);
                self.push_shape(Shape {
                    mark: Some(Mark::Clear(glyph)),
                    ..Shape::filled(rect(clear), secondary)
                });
            }
        }
        // A search field's text between its glyphs.
        let mut within = inside_border(rect(frame), style, scale);
        if parts.is_some() {
            let from = (frame.x + left * scale).round() as i32;
            let to = (frame.x + frame.width - right * scale).round() as i32;
            within.x = from;
            within.width = u32::try_from(to - from).unwrap_or(0);
        }
        self.items.push(Item::PushClip(within));
        let places = self.font.interface_carets(text);
        let x = |byte: usize| (start + field::place(&places, byte) * scale).round();
        // Between two places, either first, as a run from right to left
        // gives its start at its right.
        let span = |from: f32, to: f32, (y, height): (f32, f32)| Rect {
            x: from.min(to) as i32,
            y: y as i32,
            width: (from - to).abs() as u32,
            height: height as u32,
        };
        let on_line = (top, line.round());
        let selection = showing
            .as_ref()
            .map_or_default(|showing| showing.selection.clone());
        if focused
            && !selection.is_empty()
            && let Some(selected) = self.tokens.get("field.selection")
        {
            let rect = span(x(selection.start), x(selection.end), on_line);
            self.push_shape(Shape::filled(rect, selected));
        }
        if text.is_empty() {
            let placeholder = self.tokens.get("text.secondary").unwrap_or(color);
            let (glyphs, _) = self.font.interface_text(
                &field.placeholder,
                (start, baseline),
                placeholder,
                self.dark,
            );
            self.glyphs(glyphs);
        } else {
            let (glyphs, _) = self
                .font
                .interface_text(text, (start, baseline), color, self.dark);
            self.glyphs(glyphs);
        }
        // The composition underlined, as macOS marks it, its selected part
        // of a line twice as thick.
        let thin = scale.round().max(1.0);
        if let Some((composition, selected)) = showing.as_ref().and_then(|s| s.composition.clone())
        {
            let under = baseline + thin;
            self.push_shape(Shape::filled(
                span(x(composition.start), x(composition.end), (under, thin)),
                color,
            ));
            if !selected.is_empty() {
                self.push_shape(Shape::filled(
                    span(x(selected.start), x(selected.end), (under, 2.0 * thin)),
                    color,
                ));
            }
        }
        if focused
            && selection.is_empty()
            && let Some(caret) = showing.as_ref().map_or(Some(0), |showing| showing.caret)
        {
            let caret = x(caret);
            self.push_shape(Shape::filled(span(caret, caret + thin, on_line), color));
        }
        self.items.push(Item::PopClip);
    }

    /// The glyphs of `text`, on its line in the middle of `frame`, clipped
    /// across to it where `natural`, its width as the layout measured it, in
    /// points, passes it, as a title too long for its room: not down, where
    /// an accent above the line or a descent below it keeps its ink.
    fn text(&mut self, text: &str, frame: Frame, natural: Option<f32>, color: Color) {
        let scale = self.layout.scale();
        let face = self.font.interface();
        let (line, ascent) = (face.line() * scale, face.ascent() * scale);
        let baseline = (frame.y + (frame.height - line) / 2.0 + ascent).round();
        // A pixel past the frame, as the layout's rounding of edges takes
        // up to one from a text's width.
        let past = natural.is_some_and(|width| width * scale > frame.width + 1.0);
        // A text too long for its frame ends in an ellipsis, as macOS's
        // labels do.
        let shortened = past.then(|| self.font.interface_shortened(text, frame.width / scale));
        let (glyphs, _) = self.font.interface_text(
            shortened.as_deref().unwrap_or(text),
            (frame.x, baseline),
            color,
            self.dark,
        );
        if past {
            self.items.push(Item::PushClip(Rect {
                y: ACROSS.0,
                height: ACROSS.1,
                ..rect(frame)
            }));
            self.items.push(Item::Glyphs(glyphs));
            self.items.push(Item::PopClip);
        } else {
            self.glyphs(glyphs);
        }
    }

    /// `text` in lines from `frame`'s top, `most` of them at most, 0 for as
    /// many as it needs, broken between its words within the frame's width
    /// and a pixel more, as the layout's rounding of edges takes up to one
    /// from it, the last of the rest cut of an ellipsis; the lines that the
    /// frame has room for, the first at least.
    fn text_lines(&mut self, text: &str, frame: Frame, most: u16, color: Color) {
        let scale = self.layout.scale();
        let face = self.font.interface();
        let (line, ascent) = (face.line() * scale, face.ascent() * scale);
        let most = if most == 0 {
            usize::MAX
        } else {
            usize::from(most)
        };
        let room = (frame.width + 1.0) / scale;
        let lines = self.font.interface_lines(text, room, most);
        for (at, shown) in lines.iter().enumerate() {
            let top = at as f32 * line;
            if at > 0 && top + line > frame.height + 1.0 {
                break;
            }
            let baseline = (frame.y + top + ascent).round();
            let (glyphs, _) =
                self.font
                    .interface_text(shown, (frame.x, baseline), color, self.dark);
            self.glyphs(glyphs);
        }
    }

    /// A button's or a toggle's content, of `label` and `icon`, either
    /// empty, side by side in the middle of `frame`, in `color`: its label
    /// clipped across where its frame is too narrow for it.
    fn widget(
        &mut self,
        (label, icon): (&str, &str),
        (frame, size): (Frame, view::ControlSize),
        color: Color,
        underlined: bool,
    ) {
        let scale = self.layout.scale();
        let side = if icon.is_empty() {
            0.0
        } else {
            self.font.interface().line() * scale
        };
        let natural = if label.is_empty() {
            0.0
        } else {
            Measure::text(&mut *self.font, label).0
        };
        let gap = if label.is_empty() || icon.is_empty() {
            0.0
        } else {
            widget::GAP * scale
        };
        // A link shows no box, and no room before its label.
        let across = if underlined {
            0.0
        } else {
            widget::padding(label, size)
        };
        let room = (frame.width - 2.0 * across * scale - side - gap).max(0.0);
        let width = (natural * scale).min(room);
        let left = (frame.x + (frame.width - (side + gap + width)) / 2.0).round();
        if !icon.is_empty() {
            let at = Frame {
                x: left,
                y: (frame.y + (frame.height - side) / 2.0).round(),
                width: side,
                height: side,
            };
            self.icon(icon, at, color);
        }
        if !label.is_empty() {
            let at = Frame {
                x: left + side + gap,
                width,
                ..frame
            };
            self.text(label, at, Some(natural), color);
            // A link's line under its label, a point below its baseline.
            if underlined {
                let face = self.font.interface();
                let (line, ascent) = (face.line() * scale, face.ascent() * scale);
                let baseline = (frame.y + (frame.height - line) / 2.0 + ascent).round();
                let thick = scale.round().max(1.0);
                let under = rect(Frame {
                    x: at.x,
                    y: baseline + thick,
                    width,
                    height: thick,
                });
                self.push_shape(Shape::filled(under, color));
            }
        }
    }

    /// The shortcut `keys` as key caps from `frame`'s left, or in its
    /// middle where `centered`, in the middle of its height: each cap a
    /// rounded fill of `keycap.bg`, its symbol in its middle, in `color`.
    fn keys(&mut self, keys: &str, frame: Frame, color: Color, centered: bool) {
        let scale = self.layout.scale();
        let fill = self.tokens.get("keycap.bg");
        let caps: Vec<(String, (f32, f32))> = widget::keycaps(keys)
            .into_iter()
            .map(|cap| {
                let text = Measure::text(&mut *self.font, &cap);
                (cap, text)
            })
            .collect();
        let whole = caps
            .iter()
            .map(|(_, text)| widget::keycap_size(*text).0)
            .sum::<f32>()
            + caps.len().saturating_sub(1) as f32 * widget::KEYCAP_GAP;
        let mut x = if centered {
            frame.x + (frame.width - whole * scale) / 2.0
        } else {
            frame.x
        };
        for (cap, text) in caps {
            let (wide, tall) = widget::keycap_size(text);
            let (wide, tall) = (wide * scale, tall * scale);
            let place = Frame {
                x: x.round(),
                y: (frame.y + (frame.height - tall) / 2.0).round(),
                width: wide.round(),
                height: tall.round(),
            };
            if let Some(fill) = fill {
                self.push_shape(Shape {
                    radius: widget::KEYCAP_RADIUS * scale,
                    ..Shape::filled(rect(place), fill)
                });
            }
            let symbol = Frame {
                x: (place.x + (place.width - text.0 * scale) / 2.0).round(),
                width: text.0 * scale,
                ..place
            };
            self.text(&cap, symbol, Some(text.0), color);
            x += wide + widget::KEYCAP_GAP * scale;
        }
    }

    /// The hairlines between the rows of the group box `id`, of
    /// `group.separator`, a point thick, each in the middle of the room
    /// between two rows, across the upper one's content, inside its
    /// padding, as macOS 27's forms draw them.
    fn group_lines(&mut self, id: NodeId) {
        let Some(color) = self.tokens.get("group.separator") else {
            return;
        };
        let scale = self.layout.scale();
        let thick = scale.round().max(1.0);
        let rows: Vec<(Frame, view::Edges)> = self
            .tree
            .children(id)
            .iter()
            .filter_map(|&row| {
                let frame = self.layout.frame(self.tree, row)?;
                let padding = self.tree.layout(row).map(|own| own.padding)?;
                Some((frame, padding))
            })
            .collect();
        for pair in rows.windows(2) {
            let ((above, padding), (below, _)) = (pair[0], pair[1]);
            let middle = (above.y + above.height + below.y) / 2.0;
            let left = above.x + padding.left * scale;
            let line = Frame {
                x: (left + self.origin.0).round(),
                y: (middle - thick / 2.0 + self.origin.1).round(),
                width: (above.width - (padding.left + padding.right) * scale).max(0.0),
                height: thick,
            };
            self.push_shape(Shape::filled(rect(line), color));
        }
    }

    /// The pop-up button `pop_up` at `frame`, over its box: the text that
    /// it shows from its room before it, cut of an ellipsis where it finds
    /// no room, and its chevrons in the middle of the square of its height
    /// at its right, in `color`.
    fn pop_up(&mut self, pop_up: &view::PopUp, frame: Frame, color: Color) {
        let scale = self.layout.scale();
        let square = frame.height;
        let shown = pop_up.shown();
        if !shown.is_empty() {
            let left = (frame.x + widget::pop_up_inset(pop_up.size) * scale).round();
            let right = frame.x + frame.width - square - widget::POP_UP_GAP * scale;
            let natural = Measure::text(&mut *self.font, shown).0;
            let at = Frame {
                x: left,
                width: (right - left).max(0.0),
                ..frame
            };
            self.text(shown, at, Some(natural), color);
        }
        let chevrons = Frame {
            x: (frame.x + frame.width - square).round(),
            y: frame.y.round(),
            width: square.round(),
            height: square.round(),
        };
        self.push_shape(Shape {
            mark: Some(Mark::Chevrons(widget::chevrons(pop_up.size) * scale)),
            ..Shape::filled(rect(chevrons), color)
        });
    }

    /// The track of a switch of `size` within its node's `frame`, in
    /// pixels: at its left, in the middle of its height, on whole pixels.
    fn switch_track(&self, frame: Frame, size: view::ControlSize) -> Frame {
        let scale = self.layout.scale();
        let (width, height) = widget::track(size);
        let (width, height) = ((width * scale).round(), (height * scale).round());
        Frame {
            x: frame.x.round(),
            y: (frame.y + (frame.height - height) / 2.0).round(),
            width,
            height,
        }
    }

    /// The switch `id`, of `switch`, at `frame`: its track, of the off
    /// state's color crossfaded to the on state's as far as its knob went,
    /// its knob, of its shadow, as far across as its slide went, from off
    /// at the left to on at the right, and its label after it in `color`;
    /// a disabled one dims whole, as its node does.
    fn switch(&mut self, id: NodeId, switch: &view::Switch, frame: Frame, color: Color) {
        let scale = self.layout.scale();
        let target = if switch.on { 1.0 } else { 0.0 };
        let amount = match (self.motion, self.tree.key(id)) {
            (Some((animations, now)), Some(key)) => animations.switched(key, switch.on, now),
            _ => target,
        };
        let track = self.switch_track(frame, switch.size);
        let fill = match (
            self.tokens.get("switch.off.bg"),
            self.tokens.get("switch.on.bg"),
        ) {
            (Some(off), Some(on)) => Some(mixed(off, on, amount)),
            (off, on) => off.or(on),
        };
        if let Some(fill) = fill {
            self.push_shape(Shape {
                radius: track.height / 2.0,
                ..Shape::filled(rect(track), fill)
            });
        }
        let (x, y, width, height) = widget::knob(
            (track.x, track.y, track.width, track.height),
            switch.size,
            scale,
            amount,
        );
        self.knob(
            Frame {
                x,
                y,
                width,
                height,
            },
            scale,
        );
        if !switch.label.is_empty() {
            let natural = Measure::text(&mut *self.font, &switch.label).0;
            let left = track.x + track.width + widget::SWITCH_GAP * scale;
            let at = Frame {
                x: left,
                width: (frame.x + frame.width - left).max(0.0),
                ..frame
            };
            self.text(&switch.label, at, Some(natural), color);
        }
    }

    /// The bar and the knob of the slider `id`, of `slider`, within its
    /// node's `frame`, in pixels, the knob at the value that it shows.
    fn slider_parts(&self, id: NodeId, slider: &view::Slider, frame: Frame) -> (Frame, Frame) {
        let value = self
            .slid
            .filter(|(slid, _)| *slid == id)
            .map_or(slider.value, |(_, value)| value);
        let share = slider.share(value) as f32;
        crate::slider::parts(frame, slider.size, self.layout.scale(), share)
    }

    /// The slider `id`, of `slider`, at `frame`, as macOS's: its bar, of a
    /// switch's track that is off, over it as far as its knob's middle one
    /// that is on, and its knob, a switch's, of its shadow; a disabled one
    /// dims whole, as its node does.
    fn slider(&mut self, id: NodeId, slider: &view::Slider, frame: Frame) {
        let scale = self.layout.scale();
        let (bar, knob) = self.slider_parts(id, slider, frame);
        let filled = Frame {
            width: knob.x + knob.width / 2.0 - bar.x,
            ..bar
        };
        for (part, token) in [(bar, "switch.off.bg"), (filled, "switch.on.bg")] {
            if let Some(fill) = self.tokens.get(token) {
                self.push_shape(Shape {
                    radius: part.height / 2.0,
                    ..Shape::filled(rect(part), fill)
                });
            }
        }
        self.knob(knob, scale);
    }

    /// A switch's or a slider's knob at `frame`, of its shadow.
    fn knob(&mut self, frame: Frame, scale: f32) {
        let Some(knob) = self.tokens.get("switch.knob.bg") else {
            return;
        };
        let shadow = self
            .tokens
            .get("switch.knob.shadow")
            .filter(|shadow| shadow.alpha > 0.0)
            .map(|shadow| Shadow {
                x: 0.0,
                y: KNOB_SHADOW.0 * scale,
                blur: KNOB_SHADOW.1 * scale,
                color: shadow,
            });
        self.push_shape(Shape {
            radius: frame.height / 2.0,
            shadow,
            ..Shape::filled(rect(frame), knob)
        });
    }

    /// The box of a checkbox, or a radio button's circle, of `size` within
    /// `frame`, in pixels: at its left, in the middle of its height, on
    /// whole pixels.
    fn check_box(&self, frame: Frame, size: view::ControlSize) -> Frame {
        let side = (widget::check_side(size) * self.layout.scale()).round();
        Frame {
            x: frame.x.round(),
            y: (frame.y + (frame.height - side) / 2.0).round(),
            width: side,
            height: side,
        }
    }

    /// The label of a checkbox or a radio button, `label`, after its box,
    /// `side`, within `frame`, in `color`.
    fn check_label(&mut self, label: &str, (side, frame): (Frame, Frame), color: Color) {
        if label.is_empty() {
            return;
        }
        let natural = Measure::text(&mut *self.font, label).0;
        let left = side.x + side.width + widget::CHECK_GAP * self.layout.scale();
        let at = Frame {
            x: left,
            width: (frame.x + frame.width - left).max(0.0),
            ..frame
        };
        self.text(label, at, Some(natural), color);
    }

    /// The checkbox `id`, `checkbox`, at `frame`: its box, of the off
    /// state's fill or the on state's, darker while it is pressed, and its
    /// check while it is on, or its dash while it is mixed, as macOS 27
    /// draws them, a line of round ends of the mark's color, and its label
    /// after it in `color`.
    fn checkbox(&mut self, id: NodeId, checkbox: &view::Checkbox, frame: Frame, color: Color) {
        let side = self.check_box(frame, checkbox.size);
        let marked = checkbox.on || checkbox.mixed;
        let pressed = self.pressed == Some(id) && !checkbox.disabled;
        let fill = self.tokens.get(match (marked, pressed) {
            (true, false) => "check.on.bg",
            (true, true) => "check.on.pressed.bg",
            (false, false) => "check.off.bg",
            (false, true) => "check.off.pressed.bg",
        });
        if let Some(fill) = fill {
            self.push_shape(Shape {
                radius: side.width * widget::CHECK_ROUNDING,
                ..Shape::filled(rect(side), fill)
            });
        }
        if let (true, Some(mark)) = (marked, self.tokens.get("check.mark")) {
            if checkbox.mixed {
                let long = (side.width * widget::DASH_LENGTH).round();
                let thick = (side.width * widget::DASH_THICKNESS).round().max(1.0);
                let dash = Frame {
                    x: (side.x + (side.width - long) / 2.0).round(),
                    y: (side.y + (side.height - thick) / 2.0).round(),
                    width: long,
                    height: thick,
                };
                self.push_shape(Shape {
                    radius: thick / 2.0,
                    ..Shape::filled(rect(dash), mark)
                });
            } else {
                self.push_shape(Shape {
                    mark: Some(Mark::Check(side.width * widget::CHECK_THICKNESS)),
                    ..Shape::filled(rect(side), mark)
                });
            }
        }
        self.check_label(&checkbox.label, (side, frame), color);
    }

    /// The group of radio buttons `id`, of `radios`: each option's circle,
    /// of the off state's fill, or the on state's and its dot while it is
    /// chosen, and its label after it in `color`; an option disabled at half
    /// its opacity, its label of the dimmed text's color.
    fn radios(&mut self, id: NodeId, radios: &view::Radios, color: Color) {
        let origin = self.origin;
        let frames = self.layout.options(self.tree, id);
        let scale = self.layout.scale();
        for (at, (option, frame)) in radios.options.iter().zip(frames).enumerate() {
            let frame = Frame {
                x: frame.x + origin.0,
                y: frame.y + origin.1,
                ..frame
            };
            let chosen = radios.chosen == Some(at);
            let dim = |mut color: Color| {
                if option.disabled {
                    color.alpha *= DISABLED;
                }
                color
            };
            let circle = self.check_box(frame, radios.size);
            let fill = self.tokens.get(if chosen {
                "check.on.bg"
            } else {
                "check.off.bg"
            });
            if let Some(fill) = fill {
                self.push_shape(Shape {
                    radius: circle.width / 2.0,
                    ..Shape::filled(rect(circle), dim(fill))
                });
            }
            if chosen && let Some(mark) = self.tokens.get("check.mark") {
                let dot = (widget::check_side(radios.size) * widget::RADIO_DOT * scale).round();
                let at = Frame {
                    x: (circle.x + (circle.width - dot) / 2.0).round(),
                    y: (circle.y + (circle.height - dot) / 2.0).round(),
                    width: dot,
                    height: dot,
                };
                self.push_shape(Shape {
                    radius: dot / 2.0,
                    ..Shape::filled(rect(at), dim(mark))
                });
            }
            let color = if option.disabled {
                self.tokens.get("text.disabled").unwrap_or(color)
            } else {
                color
            };
            self.check_label(&option.label, (circle, frame), color);
        }
    }

    /// The glyph of the icon `name`, in the middle of `frame`, or its form
    /// that the host draws of its own.
    fn icon(&mut self, name: &str, frame: Frame, color: Color) {
        let side = frame.width.min(frame.height);
        let corner = (
            frame.x + (frame.width - side) / 2.0,
            frame.y + (frame.height - side) / 2.0,
        );
        // The icons drawn of the host's own, as a search field's glyphs, of
        // 13 points in a square of 16, as macOS 27's.
        let size = side * 13.0 / 16.0;
        let mark = match name {
            "magnifying-glass" => Some(Mark::Magnifier(size)),
            "clear-circle" => Some(Mark::Clear(size)),
            _ => None,
        };
        if let Some(mark) = mark {
            let square = Frame {
                x: corner.0,
                y: corner.1,
                width: side,
                height: side,
            };
            self.push_shape(Shape {
                mark: Some(mark),
                ..Shape::filled(rect(square), color)
            });
            return;
        }
        if let Some(glyph) = self
            .font
            .interface_icon(name, corner, side, color, self.dark)
        {
            self.glyphs(vec![glyph]);
        }
    }

    /// Adds `glyphs` to the glyphs of the item before, if they are glyphs.
    fn glyphs(&mut self, glyphs: Vec<PlacedGlyph>) {
        if glyphs.is_empty() {
            return;
        }
        match self.items.last_mut() {
            Some(Item::Glyphs(before)) => before.extend(glyphs),
            _ => self.items.push(Item::Glyphs(glyphs)),
        }
    }
}

/// `item` moved by `offset` pixels, and of `opacity` of its colors': its
/// places saturating, as the rest of the paint's arithmetic, of a node
/// placed past the pixels' range.
fn moved(item: &mut Item, (dx, dy): (i32, i32), opacity: f32) {
    let fade = |color: &mut Color| color.alpha *= opacity;
    match item {
        Item::Rect { rect, color } => {
            rect.x = rect.x.saturating_add(dx);
            rect.y = rect.y.saturating_add(dy);
            fade(color);
        }
        Item::Glyphs(glyphs) => {
            for glyph in glyphs {
                glyph.x = glyph.x.saturating_add(dx);
                glyph.y = glyph.y.saturating_add(dy);
                fade(&mut glyph.color);
            }
        }
        Item::Shapes(shapes) => {
            for shape in shapes {
                moved_shape(shape, (dx, dy), opacity);
            }
        }
        Item::PushClip(rect) | Item::Picture { rect, .. } => {
            rect.x = rect.x.saturating_add(dx);
            rect.y = rect.y.saturating_add(dy);
        }
        // A window's own, which no view draws.
        Item::Wallpaper { .. } => {}
        // A group's drawings fade each of its own.
        Item::PushGroup { from, to, .. } => {
            for rect in [from, to] {
                rect.x = rect.x.saturating_add(dx);
                rect.y = rect.y.saturating_add(dy);
            }
        }
        Item::Cells(_) | Item::PopClip | Item::PopGroup => {}
    }
}

/// `shape` moved by `offset` pixels, and of `opacity` of its colors'.
fn moved_shape(shape: &mut Shape, (dx, dy): (i32, i32), opacity: f32) {
    let fade = |color: &mut Color| color.alpha *= opacity;
    shape.rect.x = shape.rect.x.saturating_add(dx);
    shape.rect.y = shape.rect.y.saturating_add(dy);
    // A background that knocks out what is under it, faded, goes over it
    // instead, so that its fade leaves no hole of what is behind the
    // window, as a tab carried out of its bar would.
    if opacity < 1.0 {
        shape.knockout = false;
    }
    fade(&mut shape.fill);
    fade(&mut shape.border_color);
    if let Some(shadow) = &mut shape.shadow {
        fade(&mut shadow.color);
    }
}

/// `style` of the box of a button, a toggle or a pop-up button, `kind`, of
/// no box of its own, of rounded corners, as its state has it, the pointer
/// over it and its primary button down over it, or its menu open: a
/// button's background, lighter or
/// darker of the pointer, as a toggle's of a label when it is off; a
/// default button's of the accent, darker as it is pressed; a toggle of an
/// icon alone shows none without the pointer, as a find bar's; a toggle's
/// tint when it is on; a widget disabled shows no pointer.
fn widget_box(kind: &Kind, style: &Style, (hovered, pressed): (bool, bool)) -> Style {
    let disabled = kind.disabled();
    let on = matches!(kind, Kind::Toggle(toggle) if toggle.on);
    // A link shows no box, whatever the pointer does.
    if matches!(kind, Kind::Button(button) if button.link) {
        return Style {
            background: None,
            ..style.clone()
        };
    }
    let default = matches!(
        kind,
        Kind::Button(button) if button.variant == view::ButtonVariant::Default
    );
    let background = match kind {
        // A default button of the accent's fill, darker as it is pressed,
        // of no hover, as macOS's.
        _ if default && pressed && !disabled => Some("button.default.pressed.bg"),
        _ if default => Some("button.default.bg"),
        _ if pressed && !disabled => Some("button.pressed.bg"),
        _ if on => Some("toggle.on.bg"),
        _ if hovered && !disabled => Some("button.hover.bg"),
        Kind::Button(_) | Kind::PopUp(_) => Some("button.bg"),
        Kind::Toggle(toggle) if !toggle.label.is_empty() => Some("button.bg"),
        _ => None,
    };
    Style {
        background: background.map(view::Token::from),
        radius: if style.radius > 0.0 {
            style.radius
        } else {
            widget::RADIUS
        },
        ..style.clone()
    }
}

/// `style` of a field's box, as a field of no box of its own takes: the
/// field's background, and its border, of rounded corners.
fn field_box(style: &Style) -> Style {
    Style {
        background: Some(view::Token::from("field.bg")),
        border: Some(view::Border {
            color: view::Token::from("field.border"),
            width: 1.0,
        }),
        radius: if style.radius > 0.0 {
            style.radius
        } else {
            widget::RADIUS
        },
        ..style.clone()
    }
}

/// The width of the border of `style`, in whole pixels at `scale`, a
/// hairline one at least; 0 without a border.
fn border_pixels(style: &Style, scale: f32) -> u32 {
    style
        .border
        .as_ref()
        .map_or(0, |border| (border.width * scale).round().max(1.0) as u32)
}

/// The pixels of `rect`, a node's box of `style`, inside its border at
/// `scale`, which its children keep within when it clips them.
pub(crate) fn inside_border(rect: Rect, style: &Style, scale: f32) -> Rect {
    let border = border_pixels(style, scale);
    Rect {
        x: rect.x.saturating_add_unsigned(border),
        y: rect.y.saturating_add_unsigned(border),
        width: rect.width.saturating_sub(border.saturating_mul(2)),
        height: rect.height.saturating_sub(border.saturating_mul(2)),
    }
}

/// Where `a` and `b` overlap: an empty rectangle where they do not.
pub(crate) fn intersection(a: Rect, b: Rect) -> Rect {
    let (left, top) = (a.x.max(b.x), a.y.max(b.y));
    let right = right(a).min(right(b));
    let bottom = bottom(a).min(bottom(b));
    Rect {
        x: left,
        y: top,
        width: u32::try_from(right - i64::from(left)).unwrap_or(0),
        height: u32::try_from(bottom - i64::from(top)).unwrap_or(0),
    }
}

/// Whether `rect` covers no pixel.
pub(crate) fn is_empty(rect: Rect) -> bool {
    rect.width == 0 || rect.height == 0
}

/// The column past `rect`'s right edge.
pub(crate) fn right(rect: Rect) -> i64 {
    i64::from(rect.x) + i64::from(rect.width)
}

/// The row past `rect`'s bottom edge.
pub(crate) fn bottom(rect: Rect) -> i64 {
    i64::from(rect.y) + i64::from(rect.height)
}

/// The pixels of `frame`, whose edges the layout rounded.
pub(crate) fn rect(frame: Frame) -> Rect {
    Rect {
        x: frame.x.round() as i32,
        y: frame.y.round() as i32,
        width: frame.width.round().max(0.0) as u32,
        height: frame.height.round().max(0.0) as u32,
    }
}

/// `top` drawn over `bottom`, as one color: `top` itself where it is
/// opaque.
pub(crate) fn over(top: Color, bottom: Color) -> Color {
    let alpha = top.alpha + bottom.alpha * (1.0 - top.alpha);
    if alpha <= 0.0 {
        return Color::CLEAR;
    }
    let channel = |a: f32, b: f32| (a * top.alpha + b * bottom.alpha * (1.0 - top.alpha)) / alpha;
    Color {
        red: channel(top.red, bottom.red),
        green: channel(top.green, bottom.green),
        blue: channel(top.blue, bottom.blue),
        alpha,
    }
}

/// `from` mixed with `to` as far as `amount`, from 0, `from`, to 1, `to`,
/// of their premultiplied components: over any background, the mix shows
/// as the two drawn over it and crossfaded, between them all the way, a
/// clear `from` fading `to` in, rather than as a lighter or a darker color
/// halfway, as an opaque color mixed with a translucent one would show of
/// their plain components.
fn mixed(from: Color, to: Color, amount: f32) -> Color {
    // Its ends as they are, of no rounding.
    if amount <= 0.0 {
        return from;
    }
    if amount >= 1.0 {
        return to;
    }
    let lerp = |a: f32, b: f32| a + (b - a) * amount;
    let alpha = lerp(from.alpha, to.alpha);
    if alpha <= 0.0 {
        return Color::CLEAR;
    }
    let channel = |a: f32, b: f32| lerp(a * from.alpha, b * to.alpha) / alpha;
    Color {
        red: channel(from.red, to.red),
        green: channel(from.green, to.green),
        blue: channel(from.blue, to.blue),
        alpha,
    }
}

#[cfg(test)]
mod tests {
    use lokyr_plugin_sdk::view::{self, Border, Edges, Node, Token};
    use lokyr_render_core::Texture;
    use lokyr_text_core::{
        Bitmap, BitmapFormat, FaceId, FaceInfo, FaceMetrics, Features, FontConfig, GlyphId,
        Rendering, ShapedGlyph, Synthesis,
    };

    use super::*;

    use crate::field::Clipboard;
    use crate::theme::Theme;
    use lokyr_vt_core::input::{Key, KeyAction, KeyEvent, Mods};

    /// What a tree of no fields shows, of the dark appearance when `dark`,
    /// of the focus on `focused`.
    fn shown(dark: bool, focused: Option<NodeId>) -> Shown<'static> {
        static NONE: std::sync::OnceLock<Fields> = std::sync::OnceLock::new();
        Shown {
            dark,
            focused,
            fields: NONE.get_or_init(Fields::new),
            hovered: None,
            pressed: None,
            // A tree of no lists: nothing to keep, as the test ends.
            slid: None,
            lists: Box::leak(Box::new(Lists::new())),
            motion: None,
            fills: Fills::All,
            pictures: &crate::paint::NO_PICTURES,
            previews: &crate::paint::NO_PREVIEWS,
        }
    }

    const SYMBOLS: FaceId = FaceId(1);

    /// A font of blocks: a face whose glyph is a block, its advance 0.6 of
    /// the size, as wide as it, and its ascent 0.8, as tall; a line of the
    /// size; and a face of symbols, an em wide, whose glyphs are squares of
    /// half the size.
    struct Blocks;

    impl FontBackend for Blocks {
        fn default_family(&mut self) -> String {
            "Blocks".to_owned()
        }

        fn family(&mut self, name: &str) -> Option<Vec<FaceInfo>> {
            (name == "Blocks").then(|| {
                vec![FaceInfo {
                    id: FaceId(0),
                    style: "Regular".to_owned(),
                    weight: 400.0,
                    italic: false,
                    oblique: false,
                    width: 0.0,
                    in_group: false,
                    preferred: false,
                }]
            })
        }

        fn symbols(&mut self) -> Option<FaceId> {
            Some(SYMBOLS)
        }

        fn metrics(&mut self, face: FaceId, size: f32) -> FaceMetrics {
            FaceMetrics {
                ascent: size * 0.8,
                descent: size * 0.2,
                advance: if face == SYMBOLS { size } else { size * 0.6 },
                ..FaceMetrics::default()
            }
        }

        fn glyph(&mut self, _: FaceId, character: char) -> Option<GlyphId> {
            u16::try_from(u32::from(character)).ok().map(GlyphId)
        }

        fn fallback(&mut self, _: FaceId, _: &str) -> Option<FaceId> {
            None
        }

        fn shape(
            &mut self,
            face: FaceId,
            size: f32,
            text: &str,
            _: Features,
            glyphs: &mut Vec<ShapedGlyph>,
        ) {
            // A text of Hebrew alone from right to left, its first
            // character at its right, as a run of it is shaped.
            let backward = text.chars().all(|c| ('\u{590}'..='\u{5FF}').contains(&c));
            let count = text.chars().count();
            for (index, (at, character)) in text.char_indices().enumerate() {
                let place = if backward { count - 1 - index } else { index };
                glyphs.push(ShapedGlyph {
                    face,
                    glyph: GlyphId(u16::try_from(u32::from(character)).unwrap_or(0)),
                    cluster: at as u32,
                    x: place as f32 * size * 0.6,
                    y: 0.0,
                    right_to_left: backward,
                });
            }
        }

        fn rasterize(
            &mut self,
            face: FaceId,
            _: GlyphId,
            size: f32,
            _: Synthesis,
            _: Rendering,
        ) -> Bitmap {
            let (width, height) = if face == SYMBOLS {
                ((size / 2.0) as u32, (size / 2.0) as u32)
            } else {
                ((size * 0.6) as u32, (size * 0.8) as u32)
            };
            Bitmap {
                format: BitmapFormat::Gray,
                width,
                height,
                left: 0,
                top: height as i32,
                data: vec![255; (width * height) as usize],
            }
        }
    }

    #[test]
    fn an_image_s_node_draws_its_picture_whole_in_its_middle_of_its_proportions() {
        use lokyr_plugin_sdk::view::{Layout as Box, Length};
        let sized = |id: u64| {
            Node::image(id).layout(Box {
                width: Length::Points(100.0),
                height: Length::Points(100.0),
                ..Box::default()
            })
        };
        let root = Node::container(vec![sized(5), sized(6)]);
        let mut font = Font::new(Blocks, FontConfig::default(), 2.0).unwrap();
        let mut tree = Tree::new();
        let changes = tree.update(&root).unwrap();
        let mut layout = Layout::new(2.0);
        layout.update(&tree, &changes);
        layout.compute(&tree, Some(400.0), None, &mut font);
        // The picture of 5, twice as wide as high; none of 6.
        let pictures = Pictures::from([(
            5,
            Picture {
                id: PictureId(9),
                size: (400, 200),
            },
        )]);
        let items = paint(
            &tree,
            &layout,
            &mut font,
            &Theme::builtin().dark.tokens,
            (10.0, 0.0),
            Shown {
                pictures: &pictures,
                previews: &crate::paint::NO_PREVIEWS,
                ..shown(true, None)
            },
        );
        let drawn: Vec<(Rect, PictureId)> = items
            .iter()
            .filter_map(|item| match item {
                Item::Picture { rect, picture } => Some((*rect, *picture)),
                _ => None,
            })
            .collect();
        // Its box of 200 pixels a side, the picture 200 by 100 in its middle.
        assert_eq!(
            drawn,
            [(
                Rect {
                    x: 10,
                    y: 50,
                    width: 200,
                    height: 100
                },
                PictureId(9)
            )]
        );
    }

    #[test]
    fn a_part_of_a_theme_draws_its_box_its_texts_and_its_specimen_of_that_theme_alone() {
        use lokyr_plugin_sdk::view::{Layout as Box, Length};
        let sized = |node: Node| {
            node.layout(Box {
                width: Length::Points(200.0),
                height: Length::Points(40.0),
                ..Box::default()
            })
        };
        let boxed = |node: Node| {
            sized(node).style(view::Style {
                background: Some(Token::from("panel.bg")),
                ..view::Style::default()
            })
        };
        // A box and a text of the window's; the same within a part of the
        // light theme, of a specimen; and within a part of no theme.
        let root = Node::container(vec![
            boxed(Node::container(vec![Node::text("window")])),
            boxed(Node::themed(
                "Light",
                vec![Node::text("part"), sized(Node::terminal_specimen())],
            )),
            Node::themed(
                "Nothing",
                vec![sized(Node::container(Vec::new())).style(view::Style {
                    background: Some(Token::from("accent")),
                    ..view::Style::default()
                })],
            ),
        ]);
        let mut font = Font::new(Blocks, FontConfig::default(), 2.0).unwrap();
        let mut tree = Tree::new();
        let changes = tree.update(&root).unwrap();
        let mut layout = Layout::new(2.0);
        layout.update(&tree, &changes);
        layout.compute(&tree, Some(800.0), None, &mut font);
        let theme = Theme::builtin();
        let (dark, light) = (&theme.dark, &theme.light);
        let previews = Previews {
            themes: BTreeMap::new(),
            specimen: None,
            parts: BTreeMap::from([(
                "Light".to_owned(),
                Themed {
                    tokens: light.tokens.clone(),
                    dark: false,
                    specimen: crate::specimen::Specimen {
                        colors: light.colors.clone(),
                        selection: light.selection,
                        matches: light.match_colors(),
                        labels: light.label_colors(),
                        text: crate::pane::TextLook::default(),
                        cursor: crate::pane::CursorLook {
                            shape: lokyr_render_core::CursorShape::Block,
                            thickness: 2,
                            length: 1.0,
                        },
                    },
                },
            )]),
        };
        let items = paint(
            &tree,
            &layout,
            &mut font,
            &dark.tokens,
            (0.0, 0.0),
            Shown {
                previews: &previews,
                ..shown(true, None)
            },
        );
        let fills: Vec<Color> = items
            .iter()
            .filter_map(|item| match item {
                Item::Shapes(shapes) => Some(shapes.iter().map(|shape| shape.fill)),
                _ => None,
            })
            .flatten()
            .collect();
        let of = |variant: &crate::theme::Variant, token: &str| variant.tokens.get(token).unwrap();
        assert_ne!(of(dark, "panel.bg"), of(light, "panel.bg"));
        // Each box of its own theme's panel; the part of no theme of the
        // window's accent.
        assert_eq!(
            fills
                .iter()
                .filter(|&&fill| fill == of(dark, "panel.bg"))
                .count(),
            1
        );
        assert_eq!(
            fills
                .iter()
                .filter(|&&fill| fill == of(light, "panel.bg"))
                .count(),
            1
        );
        assert!(fills.contains(&of(dark, "accent")));
        // The texts, each of its theme's text.
        let texts: Vec<Color> = items
            .iter()
            .filter_map(|item| match item {
                Item::Glyphs(glyphs) => glyphs.first().map(|glyph| glyph.color),
                _ => None,
            })
            .collect();
        assert!(texts.contains(&of(dark, "text")));
        assert!(texts.contains(&of(light, "text")));
        // The part's specimen, of its theme's background, where the window
        // has none.
        let background = light.colors.background;
        assert!(fills.contains(&Color::from_rgb8(background.r, background.g, background.b)));
        assert!(items.iter().any(|item| matches!(item, Item::Cells(_))));
    }

    #[test]
    fn a_terminal_s_specimen_draws_its_cells_and_bars_in_its_clip_and_nothing_of_none() {
        use lokyr_plugin_sdk::view::{Layout as Box, Length};
        let root = Node::container(vec![Node::terminal_specimen().layout(Box {
            width: Length::Points(500.0),
            height: Length::Points(240.0),
            ..Box::default()
        })]);
        let mut font = Font::new(Blocks, FontConfig::default(), 2.0).unwrap();
        let mut tree = Tree::new();
        let changes = tree.update(&root).unwrap();
        let mut layout = Layout::new(2.0);
        layout.update(&tree, &changes);
        layout.compute(&tree, Some(800.0), None, &mut font);
        let theme = Theme::builtin();
        let variant = &theme.dark;
        let painted = |previews: &Previews, font: &mut Font<Blocks>| {
            paint(
                &tree,
                &layout,
                font,
                &variant.tokens,
                (0.0, 0.0),
                Shown {
                    previews,
                    ..shown(true, None)
                },
            )
        };
        // Of none, nothing.
        let items = painted(&NO_PREVIEWS, &mut font);
        assert!(!items.iter().any(|item| matches!(item, Item::Cells(_))));
        let previews = Previews {
            themes: BTreeMap::new(),
            parts: BTreeMap::new(),
            specimen: Some(crate::specimen::Specimen {
                colors: variant.colors.clone(),
                selection: variant.selection,
                matches: variant.match_colors(),
                labels: variant.label_colors(),
                text: crate::pane::TextLook::default(),
                cursor: crate::pane::CursorLook {
                    shape: lokyr_render_core::CursorShape::Block,
                    thickness: 2,
                    length: 1.0,
                },
            }),
        };
        let items = painted(&previews, &mut font);
        let at = items
            .iter()
            .position(|item| matches!(item, Item::Cells(_)))
            .expect("its cells");
        // Within its clip, past its padding, of its rows and columns, its
        // gutter's bars after them.
        assert!(matches!(items[at - 1], Item::PushClip(_)));
        let Item::Cells(cells) = &items[at] else {
            unreachable!()
        };
        assert_eq!((cells.x, cells.y), (24, 24));
        assert_eq!(
            (cells.columns, cells.rows),
            (crate::specimen::COLUMNS, crate::specimen::ROWS)
        );
        // The selected block's tint, a failed block's, the blocks' four
        // dividers and their four bars.
        assert!(matches!(&items[at + 1], Item::Shapes(bars) if bars.len() == 10));
        assert!(matches!(items[at + 2], Item::PopClip));
    }

    #[test]
    fn a_theme_s_preview_draws_its_colors_within_the_clip_and_a_placeholder_of_none_yet() {
        use lokyr_plugin_sdk::view::{Layout as Box, Length};
        let sized = |name: &str| {
            Node::theme_preview(name).layout(Box {
                width: Length::Points(160.0),
                height: Length::Points(90.0),
                ..Box::default()
            })
        };
        // Night's in a scroll area's room, Night's again below it, as a
        // card scrolled away, one not colored yet and one of no theme.
        let clipped = Node::scroll(vec![sized("Night"), sized("Night")])
            .key("scroll")
            .layout(Box {
                height: Length::Points(90.0),
                direction: view::Direction::Column,
                ..Box::default()
            });
        let root = Node::container(vec![clipped, sized("Unknown"), sized("Nothing")]);
        let mut font = Font::new(Blocks, FontConfig::default(), 2.0).unwrap();
        let mut tree = Tree::new();
        let changes = tree.update(&root).unwrap();
        let mut layout = Layout::new(2.0);
        layout.update(&tree, &changes);
        layout.compute(&tree, Some(800.0), None, &mut font);
        let background = Color::from_rgb8(10, 20, 30);
        let palette: [Color; 16] = std::array::from_fn(|at| Color::from_rgb8(100 + at as u8, 0, 0));
        let previews = Previews {
            themes: BTreeMap::from([
                (
                    "Night".to_owned(),
                    Some(PreviewColors {
                        background,
                        foreground: Color::from_rgb8(200, 200, 200),
                        palette,
                    }),
                ),
                ("Nothing".to_owned(), None),
            ]),
            specimen: None,
            parts: BTreeMap::new(),
        };
        let items = paint(
            &tree,
            &layout,
            &mut font,
            &Theme::builtin().dark.tokens,
            (0.0, 0.0),
            Shown {
                previews: &previews,
                ..shown(true, None)
            },
        );
        let fills: Vec<Color> = items
            .iter()
            .filter_map(|item| match item {
                Item::Shapes(shapes) => Some(shapes.iter().map(|shape| shape.fill)),
                _ => None,
            })
            .flatten()
            .collect();
        // One background, of rounded corners, and the sixteen colors: the
        // preview below the clip draws nothing, the one of no colors yet a
        // placeholder of the fields' background, and the one of no theme
        // nothing.
        assert_eq!(fills.iter().filter(|&&fill| fill == background).count(), 1);
        let placeholder = token("field.bg");
        assert_eq!(fills.iter().filter(|&&fill| fill == placeholder).count(), 1);
        for color in palette {
            assert_eq!(fills.iter().filter(|&&fill| fill == color).count(), 1);
        }
        // Its text, of the theme's colors, within it.
        assert!(items.iter().any(|item| matches!(item, Item::Glyphs(_))));
    }

    /// `root` laid out at `scale` in `width` points, and painted from
    /// `origin` in the dark variant's tokens.
    fn painted(
        root: &Node,
        scale: f32,
        width: f32,
        origin: (f32, f32),
    ) -> (Tree, Layout, Vec<Item>) {
        let mut font = Font::new(Blocks, FontConfig::default(), scale).unwrap();
        let mut tree = Tree::new();
        let changes = tree.update(root).unwrap();
        let mut layout = Layout::new(scale);
        layout.update(&tree, &changes);
        layout.compute(&tree, Some(width * scale), None, &mut font);
        let tokens = &Theme::builtin().dark.tokens;
        let items = paint(&tree, &layout, &mut font, tokens, origin, shown(true, None));
        (tree, layout, items)
    }

    fn token(name: &str) -> Color {
        Theme::builtin().dark.tokens.get(name).unwrap()
    }

    /// A panel of a border, rounded corners and a shadow, of a title and a
    /// button of an icon, the title in the secondary text's color.
    fn panel(title: &str) -> Node {
        Node::container(vec![
            Node::text(title).style(view::Style {
                color: Some(Token::from("text.secondary")),
                ..view::Style::default()
            }),
            Node::container(vec![Node::icon("close")]).style(view::Style {
                background: Some(Token::from("button.bg")),
                radius: 4.0,
                ..view::Style::default()
            }),
        ])
        .layout(view::Layout {
            padding: Edges::all(8.0),
            gap: 6.0,
            ..view::Layout::default()
        })
        .style(view::Style {
            background: Some(Token::from("panel.bg")),
            border: Some(Border {
                color: Token::from("panel.border"),
                width: 1.0,
            }),
            radius: 8.0,
            shadow: Some(view::Shadow::default()),
            ..view::Style::default()
        })
    }

    #[test]
    fn a_panel_paints_its_boxes_then_its_glyphs_at_their_places() {
        // Points of 13, a line of 13: a title of 3 characters 23.4 wide.
        let (_, _, items) = painted(&panel("abc"), 1.0, 200.0, (10.0, 20.0));
        let [
            Item::Shapes(boxes),
            Item::Glyphs(title),
            Item::Shapes(button),
            Item::Glyphs(icon),
        ] = &items[..]
        else {
            panic!("{items:#?}");
        };
        let [panel] = &boxes[..] else { panic!() };
        // 200 wide, the line and the padding high, from the origin.
        assert_eq!(
            panel.rect,
            Rect {
                x: 10,
                y: 20,
                width: 200,
                height: 29
            }
        );
        assert_eq!((panel.radius, panel.border), (8.0, 1.0));
        assert_eq!(panel.fill, token("panel.bg"));
        assert_eq!(panel.border_color, token("panel.border"));
        let shadow = panel.shadow.unwrap();
        assert_eq!((shadow.x, shadow.y, shadow.blur), (0.0, 2.0, 8.0));
        assert_eq!(shadow.color, token("shadow"));
        // Three blocks, from the padding, 7.8 apart, at their whole pixels
        // and the thirds past them, on the baseline 0.8 of the line down,
        // in the secondary text's color.
        assert_eq!(title.len(), 3);
        assert_eq!(
            title
                .iter()
                .map(|glyph| (glyph.x, glyph.y))
                .collect::<Vec<_>>(),
            [(18, 28), (25, 28), (33, 28)]
        );
        assert!(
            title
                .iter()
                .all(|glyph| glyph.color == token("text.secondary"))
        );
        assert!(
            title
                .iter()
                .all(|glyph| glyph.region.texture == Texture::Coverage)
        );
        // The button after the title and the gap, 47.4 rounded, a line
        // square; its icon in its middle, in the text's color, of the
        // parent's.
        let [button] = &button[..] else { panic!() };
        assert_eq!(
            button.rect,
            Rect {
                x: 47,
                y: 28,
                width: 13,
                height: 13
            }
        );
        assert_eq!((button.radius, button.shadow), (4.0, None));
        let [icon] = &icon[..] else { panic!() };
        // A square of half the size of the em that is the icon's ink, three
        // quarters of 13 pixels.
        assert_eq!((icon.region.width, icon.region.height), (4, 4));
        assert_eq!((icon.x, icon.y), (52, 33));
        assert_eq!(icon.color, token("text"));
    }

    #[test]
    fn twice_the_scale_paints_twice_the_pixels() {
        let (_, _, ones) = painted(&panel("abc"), 1.0, 200.0, (0.0, 0.0));
        let (_, _, twos) = painted(&panel("abc"), 2.0, 200.0, (0.0, 0.0));
        let shapes = |items: &[Item]| -> Vec<Shape> {
            items
                .iter()
                .filter_map(|item| match item {
                    Item::Shapes(shapes) => Some(shapes.clone()),
                    _ => None,
                })
                .flatten()
                .collect()
        };
        // Twice, within the pixel that a place of a fraction rounds to: the
        // button after a title of 37.4 points, 74.8 pixels.
        for (one, two) in shapes(&ones).iter().zip(shapes(&twos)) {
            let (a, b) = (one.rect, two.rect);
            assert!(
                b.x.abs_diff(a.x * 2) <= 1 && b.y.abs_diff(a.y * 2) <= 1,
                "{a:?} {b:?}"
            );
            assert!(b.width.abs_diff(a.width * 2) <= 1, "{a:?} {b:?}");
            assert!(b.height.abs_diff(a.height * 2) <= 1, "{a:?} {b:?}");
            assert_eq!(two.radius, one.radius * 2.0);
            assert_eq!(two.border, one.border * 2.0);
        }
        let [_, Item::Glyphs(one), ..] = &ones[..] else {
            panic!()
        };
        let [_, Item::Glyphs(two), ..] = &twos[..] else {
            panic!()
        };
        // The blocks of 26 pixels, 15.6 apart: their whole pixels, the
        // thirds past them drawn into their glyphs.
        assert_eq!(
            two.iter().map(|glyph| glyph.x).collect::<Vec<_>>(),
            [16, 31, 47]
        );
        assert_eq!(two[0].region.width, 2 * one[0].region.width + 1);
    }

    #[test]
    fn a_text_of_lines_paints_them_from_its_top_within_its_width_up_to_its_most() {
        let tip = |lines: u16| {
            Node::container(vec![
                Node::text("one two three four five six seven eight nine ten").layout(
                    view::Layout {
                        lines: Some(lines),
                        ..view::Layout::default()
                    },
                ),
            ])
            .layout(view::Layout {
                direction: view::Direction::Column,
                ..view::Layout::default()
            })
        };
        let rows = |items: &[Item]| {
            let glyphs: Vec<&PlacedGlyph> = items
                .iter()
                .filter_map(|item| match item {
                    Item::Glyphs(glyphs) => Some(glyphs),
                    _ => None,
                })
                .flatten()
                .collect();
            assert!(
                glyphs
                    .iter()
                    .all(|glyph| glyph.x + glyph.region.width as i32 <= 61),
                "{glyphs:?}"
            );
            let mut rows: Vec<i32> = glyphs.iter().map(|glyph| glyph.y).collect();
            rows.sort_unstable();
            rows.dedup();
            rows
        };
        // A column of 60 points.
        let (tree, layout, two) = painted(&tip(2), 1.0, 60.0, (0.0, 0.0));
        let text = tree.children(tree.root().unwrap())[0];
        let frame = layout.frame(&tree, text).unwrap();
        let two = rows(&two);
        // Two lines, a line apart, within its frame of two.
        assert_eq!(two.len(), 2, "{two:?}");
        assert_eq!((two[1] - two[0]) as f32 * 2.0, frame.height);
        // As many as it needs.
        let (_, _, all) = painted(&tip(0), 1.0, 60.0, (0.0, 0.0));
        let all = rows(&all);
        assert!(all.len() > 2, "{all:?}");
        assert_eq!(all[..2], two[..]);
    }

    #[test]
    fn a_text_past_its_box_and_a_box_that_clips_keep_within_it() {
        let clipped = Node::container(vec![
            Node::text("a title too long").layout(view::Layout {
                width: view::Length::Points(40.0),
                ..view::Layout::default()
            }),
            Node::container(vec![Node::text("x")]).style(view::Style {
                border: Some(Border {
                    color: Token::from("separator"),
                    width: 1.0,
                }),
                clip: true,
                ..view::Style::default()
            }),
        ]);
        let (_, _, items) = painted(&clipped, 1.0, 200.0, (0.0, 0.0));
        let [
            Item::PushClip(text),
            Item::Glyphs(glyphs),
            Item::PopClip,
            Item::Shapes(_),
            Item::PushClip(box_clip),
            Item::Glyphs(_),
            Item::PopClip,
        ] = &items[..]
        else {
            panic!("{items:#?}");
        };
        // Across alone, as an accent above the line keeps its ink.
        assert_eq!(
            *text,
            Rect {
                x: 0,
                y: ACROSS.0,
                width: 40,
                height: ACROSS.1
            }
        );
        // Cut short, of an ellipsis at its end, within its box.
        assert!(glyphs.len() < 16, "{}", glyphs.len());
        assert!(
            glyphs
                .iter()
                .all(|glyph| glyph.x + glyph.region.width as i32 <= 41)
        );
        // The box of the text of 7.8, 8 rounded, inside its border.
        assert_eq!(
            *box_clip,
            Rect {
                x: 41,
                y: 1,
                width: 6,
                height: 11
            }
        );
    }

    #[test]
    fn a_view_of_tabs_paints_its_box_its_control_inside_and_its_chosen_tab() {
        use lokyr_plugin_sdk::view::Tab;
        let tabs = vec![
            Tab::new("One"),
            Tab::new("Two"),
            Tab::new("Three"),
            Tab {
                disabled: true,
                ..Tab::new("Four")
            },
        ];
        let view = Node::container(vec![Node::tabs(tabs, 0, Node::text("page")).key("view")])
            .layout(view::Layout {
                direction: view::Direction::Column,
                ..view::Layout::default()
            });
        let scale = 2.0;
        let mut font = Font::new(Blocks, FontConfig::default(), scale).unwrap();
        let mut tree = Tree::new();
        let changes = tree.update(&view).unwrap();
        let mut layout = Layout::new(scale);
        layout.update(&tree, &changes);
        layout.compute(&tree, Some(600.0), None, &mut font);
        let node = tree.by_key(&"view".into()).unwrap();
        let tokens = &Theme::builtin().dark.tokens;
        let items = paint(
            &tree,
            &layout,
            &mut font,
            tokens,
            (0.0, 0.0),
            shown(true, Some(node)),
        );
        let shapes: Vec<Shape> = items
            .iter()
            .filter_map(|item| match item {
                Item::Shapes(shapes) => Some(shapes.clone()),
                _ => None,
            })
            .flatten()
            .collect();
        let control = layout.control(&tree, node).unwrap();
        let segments = layout.segments(&tree, node);
        let frame = layout.frame(&tree, node).unwrap();
        // The box of the whole view, the control's track inside it, the
        // first tab tinted, a line between the second and the third alone.
        assert_eq!(shapes[0].fill, token("segments.box.bg"));
        assert_eq!(shapes[0].border_color, token("segments.box.border"));
        assert_eq!(shapes[0].rect, rect(frame));
        assert!(control.y > frame.y);
        assert_eq!(
            (shapes[1].fill, shapes[1].rect),
            (token("segments.bg"), rect(control))
        );
        assert_eq!(
            (shapes[2].fill, shapes[2].rect),
            (token("segments.chosen.bg"), rect(segments[0]))
        );
        let lines: Vec<i32> = shapes
            .iter()
            .filter(|shape| shape.fill == token("separator"))
            .map(|shape| shape.rect.x)
            .collect();
        assert_eq!(
            lines,
            [segments[2].x.round() as i32, segments[3].x.round() as i32]
        );
        // The chosen tab's text of its token, the disabled one's dimmed.
        let glyphs: Vec<PlacedGlyph> = items
            .iter()
            .filter_map(|item| match item {
                Item::Glyphs(glyphs) => Some(glyphs.clone()),
                _ => None,
            })
            .flatten()
            .collect();
        let of = |segment: Frame| {
            glyphs
                .iter()
                .find(|glyph| {
                    (glyph.x as f32) >= segment.x && (glyph.x as f32) < segment.x + segment.width
                })
                .unwrap()
                .color
        };
        assert_eq!(of(segments[0]), token("segments.chosen.fg"));
        assert_eq!(of(segments[1]), token("text"));
        assert_eq!(of(segments[3]), token("text.disabled"));
        // Its focus's ring round its control, of a button's corners.
        let ring = shapes.last().unwrap();
        assert_eq!(ring.border_color, token("focus.ring"));
        assert!(ring.rect.x < control.x as i32 && ring.rect.width > control.width as u32);
        assert!(ring.rect.height < frame.height as u32);
    }

    #[test]
    fn a_move_past_the_pixels_range_saturates() {
        let mut item = Item::Rect {
            rect: Rect {
                x: i32::MAX - 1,
                y: i32::MIN + 1,
                width: 1,
                height: 1,
            },
            color: Color::BLACK,
        };
        moved(&mut item, (10, -10), 1.0);
        let Item::Rect { rect, .. } = item else {
            panic!("{item:?}");
        };
        assert_eq!((rect.x, rect.y), (i32::MAX, i32::MIN));
        let mut clip = Item::PushClip(Rect {
            x: i32::MIN,
            y: i32::MAX,
            width: 1,
            height: 1,
        });
        moved(&mut clip, (-1, 1), 1.0);
        assert!(matches!(
            clip,
            Item::PushClip(Rect {
                x: i32::MIN,
                y: i32::MAX,
                ..
            })
        ));
        let mut ring = Shape::filled(
            Rect {
                x: i32::MAX,
                y: 0,
                width: 1,
                height: 1,
            },
            Color::BLACK,
        );
        moved_shape(&mut ring, (5, 0), 1.0);
        assert_eq!(ring.rect.x, i32::MAX);
    }

    #[test]
    fn a_faded_background_that_knocks_out_goes_over_instead() {
        // A background of a token that knocks out what is under it, as a
        // translucent window's active tab's, opaque, half faded, gone.
        let of_opacity = |opacity: f32| {
            let root = Node::container(vec![
                Node::container(vec![])
                    .layout(view::Layout {
                        width: view::Length::Points(20.0),
                        height: view::Length::Points(10.0),
                        ..view::Layout::default()
                    })
                    .style(view::Style {
                        background: Some(Token::from("tabs.active.bg")),
                        opacity: Some(opacity),
                        ..view::Style::default()
                    }),
            ]);
            let mut font = Font::new(Blocks, FontConfig::default(), 1.0).unwrap();
            let mut tree = Tree::new();
            let changes = tree.update(&root).unwrap();
            let mut layout = Layout::new(1.0);
            layout.update(&tree, &changes);
            layout.compute(&tree, Some(100.0), None, &mut font);
            let mut tokens = Theme::builtin().dark.tokens.clone();
            tokens.knock_out("tabs.active.bg");
            let items = paint(
                &tree,
                &layout,
                &mut font,
                &tokens,
                (0.0, 0.0),
                shown(true, None),
            );
            items
                .iter()
                .flat_map(|item| match item {
                    Item::Shapes(shapes) => shapes.clone(),
                    _ => Vec::new(),
                })
                .map(|shape| (shape.knockout, shape.fill.alpha))
                .collect::<Vec<_>>()
        };
        let opaque = of_opacity(1.0);
        assert!(matches!(opaque[..], [(true, _)]), "{opaque:?}");
        let alpha = opaque[0].1;
        assert_eq!(of_opacity(0.5), [(false, alpha * 0.5)]);
        assert!(matches!(of_opacity(0.0)[..], [] | [(false, 0.0)]));
    }

    #[test]
    fn the_focus_s_ring_fades_with_its_node() {
        let field = Node::container(vec![]).key("field").focusable();
        let faded = Node::container(vec![field]).style(view::Style {
            opacity: Some(0.5),
            ..view::Style::default()
        });
        let mut font = Font::new(Blocks, FontConfig::default(), 1.0).unwrap();
        let mut tree = Tree::new();
        let changes = tree.update(&Node::container(vec![faded])).unwrap();
        let mut layout = Layout::new(1.0);
        layout.update(&tree, &changes);
        layout.compute(&tree, Some(100.0), None, &mut font);
        let field = tree.by_key(&"field".into()).unwrap();
        let tokens = &Theme::builtin().dark.tokens;
        let items = paint(
            &tree,
            &layout,
            &mut font,
            tokens,
            (0.0, 0.0),
            shown(true, Some(field)),
        );
        let Some(Item::Shapes(ring)) = items.last() else {
            panic!("{items:#?}");
        };
        let full = token("focus.ring");
        assert_eq!(
            ring.last().unwrap().border_color,
            full.with_alpha(full.alpha * 0.5)
        );
    }

    #[test]
    fn a_node_that_holds_the_ring_shows_it_round_itself_of_a_focus_inside_it() {
        // A search field's box, of a radius of 6, round its text field and a
        // button.
        let held = |holds: bool| {
            Node::container(vec![
                Node::field("Find").key("field").layout(view::Layout {
                    width: view::Length::Points(80.0),
                    ..view::Layout::default()
                }),
                Node::icon_button("regex").key("regex"),
            ])
            .layout(view::Layout {
                padding: Edges::all(4.0),
                ..view::Layout::default()
            })
            .style(view::Style {
                background: Some(Token::from("field.bg")),
                radius: 6.0,
                holds_ring: holds,
                ..view::Style::default()
            })
        };
        let root = |holds: bool| {
            Node::container(vec![held(holds)]).layout(view::Layout {
                padding: Edges::all(8.0),
                ..view::Layout::default()
            })
        };
        let scale = 2.0;
        let ring_of = |holds: bool| {
            let mut font = Font::new(Blocks, FontConfig::default(), scale).unwrap();
            let mut tree = Tree::new();
            let changes = tree.update(&root(holds)).unwrap();
            let mut layout = Layout::new(scale);
            layout.update(&tree, &changes);
            layout.compute(&tree, Some(300.0 * scale), None, &mut font);
            let boxed = tree.children(tree.root().unwrap())[0];
            let field = tree.by_key(&"field".into()).unwrap();
            let items = paint(
                &tree,
                &layout,
                &mut font,
                &Theme::builtin().dark.tokens,
                (0.0, 0.0),
                shown(true, Some(field)),
            );
            let ring = items
                .iter()
                .flat_map(|item| match item {
                    Item::Shapes(shapes) => shapes.clone(),
                    _ => Vec::new(),
                })
                .find(|shape| shape.border_color == token("focus.ring") && shape.border > 0.0)
                .expect("a ring");
            let frame = |id| rect(layout.frame(&tree, id).unwrap());
            (ring, frame(boxed), frame(field))
        };
        let width = (RING * scale).round() as i32;
        let outset = |inner: Rect| (inner.x - width, inner.y - width);
        // Held: round the box, of its radius.
        let (ring, boxed, _) = ring_of(true);
        assert_eq!((ring.rect.x, ring.rect.y), outset(boxed));
        assert_eq!(ring.rect.width, boxed.width + 2 * width as u32);
        assert_eq!(ring.radius, 6.0 * scale + width as f32);
        // Not held: round the field alone.
        let (ring, _, field) = ring_of(false);
        assert_eq!((ring.rect.x, ring.rect.y), outset(field));
    }

    #[test]
    fn a_node_that_hides_the_ring_shows_none_of_its_focus() {
        let field = Node::field("Execute").key("field").style(view::Style {
            hides_ring: true,
            ..view::Style::default()
        });
        let root = Node::container(vec![field]).layout(view::Layout {
            padding: Edges::all(8.0),
            ..view::Layout::default()
        });
        let mut font = Font::new(Blocks, FontConfig::default(), 1.0).unwrap();
        let mut tree = Tree::new();
        let changes = tree.update(&root).unwrap();
        let mut layout = Layout::new(1.0);
        layout.update(&tree, &changes);
        layout.compute(&tree, Some(300.0), None, &mut font);
        let field = tree.by_key(&"field".into()).unwrap();
        let items = paint(
            &tree,
            &layout,
            &mut font,
            &Theme::builtin().dark.tokens,
            (0.0, 0.0),
            shown(true, Some(field)),
        );
        let ringed = items
            .iter()
            .flat_map(|item| match item {
                Item::Shapes(shapes) => shapes.clone(),
                _ => Vec::new(),
            })
            .any(|shape| shape.border_color == token("focus.ring") && shape.border > 0.0);
        assert!(!ringed);
    }

    #[test]
    fn the_focus_s_ring_goes_round_its_node_over_the_others_within_its_clips() {
        // A panel that clips, inside its border of 1, a field of a radius
        // of 4 at 8 points from its corner, of 40 by 20, and a box after it
        // that covers its ring's right.
        let field = Node::container(vec![])
            .key("field")
            .focusable()
            .layout(view::Layout {
                width: view::Length::Points(40.0),
                height: view::Length::Points(20.0),
                ..view::Layout::default()
            })
            .style(view::Style {
                radius: 4.0,
                ..view::Style::default()
            });
        let after = Node::container(vec![])
            .layout(view::Layout {
                width: view::Length::Points(20.0),
                height: view::Length::Points(20.0),
                ..view::Layout::default()
            })
            .style(view::Style {
                background: Some(Token::from("button.bg")),
                ..view::Style::default()
            });
        let root = Node::container(vec![field, after])
            .layout(view::Layout {
                padding: Edges::all(8.0),
                ..view::Layout::default()
            })
            .style(view::Style {
                border: Some(Border {
                    color: Token::from("panel.border"),
                    width: 1.0,
                }),
                clip: true,
                ..view::Style::default()
            });
        for scale in [1.0, 2.0] {
            let mut font = Font::new(Blocks, FontConfig::default(), scale).unwrap();
            let mut tree = Tree::new();
            let changes = tree.update(&root).unwrap();
            let mut layout = Layout::new(scale);
            layout.update(&tree, &changes);
            layout.compute(&tree, Some(100.0 * scale), None, &mut font);
            let field = tree.children(tree.root().unwrap())[0];
            let tokens = &Theme::builtin().dark.tokens;
            let s = scale as i32;
            let focused = paint(
                &tree,
                &layout,
                &mut font,
                tokens,
                (10.0, 0.0),
                shown(true, Some(field)),
            );
            let [
                Item::Shapes(_),
                Item::PushClip(_),
                Item::Shapes(_),
                Item::PopClip,
                Item::PushClip(clip),
                Item::Shapes(ring),
                Item::PopClip,
            ] = &focused[..]
            else {
                panic!("{focused:#?}");
            };
            // The panel's clip, inside its border.
            assert_eq!(
                *clip,
                Rect {
                    x: 10 + s,
                    y: s,
                    width: (100 * s - 2 * s) as u32,
                    height: (36 * s - 2 * s) as u32,
                }
            );
            assert_eq!(
                ring[..],
                [Shape {
                    rect: Rect {
                        x: 10 + 5 * s,
                        y: 5 * s,
                        width: (46 * s) as u32,
                        height: (26 * s) as u32,
                    },
                    radius: 7.0 * scale,
                    fill: Color::CLEAR,
                    border: 3.0 * scale,
                    border_color: token("focus.ring"),
                    shadow: None,
                    arc: None,
                    knockout: false,
                    mark: None,
                }]
            );
            // Without the focus, or of a node that the tree lacks, no ring.
            let unfocused = paint(
                &tree,
                &layout,
                &mut font,
                tokens,
                (10.0, 0.0),
                shown(true, None),
            );
            assert_eq!(unfocused[..], focused[..4]);
            let mut other = Tree::new();
            other
                .update(&Node::container(vec![Node::spacer(); 4]))
                .unwrap();
            let elsewhere = *other.children(other.root().unwrap()).last().unwrap();
            let wrong = paint(
                &tree,
                &layout,
                &mut font,
                tokens,
                (10.0, 0.0),
                shown(true, Some(elsewhere)),
            );
            assert_eq!(wrong[..], focused[..4]);
        }
        // A ring of a node after one that clips, out of its clip.
        let clipper = Node::container(vec![Node::text("x")]).style(view::Style {
            clip: true,
            ..view::Style::default()
        });
        let field = Node::container(vec![]).key("field").focusable();
        let mut font = Font::new(Blocks, FontConfig::default(), 1.0).unwrap();
        let mut tree = Tree::new();
        let changes = tree.update(&Node::container(vec![clipper, field])).unwrap();
        let mut layout = Layout::new(1.0);
        layout.update(&tree, &changes);
        layout.compute(&tree, Some(100.0), None, &mut font);
        let field = tree.children(tree.root().unwrap())[1];
        let tokens = &Theme::builtin().dark.tokens;
        let items = paint(
            &tree,
            &layout,
            &mut font,
            tokens,
            (0.0, 0.0),
            shown(true, Some(field)),
        );
        let [.., Item::PopClip, Item::Shapes(ring)] = &items[..] else {
            panic!("{items:#?}");
        };
        assert_eq!(ring[0].border_color, token("focus.ring"));
        // A ring without a clip around it follows the shapes before it.
        let (tree, layout, _) = painted(&panel("abc"), 1.0, 200.0, (0.0, 0.0));
        let mut font = Font::new(Blocks, FontConfig::default(), 1.0).unwrap();
        let tokens = &Theme::builtin().dark.tokens;
        let root = tree.root().unwrap();
        let items = paint(
            &tree,
            &layout,
            &mut font,
            tokens,
            (0.0, 0.0),
            shown(true, Some(root)),
        );
        let Some(Item::Shapes(last)) = items.last() else {
            panic!("{items:#?}");
        };
        assert_eq!(last.last().unwrap().border_color, token("focus.ring"));
    }

    #[test]
    fn a_field_paints_its_text_its_selection_and_its_caret_inside_its_border() {
        struct Nothing;
        impl Clipboard for Nothing {
            fn read(&mut self) -> Option<String> {
                None
            }
            fn write(&mut self, _: &str) {}
        }
        // At a scale of 2, a field of 160 by 24 points, a regular control's
        // height, its text of 13 points, 7.8 a character, from its padding
        // of 6, 12 pixels in, on its line 26 high, 11 down, in its middle.
        let scale = 2.0;
        let mut font = Font::new(Blocks, FontConfig::default(), scale).unwrap();
        let mut tree = Tree::new();
        let root = Node::container(vec![Node::field("Find").key("find")]);
        let changes = tree.update(&root).unwrap();
        let mut layout = Layout::new(scale);
        layout.update(&tree, &changes);
        layout.compute(&tree, Some(200.0 * scale), None, &mut font);
        let field = tree.children(tree.root().unwrap())[0];
        assert_eq!(layout.frame(&tree, field).unwrap().height, 48.0);
        let tokens = &Theme::builtin().dark.tokens;
        let mut fields = Fields::new();
        let painted = |font: &mut Font<Blocks>, fields: &Fields, focused: Option<NodeId>| {
            paint(
                &tree,
                &layout,
                font,
                tokens,
                (0.0, 0.0),
                Shown {
                    dark: true,
                    focused,
                    fields,
                    hovered: None,
                    pressed: None,
                    slid: None,
                    lists: &Lists::new(),
                    motion: None,
                    fills: Fills::All,
                    pictures: &crate::paint::NO_PICTURES,
                    previews: &crate::paint::NO_PREVIEWS,
                },
            )
        };
        let inside = Rect {
            x: 2,
            y: 2,
            width: 316,
            height: 44,
        };
        let line = |left: i32, right: i32| Rect {
            x: left,
            y: 11,
            width: (right - left) as u32,
            height: 26,
        };
        // Empty: its placeholder, in the secondary text's color.
        let items = painted(&mut font, &fields, None);
        let [
            Item::Shapes(field_box),
            Item::PushClip(clip),
            Item::Glyphs(placeholder),
            Item::PopClip,
        ] = &items[..]
        else {
            panic!("{items:#?}");
        };
        assert_eq!(field_box[0].fill, token("field.bg"));
        assert_eq!(field_box[0].border_color, token("field.border"));
        assert_eq!(*clip, inside);
        assert_eq!(placeholder.len(), 4);
        assert_eq!(placeholder[0].x, 12);
        assert!(
            placeholder
                .iter()
                .all(|glyph| glyph.color == token("text.secondary"))
        );
        // Focused, its caret after its text, of its color, a pixel a point
        // wide; without the focus, no caret.
        let key = view::Key::from("find");
        fields.set_text(&key, "abc");
        let items = painted(&mut font, &fields, Some(field));
        let [
            Item::Shapes(_),
            Item::PushClip(_),
            Item::Glyphs(text),
            Item::Shapes(caret),
            Item::PopClip,
            Item::Shapes(_),
        ] = &items[..]
        else {
            panic!("{items:#?}");
        };
        assert_eq!(text.len(), 3);
        assert_eq!(caret[..], [Shape::filled(line(59, 61), text[0].color)]);
        let items = painted(&mut font, &fields, None);
        assert!(matches!(
            &items[..],
            [
                Item::Shapes(_),
                Item::PushClip(_),
                Item::Glyphs(_),
                Item::PopClip
            ]
        ));
        // A selection of `bc`, behind the text, and no caret; none shown
        // without the focus.
        let shift_left = KeyEvent {
            key: Key::Left,
            action: KeyAction::Press,
            mods: Mods {
                shift: true,
                ..Mods::NONE
            },
            text: "",
            unmodified: "",
            base_layout: None,
        };
        for _ in 0..2 {
            fields.key(&tree, field, &shift_left, &mut Nothing);
        }
        let items = painted(&mut font, &fields, Some(field));
        let [
            Item::Shapes(_),
            Item::PushClip(_),
            Item::Shapes(selection),
            Item::Glyphs(_),
            Item::PopClip,
            Item::Shapes(_),
        ] = &items[..]
        else {
            panic!("{items:#?}");
        };
        assert_eq!(
            selection[..],
            [Shape::filled(line(28, 59), token("field.selection"))]
        );
        let items = painted(&mut font, &fields, None);
        assert!(matches!(
            &items[..],
            [
                Item::Shapes(_),
                Item::PushClip(_),
                Item::Glyphs(_),
                Item::PopClip
            ]
        ));
        // A text longer than its room, of 30 characters, 234 points, scrolled
        // to its caret at its end: the caret at the room's right, 148 points
        // from its left, and its first glyph 172 pixels left of its place.
        fields.set_text(&key, &"x".repeat(30));
        fields.follow(&tree, &layout, Some(field), &mut font);
        let items = painted(&mut font, &fields, Some(field));
        let [
            Item::Shapes(_),
            Item::PushClip(_),
            Item::Glyphs(text),
            Item::Shapes(caret),
            Item::PopClip,
            Item::Shapes(_),
        ] = &items[..]
        else {
            panic!("{items:#?}");
        };
        assert_eq!(text[0].x, 12 - 172);
        assert_eq!(caret[0].rect, line(308, 310));
    }

    #[test]
    fn a_field_of_hebrew_paints_its_caret_and_its_selection_from_its_right() {
        struct Nothing;
        impl Clipboard for Nothing {
            fn read(&mut self) -> Option<String> {
                None
            }
            fn write(&mut self, _: &str) {}
        }
        // As the field's test: 7.8 points a character, the text from 12
        // pixels in, its line 26 high, 8 down.
        let scale = 2.0;
        let mut font = Font::new(Blocks, FontConfig::default(), scale).unwrap();
        let mut tree = Tree::new();
        let root = Node::container(vec![Node::field("Find").key("find")]);
        let changes = tree.update(&root).unwrap();
        let mut layout = Layout::new(scale);
        layout.update(&tree, &changes);
        layout.compute(&tree, Some(200.0 * scale), None, &mut font);
        let field = tree.children(tree.root().unwrap())[0];
        let tokens = &Theme::builtin().dark.tokens;
        let mut fields = Fields::new();
        fields.set_text(&view::Key::from("find"), "אבג");
        let mut painted = |fields: &Fields| {
            paint(
                &tree,
                &layout,
                &mut font,
                tokens,
                (0.0, 0.0),
                Shown {
                    dark: true,
                    focused: Some(field),
                    fields,
                    hovered: None,
                    pressed: None,
                    slid: None,
                    lists: &Lists::new(),
                    motion: None,
                    fills: Fills::All,
                    pictures: &crate::paint::NO_PICTURES,
                    previews: &crate::paint::NO_PREVIEWS,
                },
            )
        };
        let line = |left: i32, right: i32| Rect {
            x: left,
            y: 11,
            width: (right - left) as u32,
            height: 26,
        };
        // The caret at the end, the text's left.
        let items = painted(&fields);
        let [_, _, Item::Glyphs(_), Item::Shapes(caret), Item::PopClip, _] = &items[..] else {
            panic!("{items:#?}");
        };
        assert_eq!(caret[0].rect, line(12, 14));
        // The last two characters selected, from the first's right edge,
        // 15.6 points in, to the text's left.
        let shift_left = KeyEvent {
            key: Key::Left,
            action: KeyAction::Press,
            mods: Mods {
                shift: true,
                ..Mods::NONE
            },
            text: "",
            unmodified: "",
            base_layout: None,
        };
        for _ in 0..2 {
            fields.key(&tree, field, &shift_left, &mut Nothing);
        }
        let items = painted(&fields);
        let [
            _,
            _,
            Item::Shapes(selection),
            Item::Glyphs(_),
            Item::PopClip,
            _,
        ] = &items[..]
        else {
            panic!("{items:#?}");
        };
        assert_eq!(selection[0].rect, line(12, 43));
    }

    #[test]
    fn a_composition_paints_underlined_and_its_selected_part_twice_as_thick() {
        // At a scale of 2, as the field's test: 7.8 points a character, the
        // text from 12 pixels in, its baseline at 29, a line 2 pixels thick.
        let scale = 2.0;
        let mut font = Font::new(Blocks, FontConfig::default(), scale).unwrap();
        let mut tree = Tree::new();
        let root = Node::container(vec![Node::field("Find").key("find")]);
        let changes = tree.update(&root).unwrap();
        let mut layout = Layout::new(scale);
        layout.update(&tree, &changes);
        layout.compute(&tree, Some(200.0 * scale), None, &mut font);
        let field = tree.children(tree.root().unwrap())[0];
        let tokens = &Theme::builtin().dark.tokens;
        let mut fields = Fields::new();
        fields.set_text(&view::Key::from("find"), "ab");
        let mut painted = |fields: &Fields| {
            paint(
                &tree,
                &layout,
                &mut font,
                tokens,
                (0.0, 0.0),
                Shown {
                    dark: true,
                    focused: Some(field),
                    fields,
                    hovered: None,
                    pressed: None,
                    slid: None,
                    lists: &Lists::new(),
                    motion: None,
                    fills: Fills::All,
                    pictures: &crate::paint::NO_PICTURES,
                    previews: &crate::paint::NO_PREVIEWS,
                },
            )
        };
        // `にほ` after `ab`, the input method's cursor after `に`: its
        // line from 43 to 74, under the baseline, and the caret at 59.
        fields.compose(&tree, field, "にほ", 3..3);
        let items = painted(&fields);
        let [
            Item::Shapes(_),
            Item::PushClip(_),
            Item::Glyphs(text),
            Item::Shapes(marks),
            Item::PopClip,
            Item::Shapes(_),
        ] = &items[..]
        else {
            panic!("{items:#?}");
        };
        let color = text[0].color;
        assert_eq!(text.len(), 4);
        let rect = |x, y, width, height| Rect {
            x,
            y,
            width,
            height,
        };
        assert_eq!(
            marks[..],
            [
                Shape::filled(rect(43, 34, 31, 2), color),
                Shape::filled(rect(59, 11, 2, 26), color)
            ]
        );
        // `に` selected: its part twice as thick, and no caret.
        fields.compose(&tree, field, "にほ", 0..3);
        let items = painted(&fields);
        let [_, _, _, Item::Shapes(marks), Item::PopClip, _] = &items[..] else {
            panic!("{items:#?}");
        };
        assert_eq!(
            marks[..],
            [
                Shape::filled(rect(43, 34, 31, 2), color),
                Shape::filled(rect(43, 34, 16, 4), color)
            ]
        );
    }

    #[test]
    fn buttons_and_toggles_paint_of_their_state() {
        use lokyr_plugin_sdk::view::Kind;
        let disabled = Node::new(Kind::Button(view::Button {
            label: "All".to_owned(),
            disabled: true,
            ..view::Button::default()
        }))
        .key("all");
        let labelled = Node::new(Kind::Toggle(view::Toggle {
            label: "Wrap".to_owned(),
            ..view::Toggle::default()
        }))
        .key("wrap");
        let root = Node::container(vec![
            Node::button("Go").key("go"),
            Node::toggle("regex", false).key("off"),
            Node::toggle("regex", true).key("on"),
            disabled,
            Node::separator(),
            labelled,
        ])
        .layout(view::Layout {
            gap: 4.0,
            padding: Edges::all(4.0),
            ..view::Layout::default()
        });
        let mut font = Font::new(Blocks, FontConfig::default(), 1.0).unwrap();
        let mut tree = Tree::new();
        let changes = tree.update(&root).unwrap();
        let mut layout = Layout::new(1.0);
        layout.update(&tree, &changes);
        layout.compute(&tree, Some(400.0), None, &mut font);
        let node = |index: usize| tree.children(tree.root().unwrap())[index];
        let [go, off, on, all, separator, wrap] = [0, 1, 2, 3, 4, 5].map(node);
        let tokens = &Theme::builtin().dark.tokens;
        let mut painted = |hovered: Option<NodeId>, pressed: Option<NodeId>| {
            let fields = Fields::new();
            let items = paint(
                &tree,
                &layout,
                &mut font,
                tokens,
                (0.0, 0.0),
                Shown {
                    dark: true,
                    focused: None,
                    fields: &fields,
                    hovered,
                    pressed,
                    slid: None,
                    lists: &Lists::new(),
                    motion: None,
                    fills: Fills::All,
                    pictures: &crate::paint::NO_PICTURES,
                    previews: &crate::paint::NO_PREVIEWS,
                },
            );
            let mut fills = Vec::new();
            let mut glyphs = Vec::new();
            for item in items {
                match item {
                    Item::Shapes(shapes) => {
                        fills.extend(shapes.into_iter().map(|shape| (shape.rect, shape.fill)));
                    }
                    Item::Glyphs(placed) => glyphs.extend(placed),
                    _ => {}
                }
            }
            (fills, glyphs)
        };
        let box_of = |fills: &[(Rect, Color)], id: NodeId| {
            let at = rect(layout.frame(&tree, id).unwrap());
            fills
                .iter()
                .find(|(rect, _)| *rect == at)
                .map(|&(_, fill)| fill)
        };
        let ink_of = |glyphs: &[PlacedGlyph], id: NodeId| {
            let at = rect(layout.frame(&tree, id).unwrap());
            let colors: Vec<Color> = glyphs
                .iter()
                .filter(|glyph| glyph.x >= at.x && glyph.x < at.x + at.width as i32)
                .map(|glyph| glyph.color)
                .collect();
            assert!(!colors.is_empty());
            assert!(colors.iter().all(|&color| color == colors[0]));
            colors[0]
        };
        // At rest: a button's background, none of a toggle of an icon that
        // is off, a tint of one that is on, a button's of one of a label;
        // a disabled button dimmed whole, its background and its label at
        // half their opacity; the separator's line.
        let half = |mut color: Color| {
            color.alpha *= 0.5;
            color
        };
        let (fills, glyphs) = painted(None, None);
        assert_eq!(box_of(&fills, go), Some(token("button.bg")));
        assert_eq!(box_of(&fills, off), None);
        assert_eq!(box_of(&fills, on), Some(token("toggle.on.bg")));
        assert_eq!(box_of(&fills, all), Some(half(token("button.bg"))));
        assert_eq!(box_of(&fills, separator), Some(token("separator")));
        assert_eq!(box_of(&fills, wrap), Some(token("button.bg")));
        assert_eq!(ink_of(&glyphs, go), token("text"));
        assert_eq!(ink_of(&glyphs, off), token("text"));
        assert_eq!(ink_of(&glyphs, on), token("toggle.on.fg"));
        assert_eq!(ink_of(&glyphs, all), half(token("text")));
        // The pointer over them, and pressing them.
        let (fills, _) = painted(Some(off), None);
        assert_eq!(box_of(&fills, off), Some(token("button.hover.bg")));
        let (fills, _) = painted(Some(go), Some(go));
        assert_eq!(box_of(&fills, go), Some(token("button.pressed.bg")));
        let (fills, _) = painted(Some(on), Some(on));
        assert_eq!(box_of(&fills, on), Some(token("button.pressed.bg")));
        let (fills, _) = painted(Some(on), None);
        assert_eq!(box_of(&fills, on), Some(token("toggle.on.bg")));
        // A widget disabled shows neither.
        let (fills, _) = painted(Some(all), Some(all));
        assert_eq!(box_of(&fills, all), Some(half(token("button.bg"))));
        // A label too long for its button's room is clipped across, within
        // its padding.
        let narrow = Node::container(vec![Node::button("Replace All").key("all").layout(
            view::Layout {
                width: view::Length::Points(40.0),
                ..view::Layout::default()
            },
        )]);
        let (tree, layout, items) = painted_tree(
            &narrow,
            &mut Font::new(Blocks, FontConfig::default(), 1.0).unwrap(),
        );
        let all = rect(
            layout
                .frame(&tree, tree.children(tree.root().unwrap())[0])
                .unwrap(),
        );
        let clipped = items.iter().find_map(|item| match item {
            Item::PushClip(clip) => Some(*clip),
            _ => None,
        });
        assert_eq!(
            clipped.map(|clip| (clip.x, clip.width)),
            Some((all.x + 10, all.width - 20))
        );
        // Of a box of its own, the plugin's style draws it, whatever its
        // state.
        let own = Node::container(vec![Node::button("Go").key("go").style(view::Style {
            background: Some(Token::from("accent")),
            ..view::Style::default()
        })]);
        let (_, _, items) = painted_tree(
            &own,
            &mut Font::new(Blocks, FontConfig::default(), 1.0).unwrap(),
        );
        assert!(items.iter().any(|item| matches!(
            item,
            Item::Shapes(shapes) if shapes.iter().any(|shape| shape.fill == token("accent") && shape.radius == 0.0)
        )));
    }

    #[test]
    fn a_switch_paints_its_track_of_its_state_its_knob_across_and_its_label_after_it() {
        use lokyr_plugin_sdk::view::{ControlSize, Kind};
        let held = Node::new(Kind::Switch(view::Switch {
            on: true,
            disabled: true,
            size: ControlSize::Small,
            ..view::Switch::default()
        }))
        .key("held");
        let root = Node::container(vec![
            Node::switch("Notify", true).key("on"),
            Node::switch("", false).key("off"),
            held,
        ])
        .layout(view::Layout {
            gap: 4.0,
            padding: Edges::all(4.0),
            ..view::Layout::default()
        });
        let mut font = Font::new(Blocks, FontConfig::default(), 1.0).unwrap();
        let mut tree = Tree::new();
        let changes = tree.update(&root).unwrap();
        let mut layout = Layout::new(1.0);
        layout.update(&tree, &changes);
        layout.compute(&tree, Some(400.0), None, &mut font);
        let node = |index: usize| tree.children(tree.root().unwrap())[index];
        let [on, off, small] = [0, 1, 2].map(node);
        // Its track and its label after it, of its track's height: a
        // regular one 54 by 24, a small one 44 by 20.
        let frame = layout.frame(&tree, on).unwrap();
        assert_eq!((frame.x, frame.y, frame.height), (4.0, 4.0, 24.0));
        assert!(frame.width > 54.0 + widget::SWITCH_GAP);
        assert_eq!(layout.frame(&tree, off).unwrap().width, 54.0);
        assert_eq!(layout.frame(&tree, small).unwrap().width, 44.0);
        let mut painted = |tokens: &Tokens| {
            let fields = Fields::new();
            paint(
                &tree,
                &layout,
                &mut font,
                tokens,
                (0.0, 0.0),
                Shown {
                    dark: true,
                    focused: Some(off),
                    fields: &fields,
                    hovered: None,
                    pressed: None,
                    slid: None,
                    lists: &Lists::new(),
                    motion: None,
                    fills: Fills::All,
                    pictures: &crate::paint::NO_PICTURES,
                    previews: &crate::paint::NO_PREVIEWS,
                },
            )
        };
        let items = painted(&Theme::builtin().dark.tokens);
        let shapes: Vec<&Shape> = items
            .iter()
            .filter_map(|item| match item {
                Item::Shapes(shapes) => Some(shapes.iter()),
                _ => None,
            })
            .flatten()
            .collect();
        let at = |x, y, width, height| Rect {
            x,
            y,
            width,
            height,
        };
        let shape = |rect: Rect| {
            shapes
                .iter()
                .copied()
                .find(|shape| shape.rect == rect && shape.border == 0.0)
                .unwrap_or_else(|| panic!("{rect:?} in {shapes:#?}"))
        };
        // On: the accent's track, its knob at its right, a capsule 1.6
        // times as wide as tall, inset 2 points, of no shadow in the dark.
        let track = shape(at(4, 4, 54, 24));
        assert_eq!((track.fill, track.radius), (token("switch.on.bg"), 12.0));
        let knob = shape(at(24, 6, 32, 20));
        assert_eq!((knob.fill, knob.radius), (token("switch.knob.bg"), 10.0));
        assert_eq!(knob.shadow, None);
        // Off: the off track's color, its knob at its left, and the ring
        // of the focus round its track alone, of its corners.
        let x = rect(layout.frame(&tree, off).unwrap()).x;
        assert_eq!(shape(at(x, 4, 54, 24)).fill, token("switch.off.bg"));
        assert_eq!(shape(at(x + 2, 6, 32, 20)).fill, token("switch.knob.bg"));
        let ring = shapes
            .iter()
            .find(|shape| shape.border_color == token("focus.ring"))
            .expect("the ring");
        assert_eq!(ring.rect, at(x - 3, 1, 60, 30));
        assert_eq!(ring.radius, 15.0);
        // Small and disabled: a track of 44 by 20, half as opaque, as a
        // disabled control dims whole.
        let x = rect(layout.frame(&tree, small).unwrap()).x;
        let mut dimmed = token("switch.on.bg");
        dimmed.alpha *= 0.5;
        assert_eq!(shape(at(x, 6, 44, 20)).fill, dimmed);
        // Its label after its track, of the text's color.
        let glyphs: Vec<&PlacedGlyph> = items
            .iter()
            .filter_map(|item| match item {
                Item::Glyphs(glyphs) => Some(glyphs.iter()),
                _ => None,
            })
            .flatten()
            .collect();
        assert_eq!(glyphs.len(), "Notify".len());
        assert!(glyphs.iter().all(|glyph| glyph.x >= 4 + 54 + 6));
        assert!(glyphs.iter().all(|glyph| glyph.color == token("text")));
        // In the light, the knob casts its shadow, a point down.
        let light = Theme::builtin().light.tokens;
        let items = painted(&light);
        let shadow = items
            .iter()
            .filter_map(|item| match item {
                Item::Shapes(shapes) => Some(shapes.iter()),
                _ => None,
            })
            .flatten()
            .find_map(|shape| shape.shadow)
            .expect("the knob's shadow");
        assert_eq!((shadow.x, shadow.y, shadow.blur), (0.0, 1.0, 2.0));
        assert_eq!(shadow.color, light.get("switch.knob.shadow").unwrap());
    }

    #[test]
    fn checkboxes_and_radio_buttons_paint_their_boxes_of_their_state_and_their_marks() {
        use lokyr_plugin_sdk::view::{Kind, RadioOption};
        let mut every = Node::radios(
            vec![
                RadioOption::new("Daily"),
                RadioOption {
                    label: "Monthly".to_owned(),
                    disabled: true,
                },
            ],
            Some(0),
        )
        .key("every");
        if let Kind::Radios(radios) = &mut every.kind {
            radios.across = true;
        }
        let root = Node::container(vec![
            Node::checkbox("", true).key("on"),
            Node::checkbox("", false).key("off"),
            every,
        ])
        .layout(view::Layout {
            gap: 4.0,
            padding: Edges::all(4.0),
            ..view::Layout::default()
        });
        let mut font = Font::new(Blocks, FontConfig::default(), 1.0).unwrap();
        let mut tree = Tree::new();
        let changes = tree.update(&root).unwrap();
        let mut layout = Layout::new(1.0);
        layout.update(&tree, &changes);
        layout.compute(&tree, Some(400.0), None, &mut font);
        let fields = Fields::new();
        let items = paint(
            &tree,
            &layout,
            &mut font,
            &Theme::builtin().dark.tokens,
            (0.0, 0.0),
            Shown {
                dark: true,
                focused: None,
                fields: &fields,
                hovered: None,
                pressed: None,
                slid: None,
                lists: &Lists::new(),
                motion: None,
                fills: Fills::All,
                pictures: &crate::paint::NO_PICTURES,
                previews: &crate::paint::NO_PREVIEWS,
            },
        );
        let shapes: Vec<&Shape> = items
            .iter()
            .filter_map(|item| match item {
                Item::Shapes(shapes) => Some(shapes.iter()),
                _ => None,
            })
            .flatten()
            .collect();
        let at = |x, y, side| Rect {
            x,
            y,
            width: side,
            height: side,
        };
        let shape = |rect: Rect| {
            shapes
                .iter()
                .copied()
                .find(|shape| shape.rect == rect)
                .unwrap_or_else(|| panic!("{rect:?} in {shapes:#?}"))
        };
        // On: a box of 16 of the on state's fill, corners a third of its
        // side round, and its check of the mark's color; off: the off
        // state's fill, of no check.
        let on = shape(at(4, 4, 16));
        assert_eq!(on.fill, token("check.on.bg"));
        assert!((on.radius - 16.0 * widget::CHECK_ROUNDING).abs() < 1e-4);
        // Its check a line of round ends, an eighth of its side thick,
        // over its box.
        let check = shapes
            .iter()
            .find(|shape| matches!(shape.mark, Some(Mark::Check(_))))
            .expect("the check");
        assert_eq!(check.rect, at(4, 4, 16));
        assert_eq!(check.fill, token("check.mark"));
        assert_eq!(
            check.mark,
            Some(Mark::Check(16.0 * widget::CHECK_THICKNESS))
        );
        assert_eq!(shape(at(24, 4, 16)).fill, token("check.off.bg"));
        // The group: the chosen option's circle of the on state's fill and
        // its dot of 6 in its middle; the disabled one's of the off state's
        // at half its opacity.
        let group = tree.children(tree.root().unwrap())[2];
        let options = layout.options(&tree, group);
        let first = rect(options[0]).x;
        let circle = shape(at(first, 4, 16));
        assert_eq!((circle.fill, circle.radius), (token("check.on.bg"), 8.0));
        let dot = shape(at(first + 5, 9, 6));
        assert_eq!(dot.fill, token("check.mark"));
        let second = rect(options[1]).x;
        let mut dimmed = token("check.off.bg");
        dimmed.alpha *= 0.5;
        assert_eq!(shape(at(second, 4, 16)).fill, dimmed);
    }

    #[test]
    fn a_slider_paints_its_bar_filled_to_its_knob_which_the_focus_s_ring_goes_round() {
        use lokyr_plugin_sdk::view::{Align, ControlSize, Direction, Kind, Layout as Box, Slider};
        let mut font = Font::new(Blocks, FontConfig::default(), 1.0).unwrap();
        let of = |value: f64, size: ControlSize, disabled: bool| {
            Node::new(Kind::Slider(Slider {
                value,
                size,
                disabled,
                ..Slider::default()
            }))
        };
        let root = Node::container(vec![
            of(0.25, ControlSize::Regular, false).key("on"),
            of(1.0, ControlSize::Mini, true).key("off"),
        ])
        .layout(Box {
            direction: Direction::Column,
            align: Align::Start,
            ..Box::default()
        });
        let mut tree = Tree::new();
        let changes = tree.update(&root).unwrap();
        let mut layout = Layout::new(1.0);
        layout.update(&tree, &changes);
        layout.compute(&tree, Some(400.0), None, &mut font);
        let node = |index: usize| tree.children(tree.root().unwrap())[index];
        let [on, off] = [0, 1].map(node);
        assert_eq!(layout.frame(&tree, off).unwrap().y, 24.0);
        assert_eq!(layout.frame(&tree, off).unwrap().height, 16.0);
        let mut painted = |tokens: &Tokens, slid: Option<(NodeId, f64)>| {
            let fields = Fields::new();
            paint(
                &tree,
                &layout,
                &mut font,
                tokens,
                (0.0, 0.0),
                Shown {
                    dark: true,
                    focused: Some(on),
                    fields: &fields,
                    hovered: None,
                    pressed: None,
                    slid,
                    lists: &Lists::new(),
                    motion: None,
                    fills: Fills::All,
                    pictures: &crate::paint::NO_PICTURES,
                    previews: &crate::paint::NO_PREVIEWS,
                },
            )
            .into_iter()
            .filter_map(|item| match item {
                Item::Shapes(shapes) => Some(shapes),
                _ => None,
            })
            .flatten()
            .collect::<Vec<Shape>>()
        };
        let at = |x, y, width, height| Rect {
            x,
            y,
            width,
            height,
        };
        let theme = Theme::builtin();
        let shapes = painted(&theme.dark.tokens, None);
        let fills: Vec<(Rect, Color)> = shapes
            .iter()
            .filter(|shape| shape.border == 0.0)
            .map(|shape| (shape.rect, shape.fill))
            .collect();
        let dimmed = |name: &str| {
            let mut color = token(name);
            color.alpha *= 0.5;
            color
        };
        // Its bar of 6 the switch's off track's, filled as far as the
        // knob's middle, a quarter of its room of 100 along; the knob, 20 by
        // 16, over them. The other's, of 4, at half their opacity, its knob
        // of 16 by 12 at its end.
        assert_eq!(
            fills,
            [
                (at(0, 9, 120, 6), token("switch.off.bg")),
                (at(0, 9, 35, 6), token("switch.on.bg")),
                (at(25, 4, 20, 16), token("switch.knob.bg")),
                (at(0, 30, 120, 4), dimmed("switch.off.bg")),
                (at(0, 30, 112, 4), dimmed("switch.on.bg")),
                (at(104, 26, 16, 12), dimmed("switch.knob.bg")),
            ]
        );
        let round: Vec<f32> = shapes
            .iter()
            .filter(|shape| shape.border == 0.0)
            .map(|shape| shape.radius)
            .collect();
        assert_eq!(round, [3.0, 3.0, 8.0, 2.0, 2.0, 6.0]);
        // The focus's ring round its knob, a capsule as it is.
        let ring = shapes
            .iter()
            .find(|shape| shape.border_color == token("focus.ring"))
            .expect("the ring");
        assert_eq!(ring.rect, at(22, 1, 26, 22));
        assert_eq!(ring.radius, 11.0);
        // Dragged: at the value shown, not at its render's, alone.
        let shapes = painted(&theme.dark.tokens, Some((on, 0.5)));
        let knobs: Vec<i32> = shapes
            .iter()
            .filter(|shape| shape.rect.height == 16 || shape.rect.height == 12)
            .map(|shape| shape.rect.x)
            .collect();
        assert_eq!(knobs, [50, 104]);
        // In the light, its knob casts its shadow, a point down, as a
        // switch's.
        let shapes = painted(&theme.light.tokens, None);
        let knob = shapes
            .iter()
            .find(|shape| shape.rect == at(25, 4, 20, 16))
            .expect("the knob");
        assert!(knob.shadow.is_some_and(|shadow| shadow.y == 1.0));
    }

    #[test]
    fn a_mixed_checkbox_paints_its_dash_and_a_pressed_one_its_darker_box() {
        use lokyr_plugin_sdk::view::Kind;
        let checkbox = |on: bool, mixed: bool, disabled: bool| {
            let mut node = Node::checkbox("", on);
            if let Kind::Checkbox(checkbox) = &mut node.kind {
                checkbox.mixed = mixed;
                checkbox.disabled = disabled;
            }
            node
        };
        let shapes_of = |first: Node| {
            let mut font = Font::new(Blocks, FontConfig::default(), 1.0).unwrap();
            let root = Node::container(vec![
                first.key("first"),
                checkbox(true, false, false).key("second"),
            ]);
            let (_, _, items) = painted_tree(&root, &mut font);
            items
                .into_iter()
                .filter_map(|item| match item {
                    Item::Shapes(shapes) => Some(shapes),
                    _ => None,
                })
                .flatten()
                .collect::<Vec<Shape>>()
        };
        let box_at = |shapes: &[Shape], x: i32| {
            shapes
                .iter()
                .find(|shape| shape.rect.x == x && shape.rect.width == 16)
                .map(|shape| shape.fill)
        };
        let token = |name: &str| Theme::builtin().dark.tokens.get(name).unwrap();
        // Mixed and pressed: the on state's box, darker, and its dash of
        // 7 by 2 in its middle, of round ends, no check.
        let shapes = shapes_of(checkbox(false, true, false));
        assert_eq!(box_at(&shapes, 0), Some(token("check.on.pressed.bg")));
        let dash = shapes
            .iter()
            .find(|shape| shape.rect.height == 2)
            .expect("the dash");
        let dash_at = (dash.rect.x, dash.rect.y, dash.rect.width);
        assert_eq!((dash_at, dash.radius), ((5, 7, 7), 1.0));
        assert_eq!((dash.fill, dash.mark), (token("check.mark"), None));
        // Only the other, on and not pressed, has a check.
        let checks: Vec<i32> = shapes
            .iter()
            .filter(|shape| shape.mark.is_some())
            .map(|shape| shape.rect.x)
            .collect();
        assert_eq!(checks, [16]);
        assert_eq!(box_at(&shapes, 16), Some(token("check.on.bg")));
        // Off and pressed, darker too; disabled, as it rests, at half its
        // opacity.
        let shapes = shapes_of(checkbox(false, false, false));
        assert_eq!(box_at(&shapes, 0), Some(token("check.off.pressed.bg")));
        let shapes = shapes_of(checkbox(false, false, true));
        let mut dimmed = token("check.off.bg");
        dimmed.alpha *= 0.5;
        assert_eq!(box_at(&shapes, 0), Some(dimmed));
    }

    #[test]
    fn a_pop_up_button_paints_its_box_its_text_and_its_chevrons_at_its_right() {
        use lokyr_plugin_sdk::view::Kind;
        let mut font = Font::new(Blocks, FontConfig::default(), 1.0).unwrap();
        let fonts = vec!["Menlo".to_owned(), "SF Mono".to_owned()];
        let mut unset = Node::pop_up(fonts.clone(), None).key("style");
        if let Kind::PopUp(pop_up) = &mut unset.kind {
            pop_up.placeholder = "Unset".to_owned();
            pop_up.size = view::ControlSize::Small;
        }
        let root = Node::container(vec![Node::pop_up(fonts, Some(0)).key("family"), unset]);
        let (tree, layout, items) = painted_tree(&root, &mut font);
        let shapes: Vec<Shape> = items
            .iter()
            .filter_map(|item| match item {
                Item::Shapes(shapes) => Some(shapes.clone()),
                _ => None,
            })
            .flatten()
            .collect();
        let children = tree.children(tree.root().unwrap());
        let frame = |node| rect(layout.frame(&tree, node).unwrap());
        let (first, second) = (frame(children[0]), frame(children[1]));
        let token = |name: &str| Theme::builtin().dark.tokens.get(name).unwrap();
        // The first, pressed, of the pressed button's box of rounded
        // corners; the other of a button's.
        let box_of = |at: Rect| {
            shapes
                .iter()
                .find(|shape| shape.rect == at && shape.mark.is_none())
                .map(|shape| (shape.fill, shape.radius))
        };
        assert_eq!(box_of(first), Some((token("button.pressed.bg"), 6.0)));
        assert_eq!(box_of(second), Some((token("button.bg"), 6.0)));
        // Their chevrons, in the squares of their heights at their rights,
        // of their sizes' texts.
        let chevrons: Vec<(Rect, Option<Mark>)> = shapes
            .iter()
            .filter(|shape| matches!(shape.mark, Some(Mark::Chevrons(_))))
            .map(|shape| (shape.rect, shape.mark))
            .collect();
        let square = |at: Rect| Rect {
            x: at.x + at.width as i32 - at.height as i32,
            width: at.height,
            ..at
        };
        assert_eq!(
            chevrons,
            [
                (square(first), Some(Mark::Chevrons(11.0))),
                (square(second), Some(Mark::Chevrons(11.0)))
            ]
        );
        // Each of its text: the item chosen's, and the placeholder of none.
        let texts = items
            .iter()
            .filter(|item| matches!(item, Item::Glyphs(_)))
            .count();
        assert_eq!(texts, 2);
    }

    #[test]
    fn a_shortcut_paints_a_cap_of_each_key_and_a_button_of_key_caps_in_its_middle() {
        let mut button = Node::button("⌘K").key("change");
        if let view::Kind::Button(own) = &mut button.kind {
            own.keycaps = true;
        }
        let root =
            Node::container(vec![Node::keys("⇧⌘N").key("shown"), button]).layout(view::Layout {
                direction: view::Direction::Column,
                ..view::Layout::default()
            });
        let (tree, layout, items) = painted(&root, 1.0, 300.0, (0.0, 0.0));
        let caps: Vec<Rect> = items
            .iter()
            .filter_map(|item| match item {
                Item::Shapes(shapes) => Some(shapes.clone()),
                _ => None,
            })
            .flatten()
            .filter(|shape| shape.fill == token("keycap.bg"))
            .map(|shape| shape.rect)
            .collect();
        let frame = |key: &str| {
            rect(
                layout
                    .frame(&tree, tree.by_key(&key.into()).unwrap())
                    .unwrap(),
            )
        };
        let (shown, change) = (frame("shown"), frame("change"));
        // Three caps from the shortcut's left, side by side, 2 apart, of
        // the shortcut's height; two in the button's middle.
        let (of_shown, of_change): (Vec<Rect>, Vec<Rect>) =
            caps.into_iter().partition(|cap| cap.y < change.y);
        assert_eq!(of_shown.len(), 3, "{of_shown:?}");
        assert_eq!(of_shown[0].x, shown.x);
        assert_eq!(of_shown[1].x, of_shown[0].x + of_shown[0].width as i32 + 2);
        assert_eq!(of_shown[0].height, shown.height);
        assert_eq!(of_change.len(), 2, "{of_change:?}");
        let left = of_change[0].x - change.x;
        let right = change.x + change.width as i32 - (of_change[1].x + of_change[1].width as i32);
        assert!((left - right).abs() <= 1, "{left} and {right}");
        // Each cap's symbol a text.
        let glyphs = items
            .iter()
            .filter(|item| matches!(item, Item::Glyphs(_)))
            .count();
        assert!(glyphs >= 1);
    }

    #[test]
    fn a_group_box_paints_its_rounded_fill_and_a_hairline_between_each_two_rows() {
        let row = |key: &str| {
            Node::container(vec![Node::text(key)])
                .key(key)
                .layout(view::Layout {
                    padding: Edges {
                        top: 10.0,
                        right: 12.0,
                        bottom: 10.0,
                        left: 12.0,
                    },
                    width: view::Length::Fraction(1.0),
                    ..view::Layout::default()
                })
        };
        let root = Node::container(vec![
            Node::group(vec![row("first"), row("second"), row("third")]).key("group"),
        ])
        .layout(view::Layout {
            direction: view::Direction::Column,
            width: view::Length::Points(300.0),
            ..view::Layout::default()
        });
        let (tree, layout, items) = painted(&root, 1.0, 300.0, (0.0, 0.0));
        let shapes: Vec<Shape> = items
            .iter()
            .filter_map(|item| match item {
                Item::Shapes(shapes) => Some(shapes.clone()),
                _ => None,
            })
            .flatten()
            .collect();
        let frame = |key: &str| {
            rect(
                layout
                    .frame(&tree, tree.by_key(&key.into()).unwrap())
                    .unwrap(),
            )
        };
        let group = frame("group");
        let fill = shapes
            .iter()
            .find(|shape| shape.rect == group)
            .expect("the group's fill");
        assert_eq!((fill.fill, fill.radius), (token("group.bg"), 12.0));
        // Two hairlines, between the rows, inside their padding, none after
        // the last.
        let lines: Vec<Rect> = shapes
            .iter()
            .filter(|shape| shape.fill == token("group.separator"))
            .map(|shape| shape.rect)
            .collect();
        let (first, second) = (frame("first"), frame("second"));
        assert_eq!(lines.len(), 2, "{lines:?}");
        assert_eq!(
            (lines[0].x, lines[0].width, lines[0].height),
            (group.x + 12, group.width - 24, 1)
        );
        assert!(lines[0].y >= first.y + first.height as i32 - 1 && lines[0].y <= second.y);
        assert!(lines[1].y > lines[0].y);
    }

    #[test]
    fn a_search_field_paints_a_capsule_its_glass_and_its_clear_button_while_it_holds_text() {
        let mut font = Font::new(Blocks, FontConfig::default(), 1.0).unwrap();
        let mut tree = Tree::new();
        let root = Node::container(vec![
            Node::field("Search").key("full").search(),
            Node::field("Search").key("empty").search(),
            Node::icon("clear-circle"),
        ]);
        let changes = tree.update(&root).unwrap();
        let mut layout = Layout::new(1.0);
        layout.update(&tree, &changes);
        layout.compute(&tree, Some(400.0), None, &mut font);
        let mut fields = Fields::new();
        fields.set_text(&"full".into(), "abc");
        let items = paint(
            &tree,
            &layout,
            &mut font,
            &Theme::builtin().dark.tokens,
            (0.0, 0.0),
            Shown {
                fields: &fields,
                ..shown(true, None)
            },
        );
        let shapes: Vec<Shape> = items
            .iter()
            .filter_map(|item| match item {
                Item::Shapes(shapes) => Some(shapes.clone()),
                _ => None,
            })
            .flatten()
            .collect();
        let children = tree.children(tree.root().unwrap());
        let frame = |node| rect(layout.frame(&tree, node).unwrap());
        let (full, empty) = (frame(children[0]), frame(children[1]));
        let token = |name: &str| Theme::builtin().dark.tokens.get(name).unwrap();
        // Each a capsule of the field's colors.
        for field in [full, empty] {
            let capsule = shapes
                .iter()
                .find(|shape| shape.rect == field && shape.mark.is_none())
                .expect("the field's box");
            assert_eq!(capsule.fill, token("field.bg"));
            assert_eq!(capsule.radius, field.height as f32 / 2.0);
        }
        // Each its glass, of 13 points; the full one alone its clear
        // button, of the secondary text's color; the icon of the clear
        // button's form, drawn.
        let marks: Vec<(i32, Mark)> = shapes
            .iter()
            .filter_map(|shape| shape.mark.map(|mark| (shape.rect.x, mark)))
            .collect();
        let glasses = marks
            .iter()
            .filter(|(_, mark)| *mark == Mark::Magnifier(13.0))
            .count();
        assert_eq!(glasses, 2);
        let clears: Vec<i32> = marks
            .iter()
            .filter(|(_, mark)| matches!(mark, Mark::Clear(_)))
            .map(|(x, _)| *x)
            .collect();
        assert_eq!(clears.len(), 2, "{marks:?}");
        assert!(clears[0] > full.x && clears[0] < full.x + full.width as i32);
        assert!(clears[1] >= empty.x + empty.width as i32, "the icon's");
        let clear = shapes
            .iter()
            .find(|shape| matches!(shape.mark, Some(Mark::Clear(13.0))))
            .unwrap();
        assert_eq!(clear.fill, token("text.secondary"));
        // Its text clipped between its glyphs.
        let clip = items
            .iter()
            .find_map(|item| match item {
                Item::PushClip(clip) if clip.y == full.y + 1 => Some(*clip),
                _ => None,
            })
            .expect("the text's clip");
        assert_eq!((clip.x, clip.width), (full.x + 26, full.width - 52));
    }

    /// `root` laid out at a scale of 1 in 400 points, and painted of the
    /// pointer over its first child and pressing it.
    fn painted_tree(root: &Node, font: &mut Font<Blocks>) -> (Tree, Layout, Vec<Item>) {
        let mut tree = Tree::new();
        let changes = tree.update(root).unwrap();
        let mut layout = Layout::new(1.0);
        layout.update(&tree, &changes);
        layout.compute(&tree, Some(400.0), None, font);
        let first = tree.children(tree.root().unwrap())[0];
        let fields = Fields::new();
        let items = paint(
            &tree,
            &layout,
            font,
            &Theme::builtin().dark.tokens,
            (0.0, 0.0),
            Shown {
                dark: true,
                focused: None,
                fields: &fields,
                hovered: Some(first),
                pressed: Some(first),
                slid: None,
                lists: &Lists::new(),
                motion: None,
                fills: Fills::All,
                pictures: &crate::paint::NO_PICTURES,
                previews: &crate::paint::NO_PREVIEWS,
            },
        );
        (tree, layout, items)
    }

    #[test]
    fn a_tooltip_goes_below_the_pointer_within_its_window() {
        let tokens = &Theme::builtin().dark.tokens;
        // `New Tab`, 7 characters of 7.8 points, and 7 at each side; a
        // line of 13, and 3 above and below.
        let placed = |scale: f32, at: (f32, f32), room: (f32, f32)| {
            let mut font = Font::new(Blocks, FontConfig::default(), scale).unwrap();
            let items = tooltip(&mut font, tokens, "New Tab", (at, room), (scale, true));
            let [Item::Shapes(shapes), Item::Glyphs(glyphs)] = &items[..] else {
                panic!("{items:#?}");
            };
            assert_eq!(glyphs.len(), 7);
            assert!(
                glyphs
                    .iter()
                    .all(|glyph| glyph.color == token("tooltip.fg"))
            );
            let shape = &shapes[0];
            assert_eq!(shape.fill, token("tooltip.bg"));
            assert_eq!(shape.border_color, token("tooltip.border"));
            assert_eq!(shape.border, scale);
            assert!(shape.shadow.is_some());
            (shape.rect, glyphs[0].x - shape.rect.x)
        };
        let rect = |x, y, width, height| Rect {
            x,
            y,
            width,
            height,
        };
        // 20 points below the pointer, its text 7 in.
        assert_eq!(
            placed(1.0, (100.0, 50.0), (400.0, 300.0)),
            (rect(100, 70, 69, 19), 7)
        );
        // Kept 4 points from the right edge, and above the pointer where
        // the bottom has no room.
        assert_eq!(
            placed(1.0, (380.0, 50.0), (400.0, 300.0)).0,
            rect(327, 70, 69, 19)
        );
        assert_eq!(
            placed(1.0, (100.0, 290.0), (400.0, 300.0)).0,
            rect(100, 267, 69, 19)
        );
        // Within the window's left and top too.
        assert_eq!(
            placed(1.0, (-10.0, -50.0), (400.0, 300.0)).0,
            rect(4, 4, 69, 19)
        );
        // Twice the scale, twice the pixels.
        assert_eq!(
            placed(2.0, (200.0, 100.0), (800.0, 600.0)),
            (rect(200, 140, 138, 38), 14)
        );
    }

    #[test]
    fn a_list_s_item_that_starts_a_group_has_a_line_above_its_row() {
        use lokyr_plugin_sdk::view::ListItem;
        // Four rows of 20 points, the third starting a group.
        let items = (0..4)
            .map(|index| ListItem {
                texts: vec![format!("{index}")],
                divider: index == 2,
                ..ListItem::default()
            })
            .collect();
        let mut node = Node::list(Node::text(""), 4, (0, items))
            .key("rows")
            .layout(view::Layout {
                height: view::Length::Points(80.0),
                ..view::Layout::default()
            });
        if let lokyr_plugin_sdk::view::Kind::List(list) = &mut node.kind {
            list.row_height = Some(20.0);
            list.menu = true;
        }
        let root = Node::container(vec![node]).layout(view::Layout {
            direction: view::Direction::Column,
            padding: Edges::all(10.0),
            ..view::Layout::default()
        });
        let mut font = Font::new(Blocks, FontConfig::default(), 1.0).unwrap();
        let mut tree = Tree::new();
        let changes = tree.update(&root).unwrap();
        let mut layout = Layout::new(1.0);
        layout.update(&tree, &changes);
        layout.compute(&tree, Some(200.0), None, &mut font);
        let mut lists = Lists::new();
        lists.lay_out(&tree, &layout, &mut font);
        let tokens = &Theme::builtin().dark.tokens;
        let fields = Fields::new();
        let items = paint(
            &tree,
            &layout,
            &mut font,
            tokens,
            (0.0, 0.0),
            Shown {
                dark: true,
                focused: None,
                fields: &fields,
                hovered: None,
                pressed: None,
                slid: None,
                lists: &lists,
                motion: None,
                fills: Fills::All,
                pictures: &crate::paint::NO_PICTURES,
                previews: &crate::paint::NO_PREVIEWS,
            },
        );
        let separator = tokens.get("separator").unwrap();
        let lines: Vec<Rect> = items
            .iter()
            .filter_map(|item| match item {
                Item::Shapes(shapes) => Some(shapes.iter()),
                _ => None,
            })
            .flatten()
            .filter(|shape| shape.fill == separator)
            .map(|shape| shape.rect)
            .collect();
        // One line, at the third row's top, as wide as a menu's bands,
        // within the list's edges inset by 6 points.
        assert_eq!(
            lines,
            [Rect {
                x: 16,
                y: 50,
                width: 168,
                height: 1
            }]
        );
    }

    #[test]
    fn a_list_s_heading_paints_its_title_secondary_at_its_row_s_bottom_and_no_band() {
        use lokyr_plugin_sdk::view::ListItem;
        // Three rows of 30 points, the first a heading, of a menu's list.
        let items = (0..3)
            .map(|index| ListItem {
                texts: vec![format!("{index}{index}")],
                heading: index == 0,
                ..ListItem::default()
            })
            .collect();
        let mut node = Node::list(Node::text(""), 3, (0, items))
            .key("rows")
            .layout(view::Layout {
                height: view::Length::Points(90.0),
                ..view::Layout::default()
            });
        if let lokyr_plugin_sdk::view::Kind::List(list) = &mut node.kind {
            list.row_height = Some(30.0);
            list.menu = true;
        }
        let root = Node::container(vec![node]).layout(view::Layout {
            direction: view::Direction::Column,
            ..view::Layout::default()
        });
        let mut font = Font::new(Blocks, FontConfig::default(), 1.0).unwrap();
        let mut tree = Tree::new();
        let changes = tree.update(&root).unwrap();
        let mut layout = Layout::new(1.0);
        layout.update(&tree, &changes);
        layout.compute(&tree, Some(200.0), None, &mut font);
        let mut lists = Lists::new();
        lists.lay_out(&tree, &layout, &mut font);
        let tokens = &Theme::builtin().dark.tokens;
        let fields = Fields::new();
        let items = paint(
            &tree,
            &layout,
            &mut font,
            tokens,
            (0.0, 0.0),
            Shown {
                dark: true,
                focused: None,
                fields: &fields,
                hovered: None,
                pressed: None,
                slid: None,
                lists: &lists,
                motion: None,
                fills: Fills::All,
                pictures: &crate::paint::NO_PICTURES,
                previews: &crate::paint::NO_PREVIEWS,
            },
        );
        let mut glyphs = Vec::new();
        let mut bands = Vec::new();
        for item in &items {
            match item {
                Item::Glyphs(found) => glyphs.extend(found.iter().copied()),
                Item::Shapes(found) => bands.extend(found.iter().map(|shape| shape.rect)),
                _ => {}
            }
        }
        // The heading's two glyphs in the secondary color, lower in their
        // row than the next row's, centered in its own.
        let secondary = tokens.get("text.secondary").unwrap();
        let heading: Vec<&PlacedGlyph> = glyphs.iter().filter(|glyph| glyph.y < 30).collect();
        assert_eq!(heading.len(), 2);
        assert!(heading.iter().all(|glyph| glyph.color == secondary));
        let item = glyphs
            .iter()
            .find(|glyph| (30..60).contains(&glyph.y))
            .unwrap();
        assert!(heading[0].y > item.y - 30);
        // The selection's band on the item after the heading, none on it.
        assert!(bands.iter().all(|band| band.y >= 30));
        assert!(!bands.is_empty());
    }

    #[test]
    fn a_list_paints_its_rows_that_show_its_selection_and_its_scroll() {
        use lokyr_plugin_sdk::view::ListItem;
        // 100 rows of 20 points in 100, at a scale of 1: 5 show.
        let items = (0..100)
            .map(|index| ListItem {
                texts: vec![format!("{index:03}")],
                ..ListItem::default()
            })
            .collect();
        let mut node = Node::list(Node::text(""), 100, (0, items))
            .key("rows")
            .layout(view::Layout {
                height: view::Length::Points(100.0),
                ..view::Layout::default()
            });
        if let lokyr_plugin_sdk::view::Kind::List(list) = &mut node.kind {
            list.row_height = Some(20.0);
        }
        let root = Node::container(vec![node]).layout(view::Layout {
            direction: view::Direction::Column,
            padding: Edges::all(10.0),
            ..view::Layout::default()
        });
        let mut font = Font::new(Blocks, FontConfig::default(), 1.0).unwrap();
        let mut tree = Tree::new();
        let changes = tree.update(&root).unwrap();
        let mut layout = Layout::new(1.0);
        layout.update(&tree, &changes);
        layout.compute(&tree, Some(200.0), None, &mut font);
        let list = tree.children(tree.root().unwrap())[0];
        let mut lists = Lists::new();
        lists.lay_out(&tree, &layout, &mut font);
        lists.select(&tree, list, 2);
        let tokens = &Theme::builtin().dark.tokens;
        let painted = |font: &mut Font<Blocks>, focused: Option<NodeId>, lists: &Lists| {
            let fields = Fields::new();
            paint(
                &tree,
                &layout,
                font,
                tokens,
                (0.0, 0.0),
                Shown {
                    dark: true,
                    focused,
                    fields: &fields,
                    hovered: None,
                    pressed: None,
                    slid: None,
                    lists,
                    motion: None,
                    fills: Fills::All,
                    pictures: &crate::paint::NO_PICTURES,
                    previews: &crate::paint::NO_PREVIEWS,
                },
            )
        };
        let split = |items: &[Item]| {
            let mut shapes = Vec::new();
            let mut glyphs = Vec::new();
            for item in items {
                match item {
                    Item::Shapes(found) => shapes.extend(found.iter().copied()),
                    Item::Glyphs(found) => glyphs.extend(found.iter().copied()),
                    _ => {}
                }
            }
            (shapes, glyphs)
        };
        // Focused: the selection of the accent, its row's text of the
        // selection's; 3 glyphs a row, 5 rows; the list clipped within its
        // box; the indicator at the top, 24 points of 100.
        let items = painted(&mut font, Some(list), &lists);
        assert!(matches!(
            items.first(),
            Some(Item::PushClip(Rect {
                x: 10,
                y: 10,
                width: 180,
                height: 100
            }))
        ));
        let (shapes, glyphs) = split(&items);
        let band = Rect {
            x: 10,
            y: 50,
            width: 180,
            height: 20,
        };
        assert!(shapes.contains(&Shape::filled(band, token("list.selection.bg"))));
        assert_eq!(glyphs.len(), 15);
        let in_band = |glyph: &PlacedGlyph| glyph.y >= 50 && glyph.y < 70;
        assert!(
            glyphs
                .iter()
                .filter(|glyph| in_band(glyph))
                .all(|glyph| glyph.color == token("list.selection.fg"))
        );
        assert!(
            glyphs
                .iter()
                .filter(|glyph| !in_band(glyph))
                .all(|glyph| glyph.color == token("text"))
        );
        let indicator = shapes
            .iter()
            .find(|shape| shape.fill == token("scrollbar"))
            .unwrap();
        assert_eq!(
            indicator.rect,
            Rect {
                x: 10 + 180 - 4 - 2,
                y: 10,
                width: 4,
                height: 24
            }
        );
        // Without the focus, the selection of a gray, its text as the
        // others'.
        let (shapes, glyphs) = split(&painted(&mut font, None, &lists));
        assert!(shapes.contains(&Shape::filled(band, token("list.selection.inactive.bg"))));
        assert!(glyphs.iter().all(|glyph| glyph.color == token("text")));
        // Scrolled to the end, the indicator at the bottom.
        lists.scroll(&tree, list, 1e9);
        lists.lay_out(&tree, &layout, &mut font);
        let (shapes, _) = split(&painted(&mut font, None, &lists));
        let indicator = shapes
            .iter()
            .find(|shape| shape.fill == token("scrollbar"))
            .unwrap();
        assert_eq!(indicator.rect.y, 10 + 100 - 24);
        // Of the window's motion, the indicator shows as the list scrolls
        // and a moment after, then fades and goes; always where the system
        // shows its scroll bars so.
        let mut animations = crate::animation::Animations::new();
        let start = Instant::now();
        let moving = |font: &mut Font<Blocks>, animations: &crate::animation::Animations, now| {
            let fields = Fields::new();
            let items = paint(
                &tree,
                &layout,
                font,
                tokens,
                (0.0, 0.0),
                Shown {
                    dark: true,
                    focused: None,
                    fields: &fields,
                    hovered: None,
                    pressed: None,
                    slid: None,
                    lists: &lists,
                    motion: Some((animations, now)),
                    fills: Fills::All,
                    pictures: &crate::paint::NO_PICTURES,
                    previews: &crate::paint::NO_PREVIEWS,
                },
            );
            split(&items)
                .0
                .iter()
                .find(|shape| {
                    let bar = token("scrollbar");
                    (shape.fill.red, shape.fill.green, shape.fill.blue)
                        == (bar.red, bar.green, bar.blue)
                        && shape.rect.width == 4
                })
                .map(|shape| shape.fill.alpha / token("scrollbar").alpha)
        };
        assert_eq!(moving(&mut font, &animations, start), None);
        animations.scrolled(&"rows".into(), start);
        assert_eq!(moving(&mut font, &animations, start), Some(1.0));
        let fading = moving(
            &mut font,
            &animations,
            start + std::time::Duration::from_millis(1150),
        )
        .unwrap();
        assert!((fading - 0.5).abs() < 0.02, "{fading}");
        assert_eq!(
            moving(
                &mut font,
                &animations,
                start + std::time::Duration::from_secs(2)
            ),
            None
        );
        animations.always_indicators = true;
        assert_eq!(
            moving(
                &mut font,
                &animations,
                start + std::time::Duration::from_secs(2)
            ),
            Some(1.0)
        );
        // A list of no state yet paints none of its rows.
        let (_, glyphs) = split(&painted(&mut font, None, &Lists::new()));
        assert!(glyphs.is_empty());
    }

    #[test]
    fn a_menu_s_list_shows_its_selection_of_the_accent_and_its_hovered_row_in_rounded_bands() {
        use lokyr_plugin_sdk::view::ListItem;
        let items = (0..5)
            .map(|index| ListItem {
                texts: vec![format!("{index:03}")],
                ..ListItem::default()
            })
            .collect();
        let mut node = Node::list(Node::text(""), 5, (0, items))
            .key("rows")
            .layout(view::Layout {
                height: view::Length::Points(100.0),
                ..view::Layout::default()
            });
        if let lokyr_plugin_sdk::view::Kind::List(list) = &mut node.kind {
            list.row_height = Some(20.0);
            list.menu = true;
        }
        let root = Node::container(vec![node]).layout(view::Layout {
            direction: view::Direction::Column,
            padding: Edges::all(10.0),
            ..view::Layout::default()
        });
        let mut font = Font::new(Blocks, FontConfig::default(), 1.0).unwrap();
        let mut tree = Tree::new();
        let changes = tree.update(&root).unwrap();
        let mut layout = Layout::new(1.0);
        layout.update(&tree, &changes);
        layout.compute(&tree, Some(200.0), None, &mut font);
        let list = tree.children(tree.root().unwrap())[0];
        let mut lists = Lists::new();
        lists.lay_out(&tree, &layout, &mut font);
        // Its first item selected as it shows.
        assert_eq!(lists.state(&"rows".into()).unwrap().selected(), Some(0));
        lists.select(&tree, list, 2);
        // The pointer over the first row, then over none.
        assert!(lists.hover((&tree, &layout), Some((list, (15.0, 15.0)))));
        assert!(!lists.hover((&tree, &layout), Some((list, (15.0, 25.0)))));
        let tokens = &Theme::builtin().dark.tokens;
        let fields = Fields::new();
        let items = paint(
            &tree,
            &layout,
            &mut font,
            tokens,
            (0.0, 0.0),
            Shown {
                dark: true,
                focused: None,
                fields: &fields,
                hovered: None,
                pressed: None,
                slid: None,
                lists: &lists,
                motion: None,
                fills: Fills::All,
                pictures: &crate::paint::NO_PICTURES,
                previews: &crate::paint::NO_PREVIEWS,
            },
        );
        let shapes: Vec<Shape> = items
            .iter()
            .filter_map(|item| match item {
                Item::Shapes(found) => Some(found.clone()),
                _ => None,
            })
            .flatten()
            .collect();
        let band = |y: i32| Rect {
            x: 16,
            y,
            width: 168,
            height: 16,
        };
        // Without the focus, the selection of the accent all the same.
        assert!(shapes.contains(&Shape {
            radius: 6.0,
            ..Shape::filled(band(52), token("list.selection.bg"))
        }));
        assert!(shapes.contains(&Shape {
            radius: 6.0,
            ..Shape::filled(band(12), token("list.selection.inactive.bg"))
        }));
        assert!(lists.hover((&tree, &layout), None));
        assert_eq!(lists.state(&"rows".into()).unwrap().hovered(), None);
    }

    #[test]
    fn a_list_s_short_rows_sit_in_the_middle_of_theirs_and_its_selection_colors_all_their_texts() {
        use lokyr_plugin_sdk::view::ListItem;
        // Rows of a title and of a shortcut of the secondary color, of
        // `height` points each, or of their own.
        let glyphs_of = |height: Option<f32>, menu: bool| {
            let row = Node::container(vec![
                Node::text(""),
                Node::spacer(),
                Node::text("").style(view::Style {
                    color: Some(Token::from("text.secondary")),
                    ..view::Style::default()
                }),
            ]);
            let items = (0..3)
                .map(|index| ListItem {
                    texts: vec![format!("row {index}"), "⌘N".to_owned()],
                    ..ListItem::default()
                })
                .collect();
            let mut node = Node::list(row, 3, (0, items))
                .key("rows")
                .layout(view::Layout {
                    height: view::Length::Points(150.0),
                    ..view::Layout::default()
                });
            if let lokyr_plugin_sdk::view::Kind::List(list) = &mut node.kind {
                list.row_height = height;
                list.menu = menu;
            }
            let mut font = Font::new(Blocks, FontConfig::default(), 1.0).unwrap();
            let mut tree = Tree::new();
            let changes = tree.update(&node).unwrap();
            let mut layout = Layout::new(1.0);
            layout.update(&tree, &changes);
            layout.compute(&tree, Some(200.0), None, &mut font);
            let mut lists = Lists::new();
            lists.lay_out(&tree, &layout, &mut font);
            let fields = Fields::new();
            paint(
                &tree,
                &layout,
                &mut font,
                &Theme::builtin().dark.tokens,
                (0.0, 0.0),
                Shown {
                    dark: true,
                    focused: None,
                    fields: &fields,
                    hovered: None,
                    pressed: None,
                    slid: None,
                    lists: &lists,
                    motion: None,
                    fills: Fills::All,
                    pictures: &crate::paint::NO_PICTURES,
                    previews: &crate::paint::NO_PREVIEWS,
                },
            )
            .into_iter()
            .filter_map(|item| match item {
                Item::Glyphs(glyphs) => Some(glyphs),
                _ => None,
            })
            .flatten()
            .collect::<Vec<PlacedGlyph>>()
        };
        // Of their own height, one under the other.
        let own = glyphs_of(None, false);
        let mut tops: Vec<i32> = own.iter().map(|glyph| glyph.y).collect();
        tops.sort_unstable();
        tops.dedup();
        let natural = tops[1] - tops[0];
        // Of 40 points, each in the middle of its own.
        let taller = glyphs_of(Some(40.0), false);
        let first_row = taller.iter().map(|glyph| glyph.y).min().unwrap();
        let offset = ((40.0 - natural as f32) / 2.0).round() as i32;
        assert_eq!(first_row, tops[0] + offset, "{tops:?}");
        // A menu's first row, selected as it shows, of every text in the
        // selection's color, the shortcut's too; the others' shortcuts of
        // the secondary color.
        let menu = glyphs_of(Some(40.0), true);
        let in_first = |glyph: &&PlacedGlyph| glyph.y < first_row + 30;
        assert!(
            menu.iter()
                .filter(in_first)
                .all(|glyph| glyph.color == token("list.selection.fg"))
        );
        assert!(
            menu.iter()
                .filter(|glyph| !in_first(glyph))
                .any(|glyph| glyph.color == token("text.secondary"))
        );
    }

    #[test]
    fn a_progress_paints_its_track_and_its_fill_of_its_state_and_shape() {
        use lokyr_plugin_sdk::view::{Kind, Progress, ProgressShape, ProgressState};
        let mut font = Font::new(Blocks, FontConfig::default(), 2.0).unwrap();
        let painted = |font: &mut Font<Blocks>, node: Node| -> Vec<Shape> {
            let mut tree = Tree::new();
            let root = Node::container(vec![node]).layout(view::Layout {
                direction: view::Direction::Column,
                ..view::Layout::default()
            });
            let changes = tree.update(&root).unwrap();
            let mut layout = Layout::new(2.0);
            layout.update(&tree, &changes);
            layout.compute(&tree, Some(200.0), None, font);
            paint(
                &tree,
                &layout,
                font,
                &Theme::builtin().dark.tokens,
                (0.0, 0.0),
                shown(true, None),
            )
            .into_iter()
            .flat_map(|item| match item {
                Item::Shapes(shapes) => shapes,
                _ => Vec::new(),
            })
            .collect()
        };
        let of = |progress: Progress| Node::new(Kind::Progress(progress));
        // A bar 100 points wide, 4 high, at a scale of 2: its track, a
        // pill's, and 40 of its 100, of the state's color.
        let bar = Rect {
            x: 0,
            y: 0,
            width: 200,
            height: 8,
        };
        for (state, color) in [
            (ProgressState::Normal, "progress.normal"),
            (ProgressState::Error, "progress.error"),
            (ProgressState::Paused, "progress.paused"),
        ] {
            let shapes = painted(
                &mut font,
                of(Progress {
                    state,
                    value: 0.4,
                    ..Progress::default()
                }),
            );
            assert_eq!(
                shapes,
                [
                    Shape {
                        radius: 4.0,
                        ..Shape::filled(bar, token("progress.track"))
                    },
                    Shape {
                        radius: 4.0,
                        ..Shape::filled(Rect { width: 80, ..bar }, token(color))
                    }
                ]
            );
        }
        // Of a transparent track, its fill alone.
        let shapes = painted(
            &mut font,
            of(Progress {
                value: 0.4,
                ..Progress::default()
            })
            .style(view::Style {
                background: Some(Token::from("transparent")),
                ..view::Style::default()
            }),
        );
        assert_eq!(
            shapes,
            [Shape {
                radius: 4.0,
                ..Shape::filled(Rect { width: 80, ..bar }, token("progress.normal"))
            }]
        );
        // Indeterminate, or of nothing yet: its track alone; past 1, full.
        for (state, value) in [
            (ProgressState::Indeterminate, 0.5),
            (ProgressState::Normal, 0.0),
        ] {
            let shapes = painted(
                &mut font,
                of(Progress {
                    state,
                    value,
                    ..Progress::default()
                }),
            );
            assert_eq!(shapes.len(), 1);
        }
        // Of its own colors and square corners.
        let shapes = painted(
            &mut font,
            of(Progress {
                value: 1.0,
                radius: Some(0.0),
                ..Progress::default()
            })
            .style(view::Style {
                background: Some(Token::from("field.border")),
                color: Some(Token::from("search.match.current")),
                ..view::Style::default()
            }),
        );
        assert_eq!(
            shapes,
            [
                Shape::filled(bar, token("field.border")),
                Shape::filled(bar, token("search.match.current"))
            ]
        );
        // A ring of 20 points: its track all round and its fill a quarter,
        // of its line 3 points thick, 6 pixels, in its square.
        let shapes = painted(
            &mut font,
            of(Progress {
                shape: ProgressShape::Ring,
                value: 0.25,
                thickness: 3.0,
                ..Progress::default()
            })
            .layout(view::Layout {
                height: view::Length::Points(20.0),
                ..view::Layout::default()
            }),
        );
        let square = Rect {
            x: 80,
            y: 0,
            width: 40,
            height: 40,
        };
        let arc = |span| {
            Some(Arc {
                start: 0.0,
                span,
                thickness: 6.0,
            })
        };
        assert_eq!(
            shapes,
            [
                Shape {
                    arc: arc(1.0),
                    ..Shape::filled(square, token("progress.track"))
                },
                Shape {
                    arc: arc(0.25),
                    ..Shape::filled(square, token("progress.normal"))
                }
            ]
        );
    }

    #[test]
    fn the_dots_paint_their_track_and_as_many_lit_as_their_value_s_thirds() {
        use lokyr_plugin_sdk::view::{Kind, Progress, ProgressShape, ProgressState};
        // Dots of their natural side, 10 points, at a scale of 2.
        let dots = |state, value| {
            Node::container(vec![Node::new(Kind::Progress(Progress {
                state,
                value,
                shape: ProgressShape::Dots,
                ..Progress::default()
            }))])
            .layout(view::Layout {
                direction: view::Direction::Column,
                align: view::Align::Start,
                ..view::Layout::default()
            })
        };
        let shapes = |root: Node| -> Vec<Shape> {
            let (_, _, items) = painted(&root, 2.0, 200.0, (0.0, 0.0));
            items
                .into_iter()
                .flat_map(|item| match item {
                    Item::Shapes(shapes) => shapes,
                    _ => Vec::new(),
                })
                .collect()
        };
        let (track, lit) = (token("progress.track"), token("progress.normal"));
        // Indeterminate, the track's three dots, round, of 6 pixels, the
        // top one in the middle; the window server lights them.
        let spinning = shapes(dots(ProgressState::Indeterminate, 0.0));
        assert_eq!(spinning.len(), 3, "{spinning:?}");
        assert!(spinning.iter().all(|dot| dot.fill == track
            && (dot.rect.width, dot.rect.height) == (6, 6)
            && dot.radius == 3.0));
        assert_eq!(spinning[0].rect.x, 7);
        assert!(spinning[1].rect.x > spinning[2].rect.x);
        assert_eq!(spinning[1].rect.y, spinning[2].rect.y);
        assert!(spinning[0].rect.y < spinning[1].rect.y);
        // Of half, the top one and the next lit; of none, none.
        let colors = |value| -> Vec<Color> {
            shapes(dots(ProgressState::Normal, value))
                .iter()
                .map(|dot| dot.fill)
                .collect()
        };
        assert_eq!(colors(0.5), [lit, lit, track]);
        assert_eq!(colors(0.0), [track, track, track]);
        assert_eq!(colors(1.0), [lit, lit, lit]);
    }

    #[test]
    fn an_outline_paints_its_parent_s_border_and_its_fill_within_its_value_or_none_drawn_apart_but_covered()
     {
        use lokyr_plugin_sdk::view::{Kind, Progress, ProgressShape};
        let mut font = Font::new(Blocks, FontConfig::default(), 2.0).unwrap();
        // A box 100 points by 24, of corners of 6, at a scale of 2, of an
        // outline 2 points thick, 30 of its 100 filled.
        let tab = |value| {
            Node::container(vec![Node::new(Kind::Progress(Progress {
                shape: ProgressShape::Outline,
                value,
                ..Progress::default()
            }))])
            .layout(view::Layout {
                width: view::Length::Points(100.0),
                height: view::Length::Points(24.0),
                ..view::Layout::default()
            })
            .style(view::Style {
                radius: 6.0,
                ..view::Style::default()
            })
        };
        // Every fill drawn, of `None`; or those that the window server does
        // not draw, its progresses' of `Some(true)`, as something covers
        // them, and none of `Some(false)`.
        let painted = |font: &mut Font<Blocks>, node: Node, covered: Option<bool>| {
            let mut tree = Tree::new();
            let root = Node::container(vec![node]).layout(view::Layout {
                direction: view::Direction::Column,
                align: view::Align::Start,
                ..view::Layout::default()
            });
            let changes = tree.update(&root).unwrap();
            let mut layout = Layout::new(2.0);
            layout.update(&tree, &changes);
            layout.compute(&tree, Some(400.0), None, font);
            let mut progresses = BTreeSet::new();
            let mut left: Vec<NodeId> = tree.root().into_iter().collect();
            while let Some(id) = left.pop() {
                if matches!(tree.kind(id), Some(Kind::Progress(_))) {
                    progresses.insert(id);
                }
                left.extend(tree.children(id));
            }
            let none = BTreeSet::new();
            let fills = match covered {
                None => Fills::All,
                Some(true) => Fills::Covered(&progresses),
                Some(false) => Fills::Covered(&none),
            };
            paint(
                &tree,
                &layout,
                font,
                &Theme::builtin().dark.tokens,
                (0.0, 0.0),
                Shown {
                    fills,
                    ..shown(true, None)
                },
            )
        };
        let outline = Rect {
            x: 0,
            y: 0,
            width: 200,
            height: 48,
        };
        let line = |color| Shape {
            radius: 12.0,
            border: 4.0,
            border_color: token(color),
            ..Shape::filled(outline, Color::CLEAR)
        };
        let filled = |width| {
            vec![
                Item::Shapes(vec![line("progress.track")]),
                Item::PushClip(Rect { width, ..outline }),
                Item::Shapes(vec![line("progress.normal")]),
                Item::PopClip,
            ]
        };
        assert_eq!(painted(&mut font, tab(0.3), None), filled(60));
        // The window server draws the fill: the track alone; covered, the
        // paint draws it.
        assert_eq!(
            painted(&mut font, tab(0.3), Some(false)),
            [Item::Shapes(vec![line("progress.track")])]
        );
        assert_eq!(painted(&mut font, tab(0.3), Some(true)), filled(60));
        // An indeterminate one's moving part, the window server's, or,
        // covered, held still at its start, of its segment's share.
        let running = Node::container(vec![Node::new(Kind::Progress(Progress {
            shape: ProgressShape::Outline,
            state: view::ProgressState::Indeterminate,
            segment: 0.25,
            ..Progress::default()
        }))])
        .layout(view::Layout {
            width: view::Length::Points(100.0),
            height: view::Length::Points(24.0),
            ..view::Layout::default()
        })
        .style(view::Style {
            radius: 6.0,
            ..view::Style::default()
        });
        assert_eq!(
            painted(&mut font, running.clone(), Some(false)),
            [Item::Shapes(vec![line("progress.track")])]
        );
        assert_eq!(
            painted(&mut font, running.clone(), None),
            painted(&mut font, running.clone(), Some(false))
        );
        assert_eq!(painted(&mut font, running, Some(true)), filled(50));
        // A bar's and a ring's, likewise.
        for shape in [ProgressShape::Bar, ProgressShape::Ring] {
            let root = Node::new(Kind::Progress(Progress {
                shape,
                value: 0.5,
                ..Progress::default()
            }));
            let shapes = |items: Vec<Item>| -> usize {
                items
                    .iter()
                    .map(|item| match item {
                        Item::Shapes(shapes) => shapes.len(),
                        _ => 0,
                    })
                    .sum()
            };
            assert_eq!(shapes(painted(&mut font, root.clone(), None)), 2);
            assert_eq!(shapes(painted(&mut font, root.clone(), Some(true))), 2);
            assert_eq!(shapes(painted(&mut font, root, Some(false))), 1);
        }
    }

    #[test]
    fn a_node_dragged_among_its_siblings_shows_over_them_where_the_pointer_is() {
        use std::time::Instant;

        use crate::animation::Animations;
        // Three boxes of 100 points side by side, of their backgrounds.
        let boxes = ["a", "b", "c"]
            .iter()
            .map(|key| {
                Node::container(vec![])
                    .key(*key)
                    .reorderable()
                    .layout(view::Layout {
                        width: view::Length::Points(100.0),
                        height: view::Length::Points(20.0),
                        ..view::Layout::default()
                    })
                    .style(view::Style {
                        background: Some(Token::from("accent")),
                        ..view::Style::default()
                    })
            })
            .collect();
        let mut font = Font::new(Blocks, FontConfig::default(), 1.0).unwrap();
        let mut tree = Tree::new();
        let mut layout = Layout::new(1.0);
        let changes = tree.update(&Node::container(boxes)).unwrap();
        layout.update(&tree, &changes);
        layout.compute(&tree, Some(400.0), None, &mut font);
        let mut animations = Animations::new();
        let now = Instant::now();
        animations.laid_out(&tree, &layout, now, false);
        let first = tree.children(tree.root().unwrap())[0];
        assert!(animations.reorder.lift(&tree, &layout, first, now));
        animations.reorder.drag(&layout, (60.0, 5.0), now);
        let fields = Fields::new();
        let items = paint(
            &tree,
            &layout,
            &mut font,
            &Theme::builtin().dark.tokens,
            (0.0, 0.0),
            Shown {
                dark: true,
                focused: None,
                fields: &fields,
                hovered: None,
                pressed: None,
                slid: None,
                lists: &Lists::new(),
                motion: Some((&animations, now)),
                fills: Fills::All,
                pictures: &crate::paint::NO_PICTURES,
                previews: &crate::paint::NO_PREVIEWS,
            },
        );
        let xs: Vec<i32> = items
            .iter()
            .filter_map(|item| match item {
                Item::Shapes(shapes) => Some(shapes.iter().map(|shape| shape.rect.x)),
                _ => None,
            })
            .flatten()
            .collect();
        // The others at their places, the first after them, 60 points
        // across, along the row alone.
        assert_eq!(xs, [100, 200, 60]);
    }

    #[test]
    fn a_node_that_slides_moves_and_fades_with_its_children() {
        use std::time::{Duration, Instant};

        use lokyr_plugin_sdk::view::{Easing, Transition};

        use crate::animation::Animations;
        // A box of a text, of a linear transition, half opaque, moved 20
        // points right by its parent's padding, its parent of a background,
        // whose shape its own would join.
        let root = |padding: f32| {
            Node::container(vec![
                Node::container(vec![Node::text("x")])
                    .key("box")
                    .style(view::Style {
                        background: Some(Token::from("accent")),
                        opacity: Some(0.5),
                        transition: Some(Transition {
                            duration: 0.2,
                            easing: Easing::Linear,
                        }),
                        ..view::Style::default()
                    }),
            ])
            .layout(view::Layout {
                padding: Edges {
                    left: padding,
                    ..Edges::default()
                },
                ..view::Layout::default()
            })
            .style(view::Style {
                background: Some(Token::from("panel.bg")),
                ..view::Style::default()
            })
        };
        let mut font = Font::new(Blocks, FontConfig::default(), 1.0).unwrap();
        let mut tree = Tree::new();
        let mut layout = Layout::new(1.0);
        let mut animations = Animations::new();
        let start = Instant::now();
        for padding in [0.0, 20.0] {
            let changes = tree.update(&root(padding)).unwrap();
            layout.update(&tree, &changes);
            layout.compute(&tree, Some(200.0), None, &mut font);
            animations.laid_out(&tree, &layout, start, false);
        }
        let box_node = tree.children(tree.root().unwrap())[0];
        let painted = |font: &mut Font<Blocks>, now: Instant, focused: Option<NodeId>| {
            let fields = Fields::new();
            paint(
                &tree,
                &layout,
                font,
                &Theme::builtin().dark.tokens,
                (0.0, 0.0),
                Shown {
                    dark: true,
                    focused,
                    fields: &fields,
                    hovered: None,
                    pressed: None,
                    slid: None,
                    lists: &Lists::new(),
                    motion: Some((&animations, now)),
                    fills: Fills::All,
                    pictures: &crate::paint::NO_PICTURES,
                    previews: &crate::paint::NO_PREVIEWS,
                },
            )
        };
        let split = |items: &[Item]| {
            let mut shapes = Vec::new();
            let mut glyphs = Vec::new();
            for item in items {
                match item {
                    Item::Shapes(found) => shapes.extend(found.iter().copied()),
                    Item::Glyphs(found) => glyphs.extend(found.iter().copied()),
                    _ => {}
                }
            }
            (shapes, glyphs)
        };
        // Halfway: 10 points left of its place, its text with it, over its
        // parent's background, which stays; half opaque, its text too.
        let half = start + Duration::from_millis(100);
        let (shapes, glyphs) = split(&painted(&mut font, half, None));
        assert_eq!(shapes[0].rect.x, 0);
        assert_eq!(shapes[1].rect.x, 10);
        assert_eq!(shapes[1].fill.alpha, token("accent").alpha * 0.5);
        assert_eq!(glyphs[0].x, 10);
        assert_eq!(glyphs[0].color.alpha, token("text").alpha * 0.5);
        // At its end, at its place; the focus's ring with it before.
        let (shapes, glyphs) = split(&painted(
            &mut font,
            start + Duration::from_millis(200),
            None,
        ));
        assert_eq!((shapes[1].rect.x, glyphs[0].x), (20, 20));
        let ringed = painted(&mut font, half, Some(box_node));
        let (shapes, _) = split(&ringed);
        let ring = shapes.last().unwrap();
        assert_eq!(ring.rect.x, 10 - 3);
        // Without the motion, at its place, of its opacity still.
        let (shapes, _) = split(&paint(
            &tree,
            &layout,
            &mut font,
            &Theme::builtin().dark.tokens,
            (0.0, 0.0),
            shown(true, None),
        ));
        assert_eq!(shapes[1].rect.x, 20);
        assert_eq!(shapes[1].fill.alpha, token("accent").alpha * 0.5);
    }

    #[test]
    fn a_press_fades_in_over_its_hover_and_out_as_the_button_goes_up() {
        use std::time::{Duration, Instant};

        use lokyr_plugin_sdk::view::{Easing, Hover, Key, Transition};

        use crate::animation::Animations;
        let root = Node::container(vec![
            Node::container(vec![Node::text("tab")])
                .key("tab")
                .style(view::Style {
                    background: Some(Token::from("tabs.inactive.bg")),
                    hover: Some(Hover {
                        background: Some(Token::from("tabs.hover.bg")),
                        ..Hover::default()
                    }),
                    pressed: Some(Hover {
                        background: Some(Token::from("button.pressed.bg")),
                        ..Hover::default()
                    }),
                    transition: Some(Transition {
                        duration: 0.2,
                        easing: Easing::Linear,
                    }),
                    ..view::Style::default()
                }),
        ]);
        let mut font = Font::new(Blocks, FontConfig::default(), 1.0).unwrap();
        let mut tree = Tree::new();
        let mut layout = Layout::new(1.0);
        let mut animations = Animations::new();
        let changes = tree.update(&root).unwrap();
        layout.update(&tree, &changes);
        layout.compute(&tree, Some(200.0), None, &mut font);
        let start = Instant::now();
        animations.laid_out(&tree, &layout, start, false);
        let tab: Key = "tab".into();
        let fill = |font: &mut Font<Blocks>, animations: &Animations, ms: u64| {
            let fields = Fields::new();
            let items = paint(
                &tree,
                &layout,
                font,
                &Theme::builtin().dark.tokens,
                (0.0, 0.0),
                Shown {
                    dark: true,
                    focused: None,
                    fields: &fields,
                    hovered: None,
                    pressed: None,
                    slid: None,
                    lists: &Lists::new(),
                    motion: Some((animations, start + Duration::from_millis(ms))),
                    fills: Fills::All,
                    pictures: &crate::paint::NO_PICTURES,
                    previews: &crate::paint::NO_PREVIEWS,
                },
            );
            items
                .into_iter()
                .find_map(|item| match item {
                    Item::Shapes(shapes) => shapes.first().copied(),
                    _ => None,
                })
                .unwrap()
                .fill
        };
        let close_to = |a: Color, b: Color| {
            [
                (a.red, b.red),
                (a.green, b.green),
                (a.blue, b.blue),
                (a.alpha, b.alpha),
            ]
            .iter()
            .all(|(x, y)| (x - y).abs() < 1e-3)
        };
        let inactive = token("tabs.inactive.bg");
        let hovered = over(token("tabs.hover.bg"), inactive);
        let pressed = over(token("button.pressed.bg"), hovered);
        // Hovered, then pressed once the hover showed.
        animations.hovered([&tab], start);
        assert!(close_to(fill(&mut font, &animations, 200), hovered));
        animations.pressed(Some(&tab), start + Duration::from_millis(200));
        assert!(close_to(
            fill(&mut font, &animations, 300),
            mixed(hovered, pressed, 0.5)
        ));
        assert!(close_to(fill(&mut font, &animations, 400), pressed));
        // Up, halfway back to the hover, then the hover alone.
        animations.pressed(None, start + Duration::from_millis(400));
        assert!(close_to(
            fill(&mut font, &animations, 500),
            mixed(hovered, pressed, 0.5)
        ));
        assert!(close_to(fill(&mut font, &animations, 600), hovered));
        assert!(!animations.running(start + Duration::from_millis(600)));
    }

    #[test]
    fn a_mix_shows_between_its_ends_over_any_background() {
        // An opaque dark gray and a white of a tenth, over a dark
        // background, as a tab and its hover: each step of the mix, drawn
        // over it, between the two drawn, no lighter.
        let (from, to) = (
            Color {
                red: 0.1,
                green: 0.1,
                blue: 0.1,
                alpha: 1.0,
            },
            Color {
                red: 1.0,
                green: 1.0,
                blue: 1.0,
                alpha: 0.1,
            },
        );
        let over = |color: Color, background: f32| {
            color.red * color.alpha + background * (1.0 - color.alpha)
        };
        for background in [0.0, 0.1, 0.9] {
            let (start, end) = (over(from, background), over(to, background));
            let mut last = start;
            for step in 1..10 {
                let shown = over(mixed(from, to, step as f32 / 10.0), background);
                let (low, high) = (start.min(end), start.max(end));
                assert!(
                    (low - 1e-5..=high + 1e-5).contains(&shown),
                    "{background}: {shown}"
                );
                // Steadily, of the crossfade's straight line.
                let expected = start + (end - start) * step as f32 / 10.0;
                assert!((shown - expected).abs() < 1e-5, "{background}: {shown}");
                assert!((shown - last) * (end - start) >= -1e-6);
                last = shown;
            }
        }
        // A clear one fades the other in, of its hue.
        let faded = mixed(Color::CLEAR, to, 0.5);
        assert!((faded.red - 1.0).abs() < 1e-5 && (faded.alpha - 0.05).abs() < 1e-5);
    }

    #[test]
    fn a_hover_fades_in_and_out_with_no_render_its_children_of_their_parent_s() {
        use std::time::{Duration, Instant};

        use lokyr_plugin_sdk::view::{Easing, Hover, Key, Transition};

        use crate::animation::Animations;
        // A tab of a background and a hover's, of a linear transition, and
        // its close button, clear but under its tab's hover.
        let root = Node::container(vec![
            Node::container(vec![
                Node::text("tab"),
                Node::container(vec![Node::text("x")])
                    .key("close")
                    .style(view::Style {
                        opacity: Some(0.0),
                        parent_hover: Some(Hover {
                            opacity: Some(1.0),
                            ..Hover::default()
                        }),
                        ..view::Style::default()
                    }),
            ])
            .key("tab")
            .style(view::Style {
                background: Some(Token::from("tabs.bar.bg")),
                hover: Some(Hover {
                    background: Some(Token::from("tabs.hover.bg")),
                    color: Some(Token::from("accent")),
                    ..Hover::default()
                }),
                transition: Some(Transition {
                    duration: 0.2,
                    easing: Easing::Linear,
                }),
                ..view::Style::default()
            }),
        ]);
        let mut font = Font::new(Blocks, FontConfig::default(), 1.0).unwrap();
        let mut tree = Tree::new();
        let mut layout = Layout::new(1.0);
        let mut animations = Animations::new();
        let changes = tree.update(&root).unwrap();
        layout.update(&tree, &changes);
        layout.compute(&tree, Some(200.0), None, &mut font);
        let start = Instant::now();
        animations.laid_out(&tree, &layout, start, false);
        let tab: Key = "tab".into();
        // The pointer over the tab, at the start.
        animations.hovered([&tab], start);
        let at = |font: &mut Font<Blocks>, animations: &Animations, ms: u64| {
            let fields = Fields::new();
            let items = paint(
                &tree,
                &layout,
                font,
                &Theme::builtin().dark.tokens,
                (0.0, 0.0),
                Shown {
                    dark: true,
                    focused: None,
                    fields: &fields,
                    hovered: None,
                    pressed: None,
                    slid: None,
                    lists: &Lists::new(),
                    motion: Some((animations, start + Duration::from_millis(ms))),
                    fills: Fills::All,
                    pictures: &crate::paint::NO_PICTURES,
                    previews: &crate::paint::NO_PREVIEWS,
                },
            );
            let mut shapes = Vec::new();
            let mut glyphs = Vec::new();
            for item in items {
                match item {
                    Item::Shapes(found) => shapes.extend(found),
                    Item::Glyphs(found) => glyphs.extend(found),
                    _ => {}
                }
            }
            (shapes, glyphs)
        };
        let close_to = |a: Color, b: Color| {
            (a.red - b.red).abs() < 1e-3
                && (a.green - b.green).abs() < 1e-3
                && (a.blue - b.blue).abs() < 1e-3
                && (a.alpha - b.alpha).abs() < 1e-3
        };
        // The hover's veil over the tab's own background; the accent over
        // the text's color, opaque.
        let (inactive, veil) = (token("tabs.bar.bg"), token("tabs.hover.bg"));
        let hovered = over(veil, inactive);
        assert!(hovered.alpha >= 1.0 - 1e-6 && veil.alpha < 1.0);
        let (text, accent) = (token("text"), token("accent"));
        // Halfway in: the background and the text's color half the hover's,
        // the close button half opaque.
        let (shapes, glyphs) = at(&mut font, &animations, 100);
        assert!(
            close_to(shapes[0].fill, mixed(inactive, hovered, 0.5)),
            "{:?}",
            shapes[0].fill
        );
        assert!(close_to(glyphs[0].color, mixed(text, accent, 0.5)));
        let close = glyphs.last().unwrap();
        assert!((close.color.alpha - mixed(text, accent, 0.5).alpha * 0.5).abs() < 1e-3);
        // In whole, then the pointer away, halfway out.
        let (shapes, glyphs) = at(&mut font, &animations, 200);
        assert!(close_to(shapes[0].fill, hovered));
        assert!((glyphs.last().unwrap().color.alpha - accent.alpha).abs() < 1e-3);
        animations.hovered([], start + Duration::from_millis(200));
        assert!(animations.running(start + Duration::from_millis(250)));
        let (shapes, glyphs) = at(&mut font, &animations, 300);
        assert!(close_to(shapes[0].fill, mixed(inactive, hovered, 0.5)));
        assert!(
            (glyphs.last().unwrap().color.alpha - mixed(text, accent, 0.5).alpha * 0.5).abs()
                < 1e-3
        );
        // Its end, as before the hover, the close button not drawn at all.
        let (shapes, glyphs) = at(&mut font, &animations, 400);
        assert!(close_to(shapes[0].fill, inactive));
        assert!(!animations.running(start + Duration::from_millis(400)));
        assert!(
            glyphs
                .iter()
                .all(|glyph| glyph.color.alpha == 0.0 || close_to(glyph.color, text))
        );
        // Where the system reduces motion, at once.
        animations.laid_out(&tree, &layout, start, true);
        animations.hovered([&tab], start + Duration::from_millis(400));
        let (shapes, _) = at(&mut font, &animations, 400);
        assert!(close_to(shapes[0].fill, hovered));
        assert!(!animations.running(start + Duration::from_millis(400)));
    }

    #[test]
    fn a_list_whose_rows_fit_shows_no_indicator() {
        use lokyr_plugin_sdk::view::ListItem;
        let items = (0..3)
            .map(|index| ListItem {
                texts: vec![format!("{index}")],
                ..ListItem::default()
            })
            .collect();
        let mut node = Node::list(Node::text(""), 3, (0, items))
            .key("rows")
            .layout(view::Layout {
                height: view::Length::Points(100.0),
                ..view::Layout::default()
            });
        if let lokyr_plugin_sdk::view::Kind::List(list) = &mut node.kind {
            list.row_height = Some(20.0);
        }
        let mut font = Font::new(Blocks, FontConfig::default(), 1.0).unwrap();
        let mut tree = Tree::new();
        let changes = tree.update(&Node::container(vec![node])).unwrap();
        let mut layout = Layout::new(1.0);
        layout.update(&tree, &changes);
        layout.compute(&tree, Some(200.0), None, &mut font);
        let mut lists = Lists::new();
        lists.lay_out(&tree, &layout, &mut font);
        let fields = Fields::new();
        let items = paint(
            &tree,
            &layout,
            &mut font,
            &Theme::builtin().dark.tokens,
            (0.0, 0.0),
            Shown {
                dark: true,
                focused: None,
                fields: &fields,
                hovered: None,
                pressed: None,
                slid: None,
                lists: &lists,
                motion: None,
                fills: Fills::All,
                pictures: &crate::paint::NO_PICTURES,
                previews: &crate::paint::NO_PREVIEWS,
            },
        );
        let glyphs: usize = items
            .iter()
            .map(|item| match item {
                Item::Glyphs(glyphs) => glyphs.len(),
                _ => 0,
            })
            .sum();
        assert_eq!(glyphs, 3);
        assert!(!items.iter().any(|item| matches!(
            item,
            Item::Shapes(shapes) if shapes.iter().any(|shape| shape.fill == token("scrollbar"))
        )));
    }

    #[test]
    fn a_scroll_area_clips_its_children_and_shows_its_scroll() {
        let boxes: Vec<Node> = (0..10)
            .map(|index| {
                Node::container(vec![])
                    .key(format!("box-{index}").as_str())
                    .layout(view::Layout {
                        height: view::Length::Points(20.0),
                        ..view::Layout::default()
                    })
                    .style(view::Style {
                        background: Some(Token::from("accent")),
                        ..view::Style::default()
                    })
            })
            .collect();
        let area = Node::scroll(boxes).key("area").layout(view::Layout {
            direction: view::Direction::Column,
            height: view::Length::Points(50.0),
            ..view::Layout::default()
        });
        let mut font = Font::new(Blocks, FontConfig::default(), 1.0).unwrap();
        let mut tree = Tree::new();
        let root = Node::container(vec![area]).layout(view::Layout {
            direction: view::Direction::Column,
            ..view::Layout::default()
        });
        let changes = tree.update(&root).unwrap();
        let mut layout = Layout::new(1.0);
        layout.update(&tree, &changes);
        layout.compute(&tree, Some(100.0), None, &mut font);
        let node = tree.children(tree.root().unwrap())[0];
        layout.scroll_by(&tree, node, 75.0);
        let items = paint(
            &tree,
            &layout,
            &mut font,
            &Theme::builtin().dark.tokens,
            (0.0, 0.0),
            shown(true, None),
        );
        let [Item::PushClip(clip), Item::Shapes(shapes), Item::PopClip] = &items[..] else {
            panic!("{items:#?}");
        };
        assert_eq!(
            *clip,
            Rect {
                x: 0,
                y: 0,
                width: 100,
                height: 50
            }
        );
        // The boxes moved up 75 points: the fourth from -15.
        assert_eq!(shapes[3].rect.y, 60 - 75);
        // 200 points in 50: 150 to scroll, half of it, the indicator 24
        // points high, halfway down the 26 left.
        let indicator = shapes.last().unwrap();
        assert_eq!(indicator.fill, token("scrollbar"));
        assert_eq!((indicator.rect.y, indicator.rect.height), (13, 24));
    }

    #[test]
    fn huge_numbers_paint_without_overflowing() {
        // A border and a box past any display, of numbers that a tree takes,
        // the box focused and clipping its child inside its border: no
        // arithmetic overflows, as a debug build would panic of it.
        let huge = Node::container(vec![Node::text("x")])
            .key("huge")
            .focusable()
            .layout(view::Layout {
                width: view::Length::Points(5e9),
                height: view::Length::Points(10.0),
                ..view::Layout::default()
            })
            .style(view::Style {
                background: Some(Token::from("panel.bg")),
                border: Some(Border {
                    color: Token::from("panel.border"),
                    width: 1e30,
                }),
                clip: true,
                ..view::Style::default()
            });
        let root = Node::container(vec![huge.clone(), huge.key("other")]);
        let mut font = Font::new(Blocks, FontConfig::default(), 2.0).unwrap();
        let mut tree = Tree::new();
        let changes = tree.update(&root).unwrap();
        let mut layout = Layout::new(2.0);
        layout.update(&tree, &changes);
        layout.compute(&tree, None, None, &mut font);
        let first = tree.children(tree.root().unwrap())[0];
        let tokens = &Theme::builtin().dark.tokens;
        let items = paint(
            &tree,
            &layout,
            &mut font,
            tokens,
            (0.0, 0.0),
            shown(true, Some(first)),
        );
        assert!(!items.is_empty());
    }

    #[test]
    fn an_icon_of_no_width_paints_nothing() {
        let row = Node::container(vec![Node::icon("close").layout(view::Layout {
            width: view::Length::Points(0.0),
            ..view::Layout::default()
        })]);
        let (_, _, items) = painted(&row, 1.0, 100.0, (0.0, 0.0));
        assert!(items.is_empty(), "{items:#?}");
    }

    /// Texts of the system's font at their natural width, of CoreText's
    /// glyphs, whose ink reaches a pixel past their advance: no clip.
    #[cfg(target_os = "macos")]
    #[test]
    fn a_text_of_its_natural_width_takes_no_clip() {
        use lokyr_font_coretext::CoreText;
        let texts = ["~/lokyr", "let", "Hello, world", "Ångström", "fn main() {}"];
        for scale in [1.0, 2.0] {
            let mut font = Font::new(CoreText::new(), FontConfig::default(), scale).unwrap();
            let row = Node::container(texts.iter().map(|&text| Node::text(text)).collect()).layout(
                view::Layout {
                    gap: 8.0,
                    align: view::Align::Start,
                    ..view::Layout::default()
                },
            );
            let mut tree = Tree::new();
            let changes = tree.update(&row).unwrap();
            let mut layout = Layout::new(scale);
            layout.update(&tree, &changes);
            layout.compute(&tree, None, None, &mut font);
            let tokens = &Theme::builtin().light.tokens;
            let items = paint(
                &tree,
                &layout,
                &mut font,
                tokens,
                (0.0, 0.0),
                shown(false, None),
            );
            assert!(
                !items.iter().any(|item| matches!(item, Item::PushClip(_))),
                "{scale}: {items:#?}"
            );
        }
    }

    #[test]
    fn a_box_of_no_width_paints_nothing() {
        let empty = Node::container(vec![])
            .layout(view::Layout {
                width: view::Length::Points(0.0),
                height: view::Length::Points(10.0),
                ..view::Layout::default()
            })
            .style(view::Style {
                background: Some(Token::from("panel.bg")),
                shadow: Some(view::Shadow::default()),
                ..view::Style::default()
            });
        let row = Node::container(vec![empty]).layout(view::Layout {
            align: view::Align::Start,
            ..view::Layout::default()
        });
        let (_, _, items) = painted(&row, 1.0, 100.0, (0.0, 0.0));
        assert!(items.is_empty(), "{items:#?}");
    }

    #[test]
    fn a_token_that_the_theme_lacks_paints_nothing_and_an_icon_unknown_neither() {
        let node = Node::container(vec![Node::icon("no-such-icon")]).style(view::Style {
            background: Some(Token::from("nothing.here")),
            border: Some(Border {
                color: Token::from("nor.here"),
                width: 1.0,
            }),
            ..view::Style::default()
        });
        let (_, _, items) = painted(&node, 1.0, 100.0, (0.0, 0.0));
        assert!(items.is_empty(), "{items:#?}");
        // A text's color of a token unknown takes its parent's.
        let node = Node::container(vec![Node::text("a").style(view::Style {
            color: Some(Token::from("nothing.here")),
            ..view::Style::default()
        })])
        .style(view::Style {
            color: Some(Token::from("accent")),
            ..view::Style::default()
        });
        let (_, _, items) = painted(&node, 1.0, 100.0, (0.0, 0.0));
        let [Item::Glyphs(glyphs)] = &items[..] else {
            panic!("{items:#?}")
        };
        assert_eq!(glyphs[0].color, token("accent"));
    }
}
