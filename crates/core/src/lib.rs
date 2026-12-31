#[cfg(unix)]
pub mod command_env;
#[cfg(any(unix, windows))]
pub mod desktop_store;
pub mod download;
pub mod service;

pub mod files;

#[cfg(unix)]
pub use files as service_files;
#[cfg(windows)]
#[path = "files/service_windows.rs"]
pub mod service_files;

pub mod package_manager;
pub mod user_config;
pub mod version_preferences;

pub mod language_projects;
pub mod node_package;
pub mod web_panel;

#[cfg(any(unix, windows))]
pub mod service_output;

pub mod release_claim;

pub mod windows_installations;
