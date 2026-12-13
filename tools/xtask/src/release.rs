//! `cargo xtask release [<step>] <version>`: a candidate, `X.Y.Z-rc.N`, or
//! a release, `X.Y.Z`, of the crate's numbers, from the commit checked out,
//! which GitHub has, in steps that the CI runs apart and `just release`
//! runs in a row, `check`, `build` and `draft`, the maintainer publishing:
//!
//! - `check [--base <ref>]`, of no secret, as a release's pull request runs
//!   it: its notes and their listing, `CHANGELOG.md`'s section of the
//!   format that `check-changelog` checks, a release's pages of no mark of
//!   what no release has yet, the checkout as committed and on GitHub, the
//!   base's changes all in it, as the merge of `<base>`, `origin/main` by
//!   default, changes none of its files, the version not released, and the
//!   build's number, of the commit's moment, above
//!   the feeds' latest, as Sparkle tells a newer version by it: the feed
//!   of tests, if it is there, and the public one, the latest release's
//!   asset, of which a feed's first release goes `--without-feed`; of no
//!   version, the crate's, as `build`'s;
//! - `build`, of the signing identity and Apple's notary: the bundle built
//!   as that version, through `LOKYR_RELEASE`, its number checked again,
//!   the binary's dSYM of the binary's UUID, the bill of materials, and the
//!   DMG, the bundle and the image notarized and stapled, all in
//!   `target/releases/<version>`;
//! - `draft`, of the EdDSA key: the draft, `v<version>`, of the commit, a
//!   candidate's a pre-release, in place of a draft of that tag, never of a
//!   published release, of the DMG, the dSYM and the bill, its notes
//!   `docs/releases/<X.Y.Z>.md`; the DMG in the feed of tests, if it is
//!   there; a release's DMG in the public feed, its deltas and the appcast
//!   assets of the draft, which the site serves once the release is the
//!   latest; a release's Homebrew cask, of the DMG's SHA-256; and
//!   `target/releases/<version>/draft.md`, the draft's address, the DMG's
//!   size and the deltas', which the CI tells the release's pull request;
//! - `publish [--target <commit>] [--built <commit>] [--rehearsal]`: the
//!   draft, a draft alone, of the commit `<built>` if given, as the head
//!   that the release's pull request built, and of its DMG, and of its
//!   appcast of a release; moved to `<target>`, as the merge of the
//!   release's pull request, and published, its tag made there, a release
//!   the latest; a rehearsal's a pre-release, never the latest, so that the
//!   feed, the site and the updates keep the latest release; a release's
//!   candidates' drafts left deleted.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

use anyhow::{Context, Result, bail, ensure};
use serde::Deserialize;

use crate::{bundle, cask, feed, sbom, sparkle};

/// The repository of the releases.
const REPOSITORY: &str = "sephiroth74/lokyr";

/// The feed's appcast, relative to the workspace root.
const APPCAST: &str = "private/feed/appcast.xml";

/// What `release` takes.
const USAGE: &str = "release takes a step, `check`, `build`, `draft` or `publish`, if one alone, the version, X.Y.Z-rc.N or X.Y.Z (the crate's of `check` and `build` without one), and `--without-feed`; `check` takes `--base <ref>`; `publish` takes `--target <commit>`, `--built <commit>` and `--rehearsal`";

/// The branch whose changes a release's head must hold, of `check` without
/// `--base`: the releases' own.
const BASE: &str = "origin/main";

pub fn run(args: impl Iterator<Item = String>) -> Result<ExitCode> {
    let args: Vec<String> = args.collect();
    let Options {
        step,
        version,
        without_feed,
        base,
        target,
        built,
        rehearsal,
    } = parse(&args, env!("CARGO_PKG_VERSION"))?;
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .context("the workspace's root")?;
    // The version is of the crate's numbers, as the build takes it.
    bundle::version::version(env!("CARGO_PKG_VERSION"), Some(&version), 0)
        .map_err(anyhow::Error::msg)?;
    let release = Release {
        root,
        version,
        without_feed,
        base: base.unwrap_or_else(|| BASE.to_owned()),
        target,
        built,
        rehearsal,
    };
    match step {
        Some(Step::Check) => release.check()?,
        Some(Step::Build) => release.build()?,
        Some(Step::Draft) => release.draft()?,
        Some(Step::Publish) => release.publish()?,
        None => {
            release.check()?;
            release.build()?;
            release.draft()?;
        }
    }
    Ok(ExitCode::SUCCESS)
}

/// A step of a release.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Step {
    Check,
    Build,
    Draft,
    Publish,
}

/// What `release` was asked.
#[derive(Debug, PartialEq, Eq)]
struct Options {
    /// The step, if one alone.
    step: Option<Step>,
    /// The version.
    version: String,
    /// Whether it goes without the feed, as a feed's first release.
    without_feed: bool,
    /// The branch whose changes `check` asks the head to hold, if given.
    base: Option<String>,
    /// The commit that `publish` moves the draft to.
    target: Option<String>,
    /// The commit that the draft that `publish` publishes must be of.
    built: Option<String>,
    /// Whether `publish` rehearses, of a pre-release never the latest.
    rehearsal: bool,
}

