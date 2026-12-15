use std::path::PathBuf;

use nsh_core::prelude::*;

use crate::{context, failure};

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
pub enum HttpServeDropEvent {
    /// The pointer entered or left with local files.
    #[args(dragging)]
    Highlight(bool),
    /// The attempted directory registration has settled.
    #[args(error)]
    Settled(Option<SharedString>),
}

/// The AppKit drop destination. Only a native file event supplies new paths.
#[component]
pub fn HttpServeDrop(props: HttpServeDropProps, cx: Scope<HttpServeDropEvent>) -> impl IntoElement {
    view()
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
        })
        .child(props.children)
}
