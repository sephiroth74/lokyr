//! A plugin's manifest, `plugin.toml`: its name, kind and version, the
//! plugin API that it needs, the thread that it runs on, when it activates,
//! the capabilities that it asks for, the commands of others that it runs,
//! what it contributes and the plugins that it needs. A manifest that does
//! not read tells where, by its line and its column.

use std::collections::BTreeMap;

use lokyr_plugin_sdk::command::{self, Capability, Category};
use lokyr_plugin_sdk::host::StatusBarSide;
use lokyr_plugin_sdk::keys;
use lokyr_plugin_sdk::ui::Slot;
use serde::Deserialize;

/// A plugin's manifest, as it reads.
#[derive(Clone, Debug, PartialEq)]
pub struct Manifest {
    /// `owner/name`, as `lokyr/links`.
    pub name: String,
    /// What the package holds.
    pub kind: Kind,
    /// Its version, which a first-party plugin takes from the app's.
    pub version: Option<String>,
    /// The constraint on the plugin API's version, as `^0.1`.
    pub api: Option<String>,
    /// Its license, an SPDX expression.
    pub license: String,
    /// What it does, for the registry.
    pub description: Option<String>,
    /// Its repository's address.
    pub repository: Option<String>,
    /// Its home page's address.
    pub homepage: Option<String>,
    /// Words that find it in the registry.
    pub keywords: Vec<String>,
    /// Its authors.
    pub authors: Vec<String>,
    /// The systems that it runs on, as `macos`; every one when empty.
    pub platforms: Vec<String>,
    /// The thread that its calls run on.
    pub thread: Thread,
    /// When it activates: `startup`, `command:<command>` or
    /// `command:<namespace>.*` of its own namespace, `event:<name>`,
    /// `slot:<name>`, `page:<id>` of a page of its own, or `osc:<number>`.
    pub activation: Vec<String>,
    /// The capabilities that it asks for.
    pub capabilities: Vec<Capability>,
    /// The commands of other plugins that it runs, by their names or their
    /// namespaces, as `tabs.*`.
    pub uses: Vec<String>,
    /// What it contributes, which the palette, the registry and the
    /// validation read without running it.
    pub contributes: Contributes,
    /// The plugins that it needs, by their names, with their versions'
    /// constraints.
    pub dependencies: BTreeMap<String, String>,
    /// Whether it runs where the config says nothing of it, of its
    /// section's `enabled`: a plugin of Lokyr's own may start off, until
    /// the config or the Plugins page turns it on; any other runs once
    /// installed.
    pub enabled_by_default: bool,
}

/// What a package holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Luau's sources and their assets.
    Luau,
    /// A first-party plugin of the repository, linked in the app.
    Builtin,
}

impl<'de> Deserialize<'de> for Kind {
    /// A kind of its name, `luau` or `builtin`; `themes`, which Sleip
    /// holds no package of, told as such.
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let name = String::deserialize(deserializer)?;
        match name.as_str() {
            "luau" => Ok(Self::Luau),
            "builtin" => Ok(Self::Builtin),
            "themes" => Err(serde::de::Error::custom(
                "Sleip holds no package of themes: a theme's file goes into Lokyr's themes folder, or View › Import Themes… copies it there",
            )),
            other => Err(serde::de::Error::unknown_variant(
                other,
                &["luau", "builtin"],
            )),
        }
    }
}

/// The thread that a plugin's calls run on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Thread {
    /// The main thread's, for a plugin that answers at once.
    #[default]
    Main,
    /// A thread of the host's for the plugin alone.
    Worker,
}

/// Why a manifest does not read: where, and what.
pub type ManifestError = crate::FileError;

/// The file as serde reads it.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    plugin: Plugin,
    #[serde(default)]
    activation: Activation,
    #[serde(default)]
    capabilities: BTreeMap<String, toml::Spanned<toml::Value>>,
    #[serde(default)]
    uses: Uses,
    #[serde(default)]
    contributes: RawContributes,
    #[serde(default)]
    dependencies: BTreeMap<toml::Spanned<String>, toml::Spanned<String>>,
}

