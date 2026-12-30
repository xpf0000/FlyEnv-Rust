#[cfg(target_os = "macos")]
pub mod command_env;
pub mod download;
pub mod service;

pub mod files;

pub mod package_manager;
pub mod user_config;
pub mod version_preferences;

pub mod language_projects;
pub mod node_package;
pub mod web_panel;

#[cfg(any(unix, windows))]
pub mod service_output;

#[cfg(unix)]
pub mod release_claim;

pub mod windows_installations;
