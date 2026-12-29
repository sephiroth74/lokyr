//! What the app keeps of each window that it opened: what it draws into,
//! its ids in the workspace, its focus, the input under way, and what its
//! last frame showed.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::time::Instant;

use lokyr_kernel::keymap::Resolver;
use lokyr_kernel::plugins::view::{Key as NodeKey, UiEventKind};
use lokyr_kernel::workspace::{self, Grid, PaneId};
use lokyr_platform_core::{
    Appearance, Backdrop, ContentRect, Fill, KeyCode, KeyEvent, KeyState, LayerPlace, MouseButton,
    PointerArea, PointerShape, Size, Sweep, Titlebar,
};
use lokyr_render_core::{CellBatch, Color, Item, Rect, Surface as _};
use lokyr_ui_core::cursor::Blink;
use lokyr_ui_core::focus::{Focus, Target};
use lokyr_ui_core::layout::Frame;
use lokyr_ui_core::pane::Preedit;
use lokyr_ui_core::panel::Panels;
use lokyr_ui_core::theme::Tokens;
use lokyr_vt_core::terminal::{SelectionShape, SelectionUnit};

use crate::app::chrome::SlotView;

/// What a window's chrome's tokens are of: whether its own appearance is
/// dark, and its terminal's default background and text colors.
/// The look of a window's chrome: of the dark appearance or not, the
/// terminal's background and text, and the window's background's opacity.
pub(crate) type ChromeLook = (bool, Color, Color, f32);
use crate::drawing::Backend;
use crate::mouse::{Mouse, Spot};

/// The events of a native menu's items' choices, by their commands, each
/// its node's key and its press's event.
pub(crate) type Choices = BTreeMap<String, (NodeKey, UiEventKind)>;

/// A menu that the platform shows over a window, whose choice and closing
/// come as the window's events.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum NativeMenu {
    /// The window's own context menu, whose choice runs its command.
    Window,
    /// A menu's panel, by its view's id, and its items' events by their
    /// commands, whose choice its plugin hears and whose closing closes
    /// the panel.
    Panel(u32, Choices),
    /// The menu of the titlebar's buttons that find no room, of their
    /// views' ids by their items' commands, whose choice is its button's
    /// click.
    Overflow(BTreeMap<String, u32>),
    /// A menu's panel that closed while the platform showed it, whose
    /// choice and closing do nothing.
    Closed,
    /// A field's own menu, of its view's id and its node's key, whose
    /// choice cuts, copies, pastes or selects all of it.
    Field(u32, lokyr_kernel::plugins::view::Key),
    /// A pop-up button's menu, of its view's id and its node's key, whose
    /// items' highlights and choice its plugin hears.
    PopUp(u32, lokyr_kernel::plugins::view::Key),
    /// The menu of files dropped on a pane of a tailnet host's shell, whose
    /// choice pastes their paths or sends them there.
    Drop(crate::app::taildrop::DropChoice),
    /// The menu of the line suggested at the prompt, `line`, by the plugin
    /// of the namespace `plugin`, which its choice takes, forgets or turns
    /// off.
    Suggestion { line: String, plugin: String },
}

/// A drag of the edge of a window's tab bar's column: the bar's plugin,
/// whether the column is on the left, and where the drag started, in
/// points across the window, of the column's width then.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ColumnDrag {
    pub(crate) plugin: String,
    pub(crate) left: bool,
    pub(crate) from: f64,
    pub(crate) width: f32,
}

/// What a frame's cursor is of: its pane, its grid's corner, in pixels,
/// its cells' width and height, and its view's offset above the screen.
pub(crate) type CursorSteady = (PaneId, (i32, i32), (u32, u32), usize);

/// A divider's drag under way: its tab and its split's path, whether it
/// moves across, where the pointer started along it, in points, the
/// split's first part's share then, and the split's room along it, in
/// points, which the share is of.
#[derive(Clone, Debug)]
pub(crate) struct DividerDrag {
    pub(crate) tab: lokyr_kernel::workspace::TabId,
    pub(crate) path: Vec<lokyr_kernel::workspace::Side>,
    pub(crate) across: bool,
    pub(crate) from: f64,
    pub(crate) share: f64,
    pub(crate) room: f64,
}

/// What a drag of a floating pane does: moves it, of its header, or
/// resizes it from one of its edges or corners.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum FloatingGrab {
    Move,
    Resize(lokyr_platform_core::FrameEdge),
}