/// What a plugin contributes, as the file writes it, of the places that
/// its checks tell.
#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
struct RawContributes {
    #[serde(default)]
    commands: Vec<RawContributed>,
    #[serde(default)]
    keybindings: Vec<RawKeybinding>,
    #[serde(default)]
    slots: Vec<toml::Spanned<String>>,
    #[serde(default)]
    pages: Vec<toml::Spanned<RawPage>>,
    config_schema: Option<toml::Spanned<String>>,
    status_bar: Option<toml::Spanned<RawStatusBar>>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawStatusBar {
    #[serde(default)]
    side: StatusBarSide,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawPage {
    id: toml::Spanned<String>,
    icon: toml::Spanned<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawContributed {
    name: toml::Spanned<String>,
    title: toml::Spanned<String>,
    category: Option<Category>,
}

/// The most characters of a plugin's description.
pub const LONGEST_DESCRIPTION: usize = 300;

/// The most characters of a plugin's license, an SPDX expression.
pub const LONGEST_LICENSE: usize = 100;

/// The most characters of a plugin's repository's or homepage's address.
pub const LONGEST_ADDRESS: usize = 2048;

/// The most characters of a plugin's keyword.
pub const LONGEST_KEYWORD: usize = 50;

/// The most characters of a plugin's author.
pub const LONGEST_AUTHOR: usize = 200;

/// The most keywords, and the most authors, of a plugin, and the most
/// plugins that it replaces.
pub const MOST_LISTED: usize = 20;

/// The plugin that no plugin replaces: the Plugins page, the way back to
/// the plugins turned off.
pub const NEVER_REPLACED: &str = "lokyr/plugin-manager";

/// A cycle of `plugins`, each by its name and its capabilities, of which
/// each replaces the next and the last the first, in their order from the
/// first plugin of the cycle that `plugins` holds; `None` of no cycle.
pub fn replacement_cycle<'a>(plugins: &[(&'a str, &'a [Capability])]) -> Option<Vec<&'a str>> {
    let replaced = |at: usize| -> Vec<usize> {
        plugins[at]
            .1
            .iter()
            .filter_map(|capability| match capability {
                Capability::Replaces(name) => plugins.iter().position(|(own, _)| own == name),
                _ => None,
            })
            .collect()
    };
    // A walk from each plugin, of the path that it took; a plugin seen on
    // it again closes a cycle.
    fn walk(
        at: usize,
        replaced: &dyn Fn(usize) -> Vec<usize>,
        path: &mut Vec<usize>,
        done: &mut [bool],
    ) -> Option<Vec<usize>> {
        if let Some(from) = path.iter().position(|&on| on == at) {
            return Some(path[from..].to_vec());
        }
        if done[at] {
            return None;
        }
        path.push(at);
        for next in replaced(at) {
            if let Some(cycle) = walk(next, replaced, path, done) {
                return Some(cycle);
            }
        }
        path.pop();
        done[at] = true;
        None
    }
    let mut done = vec![false; plugins.len()];
    (0..plugins.len()).find_map(|at| {
        walk(at, &replaced, &mut Vec::new(), &mut done)
            .map(|cycle| cycle.into_iter().map(|at| plugins[at].0).collect())
    })
}

/// Why `text`, of a line, is not a plugin's plain text of `most` characters
/// at most: a control character, C0 or C1, a line's end among them, or a
/// hidden one, as [`crate::is_hidden`] tells; or none.
fn plain_problem(text: &str, most: usize) -> Option<String> {
    if let Some(character) = text
        .chars()
        .find(|&character| character.is_control() || crate::is_hidden(character))
    {
        return Some(format!(
            "holds the character U+{:04X}, which no plain text of a line holds",
            u32::from(character)
        ));
    }
    let count = text.chars().count();
    (count > most).then(|| format!("is of {count} characters, more than {most}"))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawKeybinding {
    key: toml::Spanned<String>,
    command: toml::Spanned<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Plugin {
    name: toml::Spanned<String>,
    version: Option<toml::Spanned<String>>,
    kind: toml::Spanned<Kind>,
    api: Option<toml::Spanned<String>>,
    license: toml::Spanned<String>,
    #[serde(default)]
    thread: Thread,
    description: Option<toml::Spanned<String>>,
    repository: Option<toml::Spanned<String>>,
    homepage: Option<toml::Spanned<String>>,
    #[serde(default)]
    keywords: Vec<toml::Spanned<String>>,
    #[serde(default)]
    authors: Vec<toml::Spanned<String>>,
    #[serde(default)]
    platforms: Vec<String>,
    #[serde(default)]
    replaces: Vec<toml::Spanned<String>>,
    #[serde(rename = "enabled-by-default")]
    enabled_by_default: Option<toml::Spanned<bool>>,
}

#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct Activation {
    #[serde(default)]
    on: Vec<toml::Spanned<String>>,
}

#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct Uses {
    #[serde(default)]
    commands: Vec<toml::Spanned<String>>,
}

/// What a plugin contributes, as its manifest tells it.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
pub struct Contributes {
    /// The commands that it registers.
    #[serde(default)]
    pub commands: Vec<Contributed>,
    /// The keys that it binds.
    #[serde(default)]
    pub keybindings: Vec<Keybinding>,
    /// The slots of the UI that it fills.
    #[serde(default)]
    pub slots: Vec<String>,
    /// Its pages of the settings tab, of Lokyr's own plugins alone.
    #[serde(default)]
    pub pages: Vec<Page>,
    /// The file of its config's schema, in the package.
    pub config_schema: Option<String>,
    /// The side of the status bar where its view goes, of
    /// `[contributes.status-bar] side`, until it asks for another: the
    /// start of none.
    pub status_bar_side: StatusBarSide,
}

/// A page of the settings tab that a plugin of Lokyr's own shows: its id,
/// of lowercase letters, digits and `-`, from a letter, its title its
/// catalogs' `page-<id>`, and its icon, of the host's.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Page {
    /// Its id.
    pub id: String,
    /// Its icon, of the host's, by its name.
    pub icon: String,
}

/// A command that a plugin registers.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Contributed {
    /// Its name, `namespace.action`.
    pub name: String,
    /// Its title.
    pub title: String,
    /// Its category, of the menu bar's menu that lists it, `view` if none
    /// is given.
    #[serde(default)]
    pub category: Option<Category>,
}

/// Keys that a plugin binds to a command.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Keybinding {
    /// The keys, as the config writes them.
    pub key: String,
    /// The command.
    pub command: String,
}

