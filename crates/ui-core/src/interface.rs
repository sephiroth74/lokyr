//! The `[interface]` section of the configuration, the font of the app's
//! own interface, as its tab bar and its panels, and its icons.
//!
//! ```toml
//! [interface]
//! font-family = "Helvetica Neue"   # the system's interface font when absent
//! font-size = 13                   # points, 4 to 200
//! ```
//!
//! The window's [`Font`](crate::font::Font) takes the interface's face, so
//! that the interface's glyphs share the atlas of the terminal's: it
//! measures the view trees' texts and icons for their
//! [`layout`](crate::layout), and draws them.

use lokyr_plugin_sdk::view::FontWeight;
use lokyr_text_core::{
    FaceError, FaceId, FaceInfo, FontBackend, FontConfig, Name, Size, choose_faces,
};
use serde::{Deserialize, Serialize};

/// The `[interface]` section: the font of the app's own interface.
#[derive(Clone, Debug, Default, PartialEq, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields, rename_all = "kebab-case")]
pub struct InterfaceConfig {
    /// The family of the interface's text; `None` for the system's, as its
    /// menus and windows show it.
    pub font_family: Option<Name>,
    /// The size of the interface's text, in points.
    pub font_size: Size,
}

/// The face of the interface's text: its family's regular face, of the
/// optical size of its points, so that a display of twice the pixels draws
/// the same forms twice as large, as a family of optical sizes, as the
/// system's, draws each size of its own otherwise; and what it measures, in
/// points.
#[derive(Clone, Debug, PartialEq)]
pub struct InterfaceFace {
    family: String,
    missing_family: Option<String>,
    /// The family's regular face, of no optical size.
    regular: FaceId,
    face: FaceId,
    size: f32,
    ascent: f32,
    line: f32,
}

impl InterfaceFace {
    /// The face that `config` names, through `backend`: of the system's
    /// interface family when it names none, or one that is not installed.
    pub fn new(backend: &mut dyn FontBackend, config: &InterfaceConfig) -> Result<Self, FaceError> {
        let wanted = config.font_family.as_ref().map(Name::as_str);
        let found = wanted.and_then(|name| Some((name.to_owned(), backend.family(name)?)));
        let missing_family = match (&found, wanted) {
            (None, Some(name)) => Some(name.to_owned()),
            _ => None,
        };
        let (family, faces) = match found {
            Some(found) => found,
            None => {
                let family = backend.interface_family();
                let faces = backend.family(&family).unwrap_or_default();
                (family, faces)
            }
        };
        let regular = choose_faces(&family, &faces, &FontConfig::default())?
            .regular
            .id;
        let size = config.font_size.points();
        Ok(Self::of(backend, family, missing_family, regular, size))
    }

    /// The face `regular` of `family`, at `size` points.
    pub(crate) fn of(
        backend: &mut dyn FontBackend,
        family: String,
        missing_family: Option<String>,
        regular: FaceId,
        size: f32,
    ) -> Self {
        let face = backend.optical(regular, size);
        let metrics = backend.metrics(face, size);
        Self {
            family,
            missing_family,
            regular,
            face,
            size,
            ascent: metrics.ascent,
            line: metrics.ascent + metrics.descent + metrics.leading,
        }
    }

    /// The same family's face at `size` points, of the optical size of
    /// those.
    pub(crate) fn sized(&self, backend: &mut dyn FontBackend, size: f32) -> Self {
        Self::of(
            backend,
            self.family.clone(),
            self.missing_family.clone(),
            self.regular,
            size,
        )
    }

    /// The same family's face nearest to `weight`, upright and of its
    /// normal width where it has one, at the same size; itself of the
    /// regular weight, or of a family whose faces the system does not list.
    pub(crate) fn weighted(&self, backend: &mut dyn FontBackend, weight: FontWeight) -> Self {
        if weight == FontWeight::Regular {
            return self.clone();
        }
        let wanted = weight.css();
        let faces = backend.family(&self.family).unwrap_or_default();
        let nearest = faces
            .iter()
            .filter(|face| !face.italic && !face.oblique)
            .min_by(|a, b| {
                let off = |face: &FaceInfo| ((face.weight - wanted).abs(), face.width.abs());
                off(a)
                    .partial_cmp(&off(b))
                    .unwrap_or(std::cmp::Ordering::Equal)
            });
        match nearest {
            Some(face) => Self::of(
                backend,
                self.family.clone(),
                self.missing_family.clone(),
                face.id,
                self.size,
            ),
            None => self.clone(),
        }
    }

    /// The family's name.
    pub fn family(&self) -> &str {
        &self.family
    }

    /// The family that the configuration names, when it is not installed
    /// and the text takes the system's instead.
    pub fn missing_family(&self) -> Option<&str> {
        self.missing_family.as_deref()
    }

    /// The face, of the optical size of its points.
    pub fn face(&self) -> FaceId {
        self.face
    }

    /// The size of the text, in points.
    pub fn size(&self) -> f32 {
        self.size
    }

