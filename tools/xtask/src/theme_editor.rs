//! What the site's Theme Editor loads, which `cargo xtask site` writes into
//! the site: `themes.wasm`, the app's own parser and rules of the themes,
//! `crates/themes-web` built for the browser; `themes.json`, the text of each
//! theme that the app holds, by its name; and `licenses.txt`, the notices of
//! the crates in the module and of the themes, beside `rust-std.html`, the
//! standard library's.
//!
//! `cargo xtask check-theme-editor` writes them into the target's
//! `theme-editor` folder and checks them: of `expected.json`, every token's
//! color of each theme as the app resolves it from its file, `node --test`
//! runs the tests of the site's `theme-editor` against the module; then the
//! app resolves the themes that the page made there, the files of the folder
//! `made`, each of the colors that `made.json` tells the page showed.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

use anyhow::{Context, Result, bail, ensure};
use cargo_metadata::MetadataCommand;
use lokyr_kernel::themes::{self, Theme};
use lokyr_plugin_sdk::theme::rules::{self, Rgba};
use lokyr_plugin_sdk::theme::{ThemeColor, builtin};
use serde_json::json;

use crate::sbom;

/// The module's crate, its file as Cargo names it, and Cargo's profile and
/// Rust's target of it.
const PACKAGE: &str = "lokyr-themes-web";
const ARTIFACT: &str = "lokyr_themes_web.wasm";
const PROFILE: &str = "web";
const TARGET: &str = "wasm32-unknown-unknown";

/// The most bytes of the module, which every reader of the page downloads:
/// one past them fails the build, so that its growth is a choice.
const MOST_BYTES: u64 = 560 * 1024;

/// The page's scripts and their tests, relative to the workspace root.
const SOURCES: &str = "site/theme-editor";

/// `cargo xtask check-theme-editor`.
pub(crate) fn run(mut args: impl Iterator<Item = String>) -> Result<ExitCode> {
    if let Some(arg) = args.next() {
        bail!("check-theme-editor takes no argument, not `{arg}`");
    }
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .context("the workspace's root")?;
    let out = target(&root)?.join("theme-editor");
    let held = write(&root, &out)?;
    let expected = serde_json::to_vec(&expected(&held)?)?;
    fs::write(out.join("expected.json"), expected).context("writing the app's colors")?;
    let made = out.join("made");
    if made.exists() {
        fs::remove_dir_all(&made).with_context(|| format!("removing {}", made.display()))?;
    }
    let status = Command::new("node")
        .args(["--test", "--test-reporter=spec"])
        .args(
            [
                "themes", "preview", "zones", "edit", "formulas", "fields", "library", "list",
                "editor",
            ]
            .map(|name| root.join(SOURCES).join(format!("{name}.test.mjs"))),
        )
        .env("LOKYR_THEME_EDITOR", &out)
        .status()
        .context("running `node`, which checks the Theme Editor's scripts")?;
    ensure!(status.success(), "the Theme Editor's tests failed");
    let count = check_made(&made, &out.join("made.json"), &held)?;
    println!("theme-editor: {count} themes made by the page, each as the app resolves it");
    Ok(ExitCode::SUCCESS)
}

/// Checks that each theme that the page made, a file of the folder `made`,
/// is in the app, installed in the themes' folder, as the page showed it, as
/// `shown` tells: its name, its variant and every color; of the themes that
/// the app holds, of the folder `held`. Returns how many there are.
fn check_made(made: &Path, shown: &Path, held: &Path) -> Result<usize> {
    let shown: BTreeMap<String, serde_json::Value> = serde_json::from_slice(
        &fs::read(shown).with_context(|| format!("reading {}", shown.display()))?,
    )?;
    let builtins = [builtin::light(), builtin::dark()];
    for (file, shown) in &shown {
        let installed = themes::themes_of(&made.join(file)).map_err(anyhow::Error::from)?;
        let [(name, _)] = installed.as_slice() else {
            bail!("{file} is {} themes", installed.len());
        };
        let theme = themes::resolve(name, Some(made), Some(held), &builtins)
            .with_context(|| format!("resolving {file}"))?
            .theme;
        let tokens: BTreeMap<String, ThemeColor> = rules::resolve(&theme.terminal, &theme.tokens)
            .into_iter()
            .map(|(token, color)| (token, in_bytes(color)))
            .collect();
        let resolved = json!({
            "name": theme.name,
            "variant": theme.variant,
            "terminal": theme.terminal,
            "tokens": tokens,
        });
        ensure!(
            &resolved == shown,
            "{file}: the app resolves it as {resolved}, and the page showed {shown}"
        );
    }
    ensure!(!shown.is_empty(), "the page's tests made no theme");
    Ok(shown.len())
}