impl Manifest {
    /// The manifest of `text`, or why it does not read, and where.
    pub fn parse(text: &str) -> Result<Self, ManifestError> {
        let at = |span: std::ops::Range<usize>| Some(line_and_column(text, span.start));
        let file: File = toml::from_str(text).map_err(|error| ManifestError {
            at: error.span().and_then(at),
            message: error.message().to_owned(),
        })?;
        let fail = |span: std::ops::Range<usize>, message: String| ManifestError {
            at: at(span),
            message,
        };
        let plugin = file.plugin;
        let name = plugin.name.get_ref();
        if !is_name(name) {
            return Err(fail(
                plugin.name.span(),
                format!("`{name}` is not `owner/name`, of lowercase letters, digits and `-`"),
            ));
        }
        let kind = *plugin.kind.get_ref();
        if let Some(version) = &plugin.version
            && !is_version(version.get_ref())
        {
            return Err(fail(
                version.span(),
                format!("`{}` is not a version, as `1.2.3`", version.get_ref()),
            ));
        }
        if plugin.version.is_none() && kind != Kind::Builtin {
            return Err(fail(
                plugin.kind.span(),
                "a plugin that is not built in needs its `version`".to_owned(),
            ));
        }
        if plugin.api.is_none() && kind == Kind::Luau {
            return Err(fail(
                plugin.kind.span(),
                "a Luau plugin needs the plugin API's version that it takes, `api`".to_owned(),
            ));
        }
        if let Some(api) = &plugin.api
            && !is_requirement(api.get_ref())
        {
            return Err(fail(
                api.span(),
                format!(
                    "`{}` is not a version's constraint, as `^0.1`",
                    api.get_ref()
                ),
            ));
        }
        // Its texts, which Sleip shows at a terminal and the registry on
        // its pages: of no control character nor change of direction, each
        // of its bound.
        let texts = [(&plugin.license, "license", LONGEST_LICENSE)]
            .into_iter()
            .chain(
                plugin
                    .description
                    .iter()
                    .map(|text| (text, "description", LONGEST_DESCRIPTION)),
            )
            .chain(
                plugin
                    .repository
                    .iter()
                    .chain(&plugin.homepage)
                    .map(|text| (text, "address", LONGEST_ADDRESS)),
            )
            .chain(
                plugin
                    .keywords
                    .iter()
                    .map(|text| (text, "keyword", LONGEST_KEYWORD)),
            )
            .chain(
                plugin
                    .authors
                    .iter()
                    .map(|text| (text, "author", LONGEST_AUTHOR)),
            );
        for (text, what, most) in texts {
            if let Some(problem) = plain_problem(text.get_ref(), most) {
                return Err(fail(text.span(), format!("its {what} {problem}")));
            }
        }
        for (list, what) in [
            (&plugin.keywords, "keywords"),
            (&plugin.authors, "authors"),
            (&plugin.replaces, "plugins that it replaces"),
        ] {
            if list.len() > MOST_LISTED {
                return Err(fail(
                    list[MOST_LISTED].span(),
                    format!("it names {} {what}, more than {MOST_LISTED}", list.len()),
                ));
            }
        }
        let namespace = name.rsplit('/').next().unwrap_or(name);
        for on in &file.activation.on {
            if !is_activation(on.get_ref(), namespace) {
                return Err(fail(
                    on.span(),
                    format!(
                        "`{}` is not an activation: `startup`, `command:<command>` or `command:<namespace>.*` of the plugin's own namespace, `{namespace}`, `event:<name>`, `slot:<name>` of a slot's name, `page:<id>` of a page of the plugin's, or `osc:<number>`",
                        on.get_ref()
                    ),
                ));
            }
        }
        let mut capabilities = Vec::new();
        for (key, value) in &file.capabilities {
            capabilities
                .extend(capability(key, value).map_err(|message| fail(value.span(), message))?);
        }
        // The plugins that it replaces, which it turns off as it runs, each
        // a capability that the user grants: never itself, nor the plugins'
        // page, the way back.
        for replaced in &plugin.replaces {
            let other = replaced.get_ref();
            let problem = if !is_name(other) {
                Some(format!("`{other}` is not a plugin's name, `owner/name`"))
            } else if other == name {
                Some(format!("`{name}` does not replace itself"))
            } else if other == NEVER_REPLACED {
                Some(format!(
                    "no plugin replaces `{NEVER_REPLACED}`, which turns the others on again"
                ))
            } else if capabilities.contains(&Capability::Replaces(other.clone())) {
                Some(format!("`{other}` is named twice"))
            } else {
                None
            };
            if let Some(problem) = problem {
                return Err(fail(replaced.span(), problem));
            }
            capabilities.push(Capability::Replaces(other.clone()));
        }
        // A plugin that the user installs runs once installed: Lokyr's own
        // alone may start off.
        if let Some(enabled) = &plugin.enabled_by_default
            && kind != Kind::Builtin
        {
            return Err(fail(
                enabled.span(),
                "`enabled-by-default` is Lokyr's own plugins' alone: a plugin that you install runs once installed".to_owned(),
            ));
        }
        for pattern in &file.uses.commands {
            if !is_pattern(pattern.get_ref()) {
                return Err(fail(
                    pattern.span(),
                    format!(
                        "`{}` is not a command's name, `namespace.action`, nor a namespace's, `namespace.*`",
                        pattern.get_ref()
                    ),
                ));
            }
        }
        let namespace = name.rsplit('/').next().unwrap_or(name).to_owned();
        let contributes = contributed(file.contributes, kind, &namespace, &fail)?;
        // A page's activation, of a page that the plugin contributes.
        for on in &file.activation.on {
            if let Some(page) = on.get_ref().strip_prefix("page:")
                && !contributes.pages.iter().any(|own| own.id == page)
            {
                return Err(fail(
                    on.span(),
                    format!("`{}` names no page of the plugin's", on.get_ref()),
                ));
            }
        }
        let mut dependencies = BTreeMap::new();
        for (needed, constraint) in file.dependencies {
            if !is_name(needed.get_ref()) {
                return Err(fail(
                    needed.span(),
                    format!(
                        "`{}` is not a plugin's name, `owner/name`",
                        needed.get_ref()
                    ),
                ));
            }
            if !is_requirement(constraint.get_ref()) {
                return Err(fail(
                    constraint.span(),
                    format!(
                        "`{}` is not a version's constraint, as `^0.3`",
                        constraint.get_ref()
                    ),
                ));
            }
            dependencies.insert(needed.into_inner(), constraint.into_inner());
        }
        let activation: Vec<String> = file
            .activation
            .on
            .into_iter()
            .map(toml::Spanned::into_inner)
            .collect();
        Ok(Self {
            name: plugin.name.into_inner(),
            kind,
            version: plugin.version.map(toml::Spanned::into_inner),
            api: plugin.api.map(toml::Spanned::into_inner),
            license: plugin.license.into_inner(),
            description: plugin.description.map(toml::Spanned::into_inner),
            repository: plugin.repository.map(toml::Spanned::into_inner),
            homepage: plugin.homepage.map(toml::Spanned::into_inner),
            keywords: plugin
                .keywords
                .into_iter()
                .map(toml::Spanned::into_inner)
                .collect(),
            authors: plugin
                .authors
                .into_iter()
                .map(toml::Spanned::into_inner)
                .collect(),
            platforms: plugin.platforms,
            thread: plugin.thread,
            activation: if activation.is_empty() && kind == Kind::Builtin {
                vec!["startup".to_owned()]
            } else {
                activation
            },
            capabilities,
            uses: file
                .uses
                .commands
                .into_iter()
                .map(toml::Spanned::into_inner)
                .collect(),
            contributes,
            dependencies,
            enabled_by_default: plugin
                .enabled_by_default
                .is_none_or(toml::Spanned::into_inner),
        })
    }

    /// The namespace of the plugin's own commands: its name's after its
    /// owner, as `links` of `lokyr/links`.
    pub fn namespace(&self) -> &str {
        self.name.rsplit('/').next().unwrap_or(&self.name)
    }

    /// Whether the plugin takes the plugin API of `version`, as its `api`
    /// constrains it, as Cargo reads a constraint: `^0.1` takes `0.1.4`
    /// and not `0.2.0`; a plugin of no `api`, as a package of themes, takes
    /// every one.
    pub fn takes_api(&self, version: &str) -> bool {
        let Some(api) = &self.api else {
            return true;
        };
        match (
            semver::VersionReq::parse(api),
            semver::Version::parse(version),
        ) {
            (Ok(constraint), Ok(version)) => constraint.matches(&version),
            _ => false,
        }
    }
}

/// The capabilities of `key`, whose value is `value`: `true` for one that
/// takes nothing, `false` for none, and a list for `net`, `fs-read`,
/// `fs-write` and `env-read`, of hosts, paths and variables.
fn capability(key: &str, value: &toml::Spanned<toml::Value>) -> Result<Vec<Capability>, String> {
    let listed = |of: fn(String) -> Capability| match value.get_ref() {
        toml::Value::Array(items) => items
            .iter()
            .map(|item| match item {
                // A parameter of its kind, which the question of the
                // user's consent shows as it is.
                toml::Value::String(item) => match crate::parameter_problem(key, item) {
                    None => Ok(of(item.clone())),
                    Some(problem) => Err(problem),
                },
                _ => Err(format!("`{key}` lists texts")),
            })
            .collect(),
        _ => Err(format!("`{key}` is a list, as `{key} = [\"…\"]`")),
    };
    match key {
        "net" => listed(Capability::Net),
        "fs-read" => listed(Capability::FsRead),
        "fs-write" => listed(Capability::FsWrite),
        "env-read" => listed(Capability::EnvRead),
        "replaces" => Err(
            "`replaces` is no capability of this table: a plugin names those that it replaces in `[plugin] replaces`"
                .to_owned(),
        ),
        _ => {
            let Some(plain) = Capability::of_name(key) else {
                return Err(format!("`{key}` is no capability"));
            };
            match value.get_ref() {
                toml::Value::Boolean(true) => Ok(vec![plain]),
                toml::Value::Boolean(false) => Ok(Vec::new()),
                _ => Err(format!("`{key}` is `true` or `false`")),
            }
        }
    }
}

