pub mod command;
pub mod discovery;
pub mod discovery_env;
#[cfg(target_os = "macos")]
pub mod fonts;
#[cfg(target_os = "macos")]
pub mod hardware;
#[cfg(any(target_os = "macos", target_os = "linux"))]
pub mod interfaces;
pub mod java;
#[cfg(target_os = "macos")]
pub mod macos_login;
pub mod paths;
pub mod process;
pub mod scan;
pub mod version_cache;

#[cfg(target_os = "macos")]
pub mod elevation;
#[cfg(any(target_os = "macos", target_os = "linux"))]
pub mod helper;

#[cfg(any(windows, test))]
pub mod windows_environment;
#[cfg(windows)]
pub mod windows_helper;
#[cfg(any(windows, test))]
mod windows_outcome;
#[cfg(any(windows, test))]
mod windows_paths;

#[cfg(any(windows, test))]
pub mod windows_link;

#[cfg(windows)]
pub mod windows_private;