/// What `args` ask: of `check` and `build` without a version, the crate's,
/// `crate_version`; `--base` of `check` alone, or of every step in a row;
/// `--target`, `--built` and `--rehearsal` of `publish` alone.
fn parse(args: &[String], crate_version: &str) -> Result<Options> {
    let (step, rest) = match args.first().map(String::as_str) {
        Some("check") => (Some(Step::Check), &args[1..]),
        Some("build") => (Some(Step::Build), &args[1..]),
        Some("draft") => (Some(Step::Draft), &args[1..]),
        Some("publish") => (Some(Step::Publish), &args[1..]),
        _ => (None, args),
    };
    let publishing = step == Some(Step::Publish);
    let checking = matches!(step, None | Some(Step::Check));
    let mut version = None;
    let mut without_feed = false;
    let mut base = None;
    let mut target = None;
    let mut built = None;
    let mut rehearsal = false;
    let mut rest = rest.iter();
    while let Some(arg) = rest.next() {
        match arg.as_str() {
            "--without-feed" => without_feed = true,
            flag @ ("--target" | "--built") if publishing => {
                let commit = rest
                    .next()
                    .with_context(|| format!("{USAGE}: `{flag}` of no commit"))?;
                ensure!(
                    !commit.is_empty() && commit.bytes().all(|byte| byte.is_ascii_hexdigit()),
                    "{USAGE}: `{commit}` is no commit's hash"
                );
                let place = if flag == "--target" {
                    &mut target
                } else {
                    &mut built
                };
                *place = Some(commit.to_owned());
            }
            "--base" if checking => {
                let branch = rest
                    .next()
                    .with_context(|| format!("{USAGE}: `--base` of no branch"))?;
                ensure!(is_branch(branch), "{USAGE}: `{branch}` is no branch's name");
                base = Some(branch.to_owned());
            }
            "--rehearsal" if publishing => rehearsal = true,
            other if other.starts_with('-') || version.is_some() => bail!("{USAGE}, not `{other}`"),
            other => version = Some(other.to_owned()),
        }
    }
    let version = match (version, step) {
        (Some(version), _) => version,
        (None, Some(Step::Check | Step::Build)) => crate_version.to_owned(),
        (None, _) => bail!("{USAGE}"),
    };
    Ok(Options {
        step,
        version,
        without_feed,
        base,
        target,
        built,
        rehearsal,
    })
}

/// Whether `name` is a branch's name that git reads as one, never as an
/// option: of letters, digits, `/`, `.`, `_` and `-`, not from `-`.
fn is_branch(name: &str) -> bool {
    !name.is_empty()
        && !name.starts_with('-')
        && name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"/._-".contains(&byte))
}

/// A release, or a candidate, of its version, from the workspace at
/// `root`.
struct Release {
    root: PathBuf,
    version: String,
    without_feed: bool,
    /// The branch whose changes the head must hold, as `check` asks.
    base: String,
    /// The commit that `publish` moves the draft to.
    target: Option<String>,
    /// The commit that the draft that `publish` publishes must be of.
    built: Option<String>,
    /// Whether `publish` rehearses, of a pre-release never the latest.
    rehearsal: bool,
}

impl Release {
    /// Its tag, `v<version>`.
    fn tag(&self) -> String {
        format!("v{}", self.version)
    }

    /// Whether it is a candidate, of a suffix.
    fn is_candidate(&self) -> bool {
        self.version.contains('-')
    }

    /// The folder of its assets, `target/releases/<version>`.
    fn out(&self) -> PathBuf {
        self.root.join("target/releases").join(&self.version)
    }

    /// Its DMG, which `build` makes.
    fn dmg(&self) -> PathBuf {
        self.root
            .join("target")
            .join(format!("{}-{}.dmg", bundle::NAME, self.version))
    }

    /// Its dSYM's archive, which `build` makes.
    fn symbols(&self) -> PathBuf {
        self.out()
            .join(format!("{}-{}.dSYM.zip", bundle::NAME, self.version))
    }

    /// Its bill of materials, which `build` makes.
    fn bill(&self) -> PathBuf {
        self.out()
            .join(format!("{}-{}.cdx.json", bundle::NAME, self.version))
    }

    /// Its notes, `docs/releases/<X.Y.Z>.md`.
    fn notes(&self) -> PathBuf {
        self.root
            .join("docs/releases")
            .join(format!("{}.md", feed::release_of(&self.version)))
    }

    /// The commit checked out, as GitHub has it.
    fn commit(&self) -> Result<String> {
        Ok(output(
            Command::new("git")
                .args(["rev-parse", "HEAD"])
                .current_dir(&self.root),
            "reading the commit",
        )?
        .trim()
        .to_owned())
    }

    /// The feeds' appcasts, the tests' if it is there and the public one,
    /// as one text; none of neither. Fails as the public one's fetch does.
    fn appcasts(&self) -> Result<Option<String>> {
        let appcasts: Vec<String> = fs::read_to_string(self.root.join(APPCAST))
            .ok()
            .into_iter()
            .chain(feed::published_appcast(&self.root)?)
            .collect();
        Ok((!appcasts.is_empty()).then(|| appcasts.join("\n")))
    }

    /// What a release takes before anything is built, of no secret.
    fn check(&self) -> Result<()> {
        epoch_unset(std::env::var_os("SOURCE_DATE_EPOCH").as_deref())?;
        let notes = self.notes();
        ensure!(
            notes.is_file(),
            "{} is not there: write the release's notes first",
            notes.display()
        );
        let release = feed::release_of(&self.version);
        let listed = fs::read_to_string(self.root.join("docs/releases/README.md"))
            .context("reading docs/releases/README.md")?;
        ensure!(
            lists_notes(&listed, release),
            "docs/releases/README.md does not list {release}'s notes: add `- [{release}]({release}.md), <date>: <what it brought>` at the top of its list"
        );
        let changelog =
            fs::read_to_string(self.root.join("CHANGELOG.md")).context("reading CHANGELOG.md")?;
        ensure!(
            crate::changelog::has_release(&changelog, release),
            "CHANGELOG.md has no `## [{release}] - YYYY-MM-DD`: move its Unreleased entries there first"
        );
        crate::changelog::check(&changelog).map_err(anyhow::Error::msg)?;
        // A release's pages tell what it has as released: a candidate's keep
        // their marks, as the release is still to come.
        if !self.is_candidate() {
            let left = crate::since::left(&self.root)?;
            ensure!(
                left.is_empty(),
                "these still say `not released yet`: {}; run `cargo xtask since {}` first, in the commit that prepares the release",
                left.join(", "),
                self.version
            );
        }
        let changed = output(
            Command::new("git")
                .args(["status", "--porcelain"])
                .current_dir(&self.root),
            "reading the checkout's state",
        )?;
        ensure!(
            changed.trim().is_empty(),
            "the checkout has changes: a release is of a commit, as it is"
        );
        holds_base(&self.root, &self.base)?;
        let commit = self.commit()?;
        ensure!(
            Command::new("gh")
                .args(["api", "--silent"])
                .arg(format!("repos/{REPOSITORY}/commits/{commit}"))
                .status()
                .is_ok_and(|status| status.success()),
            "GitHub does not have the commit {commit}: push it first"
        );
        // A draft, as the CI's, which the release's draft replaces, may be
        // there; a published release may not.
        let tag = self.tag();
        if let Some(viewed) = release_of(&tag)? {
            ensure!(
                viewed.is_draft,
                "{tag} has a release on GitHub already: release another version"
            );
        }
        // The number that the build will take, of the commit's moment.
        let number: u64 = bundle::version::stamp(bundle::build_moment(&self.root)?)
            .parse()
            .context("the build's number")?;
        above_the_feed(number, self.appcasts()?.as_deref(), self.without_feed)?;
        println!("release: {tag} of {commit}, build {number}, passes its checks");
        Ok(())
    }