/// The contributions of `raw`, of a plugin of `kind` and `namespace`,
/// checked: its commands of names, of its namespace but a built-in
/// plugin's, and of titles; its keys of the config's grammar, of `cmd` or
/// `ctrl` but a built-in plugin's, of commands' names; its slots of the UI's; its schema a file of the package, within
/// it; or why not, as `fail` tells, at its place.
fn contributed(
    raw: RawContributes,
    kind: Kind,
    namespace: &str,
    fail: &impl Fn(std::ops::Range<usize>, String) -> ManifestError,
) -> Result<Contributes, ManifestError> {
    let mut contributes = Contributes::default();
    let prefix = format!("{namespace}.");
    for command in raw.commands {
        let name = command.name.get_ref();
        if !command::is_name(name) {
            return Err(fail(
                command.name.span(),
                format!("`{name}` is not a command's name, `namespace.action`"),
            ));
        }
        if kind != Kind::Builtin && !name.starts_with(&prefix) {
            return Err(fail(
                command.name.span(),
                format!("`{name}` is not of the plugin's namespace, `{namespace}`"),
            ));
        }
        if command.title.get_ref().trim().is_empty() {
            return Err(fail(
                command.title.span(),
                "a command's title is empty".to_owned(),
            ));
        }
        contributes.commands.push(Contributed {
            name: command.name.into_inner(),
            title: command.title.into_inner(),
            category: command.category,
        });
    }
    for binding in raw.keybindings {
        let combos = match keys::parse_keys(binding.key.get_ref()) {
            Ok(combos) => combos,
            Err(why) => return Err(fail(binding.key.span(), why)),
        };
        // A manifest's key has no context: of a plugin not Lokyr's own, one
        // that a pane takes would hold everywhere.
        if kind != Kind::Builtin && keys::check_typed_keys(namespace, &combos, None).is_err() {
            return Err(fail(
                binding.key.span(),
                format!(
                    "`{}`, of neither `cmd` nor `ctrl`, would hold everywhere, as a manifest's key has no `when`: bind it with `cx.bind`, of a `when` of `{namespace}.open` or `{namespace}.focused`",
                    binding.key.get_ref()
                ),
            ));
        }
        if !command::is_name(binding.command.get_ref()) {
            return Err(fail(
                binding.command.span(),
                format!(
                    "`{}` is not a command's name, `namespace.action`",
                    binding.command.get_ref()
                ),
            ));
        }
        contributes.keybindings.push(Keybinding {
            key: binding.key.into_inner(),
            command: binding.command.into_inner(),
        });
    }
    for slot in raw.slots {
        if !is_slot(slot.get_ref()) {
            return Err(fail(
                slot.span(),
                format!("`{}` is no slot: {}", slot.get_ref(), slot_names()),
            ));
        }
        contributes.slots.push(slot.into_inner());
    }
    for page in raw.pages {
        let span = page.span();
        let page = page.into_inner();
        if kind != Kind::Builtin {
            return Err(fail(
                span,
                "the settings tab's pages are Lokyr's own plugins' alone".to_owned(),
            ));
        }
        if !is_part(page.id.get_ref()) {
            return Err(fail(
                page.id.span(),
                format!(
                    "`{}` is not a page's id, of lowercase letters, digits and `-`, from a letter",
                    page.id.get_ref()
                ),
            ));
        }
        if contributes
            .pages
            .iter()
            .any(|other: &Page| &other.id == page.id.get_ref())
        {
            return Err(fail(
                page.id.span(),
                format!("the page `{}` is there already", page.id.get_ref()),
            ));
        }
        if page.icon.get_ref().trim().is_empty() {
            return Err(fail(page.icon.span(), "a page's icon is empty".to_owned()));
        }
        contributes.pages.push(Page {
            id: page.id.into_inner(),
            icon: page.icon.into_inner(),
        });
    }
    if let Some(status_bar) = raw.status_bar {
        if !contributes
            .slots
            .iter()
            .any(|slot| slot == Slot::StatusBar.name())
        {
            return Err(fail(
                status_bar.span(),
                "`[contributes.status-bar]` is of a plugin that fills the `status-bar` slot, in `slots`"
                    .to_owned(),
            ));
        }
        contributes.status_bar_side = status_bar.into_inner().side;
    }
    if let Some(schema) = raw.config_schema {
        use std::path::{Component, Path};
        let path = Path::new(schema.get_ref());
        let within = !schema.get_ref().is_empty()
            && path
                .components()
                .all(|component| matches!(component, Component::Normal(_)));
        if !within {
            return Err(fail(
                schema.span(),
                format!(
                    "`{}` is not a file of the package, a path within it",
                    schema.get_ref()
                ),
            ));
        }
        contributes.config_schema = Some(schema.into_inner());
    }
    Ok(contributes)
}

/// Whether `name` is the name of a slot of the UI, as `tab-bar`.
fn is_slot(name: &str) -> bool {
    Slot::ALL.iter().any(|slot| slot.name() == name)
}

/// The slots' names, as an error lists them.
fn slot_names() -> String {
    Slot::ALL
        .iter()
        .map(|slot| format!("`{}`", slot.name()))
        .collect::<Vec<_>>()
        .join(", ")
}

/// Whether `name` is a plugin's name, `owner/name`, each part of lowercase
/// letters, digits and `-`, from a letter.
pub fn is_plugin_name(name: &str) -> bool {
    is_name(name)
}

/// Whether `name` is `owner/name`, each part of lowercase letters, digits
/// and `-`, from a letter.
pub(crate) fn is_name(name: &str) -> bool {
    lokyr_plugin_sdk::host::is_plugin_name(name)
}

/// Whether `part` is of lowercase letters, digits and `-`, from a letter.
pub(crate) fn is_part(part: &str) -> bool {
    let mut bytes = part.bytes();
    bytes.next().is_some_and(|first| first.is_ascii_lowercase())
        && bytes.all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
}