/// A floating pane's drag under way: the pane, what the drag does, where
/// the pointer pressed, in points, the pane's frame then, and the tab's
/// room, in points, which the frame's shares are of.
#[derive(Clone, Copy, Debug)]
pub(crate) struct FloatingDrag {
    pub(crate) pane: PaneId,
    pub(crate) grab: FloatingGrab,
    pub(crate) from: lokyr_platform_core::Point,
    pub(crate) frame: lokyr_kernel::workspace::FloatingFrame,
    pub(crate) room: (f64, f64),
}

/// A layer of a window, over its grid, which the window server blinks.
#[derive(Debug)]
pub(crate) struct WindowLayer<B: Backend> {
    /// What the app draws into, where the platform has the layer.
    pub(crate) surface: Option<B::Surface>,
    /// Where the app placed it last, and how it blinks: `None` while it is
    /// hidden.
    pub(crate) place: Option<LayerPlace>,
    /// The cells that it shows, the part of it that shows them where it
    /// shows a part alone, at what scale, and of which of the drawing's
    /// fonts, which a frame draws again only as they change.
    pub(crate) drawn: Option<(CellBatch, Option<Rect>, f64, u64)>,
    /// Whether its surface takes colors past white, of extended dynamic
    /// range.
    pub(crate) extended: bool,
}

impl<B: Backend> WindowLayer<B> {
    pub(crate) fn new(surface: Option<B::Surface>) -> Self {
        Self {
            surface,
            place: None,
            drawn: None,
            extended: false,
        }
    }

    /// Has its surface take colors past white, or not, as `extended` says,
    /// drawing its cells again as it changes.
    pub(crate) fn extend(&mut self, extended: bool) {
        if self.extended == extended {
            return;
        }
        if let Some(surface) = &self.surface {
            surface.set_extended(extended);
        }
        self.extended = extended;
        self.drawn = None;
    }

    /// Lets the layer's drawables go, all of them, as a frame of a pixel
    /// takes the place of the one that it shows; the next cells that it
    /// shows draw again.
    pub(crate) fn release(&mut self) {
        let Some(surface) = &self.surface else {
            return;
        };
        surface.release();
        if let Err(error) = surface.clear(Color::default().with_alpha(0.0)) {
            eprintln!("lokyr: {error}");
        }
        self.drawn = None;
    }
}

