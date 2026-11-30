//! `sleip gc`: the packages of the store that the lockfile does not name
//! removed, and what an install that stopped left there, under the store's
//! lock, the packages of themes that an older Sleip locked taken out of the
//! lockfile and `plugins.toml` first; refused of a lockfile that does not read, whose packages it could
//! not tell, and of none while the store holds packages, as the store is
//! every config folder's.

use std::collections::BTreeSet;

use lokyr_pkg_model::lock::Lock;
use lokyr_pkg_model::store::Digest;
use serde_json::json;

use super::{bytes_text, size_of};
use crate::output::Out;
use crate::paths::Paths;
use crate::store_lock;

/// Collects the store of `paths`, as `out` tells.
pub fn gc(paths: &Paths, out: Out) -> Result<(), String> {
    let _held = store_lock::lock(paths, out)?;
    let mut lock = Lock::read(&paths.lock()).map_err(|error| error.to_string())?;
    if let Some(lock) = lock.as_mut().filter(|lock| !lock.skipped.is_empty()) {
        forget_skipped(paths, lock, out)?;
    }
    let named: BTreeSet<Digest> = lock
        .iter()
        .flat_map(|lock| lock.packages.values())
        .filter_map(|locked| locked.checksum)
        .collect();
    let store = &paths.store;
    let (mut collected, mut freed) = (0_u64, 0_u64);
    let digests = store
        .digests()
        .map_err(|error| format!("{} cannot be read: {error}", store.root().display()))?;
    // The store is every config folder's: of no lockfile here, as of
    // another `XDG_CONFIG_HOME` than the one that installed, its packages
    // may be another lockfile's.
    if lock.is_none() && !digests.is_empty() {
        return Err(format!(
            "there is no lockfile at {}, and the store, which every config folder shares, holds {} packages that another one may name: nothing is removed",
            paths.lock().display(),
            digests.len()
        ));
    }
    for digest in digests.into_iter().filter(|digest| !named.contains(digest)) {
        let bytes = size_of(&store.folder(&digest));
        store
            .remove(&digest)
            .map_err(|error| format!("{digest} cannot be removed: {error}"))?;
        collected += 1;
        freed += bytes;
        out.tell(
            "collected",
            json!({ "digest": digest.to_string(), "bytes": bytes }),
            &format!("Removed {digest}, {}", bytes_text(bytes)),
        );
    }
    // What an install that stopped left, as no other Sleip unpacks now.
    if let Ok(entries) = std::fs::read_dir(store.root()) {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            let left = name.starts_with(".unpack-") || name.starts_with(".stale-");
            if left && entry.file_type().is_ok_and(|kind| kind.is_dir()) {
                let bytes = size_of(&entry.path());
                std::fs::remove_dir_all(entry.path())
                    .map_err(|error| format!("{name} cannot be removed: {error}"))?;
                collected += 1;
                freed += bytes;
                out.tell(
                    "collected",
                    json!({ "leftover": name, "bytes": bytes }),
                    &format!("Removed {name}, left by an install that stopped"),
                );
            }
        }
    }
    let summary = if collected == 0 {
        "Nothing to remove.".to_owned()
    } else {
        format!("Removed {collected}, {}.", bytes_text(freed))
    };
    out.tell(
        "done",
        json!({ "collected": collected, "bytes": freed }),
        &summary,
    );
    Ok(())
}

/// Takes the packages of themes that an older Sleip locked, which no Lokyr
/// reads since 1.2, out of `lock`, then out of `plugins.toml`, in place,
/// and writes the lockfile, as `out` tells: their packages in the store
/// then go as the lockfile names them no more. One that a plugin needs
/// stays, as the lockfile would not read without it, and a note tells the
/// plugin to remove first.
fn forget_skipped(paths: &Paths, lock: &mut Lock, out: Out) -> Result<(), String> {
    let needed = lock.skipped_needed();
    for (name, by) in &needed {
        let text = format!(
            "{name}, a package of themes that Sleip no longer holds, stays, as {by} needs it: `sleip remove {by}` first"
        );
        out.tell("note", json!({ "message": text }), &format!("{text}."));
    }
    let forgotten: Vec<String> = lock
        .skipped
        .keys()
        .filter(|name| !needed.contains_key(*name))
        .cloned()
        .collect();
    if forgotten.is_empty() {
        return Ok(());
    }
    let list_path = paths.list();
    match std::fs::read_to_string(&list_path) {
        Ok(text) => {
            let mut document: toml_edit::DocumentMut = text
                .parse()
                .map_err(|error| format!("{}: {error}", list_path.display()))?;
            let mut edited = false;
            if let Some(plugins) = document
                .get_mut("plugins")
                .and_then(toml_edit::Item::as_table_like_mut)
            {
                for name in &forgotten {
                    edited |= plugins.remove(name).is_some();
                }
            }
            if edited {
                lokyr_pkg_model::write_whole(&list_path, &document.to_string()).map_err(
                    |error| format!("{} cannot be written: {error}", list_path.display()),
                )?;
            }
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => return Err(format!("{} cannot be read: {error}", list_path.display())),
    }
    for name in &forgotten {
        lock.skipped.remove(name);
    }
    lock.write(&paths.lock())
        .map_err(|error| format!("{} cannot be written: {error}", paths.lock().display()))?;
    for name in &forgotten {
        out.tell(
            "removed",
            json!({ "name": name, "kind": "themes" }),
            &format!("Removed {name}, a package of themes that Sleip no longer holds."),
        );
    }
    Ok(())
}
