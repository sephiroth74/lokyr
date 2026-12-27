//! A theme of the user's folder renamed, as the Themes page's Rename…
//! asks: its new name asked, its file renamed, of either format, and the
//! name in it, then what names it, the folder's themes that extend it and
//! the config's `[theme]`, so that a theme in use stays in use; the steps
//! taken before one that fails taken back, the folder as it was.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::Instant;

use lokyr_kernel::config;
use lokyr_kernel::l10n::Arg;
use lokyr_kernel::themes;
use lokyr_platform_core::{Alert, AlertStyle, Platform, WindowId};
use lokyr_ui_core::theme as ui_theme;

use super::App;
use super::installs::shown_path;
use super::theme_catalog::{Places, is_builtin};
use crate::drawing::Backend;

/// A theme of the folder whose new name the user is asked: its file and
/// the name that the file gives it, the plugin and its question that the
/// new name answers, and the window that the question shows on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct RenameTheme {
    name: String,
    file: ThemeFile,
    folder: PathBuf,
    pub(super) answer: (String, u64),
    pub(super) window: Option<WindowId>,
}

/// A theme's file of the folder: its path, its name without its extension,
/// which its themes' names start with, and the names of the themes that it
/// holds, two of an `.itermcolors` one of both appearances.
#[derive(Clone, Debug, PartialEq, Eq)]
struct ThemeFile {
    path: PathBuf,
    stem: String,
    names: Vec<String>,
}

/// The question's button that renames the theme, the first.
const RENAME: usize = 0;

impl ThemeFile {
    /// The file of `folder` that the theme `name` resolves of: of Lokyr's
    /// format, or else an `.itermcolors` one; none of a theme that the
    /// folder has no file of.
    fn of(folder: &Path, name: &str) -> Option<Self> {
        if !themes::is_name(name) {
            return None;
        }
        let native = folder.join(format!("{name}.toml"));
        if fs::symlink_metadata(&native).is_ok() {
            return Some(Self {
                path: native,
                stem: name.to_owned(),
                names: vec![name.to_owned()],
            });
        }
        let (path, names) = themes::itermcolors_file(folder, name)?;
        let stem = path.file_stem()?.to_str()?.to_owned();
        Some(Self { path, stem, names })
    }

    /// Whether it is of Lokyr's format.
    fn is_native(&self) -> bool {
        self.path
            .extension()
            .is_some_and(|extension| extension == "toml")
    }

    /// Its path as its name, without its extension, is `stem`.
    fn renamed(&self, stem: &str) -> PathBuf {
        let extension = if self.is_native() {
            "toml"
        } else {
            "itermcolors"
        };
        self.path.with_file_name(format!("{stem}.{extension}"))
    }

    /// The name that a theme of it, `name`, has as the file's is `stem`: of
    /// the same appearance after it, as `(Light)`, where the file holds two.
    fn name_of(&self, name: &str, stem: &str) -> String {
        format!("{stem}{}", name.get(self.stem.len()..).unwrap_or_default())
    }

    /// The new name of `named`, a theme's name as a file or the config
    /// writes it, once its file is `stem`: none of a name that resolves of
    /// another file, or of none.
    fn followed(&self, folder: &Path, named: &str, stem: &str) -> Option<String> {
        let found = Self::of(folder, named)?;
        same_entry(&found.path, &self.path).then(|| found.name_of(named, stem))
    }

    /// Why `stem` cannot be its name: a name that a theme has already, of
    /// another file of `folder`, or of those that the app holds or builds
    /// in, as the file's or as a theme's of it; none of a name that is
    /// free, or of its own in another case.
    fn taken(&self, places: &Places, folder: &Path, stem: &str) -> Option<String> {
        let builtins = [ui_theme::light_spec(), ui_theme::dark_spec()];
        // The app's own alone, as the folder's are looked at of their files.
        let own = Places {
            folder: None,
            held: places.held.clone(),
        };
        // Its own file at another name is that name to the disk, of another
        // case or of an accent written otherwise, but where it has two.
        let other_file = |path: &Path| {
            fs::symlink_metadata(path).is_ok_and(|found| {
                !same_entry(path, &self.path)
                    || has_names(&found) && stem.to_lowercase() != self.stem.to_lowercase()
            })
        };
        let mut names = vec![stem.to_owned()];
        names.extend(self.names.iter().map(|name| self.name_of(name, stem)));
        names.into_iter().find(|name| {
            themes::EXTENSIONS
                .iter()
                .any(|extension| other_file(&folder.join(format!("{name}.{extension}"))))
                || themes::itermcolors_file(folder, name).is_some_and(|(path, _)| other_file(&path))
                || own.resolve(name, &builtins).is_ok()
                || is_builtin(name)
        })
    }
}