    /// The bundle, the DMG, the dSYM and the bill, of the signing identity
    /// and Apple's notary.
    fn build(&self) -> Result<()> {
        epoch_unset(std::env::var_os("SOURCE_DATE_EPOCH").as_deref())?;
        let root = &self.root;
        status(
            Command::new(env!("CARGO"))
                .args(["xtask", "bundle", "--identity", "release"])
                .env("LOKYR_RELEASE", &self.version)
                .current_dir(root),
            "building the bundle",
        )?;
        let app = root.join("target").join(format!("{}.app", bundle::NAME));
        let info = fs::read_to_string(app.join("Contents/Info.plist"))
            .context("reading the Info.plist")?;
        // A release is of the release's identity alone, never a
        // development's bundle.
        let identifier = plist_string(&info, "CFBundleIdentifier");
        ensure!(
            identifier == Some(bundle::IDENTIFIER),
            "the bundle is of {identifier:?}, not a release's {}",
            bundle::IDENTIFIER
        );
        let number: u64 = plist_string(&info, "CFBundleVersion")
            .and_then(|number| number.parse().ok())
            .context("the bundle's CFBundleVersion")?;
        above_the_feed(number, self.appcasts()?.as_deref(), self.without_feed)?;
        let out = self.out();
        if out.exists() {
            fs::remove_dir_all(&out).with_context(|| format!("removing {}", out.display()))?;
        }
        fs::create_dir_all(&out).with_context(|| format!("making {}", out.display()))?;
        let dsym = root
            .join("target/release")
            .join(format!("{}.dSYM", bundle::EXECUTABLE));
        let binary = app.join("Contents/MacOS").join(bundle::EXECUTABLE);
        let (dsym_uuid, binary_uuid) = (uuid(&dsym)?, uuid(&binary)?);
        ensure!(
            dsym_uuid == binary_uuid,
            "{} is of {dsym_uuid}, not of the bundle's binary, {binary_uuid}",
            dsym.display()
        );
        status(
            Command::new("ditto")
                .args(["-c", "-k", "--keepParent"])
                .arg(&dsym)
                .arg(self.symbols()),
            "zipping the dSYM",
        )?;
        let crates = sbom::crates(root)?;
        fs::write(
            self.bill(),
            serde_json::to_string_pretty(&sbom::bill(&self.version, &crates, sparkle::VERSION))?,
        )
        .context("writing the bill of materials")?;
        status(
            Command::new(env!("CARGO"))
                .args(["xtask", "dmg"])
                .current_dir(root),
            "building the DMG",
        )?;
        let dmg = self.dmg();
        ensure!(dmg.is_file(), "{} is not there", dmg.display());
        println!(
            "release: {}'s DMG, dSYM and bill, of build {number}, in {}",
            self.tag(),
            out.display()
        );
        Ok(())
    }

    /// The draft of the release, of what `build` made, of the EdDSA key.
    fn draft(&self) -> Result<()> {
        let root = &self.root;
        let (dmg, symbols, bill) = (self.dmg(), self.symbols(), self.bill());
        for asset in [&dmg, &symbols, &bill] {
            ensure!(
                asset.is_file(),
                "{} is not there: run `cargo xtask release build {}` first",
                asset.display(),
                self.version
            );
        }
        let commit = self.commit()?;
        let tag = self.tag();
        self.replace_draft()?;
        status(
            Command::new("gh").args(draft_arguments(
                &self.version,
                &commit,
                &self.notes(),
                &[dmg.clone(), symbols, bill],
            )),
            "making the draft of the release",
        )?;
        // The feed of tests, of the maintainer's Mac alone.
        if root.join(APPCAST).is_file() {
            status(
                Command::new(env!("CARGO"))
                    .args(["xtask", "feed", "add"])
                    .arg(&dmg)
                    .current_dir(root),
                "adding the DMG to the feed of tests",
            )?;
        }
        // A candidate stays out of the public feed and has no cask: Homebrew
        // takes the releases alone.
        if self.is_candidate() {
            self.summarize(&dmg, &[])?;
            println!(
                "release: {tag}'s draft is on GitHub, of {commit}; publish it, then `git fetch --tags`"
            );
            return Ok(());
        }
        let previous = feed::published_appcast(root)?;
        let published = feed::publish(root, &dmg, previous.as_deref())?;
        status(
            Command::new("gh")
                .args(["release", "upload", &tag, "--repo", REPOSITORY])
                .args(&published.deltas)
                .arg(&published.appcast),
            "uploading the deltas and the appcast to the draft",
        )?;
        for written in cask::write(root, &self.version, None)? {
            println!("release: the cask, {}", written.display());
        }
        self.summarize(&dmg, &published.deltas)?;
        println!(
            "release: {tag}'s draft is on GitHub, of {commit}, of its appcast; publish it, then deploy the site, `git fetch --tags`, and push the tap's cask"
        );
        Ok(())
    }

    /// Deletes the draft of the release's tag, if any, which a new draft
    /// replaces, as a pull request's new commit drafts the release again;
    /// fails of a published release of that tag.
    fn replace_draft(&self) -> Result<()> {
        let tag = self.tag();
        let Some(viewed) = release_of(&tag)? else {
            return Ok(());
        };
        ensure!(
            viewed.is_draft,
            "{tag} is released already: release another version"
        );
        println!("release: replacing {tag}'s draft");
        status(
            Command::new("gh").args(["release", "delete", &tag, "--repo", REPOSITORY, "--yes"]),
            "deleting the release's former draft",
        )
    }