/// A window that the app opened.
#[derive(Debug)]
pub(crate) struct Window<B: Backend> {
    /// What it draws into, once the app draws and the platform has a layer.
    pub(crate) surface: Option<B::Surface>,
    /// The layers of its text that blinks, over the grid, and of its
    /// cursor's cells, over everything.
    pub(crate) text_layer: WindowLayer<B>,
    pub(crate) cursor_layer: WindowLayer<B>,
    /// The workspace's window that it shows.
    pub(crate) window: workspace::WindowId,
    /// Where its active tab's panes lie, as its last frame laid them out:
    /// the zoomed one alone while one is.
    pub(crate) views: Vec<PaneView>,
    /// The rooms of the active tab's floating panes, as the last frame
    /// laid them out, from the back to the front.
    pub(crate) floating_rooms: Vec<(PaneId, lokyr_ui_core::floating::Room)>,
    /// Its panes' animations.
    pub(crate) pane_motions: crate::app::pane_motion::Motions,
    /// The text that the input method composes, shown at the cursor.
    pub(crate) preedit: Option<Preedit>,
    /// Whether it has the keyboard's focus.
    pub(crate) focused: bool,
    /// The clock of its cursor's blinking.
    pub(crate) blink: Blink,
    /// Whether its cursor blinked at its last frame.
    pub(crate) blinking: bool,
    /// Whether its cursor showed a lock at its last frame, as its pane with
    /// the keyboard hid what is typed.
    pub(crate) cursor_locked: bool,
    /// Until when it flashes for its bell.
    pub(crate) flash_until: Option<Instant>,
    /// Whether its panes changed since its accessibility tree went last,
    /// and the keyboard's pane of that tree.
    pub(crate) access_changed: bool,
    pub(crate) access_focus: Option<PaneId>,
    /// Where its panes' cursors showed in the tree that it gave last, in
    /// their panes' order.
    pub(crate) access_cursors: Vec<crate::app::TreeCursor>,
    /// Whether its slots' views or panels changed since the tree that it
    /// gave last, of a new tree, a node's state or the focus.
    pub(crate) views_changed: bool,
    /// When its last bell acted.
    pub(crate) rang_at: Option<Instant>,
    /// When its program's last notification showed.
    pub(crate) notified_at: Option<Instant>,
    /// Whether its title shows that its bell rang while it had no focus.
    pub(crate) bell_marked: bool,
    /// Whether it floats above the other applications' windows, as the
    /// user chose.
    pub(crate) floating: bool,
    /// Whether the app hid it, as the windows of a session that is not
    /// active hide.
    pub(crate) session_hidden: bool,
    /// Whether it shows opaque, of a config that makes it translucent, as
    /// View › Use Transparency left it, until the config's opacity or blur
    /// changes.
    pub(crate) opaque: bool,
    /// The backdrop that the platform has for it, while it is translucent.
    pub(crate) backdrop: Option<Backdrop>,
    /// The mouse over it.
    pub(crate) mouse: Mouse,
    /// What another application drags over it, while it does.
    pub(crate) dragged: Option<crate::app::drops::Dragging>,
    /// Whether the platform tells the pointer's moves without a button, as
    /// a program asked for them.
    pub(crate) mouse_moves: bool,
    /// How the pointer looks over it, as the platform has it.
    pub(crate) pointer: PointerShape,
    /// The shape that the platform holds the pointer at, as a drag of a
    /// slot's view's node started of, while it is under way.
    pub(crate) pointer_held: Option<PointerShape>,
    /// The sequence of keys under way, as the keymap resolves it.
    pub(crate) resolver: Resolver,
    /// The keys of the sequence under way, which go to the program if the
    /// next key does not go on with it.
    pub(crate) held_back: Vec<KeyEvent>,
    /// The keys whose presses the keymap took, whose releases go nowhere,
    /// each once.
    pub(crate) taken: Vec<KeyCode>,
    /// The pane that took the press of each key that is down, of those
    /// that went to a pane: its repeats go there, and nowhere else. A
    /// key's goes as the key goes down again, or up.
    pub(crate) key_panes: Vec<(KeyCode, PaneId)>,
    /// The selection that the mouse makes, or made last, which Shift's click
    /// extends.
    pub(crate) selecting: Option<Selecting>,
    /// The pane, and its selections before, of the left button's press that
    /// ran the command of `quadruple-click`, while the button is down: its
    /// release copies what the command selected.
    pub(crate) smart_held: Option<(PaneId, u64)>,
    /// The drag of the tab bar's column's edge under way, if one is.
    pub(crate) column_drag: Option<ColumnDrag>,
    /// The dividers of its active tab's panes, as its last frame laid them
    /// out, and the drag of one under way, if one is.
    pub(crate) dividers: Vec<crate::app::frame::Divider>,
    /// The cards' rooms of its active tab's panes, as its last frame laid
    /// them out, in the layout's order; none while the tab shows them
    /// plain, of one pane or a zoomed one.
    pub(crate) cards: Vec<(lokyr_kernel::workspace::PaneId, lokyr_render_core::Rect)>,
    /// The rooms of its active tab's panes of the splits, as its layout
    /// has them, in the layout's order: each its grid's room and its
    /// header's over it, within its padding.
    pub(crate) split_rooms: Vec<(lokyr_kernel::workspace::PaneId, lokyr_render_core::Rect)>,
    /// Where its active tab's panes of the splits show, as its last frame
    /// laid them out, in the layout's order: each its room with its
    /// padding around it and its scroll bar's room, its own, or the one
    /// that it takes on its way to it while it slides.
    pub(crate) tiles: Vec<(lokyr_kernel::workspace::PaneId, lokyr_render_core::Rect)>,
    pub(crate) divider_drag: Option<DividerDrag>,
    /// The floating pane that the pointer moves or resizes, while it does.
    pub(crate) floating_drag: Option<FloatingDrag>,
    /// The floating pane whose close button the pointer is over, if one.
    pub(crate) floating_close_hover: Option<PaneId>,
    /// The note of the annotation that the pointer rests over, which shows
    /// in a tooltip once it rested a while.
    pub(crate) note_tip: Option<crate::app::annotations::NoteTip>,
    /// The floating pane whose close button the pointer's button is held
    /// on, from its press there until its release.
    pub(crate) floating_close_press: Option<PaneId>,
    /// Its panes' scroll bars, as its last frame laid them out; what it
    /// keeps of each between its frames; the bar under the pointer, if
    /// one; the drag of a knob under way, if one is; the press held over a
    /// track, which pages toward the pointer, if one is; and when the next
    /// bar's fade starts, if one waits.
    pub(crate) bars: Vec<crate::app::scrollbars::Bar>,
    pub(crate) bars_kept: std::collections::BTreeMap<PaneId, crate::app::scrollbars::Kept>,
    pub(crate) bar_hover: Option<PaneId>,
    pub(crate) bar_drag: Option<crate::app::scrollbars::BarDrag>,
    pub(crate) bar_paging: Option<crate::app::scrollbars::BarPaging>,
    pub(crate) bar_due: Option<Instant>,
    /// The cursor's pane, its grid's corner, its cells' size and its view's
    /// offset at the last frame, of which a move of the cursor's own slides.
    pub(crate) cursor_steady: Option<CursorSteady>,
    /// The trail that its cursor left last.
    pub(crate) trail: crate::app::trail::Shown,
    /// The line suggested at its prompt, as the last frame drew it, the
    /// typed one at which the user hid it, and what the user typed that the
    /// prompt does not show yet.
    pub(crate) suggestion: Option<crate::app::suggestions::Shown>,
    pub(crate) hidden_suggestion: Option<crate::app::suggestions::Hidden>,
    pub(crate) ahead: Option<crate::app::suggestions::Ahead>,
    /// The title of the man page that it shows, as `man ls`, when it shows
    /// one: it takes the man page's colors, and keeps the page once `man`
    /// has ended.
    pub(crate) page: Option<String>,
    /// The last part of the directory of the program in its foreground, as
    /// `lokyr`, or its place on another machine, as `box: src`, and that
    /// program's name, as `zsh`, which its title shows.
    pub(crate) place: (String, String),
    /// Whether that place is on another machine, as a shell over `ssh`
    /// told it, whose title names no program after it.
    pub(crate) remote: bool,
    /// That directory, whole, as the title last looked, which stays once
    /// the program ended.
    pub(crate) directory: Option<PathBuf>,
    /// Whether the user resizes it, dragging its edge; when it drew last;
    /// the pane with the keyboard that it drew last and the size of that
    /// pane's grid, its columns and rows; and until when the label of the
    /// grid's size shows, after that pane's grid changed.
    pub(crate) live_resize: bool,
    pub(crate) drawn_at: Option<Instant>,
    pub(crate) grid_drawn: Option<(PaneId, (u16, u16))>,
    pub(crate) size_label: Option<Instant>,
    pub(crate) pointer_areas: Vec<PointerArea>,
    /// The title that the platform shows, once the app gave one.
    pub(crate) title_shown: Option<String>,
    /// When its last frame of output came, since its title last looked, for
    /// the titles' timer to look again after it, `TITLE_LOOK` after it and,
    /// of a shell that marks no command, twice more; and the looks after it
    /// that came.
    pub(crate) output_at: Option<Instant>,
    pub(crate) output_looks: usize,
    /// The title that the user gave it, which takes the place of its
    /// program's and of its own.
    pub(crate) user_title: Option<String>,
    /// The appearance of its own that the platform has for it, once the
    /// app gave one: `None` for the app's.
    pub(crate) own_appearance: Option<Option<Appearance>>,
    /// The tokens that its chrome takes, of its own appearance and of its
    /// terminal's default colors, which a change of either makes anew.
    pub(crate) chrome_tokens: Option<(ChromeLook, Tokens)>,
    /// Whether it is hidden or covered, which draws nothing.
    pub(crate) occluded: bool,
    /// What its surface shows, as its last frame drew it: its size in
    /// pixels and its scale, the drawing's fonts, the background and the
    /// items, which a frame of the same presents again for nothing.
    pub(crate) shown: Option<Shown>,
    /// The views of its slots, each a surface of its own, in the order that
    /// they draw.
    pub(crate) chrome: Vec<SlotView>,
    /// Its titlebar, as the app gave it: one of a tab bar while a tab
    /// bar's view shows.
    pub(crate) titlebar: Titlebar,
    /// The room of its titlebar for the small buttons that show, in points,
    /// as the platform was given it; none before the first.
    pub(crate) title_buttons_room: Option<f64>,
    /// The keys that bring it forward, as its titlebar shows them at its
    /// right, if it does.
    pub(crate) accessory: Option<String>,
    /// The top of the room that its panes share, in pixels, below its
    /// titlebar and its tab bar, as its last layout placed it.
    pub(crate) panes_top: u32,
    /// Where its panes lie, within the padding, as its last frame laid
    /// them out, in pixels from the content's corner, which a hidden tab's
    /// panes take too.
    pub(crate) panes_room: Option<lokyr_render_core::Rect>,
    /// The sizes, the columns and the rows, that tmux gives the panes of
    /// its window that its active tab shows, as its last layout found
    /// them, which their grids take.
    pub(crate) tmux_sizes: BTreeMap<PaneId, (u16, u16)>,
    /// The size, its columns and its rows, that the room of its active tab
    /// gives that tab's window of tmux's, as its last layout found it, for
    /// its frame to tell tmux.
    pub(crate) tmux_room: Option<(workspace::TmuxTab, (u16, u16))>,
    /// The size, in points, that the window had as it held its active
    /// tab's window of tmux's, from its opening for it until its size
    /// changes otherwise: while it keeps it, it grows or shrinks to hold
    /// tmux's window past its chrome, rather than tell tmux its room.
    pub(crate) tmux_fit: Option<Size>,
    /// The pixels, across and down, that its last layout found it short of
    /// tmux's window while it holds it, or beyond it of negative ones, for
    /// its frame to grow or shrink it.
    pub(crate) tmux_grow: Option<(i64, i64)>,
    /// The indeterminate progresses of its slots' views that the platform
    /// moves, and the moment from which their sweeps run.
    pub(crate) sweeps: (Vec<Sweep>, Instant),
    /// The fills of its slots' views' progresses that the platform draws,
    /// as the app gave them last.
    pub(crate) fills: Vec<Fill>,
    /// The keyboard's focus, on its pane or on a node of a slot's view, by
    /// the view's id.
    pub(crate) focus: Focus<u32>,
    /// The pane that had its keyboard, as the app looked last.
    pub(crate) keyboard: Option<PaneId>,
    /// Its active tab's split pane, under the floating panes, whose title,
    /// folder and program it takes, as the app looked last.
    pub(crate) split: Option<PaneId>,
    /// The id that its next slot's view takes.
    pub(crate) next_view: u32,
    /// The slot's view that the pointer's button went down over, which
    /// takes its moves and its release until it goes up, and the one that
    /// the pointer is over.
    pub(crate) captured: Option<u32>,
    pub(crate) over: Option<u32>,
    /// The button whose press made `captured` hold the pointer, whose
    /// release alone lets it go.
    pub(crate) captured_by: Option<MouseButton>,
    /// The parts of its content where the pointer's moves come, its slots'
    /// views, and of its titlebar that are the tab bar's own, in points, as
    /// the app gave them last.
    pub(crate) move_areas: Vec<ContentRect>,
    pub(crate) titlebar_areas: Vec<ContentRect>,
    /// Whether a render took away a field's composition, or set its text,
    /// which the platform's input method is to forget.
    pub(crate) composition_dropped: bool,
    /// Its plugins' panels that it draws, by their views' ids, from the
    /// lowest, where each goes and what closes it.
    pub(crate) panels: Panels<u32>,
    /// The menus that the platform shows, in the order that the app asked
    /// for them, each of which its closing takes away, its first the one
    /// that is open, its last the one that the platform holds.
    pub(crate) native: std::collections::VecDeque<NativeMenu>,
    /// The menus' panels that wait to show as the platform's, in their
    /// order.
    pub(crate) native_due: Vec<u32>,
    /// The node of the item that the open menu's panel's highlights, as
    /// the platform tells it, which its plugin hears hovered.
    pub(crate) native_hovered: Option<NodeKey>,
    /// The item that the open pop-up button's menu highlights, as the
    /// platform tells it, which its plugin hears.
    pub(crate) native_item: Option<usize>,
    /// The window's room below its titlebar and its tab bar, in pixels, as
    /// its last layout placed it, whose corners panels anchor in.
    pub(crate) overlay: Frame,
    /// The status bar's region across the window, in pixels, as its last
    /// layout placed it, while a plugin's view fills it, whose band the
    /// frame draws under the views.
    pub(crate) status_bar: Option<Frame>,
}

