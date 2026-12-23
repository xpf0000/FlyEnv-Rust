// Drive the production append while another writer holds the original inode's lock.
#![cfg(target_os = "macos")]
use std::{
    ffi::CStr,
    fs::{self, File},
    os::unix::ffi::OsStrExt,
    path::Path,
    time::{Duration, Instant},
};

fn handles_for(path: &Path) -> usize {
    (0..512)
        .filter(|&fd| {
            let mut buffer = [0; libc::MAXPATHLEN as usize];
            // SAFETY: F_GETPATH accepts a descriptor and a writable buffer of MAXPATHLEN characters.
            let result = unsafe { libc::fcntl(fd, libc::F_GETPATH, buffer.as_mut_ptr()) };
            result == 0
                && CStr::from_bytes_until_nul(&buffer)
                    .is_ok_and(|name| name.to_bytes() == path.as_os_str().as_bytes())
        })
        .count()
}

fn append_while_locked(
    root: &Path,
    path: &Path,
    change: impl FnOnce(),
) -> flyenv_shared::Result<()> {
    let holder = File::open(path).unwrap();
    holder.lock().unwrap();
    std::thread::scope(|scope| {
        let writer = scope.spawn(|| flyenv_core::files::append_log_line(path, root, "new event"));
        let deadline = Instant::now() + Duration::from_secs(2);
        while handles_for(path) < 2 {
            assert!(
                Instant::now() < deadline,
                "writer never held the original file open"
            );
            std::thread::yield_now();
        }
        change();
        holder.unlock().unwrap();
        writer.join().unwrap()
    })
}

#[test]
fn append_reopens_current_file_after_rotation_during_lock_wait() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().canonicalize().unwrap();
    let path = root.join("app.log");
    let history = root.join("previous.log");
    fs::write(&path, "original\n").unwrap();
    append_while_locked(&root, &path, || {
        fs::rename(&path, &history).unwrap();
        fs::write(&path, "replacement").unwrap();
    })
    .unwrap();
    assert_eq!(fs::read_to_string(history).unwrap(), "original\n");
    assert_eq!(
        fs::read_to_string(path).unwrap(),
        "replacement\nnew event\n"
    );
}

#[test]
fn append_rejects_a_second_link_added_while_waiting_for_the_lock() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().canonicalize().unwrap();
    let path = root.join("app.log");
    let linked = root.join("linked");
    fs::write(&path, "protected").unwrap();
    let error =
        append_while_locked(&root, &path, || fs::hard_link(&path, &linked).unwrap()).unwrap_err();
    assert_eq!(error.code, "ownership");
    assert_eq!(fs::read_to_string(path).unwrap(), "protected");
    assert_eq!(fs::read_to_string(linked).unwrap(), "protected");
}