/// `color` of its components' nearest bytes.
fn in_bytes(color: Rgba) -> ThemeColor {
    let byte = |component: f32| (component.clamp(0.0, 1.0) * 255.0).round() as u8;
    ThemeColor {
        red: byte(color.red),
        green: byte(color.green),
        blue: byte(color.blue),
        alpha: byte(color.alpha),
    }
}

/// Writes what the page loads into `out`. Returns the folder of the themes
/// that the app holds, their files as the bundle has them.
pub(crate) fn write(root: &Path, out: &Path) -> Result<PathBuf> {
    fs::create_dir_all(out).with_context(|| format!("making {}", out.display()))?;
    let target = target(root)?;
    let module = module(root, &target)?;
    let size = fs::metadata(&module)
        .with_context(|| format!("reading {}", module.display()))?
        .len();
    ensure!(
        size <= MOST_BYTES,
        "the Theme Editor's module is {size} bytes, more than {MOST_BYTES}"
    );
    fs::copy(&module, out.join("themes.wasm"))
        .with_context(|| format!("copying {}", module.display()))?;

    let work = target.join("theme-editor-held");
    let count = crate::themes::write(root, &work)?;
    let held = work.join("themes");
    let texts = texts(&held)?;
    ensure!(
        texts.len() == count,
        "{} themes of {count} in {}",
        texts.len(),
        held.display()
    );
    fs::write(out.join("themes.json"), serde_json::to_vec(&texts)?)
        .context("writing the themes' texts")?;

    let crates = work.join("crates");
    crate::licenses::write_of(
        root,
        &sbom::crates_of(root, &[PACKAGE], TARGET)?,
        "the Theme Editor's module",
        &crates,
    )?;
    write_licenses(root, &crates, &work.join("licenses/themes"), out)?;
    println!("theme-editor: a module of {size} bytes, {count} themes");
    Ok(held)
}

/// The folder of Cargo's target.
fn target(root: &Path) -> Result<PathBuf> {
    let metadata = MetadataCommand::new()
        .manifest_path(root.join("Cargo.toml"))
        .no_deps()
        .other_options(vec!["--locked".to_owned()])
        .exec()
        .context("running `cargo metadata`")?;
    Ok(metadata.target_directory.into_std_path_buf())
}

/// Builds the module into the target's folder `target`: its file.
fn module(root: &Path, target: &Path) -> Result<PathBuf> {
    // The target's standard library, which rustup adds: no part of
    // `rust-toolchain.toml`'s, as nothing else builds for it.
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_owned());
    let library = Command::new(&rustc)
        .args(["--print", "target-libdir", "--target", TARGET])
        .current_dir(root)
        .output()
        .with_context(|| format!("running `{rustc}`"))?;
    ensure!(
        library.status.success(),
        "`{rustc} --print target-libdir` failed"
    );
    ensure!(
        Path::new(String::from_utf8_lossy(&library.stdout).trim()).is_dir(),
        "the site's Theme Editor is built for the browser, a target that this toolchain lacks: `rustup target add {TARGET}` adds it"
    );
    let status = Command::new(env!("CARGO"))
        .args(["build", "--quiet", "--locked", "--package", PACKAGE])
        .args(["--target", TARGET, "--profile", PROFILE])
        .current_dir(root)
        .status()
        .context("running `cargo build`")?;
    ensure!(
        status.success(),
        "building the Theme Editor's module failed"
    );
    Ok(target.join(TARGET).join(PROFILE).join(ARTIFACT))
}