/// Where a pane of a window lies, as a frame laid it out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct PaneView {
    /// The pane.
    pub(crate) pane: PaneId,
    /// Its room, in pixels from the window's content's top left corner,
    /// which its grid fills from its top left corner, of whole cells.
    pub(crate) rect: Rect,
    /// Its grid, of the cells that its room holds.
    pub(crate) grid: Grid,
}

/// What a window's surface shows.
#[derive(Debug, PartialEq)]
pub(crate) struct Shown {
    pub(crate) pixels: (u32, u32),
    pub(crate) scale: f64,
    pub(crate) fonts: u64,
    pub(crate) background: Color,
    pub(crate) items: Vec<Item>,
    /// The atlas's frame that its drawings are of, by its number.
    pub(crate) frame: u64,
    /// Where its floating panes' drawings are in `items`, which a pane
    /// that goes shows still.
    pub(crate) floating: Vec<crate::app::pane_motion::Run>,
    /// How many of `items`, from the first, are the splits': their panes'
    /// drawings, their cards' and their views', which a pane of the splits
    /// that goes shows still.
    pub(crate) splits: usize,
    /// Where the views of the splits' panes are in `items`, of those that
    /// it draws after the splits' other drawings.
    pub(crate) views: std::ops::Range<usize>,
}

