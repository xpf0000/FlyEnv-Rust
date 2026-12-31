//! Download, verification and atomic installation under module-supplied policy.
mod http;
mod network;
pub use network::{NetworkProfile, client_builder, package_environment, proxy_environment};
mod task;

pub use flyenv_module_api::download::{Progress, TransferState};
pub use http::{
    client, network, parse_sha256, read_bounded, request_io, runtime, write_download,
    write_verified, write_verified_file,
};
pub use task::{InstallContext, Transfer};

#[cfg(any(unix, windows))]
pub mod managed_zip;

#[cfg(any(unix, windows))]
pub mod github_release;