/// The texts of the themes' files of `folder`, by their names.
fn texts(folder: &Path) -> Result<BTreeMap<String, String>> {
    let mut texts = BTreeMap::new();
    for entry in fs::read_dir(folder).with_context(|| format!("reading {}", folder.display()))? {
        let path = entry?.path();
        let name = path
            .file_stem()
            .and_then(|stem| stem.to_str())
            .with_context(|| format!("{}'s name", path.display()))?
            .to_owned();
        let text =
            fs::read_to_string(&path).with_context(|| format!("reading {}", path.display()))?;
        texts.insert(name, text);
    }
    Ok(texts)
}

/// Each theme as the app resolves it, the built-in ones and those of the
/// folder `held`, by its name: its variant and its tokens' colors, their
/// components from 0 to 1.
fn expected(held: &Path) -> Result<BTreeMap<String, serde_json::Value>> {
    let builtins = [builtin::light(), builtin::dark()];
    let mut names: Vec<String> = texts(held)?.into_keys().collect();
    names.extend(builtins.iter().map(|theme| theme.name.clone()));
    names
        .into_iter()
        .map(|name| {
            let Theme {
                variant,
                terminal,
                tokens,
                ..
            } = themes::resolve(&name, None, Some(held), &builtins)
                .with_context(|| format!("resolving {name}"))?
                .theme;
            let colors: BTreeMap<String, [f32; 4]> = rules::resolve(&terminal, &tokens)
                .into_iter()
                .map(|(token, color)| (token, [color.red, color.green, color.blue, color.alpha]))
                .collect();
            Ok((name, json!({"variant": variant, "tokens": colors})))
        })
        .collect()
}

/// Writes into `out` the notices of the module's crates, of the folder
/// `crates`, and of the themes, of the folder `held`, as one text, each file
/// under its name; the standard library's, a page, beside it.
fn write_licenses(root: &Path, crates: &Path, held: &Path, out: &Path) -> Result<()> {
    let mut text = String::from(
        "The Theme Editor of lokyr.dev holds Lokyr's own code, code of other projects and\n\
         the themes of a collection. These are their licenses and notices.\n",
    );
    let read = |path: &Path| {
        fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))
    };
    let mut add = |title: &str, notice: &str| {
        let _ = write!(
            text,
            "\n\n{}\n{title}\n{}\n\n{}\n",
            "=".repeat(80),
            "=".repeat(80),
            notice.trim_end()
        );
    };
    add("Lokyr", &read(&root.join("LICENSE"))?);
    for (folder, title) in [(crates, "themes.wasm"), (held, "themes.json")] {
        for path in files(folder)? {
            let name = path.strip_prefix(folder)?.display().to_string();
            let title = format!("{title}: {name}");
            if path
                .extension()
                .is_some_and(|extension| extension == "html")
            {
                let page = format!("{}.html", sbom::STD);
                fs::copy(&path, out.join(&page))
                    .with_context(|| format!("copying {}", path.display()))?;
                add(&title, &format!("In {page}, beside this file."));
            } else {
                add(&title, &read(&path)?);
            }
        }
    }
    fs::write(out.join("licenses.txt"), text).context("writing the Theme Editor's licenses")
}

/// The files of `folder` and of the folders in it, a folder's own first, the
/// index, `README.md`, before the others.
fn files(folder: &Path) -> Result<Vec<PathBuf>> {
    let mut own = Vec::new();
    let mut folders = Vec::new();
    for entry in fs::read_dir(folder).with_context(|| format!("reading {}", folder.display()))? {
        let path = entry?.path();
        if path.is_dir() {
            folders.push(path);
        } else {
            own.push(path);
        }
    }
    own.sort_by_key(|path| (!path.ends_with("README.md"), path.clone()));
    folders.sort();
    for folder in folders {
        own.extend(files(&folder)?);
    }
    Ok(own)
}