/// A selection that the mouse's left button makes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Selecting {
    /// Where the press started it.
    pub(crate) anchor: Spot,
    /// Where the pointer is, or was as the button went up.
    pub(crate) last: Spot,
    pub(crate) shape: SelectionShape,
    pub(crate) unit: SelectionUnit,
    /// Whether the button is down.
    pub(crate) held: bool,
    /// How many rows past the grid's top, negative, or bottom, positive,
    /// the pointer is, which scrolls the view.
    pub(crate) beyond: i64,
    /// Whether a plain click started it, of no modifier, which, as the
    /// button goes up where it went down, moves the shell's cursor at its
    /// prompt.
    pub(crate) plain: bool,
}

impl Selecting {
    /// Whether it may select something: a word's or a line's, or cells
    /// that the pointer moved over from its anchor; not a click's. A test
    /// that needs no terminal, which the terminal's own selection settles.
    pub(crate) fn selects(&self) -> bool {
        self.unit != SelectionUnit::Cell
            || (self.anchor.row, self.anchor.boundary) != (self.last.row, self.last.boundary)
    }
}

/// The surfaces of a window that the platform gives, where it has them:
/// its own, and those of its layers.
pub(crate) struct Surfaces<B: Backend> {
    /// The window's, of its frames.
    pub(crate) window: Option<B::Surface>,
    /// The layer's of its text that blinks.
    pub(crate) text: Option<B::Surface>,
    /// The layer's of its cursor's cells.
    pub(crate) cursor: Option<B::Surface>,
}

