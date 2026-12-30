//! Read and update files belonging to a selected Windows CGI installation.
//! A native file dialog, project path or installation preference is not a
//! privileged grant. Keep caller-chosen custom versions ordinary-only.
use super::{
    Error, IniRevision, Installation, Next, Path, PhpModule, Readback, Result, Write, conflict,
    files,
};
use flyenv_core::files::windows as documents;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileRole {
    Ini,
    DefaultIni,
    ErrorLog,
}

pub type FileAccess = documents::FileAccess<FileRole>;

fn direct(path: &Path) -> Result<Readback> {
    documents::read(path, path.parent().ok_or_else(conflict)?)
}

impl PhpModule {
    fn authorized_scope(&self, path: &Path) -> bool {
        self.access.is_some()
            && self
                .projects
                .workspace
                .root()
                .parent()
                .is_some_and(|root| path.starts_with(root.join("app")))
    }

    /// AppNodeFn handles the first ordinary attempt. Only a pre-commit
    /// denial in scope reaches WindowsPrivilegeOperation's second ordinary
    /// attempt. Never repeat a dispatched or partially confirmed action.
    pub(super) fn ordinary<T>(
        &self,
        path: &Path,
        mut attempt: impl FnMut() -> Result<T>,
    ) -> Result<T> {
        match attempt() {
            Err(err) if err.code == "permission" && self.authorized_scope(path) => attempt(),
            result => result,
        }
    }

    pub(super) fn fallback(
        &self,
        row: &Installation,
        path: &Path,
        role: FileRole,
        write: Option<Write<'_>>,
        denial: Error,
        next: Next<'_>,
    ) -> Result<Readback> {
        if denial.code != "permission" || !self.authorized_scope(path) {
            return Err(denial);
        }
        let Some(access) = &self.access else {
            return Err(denial);
        };
        let depth = if role == FileRole::ErrorLog { 3 } else { 1 };
        let root = path.ancestors().nth(depth).ok_or_else(conflict)?;
        let verified = self.bin(&row.bin)?;
        if row.install_dir != root
            || verified.install_dir != root
            || verified.version != row.version
        {
            return Err(conflict());
        }
        access(path, &row.bin, role, write, &|| {
            self.pause(row, path, role, write, next)
        })
    }

    pub(super) fn read_checked(
        &self,
        path: &Path,
        role: FileRole,
        resume: Option<(&Installation, Next<'_>)>,
    ) -> Result<Readback> {
        let Some((row, next)) = resume else {
            return direct(path);
        };
        match self.ordinary(path, || direct(path)) {
            Err(e) => self.fallback(row, path, role, None, e, next),
            result => result,
        }
    }

    pub(super) fn save_checked(
        &self,
        row: &Installation,
        path: &Path,
        before: &IniRevision,
        text: &str,
        next: Next<'_>,
    ) -> Result<Readback> {
        let bytes = files::config_bytes(&before.newline, text)?;
        let ordinary = || documents::save(path, &row.install_dir, text, before, &bytes);
        match self.ordinary(path, ordinary) {
            Ok(saved) => Ok(saved),
            Err(e) => self.fallback(
                row,
                path,
                FileRole::Ini,
                Some(Write {
                    id: &before.id,
                    digest: &before.digest,
                    bytes: &bytes,
                }),
                e,
                next,
            ),
        }
    }
}