impl<B: Backend> App<B> {
    /// Asks the new name of the theme `name` of the themes' folder, of a
    /// field that holds the one that it has, as `answer`'s plugin asks, its
    /// new name the answer once renamed; or tells why it cannot be, none
    /// answering it: no folder of themes, or no file that holds it.
    pub(super) fn ask_rename_theme(
        &mut self,
        platform: &mut dyn Platform,
        answer: (String, u64),
        name: String,
    ) {
        let Some(folder) = self.theme_places().folder.clone() else {
            self.unanswered(Some(answer));
            let why = self.texts.text("theme-install-no-folder");
            return self.tell_theme_failed(platform, "rename-theme-failed", why);
        };
        let Some(file) = ThemeFile::of(&folder, &name) else {
            self.unanswered(Some(answer));
            let why = self.texts.text_with(
                "rename-theme-no-file",
                &[
                    ("name", Arg::Text(&name)),
                    ("folder", Arg::Text(&shown_path(&folder))),
                ],
            );
            return self.tell_theme_failed(platform, "rename-theme-failed", why);
        };
        let text = file.stem.clone();
        let ask = RenameTheme {
            name,
            file,
            folder,
            answer,
            window: None,
        };
        self.show_rename_ask(platform, ask, &text, None);
    }

    /// Asks the new name of the theme of `ask`, of a field that holds
    /// `text`, telling first `why` the last name given cannot be one.
    fn show_rename_ask(
        &mut self,
        platform: &mut dyn Platform,
        mut ask: RenameTheme,
        text: &str,
        why: Option<String>,
    ) {
        let folder = shown_path(&ask.folder);
        let other = ask.file.names.iter().find(|name| **name != ask.name);
        let mut detail = match other {
            Some(other) => self.texts.text_with(
                "rename-theme-detail-both",
                &[("other", Arg::Text(other)), ("folder", Arg::Text(&folder))],
            ),
            None => self
                .texts
                .text_with("rename-theme-detail", &[("folder", Arg::Text(&folder))]),
        };
        if let Some(why) = why {
            detail = format!("{why}\n\n{detail}");
        }
        let alert = Alert {
            style: AlertStyle::Informational,
            message: self
                .texts
                .text_with("rename-theme-message", &[("name", Arg::Text(&ask.name))]),
            detail,
            buttons: vec![
                self.texts.text("rename-theme-rename"),
                self.texts.text("rename-theme-cancel"),
            ],
            suppression: None,
            input: Some(text.to_owned()),
        };
        let window = self.acting.or_else(|| platform.focused_window());
        ask.window = window;
        let id = self.show_alert(platform, window, &alert);
        self.rename_asks.insert(id, ask);
    }

    /// The answer to the question of `ask`: its `button`, from the first,
    /// and the name given, `text`. A name that cannot name a theme, or that
    /// a theme has already, asks again, saying why; the one that it has
    /// changes nothing; else the theme is renamed, the themes read anew and
    /// its new name told to the plugin that asked, a failure in an alert.
    pub(super) fn rename_theme_answered(
        &mut self,
        platform: &mut dyn Platform,
        ask: RenameTheme,
        button: usize,
        text: Option<&str>,
    ) {
        let stem = text.unwrap_or_default().trim().to_owned();
        if button != RENAME || stem == ask.file.stem {
            return self.unanswered(Some(ask.answer));
        }
        let why = if themes::is_name(&stem) {
            ask.file
                .taken(&self.theme_places(), &ask.folder, &stem)
                .map(|name| ("new-theme-taken", name))
        } else {
            Some(("new-theme-not-a-name", stem.clone()))
        };
        if let Some((why, name)) = why {
            let why = self.texts.text_with(why, &[("name", Arg::Text(&name))]);
            return self.show_rename_ask(platform, ask, &stem, Some(why));
        }
        let config_file = self.config_file.as_ref().map(|file| file.path.clone());
        let named = [
            ("light", self.config.theme.light.as_str()),
            ("dark", self.config.theme.dark.as_str()),
        ];
        // As the files are still: a name of another case is of its file too.
        let named: Vec<(&str, String)> = named
            .into_iter()
            .filter_map(|(key, name)| Some((key, ask.file.followed(&ask.folder, name, &stem)?)))
            .collect();
        let previewed = self
            .theme_preview
            .as_ref()
            .and_then(|name| ask.file.followed(&ask.folder, name, &stem));
        let mut done = Steps::default();
        if let Err(why) = done.rename(&ask, &stem, (config_file.as_deref(), &named)) {
            done.take_back();
            self.unanswered(Some(ask.answer));
            return self.tell_theme_failed(platform, "rename-theme-failed", why);
        }
        if previewed.is_some() {
            self.theme_preview = previewed;
        }
        // The config of the new names, then the themes of their new files,
        // which the watches follow.
        if !named.is_empty() {
            self.reload(platform);
        }
        self.load_themes(platform);
        self.theme_catalog.borrow_mut().renew(
            self.theme_places(),
            self.waker.as_ref(),
            Instant::now(),
        );
        let new = ask.file.name_of(&ask.name, &stem);
        let (plugin, id) = ask.answer;
        self.plugins.answer(&plugin, id, Some(new));
    }
}