impl<B: Backend> Window<B> {
    pub(crate) fn new(
        surfaces: Surfaces<B>,
        window: workspace::WindowId,
        focused: bool,
        now: Instant,
    ) -> Self {
        Self {
            surface: surfaces.window,
            text_layer: WindowLayer::new(surfaces.text),
            cursor_layer: WindowLayer::new(surfaces.cursor),
            window,
            views: Vec::new(),
            floating_rooms: Vec::new(),
            pane_motions: crate::app::pane_motion::Motions::default(),
            preedit: None,
            focused,
            blink: Blink::new(now),
            blinking: false,
            cursor_locked: false,
            flash_until: None,
            access_changed: false,
            access_focus: None,
            access_cursors: Vec::new(),
            views_changed: false,
            rang_at: None,
            notified_at: None,
            bell_marked: false,
            floating: false,
            session_hidden: false,
            opaque: false,
            backdrop: None,
            mouse: Mouse::default(),
            dragged: None,
            mouse_moves: false,
            pointer: PointerShape::Arrow,
            pointer_held: None,
            resolver: Resolver::new(),
            held_back: Vec::new(),
            taken: Vec::new(),
            key_panes: Vec::new(),
            selecting: None,
            smart_held: None,
            column_drag: None,
            dividers: Vec::new(),
            cards: Vec::new(),
            split_rooms: Vec::new(),
            tiles: Vec::new(),
            divider_drag: None,
            floating_drag: None,
            floating_close_hover: None,
            note_tip: None,
            floating_close_press: None,
            bars: Vec::new(),
            bars_kept: std::collections::BTreeMap::new(),
            bar_hover: None,
            bar_drag: None,
            bar_paging: None,
            bar_due: None,
            cursor_steady: None,
            trail: None,
            suggestion: None,
            hidden_suggestion: None,
            ahead: None,
            page: None,
            place: (String::new(), String::new()),
            remote: false,
            directory: None,
            live_resize: false,
            drawn_at: None,
            grid_drawn: None,
            size_label: None,
            pointer_areas: Vec::new(),
            title_shown: None,
            output_at: None,
            output_looks: 0,
            user_title: None,
            own_appearance: None,
            chrome_tokens: None,
            occluded: false,
            shown: None,
            chrome: Vec::new(),
            titlebar: Titlebar::default(),
            title_buttons_room: None,
            accessory: None,
            panes_top: 0,
            panes_room: None,
            tmux_sizes: BTreeMap::new(),
            tmux_room: None,
            tmux_fit: None,
            tmux_grow: None,
            sweeps: (Vec::new(), now),
            fills: Vec::new(),
            focus: Focus::new(),
            keyboard: None,
            split: None,
            next_view: 0,
            captured: None,
            captured_by: None,
            over: None,
            move_areas: Vec::new(),
            titlebar_areas: Vec::new(),
            composition_dropped: false,
            panels: Panels::new(),
            native: std::collections::VecDeque::new(),
            native_due: Vec::new(),
            native_hovered: None,
            native_item: None,
            overlay: Frame::default(),
            status_bar: None,
        }
    }

