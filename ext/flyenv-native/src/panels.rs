//! Some dialogs request showHiddenFiles. NSH 0.8.1 exposes neither
//! this switch nor a native panel handle. Keep every other caller on NSH.
use nsh_core::{
    file_dialog::{OpenDialog, SaveDialog},
    prelude::{pick_paths, pick_save_path},
};
use std::path::PathBuf;

pub(super) async fn open(
    dialog: OpenDialog,
    show_hidden: Option<bool>,
) -> Result<Option<PathBuf>, String> {
    #[cfg(target_os = "macos")]
    if show_hidden == Some(true) {
        return mac::present(mac::Panel::Open(dialog)).await;
    }
    #[cfg(not(target_os = "macos"))]
    let _ = show_hidden;
    Ok(pick_paths(dialog)
        .await?
        .and_then(|paths| paths.into_iter().next()))
}

pub(super) fn config_dialog(suggested_name: &str, filter_extension: Option<&str>) -> SaveDialog {
    // This hint supplies a basename only. The system dialog owns destination selection.
    let name = suggested_name
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or("config.conf");
    let source = std::path::Path::new(name);
    let ext = source
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or("conf");
    let stem = source
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("config");
    // AppKit appends the filter extension to the name field when saving.
    let filename = if cfg!(target_os = "macos") {
        format!("{stem}-custom")
    } else {
        format!("{stem}-custom.{ext}")
    };
    // ConfSetup supplies an independent filter for project profiles.
    // The suggested name and the filter may have different extensions.
    let filter = filter_extension
        .filter(|value| !value.is_empty() && value.bytes().all(|c| c.is_ascii_alphanumeric()))
        .unwrap_or(ext);
    SaveDialog::new()
        .file_name(filename)
        .filter(nsh_core::file_dialog::FileFilter::new(
            "Config File",
            [filter],
        ))
}

pub(super) async fn save(
    dialog: SaveDialog,
    show_hidden: Option<bool>,
) -> Result<Option<PathBuf>, String> {
    #[cfg(target_os = "macos")]
    if show_hidden == Some(true) {
        return mac::present(mac::Panel::Save(dialog)).await;
    }
    #[cfg(not(target_os = "macos"))]
    let _ = show_hidden;
    pick_save_path(dialog).await
}

#[cfg(target_os = "macos")]
mod mac {
    use super::{OpenDialog, PathBuf, SaveDialog};
    use block2::RcBlock;
    use dispatch2::DispatchQueue;
    use futures_channel::oneshot;
    use objc2::{MainThreadMarker, rc::Retained};
    use objc2_app_kit::{NSApplication, NSModalResponseOK, NSOpenPanel, NSSavePanel};
    use objc2_foundation::{NSArray, NSString, NSURL};
    use std::cell::Cell;

    pub(super) enum Panel {
        Open(OpenDialog),
        Save(SaveDialog),
    }

    fn create(request: Panel, mtm: MainThreadMarker) -> Retained<NSSavePanel> {
        let panel = match request {
            Panel::Open(options) => {
                let open = NSOpenPanel::openPanel(mtm);
                open.setCanChooseFiles(options.picks_files());
                open.setCanChooseDirectories(options.picks_folders());
                open.setCanCreateDirectories(options.picks_folders());
                open.setAllowsMultipleSelection(false);
                if let Some(path) = options.directory {
                    let directory = NSString::from_str(&path.to_string_lossy());
                    open.setDirectoryURL(Some(&NSURL::fileURLWithPath_isDirectory(
                        &directory, true,
                    )));
                }
                open.into_super()
            }
            Panel::Save(options) => {
                let save = NSSavePanel::savePanel(mtm);
                save.setCanCreateDirectories(true);
                if let Some(name) = options.file_name {
                    save.setNameFieldStringValue(&NSString::from_str(&name));
                }
                let allowed: Vec<_> = nsh_core::file_dialog::extensions(&options.filters)
                    .iter()
                    .map(|ext| NSString::from_str(ext))
                    .collect();
                if !allowed.is_empty() {
                    // Same extension filter as NSH, including custom suffixes.
                    #[allow(
                        deprecated,
                        reason = "match NSH extension filters including custom suffixes"
                    )]
                    save.setAllowedFileTypes(Some(&NSArray::from_retained_slice(&allowed)));
                }
                save
            }
        };
        panel.setShowsHiddenFiles(true);
        panel
    }

    pub(super) async fn present(request: Panel) -> Result<Option<PathBuf>, String> {
        let (tx, rx) = oneshot::channel();
        DispatchQueue::main().exec_async(move || {
            let Some(mtm) = MainThreadMarker::new() else {
                return;
            };
            if tx.is_canceled() {
                return;
            }
            let app = NSApplication::sharedApplication(mtm);
            let window = app.mainWindow().filter(|w| {
                !app.isHidden() && w.isVisible() && !w.isMiniaturized() && w.screen().is_some()
            });
            let panel = create(request, mtm);
            let result = panel.clone();
            let reply = Cell::new(Some(tx));
            let done = RcBlock::new(move |response| {
                if let Some(tx) = reply.take() {
                    let path = if response == NSModalResponseOK {
                        result.URL().and_then(|url| url.to_file_path())
                    } else {
                        None
                    };
                    // A closed receiver means the requesting window was dismissed.
                    drop(tx.send(path));
                }
            });
            if let Some(window) = window {
                panel.beginSheetModalForWindow_completionHandler(&window, &done);
            } else {
                app.activate();
                panel.beginWithCompletionHandler(&done);
            }
        });
        rx.await
            .map_err(|_| "File dialog closed before returning its selection".to_string())
    }
}