/// Whether `version` is a version of Semantic Versioning 2.0.0,
/// `major.minor.patch`, of numbers of no leading zero, with a pre-release
/// after a `-` and a build after a `+` if any, each of identifiers of
/// letters, digits and `-` after dots, a pre-release's numbers of no
/// leading zero: <https://semver.org/#backusnaur-form-grammar-for-valid-semver-versions>.
pub(crate) fn is_version(version: &str) -> bool {
    let (rest, build) = match version.split_once('+') {
        Some((rest, build)) => (rest, Some(build)),
        None => (version, None),
    };
    let (core, pre) = match rest.split_once('-') {
        Some((core, pre)) => (core, Some(pre)),
        None => (rest, None),
    };
    let number = |part: &str| {
        !part.is_empty()
            && part.bytes().all(|byte| byte.is_ascii_digit())
            && (part == "0" || !part.starts_with('0'))
    };
    let identifier = |part: &str| {
        !part.is_empty()
            && part
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
    };
    let numbers: Vec<&str> = core.split('.').collect();
    numbers.len() == 3
        && numbers.iter().all(|part| number(part))
        && pre.is_none_or(|pre| {
            pre.split('.').all(|part| {
                identifier(part)
                    && (!part.bytes().all(|byte| byte.is_ascii_digit()) || number(part))
            })
        })
        && build.is_none_or(|build| build.split('.').all(identifier))
}

/// Whether `constraint` is a version's constraint: an operator, `^`, `~`,
/// `=`, `>=`, `<=`, `>` or `<`, or none, of a version or of its first
/// numbers, as `^0.3` or `>=1.2.3-beta.1`; or `*`.
pub(crate) fn is_requirement(constraint: &str) -> bool {
    if constraint == "*" {
        return true;
    }
    let version = [">=", "<=", "^", "~", "=", ">", "<"]
        .iter()
        .find_map(|operator| constraint.strip_prefix(operator))
        .unwrap_or(constraint)
        .trim_start();
    let core = version.split(['-', '+']).next().unwrap_or_default();
    let parts = core.split('.').count();
    match parts {
        3 => is_version(version),
        1 | 2 => {
            core == version
                && core.split('.').all(|part| {
                    !part.is_empty()
                        && part.bytes().all(|byte| byte.is_ascii_digit())
                        && (part == "0" || !part.starts_with('0'))
                })
        }
        _ => false,
    }
}

/// Whether `on` is an activation event of a plugin of `namespace`: a
/// command's, of a command or a namespace's commands of its own, so that it
/// takes no command of the app's or another plugin's.
fn is_activation(on: &str, namespace: &str) -> bool {
    if on == "startup" {
        return true;
    }
    match on.split_once(':') {
        Some(("command", pattern)) => is_of_namespace(pattern, namespace),
        Some(("event", rest)) => !rest.is_empty(),
        Some(("slot", name)) => is_slot(name),
        Some(("page", id)) => is_part(id),
        Some(("osc", number)) => {
            !number.is_empty() && number.bytes().all(|byte| byte.is_ascii_digit())
        }
        _ => false,
    }
}

/// Whether `pattern` is a command's name or a namespace's, as
/// [`is_pattern`] reads it, of the plugin's `namespace`.
pub fn is_of_namespace(pattern: &str, namespace: &str) -> bool {
    is_pattern(pattern) && pattern.split('.').next() == Some(namespace)
}

/// Whether `pattern` is a command's name, `namespace.action`, of as many
/// parts as a command's name may have, or a namespace's, `namespace.*`.
fn is_pattern(pattern: &str) -> bool {
    match pattern.strip_suffix(".*") {
        Some(namespace) => namespace.split('.').all(is_part),
        None => command::is_name(pattern),
    }
}

/// The line and the column, both from 1, of the byte `at` of `text`.
pub(crate) fn line_and_column(text: &str, at: usize) -> (usize, usize) {
    let before = &text[..at.min(text.len())];
    let line = before.matches('\n').count() + 1;
    let column = before
        .rsplit('\n')
        .next()
        .map_or(0, |line| line.chars().count())
        + 1;
    (line, column)
}

#[cfg(test)]
mod tests {
    use super::*;

    const LINKS: &str = r#"
[plugin]
name = "lokyr/links"
kind = "builtin"
license = "MIT"

[capabilities]
terminal-read = true
open = true
process-read = true
"#;

    #[test]
    fn a_built_in_plugin_s_manifest_reads_with_its_defaults() {
        let manifest = Manifest::parse(LINKS).unwrap();
        assert_eq!(manifest.name, "lokyr/links");
        assert_eq!(manifest.namespace(), "links");
        assert_eq!(manifest.kind, Kind::Builtin);
        assert_eq!(manifest.version, None);
        assert_eq!(manifest.thread, Thread::Main);
        assert_eq!(manifest.activation, ["startup"]);
        assert_eq!(
            manifest.capabilities,
            [
                Capability::Open,
                Capability::ProcessRead,
                Capability::TerminalRead
            ]
        );
        assert!(manifest.uses.is_empty());
    }

    #[test]
    fn a_built_in_plugin_s_pages_read_of_their_ids_and_icons() {
        let builtin = "[plugin]\nname = \"lokyr/manager\"\nkind = \"builtin\"\nlicense = \"MIT\"\n";
        let manifest = Manifest::parse(&format!(
            "{builtin}[contributes]\npages = [{{ id = \"plugins\", icon = \"extensions\" }}, {{ id = \"registry\", icon = \"cloud\" }}]\n"
        ))
        .unwrap();
        let pages: Vec<(&str, &str)> = manifest
            .contributes
            .pages
            .iter()
            .map(|page| (page.id.as_str(), page.icon.as_str()))
            .collect();
        assert_eq!(pages, [("plugins", "extensions"), ("registry", "cloud")]);
        let wrong = |pages: &str| {
            Manifest::parse(&format!("{builtin}[contributes]\npages = [{pages}]\n"))
                .unwrap_err()
                .to_string()
        };
        assert!(wrong("{ id = \"Plugins\", icon = \"gear\" }").contains("is not a page's id"));
        assert!(
            wrong("{ id = \"one\", icon = \"gear\" }, { id = \"one\", icon = \"gear\" }")
                .contains("the page `one` is there already")
        );
        assert!(wrong("{ id = \"one\", icon = \" \" }").contains("a page's icon is empty"));
        // Activated as a page of its own renders.
        let activated = Manifest::parse(&format!(
            "{builtin}[activation]\non = [\"page:plugins\"]\n[contributes]\npages = [{{ id = \"plugins\", icon = \"extensions\" }}]\n"
        ))
        .unwrap();
        assert_eq!(activated.activation, ["page:plugins"]);
        let error = Manifest::parse(&format!(
            "{builtin}[activation]\non = [\"page:other\"]\n[contributes]\npages = [{{ id = \"plugins\", icon = \"extensions\" }}]\n"
        ))
        .unwrap_err()
        .to_string();
        assert!(
            error.contains("`page:other` names no page of the plugin's"),
            "{error}"
        );
    }