    /// Deletes the drafts of the release's candidates, `v<version>-rc.N`,
    /// that a pull request in draft made and no one published; told and
    /// passed over of a failure, as the release is out.
    fn delete_candidates_drafts(&self) {
        let listed = output(
            Command::new("gh")
                .args(["release", "list", "--repo", REPOSITORY, "--limit", "100"])
                .args(["--json", "tagName,isDraft"])
                .args(["--jq", ".[] | select(.isDraft) | .tagName"]),
            "listing the drafts",
        );
        let listed = match listed {
            Ok(listed) => listed,
            Err(error) => {
                eprintln!("release: the candidates' drafts are left: {error:#}");
                return;
            }
        };
        let drafts: Vec<&str> = listed.lines().map(str::trim).collect();
        for tag in candidates_of(&drafts, &self.version) {
            match status(
                Command::new("gh").args(["release", "delete", tag, "--repo", REPOSITORY, "--yes"]),
                "deleting a candidate's draft",
            ) {
                Ok(()) => println!("release: {tag}'s draft deleted"),
                Err(error) => eprintln!("release: {tag}'s draft is left: {error:#}"),
            }
        }
    }

    /// Writes `draft.md` beside the release's assets: the draft's address,
    /// the size of its `dmg` and of its `deltas`, which the CI tells the
    /// release's pull request.
    fn summarize(&self, dmg: &Path, deltas: &[PathBuf]) -> Result<()> {
        let tag = self.tag();
        let address = output(
            Command::new("gh")
                .args(["release", "view", &tag, "--repo", REPOSITORY])
                .args(["--json", "url", "--jq", ".url"]),
            "reading the draft's address",
        )?;
        let deltas: Vec<(String, u64)> = deltas
            .iter()
            .map(|delta| {
                let name = delta
                    .file_name()
                    .map_or_default(|name| name.to_string_lossy().into_owned());
                (name, bundle::size_of(delta))
            })
            .collect();
        let text = summary(&tag, address.trim(), bundle::size_of(dmg), &deltas);
        let file = self.out().join("draft.md");
        fs::write(&file, text).with_context(|| format!("writing {}", file.display()))
    }

    /// The draft, a draft alone, of the built commit if told and of its
    /// assets, moved to the target if any, and published, its tag made
    /// there: a candidate a pre-release, a release the latest; a
    /// rehearsal's a pre-release, never the latest. A release published at
    /// the target already passes, unchanged, as a publishing run again
    /// after a later step failed.
    fn publish(&self) -> Result<()> {
        let tag = self.tag();
        let viewed = release_of(&tag)?
            .with_context(|| format!("{tag} has no draft: draft the release first"))?;
        if !viewed.is_draft && self.target.as_deref() == Some(viewed.target_commitish.as_str()) {
            println!(
                "release: {tag} is published already, at {}: nothing to do",
                viewed.target_commitish
            );
            return Ok(());
        }
        publishable(
            &viewed,
            &self.version,
            self.built.as_deref(),
            self.target.as_deref(),
        )?;
        if let Some(target) = &self.target {
            status(
                Command::new("gh")
                    .args(["release", "edit", &tag, "--repo", REPOSITORY])
                    .args(["--target", target]),
                "moving the draft to its commit",
            )?;
        }
        let mut command = Command::new("gh");
        command.args([
            "release",
            "edit",
            &tag,
            "--repo",
            REPOSITORY,
            "--draft=false",
        ]);
        command.args(publish_flags(self.is_candidate(), self.rehearsal));
        status(&mut command, "publishing the release")?;
        // A rehearsal's leaves the real release's candidates as they are.
        if !self.is_candidate() && !self.rehearsal {
            self.delete_candidates_drafts();
        }
        println!(
            "release: {tag} published{}",
            if self.rehearsal {
                ", a rehearsal's pre-release"
            } else {
                ""
            }
        );
        Ok(())
    }
}

/// The release of `tag` on GitHub, as [`Viewed`] tells it; none where
/// GitHub has none of that tag. Fails of `gh`'s other failures, as of the
/// network, rather than take them for no release.
fn release_of(tag: &str) -> Result<Option<Viewed>> {
    let told = Command::new("gh")
        .args(["release", "view", tag, "--repo", REPOSITORY])
        .args(["--json", "isDraft,targetCommitish,assets"])
        .output()
        .context("running gh")?;
    viewed_of(
        told.status.success(),
        &String::from_utf8_lossy(&told.stdout),
        &String::from_utf8_lossy(&told.stderr),
    )
}

/// The release that `gh release view` told, of whether it `succeeded`, its
/// `stdout` and its `stderr`, as [`release_of`] gives it.
fn viewed_of(succeeded: bool, stdout: &str, stderr: &str) -> Result<Option<Viewed>> {
    if succeeded {
        return serde_json::from_str(stdout)
            .map(Some)
            .context("reading what GitHub tells of the release");
    }
    ensure!(
        stderr.trim() == "release not found",
        "asking GitHub for the release failed: {}",
        stderr.trim()
    );
    Ok(None)
}

/// What `gh release view --json isDraft,targetCommitish,assets` tells of
/// a release.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Viewed {
    is_draft: bool,
    /// The commit that it was drafted of, or moved to.
    target_commitish: String,
    assets: Vec<Asset>,
}

/// A release's asset, of its name.
#[derive(Debug, Deserialize)]
struct Asset {
    name: String,
}

