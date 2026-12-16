//! The open panel, a sheet on a window, of files of some extensions,
//! several chosen at once, which tells the files that the user chose, or
//! none; or of a folder, which tells the folder, or none.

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
    let kinds: Vec<_> = extensions
        .iter()
        .filter_map(|extension| UTType::typeWithFilenameExtension(&NSString::from_str(extension)))
        .collect();
    if !kinds.is_empty() {
        panel.setAllowedContentTypes(&NSArray::from_retained_slice(&kinds));
    }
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

/// Opens the open panel of a folder on `window`, one chosen, which shows
/// `start` first, of `message` over it, whose end posts
/// [`AppEvent::SavePanelClosed`] of `id`; returns the panel, a save panel
/// to AppKit, which ends its sheet alike.
pub(crate) fn begin_folder(
    mtm: MainThreadMarker,
    window: &NSWindow,
    (start, message): (Option<&Path>, &str),
    shared: Weak<Shared>,
    id: SavePanelId,
) -> Retained<NSSavePanel> {
    let panel = NSOpenPanel::openPanel(mtm);
    panel.setMessage(Some(&NSString::from_str(message)));
    panel.setCanChooseFiles(false);
    panel.setCanChooseDirectories(true);
    panel.setAllowsMultipleSelection(false);
    panel.setCanCreateDirectories(true);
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