/// What a rename did so far, for a step that fails to take back.
#[derive(Debug, Default)]
struct Steps(Vec<Step>);

/// A step of a rename.
#[derive(Debug)]
enum Step {
    /// The theme's file renamed, from its old path to its new one.
    Moved(PathBuf, PathBuf),
    /// A file written, of the text that it had.
    Written(PathBuf, String),
}

impl Steps {
    /// Renames the file of `ask` to `stem`, and the name in it, the folder's
    /// themes that extend a theme of it extending its new name, and the keys
    /// `named` of the `[theme]` of the config file `config` its new name
    /// too; or why a step failed, those before it left for [`Self::take_back`].
    fn rename(
        &mut self,
        ask: &RenameTheme,
        stem: &str,
        (config, named): (Option<&Path>, &[(&str, String)]),
    ) -> Result<(), String> {
        let (file, folder) = (&ask.file, &ask.folder);
        let to = file.renamed(stem);
        // Every text made first, of the names as the files have them now.
        let mut texts: Vec<(PathBuf, String, String)> = Vec::new();
        if file.is_native() {
            let text = read(&file.path)?;
            let new =
                themes::renamed(&text, &file.path, stem).map_err(|error| error.to_string())?;
            texts.push((to.clone(), text, new));
        }
        for path in natives(folder) {
            if same_entry(&path, &file.path) {
                continue;
            }
            // One that does not read is no theme, and is left as it is.
            let Ok(text) = read(&path) else { continue };
            let Some(extended) = themes::extended(&text, &path) else {
                continue;
            };
            let Some(new) = file.followed(folder, &extended, stem) else {
                continue;
            };
            let new = themes::extending(&text, &path, &new).map_err(|error| error.to_string())?;
            texts.push((path, text, new));
        }
        let failed = |path: &Path, error: std::io::Error| format!("{}: {error}", shown_path(path));
        fs::rename(&file.path, &to).map_err(|error| failed(&file.path, error))?;
        self.0.push(Step::Moved(file.path.clone(), to));
        for (path, old, new) in texts {
            if old == new {
                continue;
            }
            lokyr_pkg_model::write_whole(&path, &new).map_err(|error| failed(&path, error))?;
            self.0.push(Step::Written(path, old));
        }
        if let (Some(path), false) = (config, named.is_empty()) {
            let old = fs::read_to_string(path).ok();
            for (key, name) in named {
                config::set_string(path, "theme", key, name).map_err(|error| error.to_string())?;
                if let Some(old) = &old {
                    self.0.push(Step::Written(path.to_owned(), old.clone()));
                }
            }
        }
        Ok(())
    }

    /// Takes back every step done, the last first, what cannot be told in
    /// the log.
    fn take_back(self) {
        for step in self.0.into_iter().rev() {
            let (path, taken) = match step {
                Step::Moved(from, to) => {
                    let taken = fs::rename(&to, &from);
                    (to, taken)
                }
                Step::Written(path, text) => {
                    let taken = lokyr_pkg_model::write_whole(&path, &text);
                    (path, taken)
                }
            };
            if let Err(error) = taken {
                eprintln!(
                    "lokyr: {}: the rename is not taken back: {error}",
                    shown_path(&path)
                );
            }
        }
    }
}

/// The files of Lokyr's format of `folder`, of its first
/// [`themes::MOST_THEME_FILES`] entries.
fn natives(folder: &Path) -> Vec<PathBuf> {
    let Ok(entries) = fs::read_dir(folder) else {
        return Vec::new();
    };
    entries
        .take(themes::MOST_THEME_FILES)
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| {
            path.extension()
                .is_some_and(|extension| extension == "toml")
        })
        .collect()
}

/// The text of the theme's file at `path`, read within the themes' bounds,
/// or why it does not read.
fn read(path: &Path) -> Result<String, String> {
    themes::read_file(path)
        .map_err(|error| error.to_string())
        .and_then(|bytes| String::from_utf8(bytes).map_err(|error| error.to_string()))
        .map_err(|error| format!("{}: {error}", shown_path(path)))
}

/// Whether the file of `found` has more than one name, hard links.
fn has_names(found: &fs::Metadata) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        found.nlink() > 1
    }
    #[cfg(not(unix))]
    {
        let _ = found;
        false
    }
}

/// Whether `one` and `other` are the same entry of a folder, whatever the
/// case that they write its name in on a disk that ignores it: the entry
/// itself, not what a link leads to.
fn same_entry(one: &Path, other: &Path) -> bool {
    if one == other {
        return true;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if let (Ok(one), Ok(other)) = (fs::symlink_metadata(one), fs::symlink_metadata(other)) {
            return (one.dev(), one.ino()) == (other.dev(), other.ino());
        }
    }
    false
}