/// Whether `viewed`, the release `version`'s, may be published: a draft,
/// of the commit `built` if told, which `target` stands for once a former
/// publishing moved it there, and of its DMG, and of its appcast of a
/// release, which its `draft` uploads last, so that a draft of a former
/// push, or of a `draft` that failed or runs still, is refused.
fn publishable(
    viewed: &Viewed,
    version: &str,
    built: Option<&str>,
    target: Option<&str>,
) -> Result<()> {
    let tag = format!("v{version}");
    ensure!(
        viewed.is_draft,
        "{tag} is no draft: published already, or of no draft"
    );
    let of = viewed.target_commitish.as_str();
    if let Some(built) = built {
        ensure!(
            of == built || Some(of) == target,
            "{tag}'s draft is of {of}, not of {built}, the head that the release built: \
             its `build` and `draft` of the head are left to run, or ran of a former push; \
             run them again, then publish"
        );
    }
    let has = |name: &str| viewed.assets.iter().any(|asset| asset.name == name);
    let dmg = format!("{}-{version}.dmg", bundle::NAME);
    let mut wanted = vec![dmg.as_str()];
    if !version.contains('-') {
        wanted.push("appcast.xml");
    }
    let missing: Vec<&str> = wanted.into_iter().filter(|name| !has(name)).collect();
    ensure!(
        missing.is_empty(),
        "{tag}'s draft lacks {}: its `draft` failed, or runs still; run it again, then publish",
        missing.join(" and ")
    );
    Ok(())
}

/// The tags of `tags` that are candidates of the release `version`,
/// `v<version>-rc.N`.
fn candidates_of<'a>(tags: &[&'a str], version: &str) -> Vec<&'a str> {
    let prefix = format!("v{version}-rc.");
    tags.iter()
        .copied()
        .filter(|tag| {
            tag.strip_prefix(&prefix).is_some_and(|number| {
                !number.is_empty() && number.bytes().all(|byte| byte.is_ascii_digit())
            })
        })
        .collect()
}

/// The flags of `gh release edit` that publish a release: a rehearsal's a
/// pre-release that is never the latest, a candidate a pre-release, a
/// release the latest.
fn publish_flags(candidate: bool, rehearsal: bool) -> &'static [&'static str] {
    match (rehearsal, candidate) {
        (true, _) => &["--prerelease", "--latest=false"],
        (false, true) => &["--prerelease"],
        (false, false) => &["--latest"],
    }
}

/// The draft's summary, in Markdown, of its `tag`, its `address`, its DMG's
/// size `dmg` and its `deltas`, each of its name and size.
fn summary(tag: &str, address: &str, dmg: u64, deltas: &[(String, u64)]) -> String {
    let mut text = format!(
        "**{tag}** is drafted: [its draft]({address}).\n\n- The DMG: {}.\n",
        bundle::megabytes(dmg)
    );
    if deltas.is_empty() {
        text.push_str("- No deltas: a candidate stays out of the public feed.\n");
    } else {
        text.push_str(&format!("- {} deltas:\n", deltas.len()));
        for (name, size) in deltas {
            text.push_str(&format!("  - `{name}`, {}\n", bundle::megabytes(*size)));
        }
    }
    text
}

/// Whether `list`, the release notes' list, `docs/releases/README.md`'s,
/// has an item that links the notes of `release`.
fn lists_notes(list: &str, release: &str) -> bool {
    let link = format!("- [{release}]({release}.md)");
    list.lines()
        .any(|line| line.trim_start().starts_with(&link))
}

/// Fails where `SOURCE_DATE_EPOCH` is set, to `epoch`, which would give the
/// build its number in place of the commit's.
fn epoch_unset(epoch: Option<&std::ffi::OsStr>) -> Result<()> {
    ensure!(
        epoch.is_none(),
        "SOURCE_DATE_EPOCH is set, which would give the build its number in place of the commit's: unset it"
    );
    Ok(())
}

/// Fails unless the build's `number` is above the latest of the feed's
/// `appcast`, as Sparkle tells a newer version by it; or where the feed is
/// not there, or tells no number, unless `without_feed`, as a feed's
/// first release.
fn above_the_feed(number: u64, appcast: Option<&str>, without_feed: bool) -> Result<()> {
    match appcast.and_then(latest_build) {
        Some(latest) => ensure!(
            number > latest,
            "the build's number, {number}, is not above the feed's latest, {latest}: build the release of a commit of its own, after its last candidate's"
        ),
        None => ensure!(
            without_feed,
            "the feed, {APPCAST}, is not there or tells no build's number, against which the release's must be checked: `--without-feed` releases without it, as a feed's first release"
        ),
    }
    Ok(())
}

/// The arguments of `gh` that make the draft of `version`'s release, of
/// `commit`, its notes of the file `notes`, with `assets`: a candidate's is
/// a pre-release.
fn draft_arguments(version: &str, commit: &str, notes: &Path, assets: &[PathBuf]) -> Vec<String> {
    let mut arguments = vec![
        "release".to_owned(),
        "create".to_owned(),
        format!("v{version}"),
        "--repo".to_owned(),
        REPOSITORY.to_owned(),
        "--draft".to_owned(),
        "--target".to_owned(),
        commit.to_owned(),
        "--title".to_owned(),
        format!("{} {version}", bundle::NAME),
        "--notes-file".to_owned(),
        notes.display().to_string(),
    ];
    if version.contains("-rc.") {
        arguments.push("--prerelease".to_owned());
    }
    arguments.extend(assets.iter().map(|asset| asset.display().to_string()));
    arguments
}

/// The string of `key` in the plist's `text`, as the bundle writes it.
fn plist_string<'a>(text: &'a str, key: &str) -> Option<&'a str> {
    let after = text.split_once(&format!("<key>{key}</key>"))?.1;
    let value = after.trim_start().strip_prefix("<string>")?;
    value.split_once("</string>").map(|(value, _)| value)
}

/// The highest build's number of the appcast's `text`, its items'
/// `sparkle:version`.
fn latest_build(text: &str) -> Option<u64> {
    text.split("<sparkle:version>")
        .skip(1)
        .filter_map(|rest| rest.split_once("</sparkle:version>")?.0.trim().parse().ok())
        .max()
}

/// The UUID of the arm64 code of the binary or the dSYM at `path`, as
/// `dwarfdump --uuid` tells it.
fn uuid(path: &Path) -> Result<String> {
    let told = output(
        Command::new("dwarfdump").arg("--uuid").arg(path),
        &format!("reading the UUID of {}", path.display()),
    )?;
    arm64_uuid(&told).with_context(|| format!("dwarfdump told no arm64 UUID of {}", path.display()))
}