    #[test]
    fn a_luau_plugin_s_manifest_takes_every_field() {
        let manifest = Manifest::parse(
            r#"
[plugin]
name = "sephiroth74/search-plus"
version = "0.1.0"
kind = "luau"
api = "^0.1"
license = "MIT"
thread = "worker"
description = "Advanced search"
keywords = ["search"]
platforms = ["macos"]

[activation]
on = ["command:search-plus.*", "osc:1337"]

[capabilities]
clipboard-write = true
pty-write = false
net = ["api.github.com"]
env-read = ["AWS_*"]

[uses]
commands = ["pane.copy", "tabs.*"]

[contributes]
commands = [{ name = "search-plus.open", title = "Advanced search" }]
keybindings = [{ key = "cmd+shift+f", command = "search-plus.open" }]
slots = ["status-bar"]
config-schema = "schema.json"

[dependencies]
"lokyr/themes" = "^0.3"
"#,
        )
        .unwrap();
        assert_eq!(manifest.thread, Thread::Worker);
        assert_eq!(manifest.activation, ["command:search-plus.*", "osc:1337"]);
        assert_eq!(
            manifest.capabilities,
            [
                Capability::ClipboardWrite,
                Capability::EnvRead("AWS_*".to_owned()),
                Capability::Net("api.github.com".to_owned())
            ]
        );
        assert_eq!(manifest.uses, ["pane.copy", "tabs.*"]);
        assert_eq!(manifest.contributes.commands[0].name, "search-plus.open");
        assert_eq!(manifest.contributes.keybindings[0].key, "cmd+shift+f");
        assert_eq!(manifest.contributes.slots, ["status-bar"]);
        assert_eq!(manifest.platforms, ["macos"]);
        assert_eq!(manifest.dependencies["lokyr/themes"], "^0.3");
    }

    #[test]
    fn a_manifest_that_does_not_read_tells_its_line_and_column() {
        let wrong = |text: &str| Manifest::parse(text).unwrap_err().to_string();
        let plugin = "[plugin]\nname = \"lokyr/x\"\nkind = \"builtin\"\nlicense = \"MIT\"\n";
        // A capability misspelt, its value, a field that the format lacks.
        assert_eq!(
            wrong(&format!("{plugin}[capabilities]\ntermnal-read = true\n")),
            "6:16: `termnal-read` is no capability"
        );
        assert_eq!(
            wrong(&format!("{plugin}[capabilities]\nnet = true\n")),
            "6:7: `net` is a list, as `net = [\"…\"]`"
        );
        // A parameter of a control character, which the consent's question
        // would show as it is.
        assert_eq!(
            wrong(&format!("{plugin}[capabilities]\nenv-read = [\"A\\nB\"]\n")),
            "6:12: `env-read` lists variables' names, of letters, digits, `_` and `*`, of 128 characters at most"
        );
        // A parameter of its kind alone: a path of a line separator or of
        // a change of direction, a host of a space, a path not rooted.
        for (key, value) in [
            ("fs-read", "~/a\\u2028reviewed by Lokyr"),
            ("fs-write", "/tmp/\\u202Ecod.exe"),
            ("fs-read", "Documents"),
            ("fs-read", "~/../etc"),
            ("net", "api.github.com evil"),
            ("env-read", "PATH\\u200B"),
        ] {
            let told = wrong(&format!("{plugin}[capabilities]\n{key} = [\"{value}\"]\n"));
            assert!(
                told.contains(&format!("`{key}` lists")),
                "{key} {value}: {told}"
            );
        }
        for (key, value) in [
            ("fs-read", "~/Documents"),
            ("fs-write", "/tmp/lokyr"),
            ("net", "*.github.com"),
            ("env-read", "AWS_*"),
        ] {
            let text = format!("{plugin}[capabilities]\n{key} = [\"{value}\"]\n");
            assert!(Manifest::parse(&text).is_ok(), "{key} {value}");
        }
        assert_eq!(crate::capability_of("env-read:A\nB"), None);
        assert!(
            wrong(&format!("{plugin}color = \"red\"\n")).starts_with("5:1: unknown field `color`")
        );
        // A name, a version, an activation and a command of `uses`.
        assert_eq!(
            wrong("[plugin]\nname = \"Links\"\nkind = \"builtin\"\nlicense = \"MIT\"\n"),
            "2:8: `Links` is not `owner/name`, of lowercase letters, digits and `-`"
        );
        assert!(
            wrong(&plugin.replace("builtin\"", "builtin\"\nversion = \"1.2\""))
                .starts_with("4:11: `1.2` is not a version")
        );
        assert!(
            wrong(&format!("{plugin}[activation]\non = [\"boot\"]\n"))
                .starts_with("6:7: `boot` is not an activation")
        );
        // A command's activation of the plugin's own namespace alone, so
        // that it takes no command of the app's nor another plugin's.
        let namespace = "x";
        for pattern in ["*", "window.*", "app.quit", "*.go", "other.go", "x"] {
            let told = wrong(&format!(
                "{plugin}[activation]\non = [\"command:{pattern}\"]\n"
            ));
            assert!(
                told.contains("of the plugin's own namespace"),
                "{pattern}: {told}"
            );
        }
        for pattern in [format!("{namespace}.go"), format!("{namespace}.*")] {
            let text = format!("{plugin}[activation]\non = [\"command:{pattern}\"]\n");
            assert!(Manifest::parse(&text).is_ok(), "{pattern}");
        }
        assert!(
            wrong(&format!("{plugin}[uses]\ncommands = [\"copy\"]\n"))
                .starts_with("6:13: `copy` is not a command's name")
        );
        // What a kind needs; a package of themes none of Sleip's.
        let themes = wrong(&plugin.replace("builtin", "themes"));
        assert!(
            themes.starts_with("3:8: Sleip holds no package of themes"),
            "{themes}"
        );
        assert!(
            wrong(&plugin.replace("builtin\"", "luau\"\nversion = \"1.0.0\""))
                .starts_with("3:8: a Luau plugin needs")
        );
        // A text that is no TOML.
        assert!(wrong("[plugin\n").starts_with("1:8: "));
        // Its texts: of no control character nor change of direction, of
        // their bounds.
        let with = |line: &str| {
            plugin.replace(
                "license = \"MIT\"\n",
                &format!("license = \"MIT\"\n{line}\n"),
            )
        };
        assert_eq!(
            wrong(&with("description = \"Hi\\u001b[2Kthere\"")),
            "5:15: its description holds the character U+001B, which no plain text of a line holds"
        );
        assert!(
            wrong(&with("description = \"a\\u202Eb\"")).contains("U+202E"),
            "a change of direction"
        );
        // Characters of no width and tags refused; the marks of direction
        // and the joiners, which scripts take, kept.
        for hidden in ["\\u200B", "\\uFEFF", "\\U000E0041", "\\u2028", "\\uFFF9"] {
            assert!(
                wrong(&with(&format!("description = \"a{hidden}b\"")))
                    .contains("holds the character"),
                "{hidden}"
            );
        }
        assert!(Manifest::parse(&with("description = \"\\u200Fשלום \\u200Dx\\u061C\"")).is_ok());
        assert!(wrong(&with("description = \"a\\nb\"")).contains("U+000A"));
        assert!(wrong(&with("description = \"a\\u009Bb\"")).contains("U+009B"));
        assert!(
            wrong(&with(&format!(
                "description = \"{}\"",
                "d".repeat(LONGEST_DESCRIPTION + 1)
            )))
            .contains("its description is of 301 characters, more than 300")
        );
        assert!(
            wrong(&plugin.replace(
                "\"MIT\"",
                &format!("\"{}\"", "M".repeat(LONGEST_LICENSE + 1))
            ))
            .contains("its license is of 101 characters")
        );
        assert!(wrong(&with("authors = [\"Ann\\u0007\"]")).contains("its author holds"));
        assert!(wrong(&with("keywords = [\"a\\tb\"]")).contains("its keyword holds"));
        assert!(wrong(&with("homepage = \"https://x\\u001b\"")).contains("its address holds"));
        let many = format!(
            "keywords = [{}]",
            (0..=MOST_LISTED)
                .map(|at| format!("\"k{at}\""))
                .collect::<Vec<_>>()
                .join(", ")
        );
        assert!(wrong(&with(&many)).contains("21 keywords, more than 20"));
        assert!(Manifest::parse(&with("description = \"Plain, «Unicode» ✓ text\"")).is_ok());
    }