    /// Whether a press of the mouse goes on in it, until its release: a
    /// selection, a drag of a view's node, as a tab's, of the tab bar's
    /// column, a divider, a floating pane or a scroll bar, a track's
    /// paging, a floating pane's close button held, or the buttons that a
    /// pane's program holds.
    pub(crate) fn pressing(&self) -> bool {
        self.selecting.is_some_and(|selecting| selecting.held)
            || self.smart_held.is_some()
            || self.mouse.holder().is_some()
            || self.pressing_beside()
    }

    /// Whether a press of the mouse goes on in it that is none of a pane's
    /// rows: a view's node, the tab bar's column, a divider, a floating
    /// pane's box or a scroll bar has it.
    pub(crate) fn pressing_beside(&self) -> bool {
        self.captured.is_some()
            || self.column_drag.is_some()
            || self.divider_drag.is_some()
            || self.floating_drag.is_some()
            || self.floating_close_press.is_some()
            || self.bar_drag.is_some()
            || self.bar_paging.is_some()
    }

    /// Whether its pane has the keyboard's focus, rather than a node of a
    /// slot's view.
    pub(crate) fn pane_has_focus(&self) -> bool {
        self.focus.target() == Target::Pane
    }

    /// Takes the press of the key at `code` for the keymap, so that its
    /// release goes nowhere.
    pub(crate) fn take(&mut self, code: KeyCode) {
        if !self.taken.contains(&code) {
            self.taken.push(code);
        }
    }

    /// Whether `pane` takes `key`, which would go to it, to its program
    /// or to what scrolls it: a key that goes down is its, and so is one
    /// that the system repeats while it is held, of a press that went to
    /// it. A repeat of a press that went elsewhere, to a view, a command, a
    /// menu or another pane, is not: a key held goes on where it went
    /// down. A release goes as it did.
    pub(crate) fn pane_takes(&mut self, key: &KeyEvent, pane: PaneId) -> bool {
        match key.state {
            KeyState::Pressed => {
                self.key_panes.push((key.code, pane));
                true
            }
            KeyState::Repeated => self.key_panes.contains(&(key.code, pane)),
            KeyState::Released => true,
        }
    }

    /// Ends the sequence under way, and gives back its keys, for the
    /// program, whose releases go to it too, as the keymap no longer takes
    /// their presses.
    pub(crate) fn end_sequence(&mut self) -> Vec<KeyEvent> {
        self.resolver = Resolver::new();
        let keys = std::mem::take(&mut self.held_back);
        for key in &keys {
            self.taken.retain(|&code| code != key.code);
        }
        keys
    }
}