/// The UUID of the arm64 code of `dwarfdump --uuid`'s `told`.
fn arm64_uuid(told: &str) -> Option<String> {
    told.lines().find_map(|line| {
        let rest = line.strip_prefix("UUID: ")?;
        let (uuid, rest) = rest.split_once(' ')?;
        rest.starts_with("(arm64)").then(|| uuid.to_owned())
    })
}

/// Fails unless the head of the repository at `root` holds every change of
/// `base`: unless the merge of `base` into it gives its own tree, so that
/// the merge of the release's pull request publishes what the release
/// built. A merge of no change to the files, as of a fix that the head
/// holds of another merge, passes; one that conflicts fails.
fn holds_base(root: &Path, base: &str) -> Result<()> {
    let git = || {
        let mut git = Command::new("git");
        git.current_dir(root);
        git
    };
    let merged = git()
        .args(["merge-tree", "--write-tree", "--no-messages", base, "HEAD"])
        .output()
        .with_context(|| format!("merging {base} into the head"))?;
    let tree = String::from_utf8_lossy(&merged.stdout)
        .lines()
        .next()
        .unwrap_or_default()
        .to_owned();
    // A conflict, as a failure, ends of 1: its merge tells its tree first.
    let written = !tree.is_empty() && tree.bytes().all(|byte| byte.is_ascii_hexdigit());
    match (merged.status.code(), written) {
        (Some(0), true) => {}
        (Some(1), true) => bail!(
            "{base} holds changes that the head lacks, which conflict with it: merge {base} into the release's branch first (`git merge {base}`), then push it"
        ),
        _ => bail!(
            "merging {base} into the head failed: {}{}",
            String::from_utf8_lossy(&merged.stderr).trim(),
            if base == BASE {
                "; fetch it first (`git fetch origin main`), or name another with `--base`"
            } else {
                ""
            }
        ),
    }
    let own = output(
        git().args(["rev-parse", "HEAD^{tree}"]),
        "reading the head's tree",
    )?;
    if tree == own.trim() {
        return Ok(());
    }
    let changed = output(
        git().args(["diff", "--name-only", "HEAD", &tree, "--"]),
        "reading what the merge changes",
    )?;
    let changed: Vec<&str> = changed.lines().collect();
    bail!(
        "{base} holds changes that the head lacks, of {}: merge {base} into the release's branch first (`git merge {base}`), then push it",
        changed.join(", ")
    )
}

/// Runs `command`, which `what` describes, and fails if it fails.
fn status(command: &mut Command, what: &str) -> Result<()> {
    let status = command.status().with_context(|| what.to_owned())?;
    if !status.success() {
        bail!("{what} failed: {status}");
    }
    Ok(())
}