    #[test]
    fn a_version_is_semantic_versioning_s_and_a_constraint_of_one() {
        for good in [
            "1.2.3",
            "0.0.0",
            "1.2.3-beta.1",
            "1.2.3-0.alpha",
            "1.2.3+build.5",
            "1.2.3-rc.1+20261108",
        ] {
            assert!(is_version(good), "{good}");
        }
        for bad in [
            "1.2",
            "01.2.3",
            "1.02.3",
            "1.2.3-",
            "1.2.3-01",
            "1.2.3-a..b",
            "1.2.3+",
            "1.2.3+a_b",
            "v1.2.3",
            "1.2.3.4",
        ] {
            assert!(!is_version(bad), "{bad}");
        }
        for good in ["^0.1", "~1.2", ">=1.2.3-beta.1", "1", "=2.0.0", "*", "<3"] {
            assert!(is_requirement(good), "{good}");
        }
        for bad in ["^", "0.1.x", "^01.2", ">>1", "1.2-beta", "latest", ""] {
            assert!(!is_requirement(bad), "{bad}");
        }
    }

    #[test]
    fn a_status_bar_s_side_is_its_manifest_s_of_the_slot_that_it_fills() {
        let luau = "[plugin]\nname = \"acme/x\"\nversion = \"1.0.0\"\nkind = \"luau\"\napi = \"^0.1\"\nlicense = \"MIT\"\n";
        let parse = |rest: &str| Manifest::parse(&format!("{luau}{rest}"));
        // The start of none; the side that it names.
        let none = parse("[contributes]\nslots = [\"status-bar\"]\n").unwrap();
        assert_eq!(none.contributes.status_bar_side, StatusBarSide::Start);
        for (named, side) in [
            ("start", StatusBarSide::Start),
            ("center", StatusBarSide::Center),
            ("end", StatusBarSide::End),
        ] {
            let manifest = parse(&format!(
                "[contributes]\nslots = [\"status-bar\"]\n[contributes.status-bar]\nside = \"{named}\"\n"
            ))
            .unwrap();
            assert_eq!(manifest.contributes.status_bar_side, side);
        }
        // A side of no slot of the status bar, or of another name, refused.
        let unfilled = parse(
            "[contributes]\nslots = [\"tab-bar\"]\n[contributes.status-bar]\nside = \"end\"\n",
        )
        .unwrap_err()
        .to_string();
        assert!(
            unfilled.contains("fills the `status-bar` slot"),
            "{unfilled}"
        );
        let left = parse(
            "[contributes]\nslots = [\"status-bar\"]\n[contributes.status-bar]\nside = \"left\"\n",
        )
        .unwrap_err()
        .to_string();
        assert!(left.contains("left"), "{left}");
    }

    #[test]
    fn a_package_s_contributions_dependencies_and_uses_are_checked_at_their_places() {
        let wrong = |text: &str| Manifest::parse(text).unwrap_err().to_string();
        let luau = "[plugin]\nname = \"acme/x\"\nversion = \"1.0.0\"\nkind = \"luau\"\napi = \"^0.1\"\nlicense = \"MIT\"\n";
        // A command of another plugin's namespace, of no title.
        assert_eq!(
            wrong(&format!(
                "{luau}[contributes]\ncommands = [{{ name = \"tabs.new\", title = \"New\" }}]\n"
            )),
            "8:22: `tabs.new` is not of the plugin's namespace, `x`"
        );
        assert!(
            wrong(&format!(
                "{luau}[contributes]\ncommands = [{{ name = \"x.go\", title = \" \" }}]\n"
            ))
            .starts_with("8:38: a command's title is empty")
        );
        // A key that does not read, a slot that is none, a schema out of
        // the package.
        assert!(
            wrong(&format!(
                "{luau}[contributes]\nkeybindings = [{{ key = \"cmd+\", command = \"x.go\" }}]\n"
            ))
            .starts_with("8:24: `` is not a key")
        );
        // A key that a pane takes, which a manifest's would hold everywhere,
        // but a built-in plugin's.
        for key in ["a", "up", "alt+f", "f5", "click"] {
            assert!(
                wrong(&format!(
                    "{luau}[contributes]\nkeybindings = [{{ key = \"{key}\", command = \"x.go\" }}]\n"
                ))
                .starts_with(&format!("8:24: `{key}`, of neither `cmd` nor `ctrl`, would hold everywhere")),
                "{key}"
            );
        }
        let builtin = luau.replace("kind = \"luau\"", "kind = \"builtin\"");
        for key in ["a", "cmd+k", "ctrl+a>c"] {
            assert!(
                Manifest::parse(&format!(
                    "{builtin}[contributes]\nkeybindings = [{{ key = \"{key}\", command = \"x.go\" }}]\n"
                ))
                .is_ok(),
                "{key}"
            );
        }
        for key in ["cmd+k", "ctrl+a>c"] {
            assert!(
                Manifest::parse(&format!(
                    "{luau}[contributes]\nkeybindings = [{{ key = \"{key}\", command = \"x.go\" }}]\n"
                ))
                .is_ok(),
                "{key}"
            );
        }
        assert!(
            wrong(&format!("{luau}[contributes]\nslots = [\"tabbar\"]\n"))
                .starts_with("8:10: `tabbar` is no slot: `pane-header`")
        );
        // The settings tab's pages, of Lokyr's own plugins alone.
        assert!(
            wrong(&format!(
                "{luau}[contributes]\npages = [{{ id = \"notes\", icon = \"gear\" }}]\n"
            ))
            .starts_with("8:10: the settings tab's pages are Lokyr's own plugins' alone")
        );
        assert!(
            wrong(&format!(
                "{luau}[contributes]\nconfig-schema = \"../x.json\"\n"
            ))
            .starts_with("8:17: `../x.json` is not a file of the package")
        );
        // A dependency's name and constraint, the API's constraint.
        assert!(
            wrong(&format!("{luau}[dependencies]\nThemes = \"^0.3\"\n"))
                .starts_with("8:1: `Themes` is not a plugin's name")
        );
        assert!(
            wrong(&format!(
                "{luau}[dependencies]\n\"lokyr/themes\" = \"newest\"\n"
            ))
            .starts_with("8:18: `newest` is not a version's constraint")
        );
        assert!(
            wrong(&luau.replace("^0.1", "one"))
                .starts_with("5:7: `one` is not a version's constraint")
        );
        // An activation of a slot that is none.
        assert!(
            wrong(&format!("{luau}[activation]\non = [\"slot:sidebar\"]\n"))
                .starts_with("8:7: `slot:sidebar` is not an activation")
        );
        // Commands of three parts, and namespaces of two, in `uses`.
        let manifest = Manifest::parse(&format!(
            "{luau}[uses]\ncommands = [\"search-plus.open.recent\", \"search-plus.open.*\"]\n[contributes]\nslots = [\"tab-bar\"]\n"
        ))
        .unwrap();
        assert_eq!(
            manifest.uses,
            ["search-plus.open.recent", "search-plus.open.*"]
        );
        assert_eq!(manifest.contributes.slots, ["tab-bar"]);
        // A built-in plugin contributes the app's commands.
        let builtin = "[plugin]\nname = \"lokyr/quick\"\nkind = \"builtin\"\nlicense = \"MIT\"\n[contributes]\ncommands = [{ name = \"window.toggle-quick\", title = \"Quick\" }]\n";
        assert!(Manifest::parse(builtin).is_ok());
    }