    /// The height of the text above its baseline, in points.
    pub fn ascent(&self) -> f32 {
        self.ascent
    }

    /// The height of a line of the text, in points, of which an icon takes a
    /// square.
    pub fn line(&self) -> f32 {
        self.line
    }
}

/// The icons of the host, by their names, which a view tree's icon names:
/// of Symbols Nerd Font, which the terminal's text takes too, the codicons,
/// and the marks of programs, languages and AI agents, as `rust`, `python`,
/// `git` or `claude`,
/// of its devicons and a few of its other sets, each drawn in the text's
/// color.
const ICONS: &[(&str, char)] = &[
    ("add", '\u{ea60}'),
    ("android", '\u{f17b}'),
    ("apple", '\u{f179}'),
    ("arrow-down", '\u{ea9a}'),
    ("arrow-up", '\u{eaa1}'),
    ("bell", '\u{eaa2}'),
    ("bold", '\u{eaa3}'),
    ("book", '\u{eaa4}'),
    ("browser", '\u{eaae}'),
    ("bun", '\u{e76f}'),
    ("c", '\u{e771}'),
    ("case-sensitive", '\u{eab1}'),
    ("check", '\u{eab2}'),
    ("chevron-down", '\u{eab4}'),
    ("chevron-left", '\u{eab5}'),
    ("chevron-right", '\u{eab6}'),
    ("chevron-up", '\u{eab7}'),
    ("circle", '\u{eabc}'),
    ("circle-filled", '\u{ea71}'),
    ("claude", '\u{ec82}'),
    ("clippy", '\u{eac0}'),
    ("clojure", '\u{e768}'),
    ("close", '\u{ea76}'),
    ("cloud-download", '\u{eac2}'),
    ("coffee", '\u{ec15}'),
    ("copilot", '\u{ec1e}'),
    ("copy", '\u{ebcc}'),
    ("cplusplus", '\u{e7a3}'),
    ("cursor", '\u{ec5c}'),
    ("dart", '\u{e798}'),
    ("database", '\u{eace}'),
    ("debug", '\u{ead8}'),
    ("docker", '\u{e7b0}'),
    ("dotnet", '\u{e77f}'),
    ("edit", '\u{ea73}'),
    ("elixir", '\u{e7cd}'),
    ("ellipsis", '\u{ea7c}'),
    ("emacs", '\u{e7cf}'),
    ("erlang", '\u{e7b1}'),
    ("error", '\u{ea87}'),
    ("extensions", '\u{eae6}'),
    ("eye-closed", '\u{eae7}'),
    ("file", '\u{ea7b}'),
    ("filter", '\u{eaf1}'),
    ("flutter", '\u{e7dd}'),
    ("folder", '\u{ea83}'),
    ("freebsd", '\u{f30c}'),
    ("git", '\u{e702}'),
    ("git-branch", '\u{ec6f}'),
    ("github", '\u{ea84}'),
    ("gitlab", '\u{e7eb}'),
    ("go", '\u{e627}'),
    ("google", '\u{e7f0}'),
    ("gradle", '\u{e7f2}'),
    ("haskell", '\u{e777}'),
    ("history", '\u{ea82}'),
    ("homebrew", '\u{e7fd}'),
    ("hubot", '\u{eb08}'),
    ("info", '\u{ea74}'),
    ("java", '\u{e738}'),
    ("javascript", '\u{e781}'),
    ("julia", '\u{e80d}'),
    ("key", '\u{eb11}'),
    ("keyboard", '\u{ea65}'),
    ("kotlin", '\u{e81b}'),
    ("kubernetes", '\u{e81d}'),
    ("layout", '\u{ebeb}'),
    ("layout-panel", '\u{ebf2}'),
    ("lightbulb", '\u{ea61}'),
    ("link", '\u{eb15}'),
    ("linux", '\u{f17c}'),
    ("lock", '\u{ea75}'),
    ("lua", '\u{e826}'),
    ("maven", '\u{e82c}'),
    ("megaphone", '\u{eb1e}'),
    ("mongodb", '\u{e7a4}'),
    ("mysql", '\u{e704}'),
    ("nano", '\u{e838}'),
    ("neovim", '\u{f36f}'),
    ("nodejs", '\u{ed0d}'),
    ("npm", '\u{e71e}'),
    ("ocaml", '\u{e84e}'),
    ("openai", '\u{ec81}'),
    ("perl", '\u{e769}'),
    ("php", '\u{e73d}'),
    ("pin", '\u{eb2b}'),
    ("pinned", '\u{eba0}'),
    ("pnpm", '\u{e865}'),
    ("postgresql", '\u{e76e}'),
    ("pulse", '\u{eb31}'),
    ("python", '\u{e73c}'),
    ("r", '\u{e881}'),
    ("redis", '\u{e76d}'),
    ("regex", '\u{eb38}'),
    ("remote", '\u{eb3a}'),
    ("remove", '\u{eb3b}'),
    ("replace", '\u{eb3d}'),
    ("rocket", '\u{eb44}'),
    ("ruby", '\u{e739}'),
    ("rust", '\u{e7a8}'),
    ("scala", '\u{e737}'),
    ("screen-full", '\u{eb4c}'),
    ("search", '\u{ea6d}'),
    ("server", '\u{eb50}'),
    ("settings", '\u{eb51}'),
    ("sparkle", '\u{ec10}'),
    ("split-horizontal", '\u{eb56}'),
    ("split-vertical", '\u{eb57}'),
    ("sqlite", '\u{e7c4}'),
    ("swift", '\u{e755}'),
    ("symbol-color", '\u{eb5c}'),
    ("symbol-constant", '\u{eb5d}'),
    ("terminal", '\u{ea85}'),
    ("terraform", '\u{e8bd}'),
    ("text-size", '\u{eb69}'),
    ("tmux", '\u{e94c}'),
    ("trash", '\u{ea81}'),
    ("typescript", '\u{e8ca}'),
    ("vim", '\u{e62b}'),
    ("warning", '\u{ea6c}'),
    ("whole-word", '\u{eb7e}'),
    ("window", '\u{eb7f}'),
    ("windows", '\u{f17a}'),
    ("yarn", '\u{e8ec}'),
    ("zap", '\u{ea86}'),
    ("zig", '\u{e8ef}'),
];

