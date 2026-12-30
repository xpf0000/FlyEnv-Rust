//! An installation owns the target and the ordinary attempt. The application
//! owns the user's privilege preference and the serialized authorization.
use super::{Coordinator, Error, Path, Result};
use base64::{Engine as _, engine::general_purpose::STANDARD};

const LIMIT: usize = 1024 * 1024;

fn hex(value: &str, len: usize) -> bool {
    value.len() == len
        && value
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

fn readback(data: &str) -> Result<(String, Vec<u8>)> {
    bounded_readback(data, LIMIT)
}

pub(super) fn bounded_readback(data: &str, limit: usize) -> Result<(String, Vec<u8>)> {
    let invalid = || Error::new("windows_helper_unconfirmed", "Invalid protected file reply");
    let (id, body) = data.split_once('.').ok_or_else(invalid)?;
    if !hex(id, 24) || body.len() > limit.div_ceil(3) * 4 {
        return Err(invalid());
    }
    let bytes = STANDARD.decode(body).map_err(|_| invalid())?;
    if bytes.len() > limit {
        return Err(invalid());
    }
    Ok((id.to_owned(), bytes))
}

fn launcher_in<'a>(root: &Path, bin: &'a Path) -> Option<&'a Path> {
    use flyenv_platform::discovery::windows::installation_root;
    let relative = bin.strip_prefix(root).ok()?;
    if installation_root(bin)? != root
        || relative
            .components()
            .any(|c| !matches!(c, std::path::Component::Normal(_)))
        || !bin
            .file_name()?
            .to_str()?
            .eq_ignore_ascii_case("php-cgi.exe")
        || !bin
            .symlink_metadata()
            .is_ok_and(|m| m.file_type().is_file())
    {
        return None;
    }
    for parent in bin.parent()?.ancestors().take_while(|p| *p != root) {
        if !parent
            .symlink_metadata()
            .is_ok_and(|m| m.file_type().is_dir())
        {
            return None;
        }
    }
    Some(relative)
}

impl Coordinator {
    fn file_choice(
        &mut self,
        write: bool,
        path: &Path,
        resume: super::picked::Resume,
    ) -> Result<Error> {
        let id = self.choice.get_or_insert_with(|| {
            self.sequence += 1;
            format!("file-{}-{}", self.revision, self.sequence)
        });
        let ticket = self.picked.hold(id, super::picked::Job::Document(resume))?;
        let method = if write {
            "writeFileByRoot"
        } else {
            "readFileByRoot"
        };
        Ok(Error::new(
            "windowsFileChoice",
            serde_json::json!({
                "id":id,"ticket":ticket,"operation":format!("tools/{method}"),
                "reason":{"items":[{"kind":method,"target":path}]}
            }),
        ))
    }
}

