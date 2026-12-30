#[cfg(target_os = "macos")]
use std::path::PathBuf;

use nsh_core::prelude::*;

#[cfg(target_os = "macos")]
use crate::{context, failure};

#[cfg(target_os = "macos")]
pub(super) fn add_directories(paths: &[PathBuf]) -> Result<(), String> {
    context()?
        .add_selected_directories("httpserver", paths)
        .map_err(|error| failure(error.code, error.message))
}

#[derive(Clone, PartialEq, Props)]
pub struct HttpServeDropProps {
    /// The directory list and its empty state.
    pub children: Prop<Children>,
}

#[derive(Event)]
#[cfg_attr(
    not(target_os = "macos"),
    expect(
        dead_code,
        reason = "The desktop API is shared, only AppKit emits file events"
    )
)]
pub enum HttpServeDropEvent {
    /// The pointer entered or left with local files.
    #[args(dragging)]
    Highlight(bool),
    /// The attempted directory registration has settled.
    #[args(error)]
    Settled(Option<SharedString>),
}

/// Keep the container available to every desktop bundle. Only the AppKit
/// drop destination can register directories using a native file event.
#[component]
pub fn HttpServeDrop(props: HttpServeDropProps, cx: Scope<HttpServeDropEvent>) -> impl IntoElement {
    let container = view();
    #[cfg(not(target_os = "macos"))]
    let _ = cx;
    #[cfg(target_os = "macos")]
    let container = container
        .on_file_drag_enter(move |event: &FileDragEvent| {
            cx.emit(HttpServeDropEvent::Highlight(
                event.uris.iter().any(|uri| uri.starts_with("file:")),
            ));
        })
        .on_file_drag_leave(move || cx.emit(HttpServeDropEvent::Highlight(false)))
        .on_file_drop(move |event: &FileDropEvent| {
            cx.emit(HttpServeDropEvent::Highlight(false));
            let paths: Vec<PathBuf> = event
                .uris
                .iter()
                .filter_map(|uri| nsh_core::access::file_url_path(uri))
                .collect();
            if paths.is_empty() {
                return;
            }
            let worker = blocking(move || add_directories(&paths));
            spawn(async move {
                let result = worker.await.map_err(|error| failure("worker", error));
                let error = result
                    .and_then(|result| result)
                    .err()
                    .map(SharedString::from);
                cx.emit(HttpServeDropEvent::Settled(error));
            });
        });
    container.child(props.children)
}