/// The icons that the host draws of its own, as macOS 27's search field
/// draws them, of SF Symbols' forms: its magnifying glass, and its clear
/// button's cross knocked out of a disc.
pub const DRAWN: [&str; 2] = ["clear-circle", "magnifying-glass"];

/// The names of the host's icons, the symbols' font's and those that it
/// draws of its own, in their order.
pub fn icons() -> impl Iterator<Item = &'static str> {
    let mut names: Vec<&'static str> = ICONS.iter().map(|(name, _)| *name).chain(DRAWN).collect();
    names.sort_unstable();
    names.into_iter()
}

/// The character of the icon `name`, of the symbols' font, if the host has
/// it.
pub fn icon(name: &str) -> Option<char> {
    ICONS
        .binary_search_by(|(known, _)| known.cmp(&name))
        .ok()
        .map(|index| ICONS[index].1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_icons_are_the_sdk_s_which_plugins_name() {
        assert!(icons().eq(lokyr_plugin_sdk::view::ICONS));
    }

    /// Each icon of the font is one that the binary's symbols' font draws,
    /// not a box of the system's last resort.
    #[cfg(target_os = "macos")]
    #[test]
    fn the_symbols_font_draws_every_icon() {
        use lokyr_font_coretext::CoreText;
        use lokyr_text_core::FontBackend;
        let mut backend = CoreText::new();
        let symbols = backend.symbols().expect("the symbols' font loads");
        let missing: Vec<&str> = ICONS
            .iter()
            .filter(|(_, character)| backend.glyph(symbols, *character).is_none())
            .map(|(name, _)| *name)
            .collect();
        assert!(missing.is_empty(), "no glyph of {missing:?}");
    }

    #[test]
    fn the_icons_are_named_in_order_and_found_by_their_names() {
        assert!(ICONS.windows(2).all(|pair| pair[0].0 < pair[1].0));
        assert_eq!(icon("terminal"), Some('\u{ea85}'));
        assert_eq!(icon("whole-word"), Some('\u{eb7e}'));
        assert_eq!(icon("add"), Some('\u{ea60}'));
        // A steaming cup, as of a Mac kept awake; a closed eye, as of one
        // that sleeps as usual; a pulse, as of one awake while work goes on.
        assert_eq!(icon("coffee"), Some('\u{ec15}'));
        assert_eq!(icon("eye-closed"), Some('\u{eae7}'));
        assert_eq!(icon("pulse"), Some('\u{eb31}'));
        // A sheet of paper, as of a file beside a folder.
        assert_eq!(icon("file"), Some('\u{ea7b}'));
        // The marks of programs, of the devicons.
        assert_eq!(icon("rust"), Some('\u{e7a8}'));
        assert_eq!(icon("python"), Some('\u{e73c}'));
        assert_eq!(icon("neovim"), Some('\u{f36f}'));
        // The systems of hosts, of Font Awesome's brands and a codicon.
        assert_eq!(icon("android"), Some('\u{f17b}'));
        assert_eq!(icon("apple"), Some('\u{f179}'));
        assert_eq!(icon("freebsd"), Some('\u{f30c}'));
        assert_eq!(icon("linux"), Some('\u{f17c}'));
        assert_eq!(icon("server"), Some('\u{eb50}'));
        assert_eq!(icon("windows"), Some('\u{f17a}'));
        assert_eq!(icon("Terminal"), None);
        assert_eq!(icon(""), None);
        assert_eq!(icons().count(), ICONS.len() + DRAWN.len());
        assert!(
            icons().all(|name| icon(name).is_some() != DRAWN.contains(&name)),
            "each of the font or drawn"
        );
    }
}