    #[test]
    fn lokyr_s_own_plugins_alone_start_off() {
        let builtin = |more: &str| {
            format!(
                "[plugin]\nname = \"lokyr/blocks\"\nkind = \"builtin\"\nlicense = \"MIT\"\n{more}"
            )
        };
        assert!(Manifest::parse(&builtin("")).unwrap().enabled_by_default);
        let off = Manifest::parse(&builtin("enabled-by-default = false\n")).unwrap();
        assert!(!off.enabled_by_default);
        let luau = "[plugin]\nname = \"acme/hello\"\nversion = \"1.0.0\"\nkind = \"luau\"\napi = \"^0.1\"\nlicense = \"MIT\"\nenabled-by-default = false\n";
        assert_eq!(
            Manifest::parse(luau).unwrap_err().to_string(),
            "7:22: `enabled-by-default` is Lokyr's own plugins' alone: a plugin that you install runs once installed"
        );
    }

    #[test]
    fn a_plugin_replaces_others_of_their_names_each_a_capability_never_itself_nor_the_plugins_page()
    {
        let wrong = |text: &str| Manifest::parse(text).unwrap_err().to_string();
        let plugin = |replaces: &str| {
            format!(
                "[plugin]\nname = \"acme/tabs-plus\"\nversion = \"1.0.0\"\nkind = \"luau\"\napi = \"^0.1\"\nlicense = \"MIT\"\nreplaces = {replaces}\n[capabilities]\nworkspace-write = true\n"
            )
        };
        // Each a capability after the table's, which the user grants.
        let manifest = Manifest::parse(&plugin(r#"["lokyr/tabs", "acme/bar"]"#)).unwrap();
        assert_eq!(
            manifest.capabilities,
            [
                Capability::WorkspaceWrite,
                Capability::Replaces("lokyr/tabs".to_owned()),
                Capability::Replaces("acme/bar".to_owned()),
            ]
        );
        assert_eq!(
            crate::capability_of("replaces:lokyr/tabs"),
            Some(Capability::Replaces("lokyr/tabs".to_owned()))
        );
        assert_eq!(crate::capability_of("replaces:Tabs"), None);
        // A name that is none, itself, the plugins' page, one twice.
        assert_eq!(
            wrong(&plugin(r#"["tabs"]"#)),
            "7:13: `tabs` is not a plugin's name, `owner/name`"
        );
        assert_eq!(
            wrong(&plugin(r#"["acme/tabs-plus"]"#)),
            "7:13: `acme/tabs-plus` does not replace itself"
        );
        assert_eq!(
            wrong(&plugin(r#"["lokyr/plugin-manager"]"#)),
            "7:13: no plugin replaces `lokyr/plugin-manager`, which turns the others on again"
        );
        assert_eq!(
            wrong(&plugin(r#"["lokyr/tabs", "lokyr/tabs"]"#)),
            "7:27: `lokyr/tabs` is named twice"
        );
        // Of the plugin's table alone, not of the capabilities'.
        assert!(
            wrong(&plugin("[]").replace("workspace-write = true", "replaces = [\"lokyr/tabs\"]"))
                .contains("a plugin names those that it replaces in `[plugin] replaces`")
        );
        // A built-in plugin replaces another of Lokyr's own.
        let builtin = "[plugin]\nname = \"lokyr/blocks\"\nkind = \"builtin\"\nlicense = \"MIT\"\nreplaces = [\"lokyr/command-header\"]\n";
        assert_eq!(
            Manifest::parse(builtin).unwrap().capabilities,
            [Capability::Replaces("lokyr/command-header".to_owned())]
        );
    }

    #[test]
    fn a_cycle_of_replacements_is_found_of_its_plugins_in_their_order_and_a_chain_is_none() {
        let replaces = |name: &str| vec![Capability::Replaces(name.to_owned())];
        let (a, b, c) = (replaces("acme/b"), replaces("acme/c"), replaces("acme/a"));
        let open = vec![Capability::Open];
        // A chain, `a` replacing `b` replacing `c`: no cycle.
        let chain = [
            ("acme/a", a.as_slice()),
            ("acme/b", b.as_slice()),
            ("acme/c", open.as_slice()),
        ];
        assert_eq!(replacement_cycle(&chain), None);
        // `c` replacing `a` closes it, of a plugin outside it first.
        let cycle = [
            ("acme/x", open.as_slice()),
            ("acme/a", a.as_slice()),
            ("acme/b", b.as_slice()),
            ("acme/c", c.as_slice()),
        ];
        assert_eq!(
            replacement_cycle(&cycle),
            Some(vec!["acme/a", "acme/b", "acme/c"])
        );
    }
}
