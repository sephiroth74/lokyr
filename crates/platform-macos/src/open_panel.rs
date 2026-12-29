//! The open panel, a sheet on a window, of files of some extensions,
//! several chosen at once, which tells the files that the user chose, or
//! none; or of a folder or a file, one, which tells it, or none.

use std::path::{Path, PathBuf};
use std::rc::Weak;

use block2::RcBlock;
use lokyr_platform_core::{AppEvent, SavePanelId};
use objc2::MainThreadMarker;
use objc2::rc::Retained;
use objc2_app_kit::{NSModalResponse, NSModalResponseOK, NSOpenPanel, NSSavePanel, NSWindow};
use objc2_foundation::{NSArray, NSString, NSURL};
use objc2_uniform_type_identifiers::UTType;

use crate::shared::{Pending, Shared};

/// Opens the open panel on `window`, of the files of `extensions`, several
/// chosen at once, of `message` over it, whose end posts
/// [`AppEvent::FilesChosen`].
pub(crate) fn begin(
    mtm: MainThreadMarker,
    window: &NSWindow,
    (extensions, message): (&[&str], &str),
    shared: Weak<Shared>,
) {
    let panel = NSOpenPanel::openPanel(mtm);
    panel.setMessage(Some(&NSString::from_str(message)));
    panel.setCanChooseFiles(true);
    panel.setCanChooseDirectories(false);
    panel.setAllowsMultipleSelection(true);
    allow(&panel, extensions.iter().copied());
    let shown = panel.clone();
    let completion = RcBlock::new(move |response: NSModalResponse| {
        let paths: Vec<PathBuf> = if response == NSModalResponseOK {
            let urls = shown.URLs();
            (0..urls.count())
                .filter_map(|index| urls.objectAtIndex(index).path())
                .map(|path| PathBuf::from(path.to_string()))
                .collect()
        } else {
            Vec::new()
        };
        if let Some(shared) = shared.upgrade() {
            shared.post(Pending::App(AppEvent::FilesChosen(paths)));
        }
    });
    panel.beginSheetModalForWindow_completionHandler(window, &completion);
}

/// Lets `panel` choose the files of `extensions` alone, or any of none.
fn allow<'a>(panel: &NSOpenPanel, extensions: impl Iterator<Item = &'a str>) {
    let kinds: Vec<_> = extensions
        .filter_map(|extension| UTType::typeWithFilenameExtension(&NSString::from_str(extension)))
        .collect();
    if !kinds.is_empty() {
        panel.setAllowedContentTypes(&NSArray::from_retained_slice(&kinds));
    }
}

/// Opens the open panel of a folder on `window`, or of a file of the
/// extensions `files` where given, of any file where it names none, one
/// chosen, which shows `start` first, of `message` over it, whose end posts
/// [`AppEvent::SavePanelClosed`] of `id`; returns the panel, a save panel
/// to AppKit, which ends its sheet alike.
pub(crate) fn begin_one(
    mtm: MainThreadMarker,
    window: &NSWindow,
    (files, start, message): (Option<&[String]>, Option<&Path>, &str),
    shared: Weak<Shared>,
    id: SavePanelId,
) -> Retained<NSSavePanel> {
    let panel = NSOpenPanel::openPanel(mtm);
    panel.setMessage(Some(&NSString::from_str(message)));
    panel.setCanChooseFiles(files.is_some());
    panel.setCanChooseDirectories(files.is_none());
    panel.setAllowsMultipleSelection(false);
    panel.setCanCreateDirectories(files.is_none());
    allow(&panel, files.unwrap_or_default().iter().map(String::as_str));
    if let Some(start) = start.and_then(Path::to_str) {
        let url = NSURL::fileURLWithPath_isDirectory(&NSString::from_str(start), true);
        panel.setDirectoryURL(Some(&url));
    }
    let shown = panel.clone();
    let completion = RcBlock::new(move |response: NSModalResponse| {
        let path = (response == NSModalResponseOK)
            .then(|| shown.URL())
            .flatten()
            .and_then(|url| url.path())
            .map(|path| PathBuf::from(path.to_string()));
        if let Some(shared) = shared.upgrade() {
            shared.post(Pending::App(AppEvent::SavePanelClosed { panel: id, path }));
        }
    });
    panel.beginSheetModalForWindow_completionHandler(window, &completion);
    Retained::into_super(panel)
}