#[cfg(windows)]
type Rule<Role> =
    fn(&Path, &Path, &Path, Role, Option<&[u8]>) -> Result<(&'static str, std::path::PathBuf)>;

#[cfg(windows)]
fn refused() -> Error {
    Error::new(
        "permission",
        "Windows denied this managed document operation",
    )
}

#[cfg(windows)]
fn managed_access<Role: 'static>(
    root: &Path,
    owner: std::sync::Arc<super::Access>,
    version: &'static str,
    validate: Rule<Role>,
) -> Option<flyenv_core::files::windows::FileAccess<Role>> {
    use super::{Saved, WindowsElevationMethod, is_default_root, settings_root};
    use flyenv_core::files::windows::Readback;
    use flyenv_platform::windows_helper as platform;
    use std::path::PathBuf;
    if !is_default_root(root) {
        return None;
    }
    let root = root.to_owned();
    // A pending action cannot keep the application alive.
    let access = std::sync::Arc::downgrade(&owner);
    Some(std::sync::Arc::new(
        move |path, proof, role, write, suspend| {
            let owner = access
                .upgrade()
                .ok_or_else(|| Error::new("expired", "File owner closed"))?;

            if platform::elevated()? {
                return Err(refused());
            }
            let visible = PathBuf::from(flyenv_platform::discovery::windows::external_path(
                path.to_str().ok_or_else(refused)?,
            ));

            let proof = PathBuf::from(flyenv_platform::discovery::windows::external_path(
                proof.to_str().ok_or_else(refused)?,
            ));
            let (role, launcher) = validate(&root, &visible, &proof, role, write.map(|w| w.bytes))?;
            let (expected, body) = if let Some(w) = write.as_ref() {
                if !hex(w.id, 24) || !hex(w.digest, 64) || w.bytes.len() > LIMIT {
                    return Err(refused());
                }
                (
                    format!("{}.{}", w.id, w.digest),
                    Some(STANDARD.encode(w.bytes)),
                )
            } else {
                (version.into(), None)
            };
            let prefs = settings_root(&root);
            let mut control = flyenv_shared::lock(&owner.control)?;
            let Some(method) = Saved::load(&prefs)?.confirmed() else {
                let resume = suspend()
                    .ok_or_else(|| Error::new("expired", "Authorization choice has expired"))?;
                return Err(control.file_choice(write.is_some(), &visible, resume)?);
            };
            drop(control);
            let _lease = owner.acquire(&prefs, Some(method))?;
            let data = platform::managed_document(
                &root,
                method == WindowsElevationMethod::Helper,
                &visible,
                role,
                &launcher,
                &expected,
                body.as_deref(),
            )?;
            if let Some(write) = write {
                // windows_outcome only accepts an explicit changed/unchanged
                // receipt. A timeout or malformed result never retries a write.
                Ok(Readback {
                    id: write.id.into(),
                    bytes: write.bytes.to_vec(),
                })
            } else {
                let (id, bytes) = readback(&data)?;
                Ok(Readback { id, bytes })
            }
        },
    ))
}

#[cfg(windows)]
pub(crate) fn php_access(
    root: &Path,
    owner: std::sync::Arc<super::Access>,
) -> Option<flyenv_php::windows::FileAccess> {
    use flyenv_php::windows::FileRole;
    managed_access(root, owner, "php-v1", |root, visible, bin, role, write| {
        let app = root.join("app");
        if !visible.starts_with(&app)
            || visible
                .components()
                .any(|v| matches!(v, std::path::Component::ParentDir))
        {
            return Err(refused());
        }
        let dir = visible.parent().ok_or_else(refused)?;
        let (role, installation) = match role {
            FileRole::Ini if visible == dir.join("php.ini") => ("php-ini", dir),
            FileRole::DefaultIni if write.is_none() && visible == dir.join("php.ini.default") => {
                ("php-default", dir)
            }
            FileRole::ErrorLog
                if dir.ends_with("var/log")
                    && visible
                        .extension()
                        .is_some_and(|s| s.eq_ignore_ascii_case("log"))
                    && write.as_ref().is_none_or(|w| w.is_empty()) =>
            {
                ("php-error", dir.ancestors().nth(2).ok_or_else(refused)?)
            }
            _ => return Err(refused()),
        };
        if installation == app || !installation.starts_with(&app) {
            return Err(refused());
        }

        let launcher = launcher_in(installation, bin).ok_or_else(refused)?;
        Ok((role, launcher.to_owned()))
    })
}