/// Runs `command`, which `what` describes, and gives its output; fails if
/// it fails.
fn output(command: &mut Command, what: &str) -> Result<String> {
    let output = command.output().with_context(|| what.to_owned())?;
    if !output.status.success() {
        bail!(
            "{what} failed: {}: {}",
            output.status,
            String::from_utf8_lossy(&output.stderr)
        );
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_release_s_candidates_are_told_by_their_tags() {
        let tags = [
            "v1.6.0-rc.1",
            "v1.6.0-rc.12",
            "v1.6.0",
            "v1.6.0-rc.",
            "v1.6.0-rc.2x",
            "v1.60.0-rc.1",
        ];
        assert_eq!(
            candidates_of(&tags, "1.6.0"),
            ["v1.6.0-rc.1", "v1.6.0-rc.12"]
        );
        assert!(candidates_of(&tags, "1.7.0").is_empty());
    }

    #[test]
    fn a_rehearsal_is_never_the_latest() {
        assert_eq!(publish_flags(false, false), ["--latest"]);
        assert_eq!(publish_flags(true, false), ["--prerelease"]);
        assert_eq!(
            publish_flags(false, true),
            ["--prerelease", "--latest=false"]
        );
        assert_eq!(
            publish_flags(true, true),
            ["--prerelease", "--latest=false"]
        );
    }

    #[test]
    fn the_draft_s_summary_tells_its_address_and_sizes() {
        let text = summary(
            "v1.6.0",
            "https://github.com/o/r/releases/tag/untagged-1",
            19_200_000,
            &[("Lokyr2-1.delta".to_owned(), 2_500_000)],
        );
        assert!(text.contains(
            "**v1.6.0** is drafted: [its draft](https://github.com/o/r/releases/tag/untagged-1)"
        ));
        assert!(text.contains("- The DMG: 19.2 MB."));
        assert!(text.contains("- 1 deltas:\n  - `Lokyr2-1.delta`, 2.5 MB"));
        assert!(summary("v1.6.0-rc.1", "a", 1, &[]).contains("No deltas"));
    }

    #[test]
    fn a_release_takes_a_step_alone_or_all_of_them_and_check_the_crate_s_version() {
        let args =
            |text: &str| -> Vec<String> { text.split_whitespace().map(str::to_owned).collect() };
        let options = |step, version: &str, without_feed| Options {
            step,
            version: version.to_owned(),
            without_feed,
            base: None,
            target: None,
            built: None,
            rehearsal: false,
        };
        assert_eq!(
            parse(&args("1.6.0"), "1.6.0").unwrap(),
            options(None, "1.6.0", false)
        );
        assert_eq!(
            parse(&args("check"), "1.6.0").unwrap(),
            options(Some(Step::Check), "1.6.0", false)
        );
        assert_eq!(
            parse(&args("build 1.6.0-rc.1 --without-feed"), "1.6.0").unwrap(),
            options(Some(Step::Build), "1.6.0-rc.1", true)
        );
        // A step of no version but `check` and `build`, and anything else,
        // refused.
        assert_eq!(
            parse(&args("build"), "1.6.0").unwrap(),
            options(Some(Step::Build), "1.6.0", false)
        );
        assert_eq!(
            parse(
                &args("publish 1.6.0 --target 0123abcd --rehearsal"),
                "1.6.0"
            )
            .unwrap(),
            Options {
                target: Some("0123abcd".to_owned()),
                rehearsal: true,
                ..options(Some(Step::Publish), "1.6.0", false)
            }
        );
        assert_eq!(
            parse(
                &args("publish 1.6.0 --target 0123abcd --built 4567ef"),
                "1.6.0"
            )
            .unwrap()
            .built,
            Some("4567ef".to_owned())
        );
        assert!(parse(&args("publish 1.6.0 --built"), "1.6.0").is_err());
        assert!(parse(&args("draft 1.6.0 --built 4567ef"), "1.6.0").is_err());
        assert!(parse(&args("publish 1.6.0 --target"), "1.6.0").is_err());
        assert!(parse(&args("publish 1.6.0 --target main;rm"), "1.6.0").is_err());
        assert!(parse(&args("draft 1.6.0 --rehearsal"), "1.6.0").is_err());
        assert!(parse(&args("draft"), "1.6.0").is_err());
        assert!(parse(&args(""), "1.6.0").is_err());
        assert!(parse(&args("1.6.0 1.6.1"), "1.6.0").is_err());
        assert!(parse(&args("check --fast"), "1.6.0").is_err());
        // `check`'s base, of every step in a row too, a branch's name alone.
        assert_eq!(
            parse(&args("check --base origin/test/main"), "1.6.0")
                .unwrap()
                .base,
            Some("origin/test/main".to_owned())
        );
        assert_eq!(
            parse(&args("1.6.0 --base origin/main"), "1.6.0")
                .unwrap()
                .base,
            Some("origin/main".to_owned())
        );
        assert!(parse(&args("build --base origin/main"), "1.6.0").is_err());
        assert!(parse(&args("check --base"), "1.6.0").is_err());
        assert!(parse(&args("check --base --upload-pack=x"), "1.6.0").is_err());
        assert!(parse(&args("check --base main;rm"), "1.6.0").is_err());
    }

    /// A repository of the test's, of a branch `main`, which goes with it.
    struct Repository(PathBuf);

    impl Repository {
        fn new(test: &str) -> Self {
            let path =
                std::env::temp_dir().join(format!("lokyr-xtask-{test}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&path);
            fs::create_dir_all(&path).unwrap();
            let repository = Self(path);
            repository.git(&["init", "-q", "-b", "main"]);
            repository
        }

        /// Runs git of `args`, of none of the machine's own settings.
        fn git(&self, args: &[&str]) {
            let status = Command::new("git")
                .args(args)
                .current_dir(&self.0)
                .env("GIT_CONFIG_GLOBAL", "/dev/null")
                .env("GIT_CONFIG_NOSYSTEM", "1")
                .env("GIT_AUTHOR_NAME", "Test")
                .env("GIT_AUTHOR_EMAIL", "test@example.com")
                .env("GIT_COMMITTER_NAME", "Test")
                .env("GIT_COMMITTER_EMAIL", "test@example.com")
                .status()
                .unwrap();
            assert!(status.success(), "git {args:?}");
        }

        /// Commits `text` as the file `name`.
        fn commit(&self, name: &str, text: &str) {
            fs::write(self.0.join(name), text).unwrap();
            self.git(&["add", name]);
            self.git(&["commit", "-q", "-m", name]);
        }

        /// Merges `branch` into the branch checked out, of a merge commit.
        fn merge(&self, branch: &str) {
            self.git(&["merge", "-q", "--no-ff", "--no-edit", branch]);
        }
    }

    impl Drop for Repository {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn a_release_holds_every_change_of_its_base_but_its_merges() {
        let repository = Repository::new("base");
        repository.commit("README.md", "1.8.0\n");
        repository.git(&["checkout", "-q", "-b", "release/1.8.1"]);
        repository.commit("CHANGELOG.md", "1.8.1\n");
        // A base that the head holds whole.
        holds_base(&repository.0, "main").unwrap();
        // A fix of the docs merged into both: the base's merge commit is not
        // the head's, and its files are.
        repository.git(&["checkout", "-q", "-b", "hotfix/docs", "main"]);
        repository.commit("docs.md", "fixed\n");
        repository.git(&["checkout", "-q", "main"]);
        repository.merge("hotfix/docs");
        repository.git(&["checkout", "-q", "release/1.8.1"]);
        repository.merge("hotfix/docs");
        holds_base(&repository.0, "main").unwrap();
        // A fix merged into the base alone: told, of its file.
        repository.git(&["checkout", "-q", "-b", "hotfix/post", "main"]);
        repository.commit("post.md", "a post\n");
        repository.git(&["checkout", "-q", "main"]);
        repository.merge("hotfix/post");
        repository.git(&["checkout", "-q", "release/1.8.1"]);
        let told = holds_base(&repository.0, "main").unwrap_err().to_string();
        assert!(
            told.contains("main holds changes that the head lacks, of post.md")
                && told.contains("git merge main"),
            "{told}"
        );
        // Merged into the head, it passes.
        repository.merge("main");
        holds_base(&repository.0, "main").unwrap();
        // A change of the base that conflicts with the head's: told.
        repository.git(&["checkout", "-q", "main"]);
        repository.commit("CHANGELOG.md", "1.8.0's fix\n");
        repository.git(&["checkout", "-q", "release/1.8.1"]);
        let told = holds_base(&repository.0, "main").unwrap_err().to_string();
        assert!(told.contains("which conflict with it"), "{told}");
        // A base that is not there: told, as git tells it.
        let told = holds_base(&repository.0, "origin/none")
            .unwrap_err()
            .to_string();
        assert!(
            told.starts_with("merging origin/none into the head failed"),
            "{told}"
        );
    }

    #[test]
    fn gh_s_failure_is_told_apart_from_no_release() {
        let told =
            r#"{"assets":[{"name":"Lokyr-1.6.0.dmg"}],"isDraft":true,"targetCommitish":"abc"}"#;
        let viewed = viewed_of(true, told, "").unwrap().unwrap();
        assert!(viewed.is_draft);
        assert_eq!(viewed.target_commitish, "abc");
        assert_eq!(viewed.assets[0].name, "Lokyr-1.6.0.dmg");
        assert!(
            viewed_of(false, "", "release not found\n")
                .unwrap()
                .is_none()
        );
        assert!(viewed_of(false, "", "HTTP 502: Bad Gateway").is_err());
        assert!(viewed_of(false, "", "error connecting to api.github.com").is_err());
    }

    #[test]
    fn a_draft_of_another_commit_or_of_no_feed_is_not_published() {
        let viewed = |draft: bool, of: &str, assets: &[&str]| Viewed {
            is_draft: draft,
            target_commitish: of.to_owned(),
            assets: assets
                .iter()
                .map(|name| Asset {
                    name: (*name).to_owned(),
                })
                .collect(),
        };
        let whole = ["Lokyr-1.6.0.dmg", "appcast.xml", "Lokyr-1.6.0.dSYM.zip"];
        // The built head's draft, of its DMG and appcast.
        assert!(publishable(&viewed(true, "b", &whole), "1.6.0", Some("b"), Some("m")).is_ok());
        // Moved to the merge already, by a former publishing that failed
        // after.
        assert!(publishable(&viewed(true, "m", &whole), "1.6.0", Some("b"), Some("m")).is_ok());
        // Of a former push.
        let stale = publishable(&viewed(true, "a", &whole), "1.6.0", Some("b"), Some("m"))
            .unwrap_err()
            .to_string();
        assert!(stale.contains("is of a, not of b"), "{stale}");
        // Of no appcast: its `draft` failed or runs still.
        let partial = publishable(
            &viewed(true, "b", &["Lokyr-1.6.0.dmg"]),
            "1.6.0",
            Some("b"),
            None,
        )
        .unwrap_err()
        .to_string();
        assert!(partial.contains("lacks appcast.xml"), "{partial}");
        assert!(
            publishable(&viewed(true, "b", &[]), "1.6.0", None, None)
                .unwrap_err()
                .to_string()
                .contains("lacks Lokyr-1.6.0.dmg and appcast.xml")
        );
        // A candidate has no feed; of no built commit told, by hand, any.
        assert!(
            publishable(
                &viewed(true, "x", &["Lokyr-1.6.0-rc.1.dmg"]),
                "1.6.0-rc.1",
                None,
                None
            )
            .is_ok()
        );
        // Published already.
        assert!(publishable(&viewed(false, "b", &whole), "1.6.0", Some("b"), None).is_err());
    }

    #[test]
    fn the_notes_list_names_a_release_of_its_item() {
        let list = "# Release notes\n\n- [1.2.0](1.2.0.md), 16 November 2026: themes.\n- [1.1.0](1.1.0.md), 14 November 2026: settings.\n";
        assert!(lists_notes(list, "1.2.0"));
        assert!(lists_notes(list, "1.1.0"));
        assert!(!lists_notes(list, "1.3.0"));
        assert!(!lists_notes("See [1.2.0](1.2.0.md).", "1.2.0"));
    }

    #[test]
    fn the_feed_s_latest_build_is_its_highest_number() {
        let appcast = "<item><sparkle:version>202611021148</sparkle:version></item>\
            <item><sparkle:version>202611030900</sparkle:version></item>\
            <item><sparkle:version>202611011000</sparkle:version></item>";
        assert_eq!(latest_build(appcast), Some(202_611_030_900));
        assert_eq!(latest_build("<rss></rss>"), None);
    }

    #[test]
    fn a_release_is_above_the_feed_s_latest_or_told_to_go_without_it() {
        let appcast = "<item><sparkle:version>202611021148</sparkle:version></item>";
        assert!(above_the_feed(202_611_021_200, Some(appcast), false).is_ok());
        // The last candidate's own number.
        assert!(above_the_feed(202_611_021_148, Some(appcast), false).is_err());
        // No feed, or none of a number: refused, unless told.
        assert!(above_the_feed(202_611_021_200, None, false).is_err());
        assert!(above_the_feed(202_611_021_200, Some("<rss></rss>"), false).is_err());
        assert!(above_the_feed(202_611_021_200, None, true).is_ok());
        // Told, a number below the feed's latest is still refused.
        assert!(above_the_feed(202_611_021_100, Some(appcast), true).is_err());
    }

    #[test]
    fn a_release_refuses_a_source_date_epoch_left_set() {
        assert!(epoch_unset(None).is_ok());
        assert!(epoch_unset(Some(std::ffi::OsStr::new("1793625907"))).is_err());
    }

    #[test]
    fn the_plist_gives_its_strings() {
        let plist = "<dict>\n\t<key>CFBundleShortVersionString</key>\n\t<string>0.3.0</string>\n\
            \t<key>CFBundleVersion</key>\n\t<string>202611021148</string>\n</dict>";
        assert_eq!(plist_string(plist, "CFBundleVersion"), Some("202611021148"));
        assert_eq!(
            plist_string(plist, "CFBundleShortVersionString"),
            Some("0.3.0")
        );
        assert_eq!(plist_string(plist, "Missing"), None);
    }

    #[test]
    fn dwarfdump_s_uuid_of_arm64_is_read() {
        let told = "UUID: 0D7C1F2A-0000-1111-2222-333344445555 (arm64) target/release/lokyr.dSYM/Contents/Resources/DWARF/lokyr\n";
        assert_eq!(
            arm64_uuid(told).as_deref(),
            Some("0D7C1F2A-0000-1111-2222-333344445555")
        );
        assert_eq!(arm64_uuid("UUID: AAAA (x86_64) lokyr\n"), None);
    }

    #[test]
    fn a_candidate_s_draft_is_a_pre_release_and_a_release_s_is_not() {
        let assets = [PathBuf::from("target/Lokyr-0.3.0-rc.1.dmg")];
        let notes = Path::new("docs/releases/0.3.0.md");
        let candidate = draft_arguments("0.3.0-rc.1", "abc123", notes, &assets);
        assert_eq!(candidate[..3], ["release", "create", "v0.3.0-rc.1"]);
        assert!(candidate.contains(&"--draft".to_owned()));
        assert!(candidate.contains(&"--prerelease".to_owned()));
        assert!(candidate.contains(&"abc123".to_owned()));
        assert_eq!(candidate.last().unwrap(), "target/Lokyr-0.3.0-rc.1.dmg");
        let release = draft_arguments("0.3.0", "abc123", notes, &assets);
        assert!(!release.contains(&"--prerelease".to_owned()));
        assert!(release.contains(&"Lokyr 0.3.0".to_owned()));
    }
}