#[cfg(windows)]
pub(crate) fn tomcat_access(
    root: &Path,
    owner: std::sync::Arc<super::Access>,
) -> Option<flyenv_tomcat::FileAccess> {
    managed_access(
        root,
        owner,
        "tomcat-v1",
        |root, visible, proof, role: flyenv_tomcat::FileRole, write| {
            if proof != root.join("tomcat") || !role.allows(proof, visible, write) {
                return Err(refused());
            }
            Ok((role.name(), std::path::PathBuf::new()))
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn recognized_cgi_locations_match_the_windows_installation_root() {
        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path();
        for name in [
            "other",
            "bin",
            "sbin",
            "bin/x64",
            "sbin/x64/zts",
            "other/bin",
            "bin/bin/sub",
            "",
        ] {
            let base = dir.join(name);
            std::fs::create_dir_all(&base).unwrap();
            let exe = base.join("php-cgi.exe");
            std::fs::write(&exe, "").unwrap();
            assert_eq!(
                launcher_in(dir, &exe).is_some(),
                !matches!(name, "other" | "other/bin" | "bin/bin/sub")
            );
            std::fs::remove_file(exe).unwrap();
        }
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink("other", dir.join("php-cgi.exe")).unwrap();
            assert!(launcher_in(dir, &dir.join("php-cgi.exe")).is_none());
        }
    }
    #[test]
    fn checked_file_payloads_require_an_identity_and_bounded_bytes() {
        let id = "0123456789abcdef12345678";
        assert_eq!(
            readback(&format!("{id}.AAH/")).unwrap(),
            (id.to_string(), vec![0, 1, 255])
        );
        for invalid in [
            "true".to_string(),
            "10.YQ==".to_owned(),
            format!("{id}.not base64"),
            format!("{id}.{}", STANDARD.encode(vec![0; LIMIT + 1])),
        ] {
            assert!(readback(&invalid).is_err());
        }
    }
    #[test]
    fn document_choice_shares_the_first_waiter_without_content_or_revision() {
        let mut c = Coordinator::default();
        let dir = tempfile::tempdir().unwrap();
        let file = Path::new("C:/Data/app/php/8.4/php.ini");
        let mut pending = None;
        for write in [false, true] {
            let e = c
                .file_choice(write, file, Box::new(|| Ok("ready".into())))
                .unwrap();
            assert_eq!(e.code, "windowsFileChoice");
            let info: serde_json::Value = serde_json::from_str(&e.message).unwrap();
            let action = if write {
                "writeFileByRoot"
            } else {
                "readFileByRoot"
            };
            assert_eq!(info["operation"], format!("tools/{action}"));
            assert_eq!(
                info["reason"]["items"][0],
                serde_json::json!({"kind":action,"target":file})
            );
            assert_eq!(info.as_object().unwrap().len(), 4);
            assert_eq!(info["ticket"].as_str().unwrap().len(), 32);
            let id = c
                .snapshot(dir.path(), false, None)
                .unwrap()
                .choice_id
                .unwrap();
            assert_eq!(info["id"], id);
            assert_eq!(pending.get_or_insert(id.clone()), &id);
        }
        c.cancel(super::super::Cancel {
            choice_id: pending.unwrap(),
        });
        assert!(
            c.snapshot(dir.path(), false, None)
                .unwrap()
                .choice_id
                .is_none()
        );
    }
}

#[cfg(test)]
#[test]
fn pending_php_access_is_bound_to_one_choice_and_consumed_even_on_an_unknown_reply() {
    use super::{Cancel, Selection, WindowsElevationMethod, picked::Job};
    use std::sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    };
    let mut owner = Coordinator::default();
    let prefs = tempfile::tempdir().unwrap();
    let calls = Arc::new(AtomicUsize::new(0));
    let file = Path::new("C:/Data/app/php/8.4/php.ini");
    let request = |owner: &mut Coordinator| {
        let calls = calls.clone();
        let e = owner
            .file_choice(
                true,
                file,
                Box::new(move || {
                    calls.fetch_add(1, Ordering::Relaxed);
                    Err(Error::new("helperUncertain", "no reply"))
                }),
            )
            .unwrap();
        let info: serde_json::Value = serde_json::from_str(&e.message).unwrap();
        (
            info["id"].as_str().unwrap().to_owned(),
            info["ticket"].as_str().unwrap().to_owned(),
        )
    };
    let (cancelled, old) = request(&mut owner);
    assert!(owner.picked.take(&old, false).is_err());
    owner.cancel(Cancel {
        choice_id: cancelled,
    });
    let (choice, ticket) = request(&mut owner);
    owner
        .select(
            prefs.path(),
            Selection {
                choice_id: Some(choice),
                method: WindowsElevationMethod::Helper,
            },
            false,
        )
        .unwrap();
    assert!(owner.picked.take(&old, false).is_err());
    let Some(Job::Document(resume)) = owner.picked.take(&ticket, false).unwrap() else {
        panic!("missing action")
    };
    assert_eq!(resume().unwrap_err().code, "helperUncertain");
    assert!(owner.picked.take(&ticket, false).is_err());
    assert_eq!(calls.load(Ordering::Relaxed), 1);
}
