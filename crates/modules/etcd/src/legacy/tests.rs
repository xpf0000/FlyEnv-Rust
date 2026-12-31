use super::*;
use serde_json::json;

const V: &str = "3.7.1";
const NAME: &str = "etcd-flyenv-test";

struct Sample {
    _temp: tempfile::TempDir,
    profile: PathBuf,
    data: PathBuf,
    bin: PathBuf,
    config: PathBuf,
    log: PathBuf,
}

impl Sample {
    fn new() -> Result<Self> {
        let temp = tempfile::tempdir()?;
        let root = temp.path().canonicalize()?;
        let profile = root.join("owner/etcd/profiles").join(V);
        let install = root.join("app/etcd").join(V);
        let dir = root.join("server/etcd");
        let data = install.join(format!("{NAME}.etcd"));
        fs::create_dir_all(&profile)?;
        fs::create_dir_all(data.join("member/snap"))?;
        fs::create_dir_all(data.join("member/wal"))?;
        fs::create_dir_all(&dir)?;
        let bin = install.join(releases::Publisher::EXECUTABLE);
        let config = dir.join(document::LIVE);
        let log = document::log_path(&dir, V, "out");
        fs::write(&bin, "fixture")?;
        fs::write(&config, settings::DEFAULT)?;
        let mut prefix = [0_u8; 4 * 4096];
        for page in 0..2_usize {
            let header = &mut prefix[4096 * page..];
            header[..8].copy_from_slice(&(page as u64).to_le_bytes());
            header[8] = 4;
            header[16..20].copy_from_slice(&0xed0cdaed_u32.to_le_bytes());
            header[20..24].copy_from_slice(&2_u32.to_le_bytes());
            header[24..28].copy_from_slice(&4096_u32.to_le_bytes());
            header[32..40].copy_from_slice(&3_u64.to_le_bytes());
            header[48..56].copy_from_slice(&2_u64.to_le_bytes());
            header[56..64].copy_from_slice(&4_u64.to_le_bytes());
        }
        fs::write(data.join("member/snap/db"), prefix)?;
        fs::write(
            data.join("member/wal/0000000000000000-0000000000000000.wal"),
            // Padded CRC, metadata and initial snapshot. No user records.
            [
                4, 0, 0, 0, 0, 0, 0, 0x84, 8, 4, 16, 0, 0, 0, 0, 0, 10, 0, 0, 0, 0, 0, 0, 0x86, 8,
                1, 16, 0, 26, 4, 8, 1, 16, 2, 0, 0, 0, 0, 0, 0, 10, 0, 0, 0, 0, 0, 0, 0x86, 8, 5,
                16, 0, 26, 4, 8, 0, 16, 0, 0, 0, 0, 0, 0, 0,
            ],
        )?;
        let sample = Self {
            _temp: temp,
            profile,
            data,
            bin,
            config,
            log,
        };
        fs::write(&sample.log, sample.history())?;
        Ok(sample)
    }

    fn history(&self) -> String {
        let dir = format!("{NAME}.etcd");
        let member = Path::new(&dir).join("member");
        [
            json!({"msg":"Running: ","args":[self.bin,"--config-file",self.config]}),
            json!({"msg":"starting an etcd server","etcd-version":V,"name":NAME,
                "data-dir":dir,"member-dir":member,"wal-dir":"","initial-cluster":"",
                "advertise-client-urls":["http://127.0.0.1:2379"],
                "listen-client-urls":["http://0.0.0.0:2379"],"listen-peer-urls":["http://0.0.0.0:2380"],
                "initial-advertise-peer-urls":["http://127.0.0.1:2380"]}),
            json!({"msg":"ready to serve client requests"}),
            json!({"msg":"closed etcd server","name":NAME,"data-dir":dir,
                "advertise-peer-urls":["http://127.0.0.1:2380"],
                "advertise-client-urls":["http://127.0.0.1:2379"]}),
        ].into_iter().map(|line| format!("{line}\n")).collect()
    }

    fn open(&self) -> Result<Member> {
        let plan =
            settings::effective(settings::DEFAULT, &self.bin, &self.profile, Some(&self.bin))?;
        let member = Member::open(&self.profile, &self.data, &self.bin, &self.config, V, &plan)?;
        member.available()?;
        Ok(member)
    }
}

#[test]
fn only_one_complete_session_can_establish_the_original_invocation() -> Result<()> {
    let sample = Sample::new()?;
    let history = sample.history();
    let mut lines = history.lines();
    let running = lines.next().unwrap();
    let start = lines.next().unwrap();
    let ready = lines.next().unwrap();
    let closed = lines.next().unwrap();
    for invalid in [
        String::new(),
        format!("{history}{running}\n"),
        format!("{history}{running}\n{ready}\n{closed}"),
        format!("{running}\n{start}\n{running}\n{ready}\n{closed}"),
        history.replace("--config-file", "--other-file"),
        history.replace("etcd.yaml", "private.yaml"),
        history.replace(V, "3.6.14"),
        history.replace("2380", "2381"),
        history.replace(NAME, "other"),
        history.replace(ready, r#"{"level":"fatal","msg":"failed"}"#),
        history.replace("0.0.0.0", "192.0.2.1"),
    ] {
        fs::write(&sample.log, invalid)?;
        assert!(sample.open().is_err());
    }
    let diagnostics = "{\"msg\":\"diagnostic\"}\n".repeat(7300);
    fs::write(
        &sample.log,
        format!("{running}\n{start}\n{diagnostics}{ready}\n{closed}\n"),
    )?;
    let plan = sample.open()?;
    plan.before_spawn()?;
    fs::write(&sample.log, history)?;
    assert!(plan.before_spawn().is_err());
    assert!(fs::read_dir(sample.profile)?.next().is_none());
    Ok(())
}

#[test]
fn rejects_empty_or_foreign_files_and_preserves_private_profiles() -> Result<()> {
    let sample = Sample::new()?;
    let db = sample.data.join("member/snap/db");
    let original = fs::read(&db)?;
    for bytes in [
        Vec::new(),
        vec![0; 8192],
        original[..28].to_vec(),
        original[..8192].to_vec(),
        original[..16383].to_vec(),
    ] {
        fs::write(&db, bytes)?;
        fs::write(&sample.log, sample.history())?;
        assert!(sample.open().is_err());
    }
    fs::write(&db, original)?;
    let wal = sample.data.join("member/wal");
    let segment = fs::read_dir(&wal)?.next().unwrap()?.path();
    let valid = fs::read(&segment)?;
    for invalid in [
        vec![0; 64],
        valid[..18].to_vec(),
        valid[..32].to_vec(),
        valid[..40].to_vec(),
        valid[..63].to_vec(),
    ] {
        fs::write(&segment, invalid)?;
        fs::write(&sample.log, sample.history())?;
        assert!(sample.open().is_err());
    }
    fs::write(&segment, valid)?;
    fs::rename(&segment, wal.join("wrong.wal"))?;
    fs::write(&sample.log, sample.history())?;
    assert!(sample.open().is_err());
    fs::rename(wal.join("wrong.wal"), segment)?;
    fs::write(&sample.log, sample.history())?;
    let marker = sample.profile.join(flyenv_core::release_claim::MARKER);
    fs::write(&marker, V)?;
    assert!(sample.open().is_err());
    assert_eq!(fs::read_to_string(marker)?, V);
    assert!(!sample.profile.join(RECEIPT).exists());
    Ok(())
}

#[cfg(unix)]
#[test]
fn writable_or_aliased_member_and_history_are_not_evidence() -> Result<()> {
    let sample = Sample::new()?;
    for path in [
        &sample.log,
        &sample.bin,
        &sample.data.join("member/snap/db"),
    ] {
        let mode = path.metadata()?.permissions();
        fs::set_permissions(path, fs::Permissions::from_mode(0o666))?;
        assert!(sample.open().is_err());
        fs::set_permissions(path, mode)?;
        let alias = sample.profile.parent().unwrap().join("alias");
        fs::hard_link(path, &alias)?;
        assert!(sample.open().is_err());
        fs::remove_file(alias)?;
    }
    sample.open()?.before_spawn()?;
    assert!(fs::read_dir(sample.profile)?.next().is_none());
    Ok(())
}

#[test]
#[ignore = "read-only preflight on a stopped desktop installation with original startup logs"]
fn existing_default_member_without_launch_or_registration() -> Result<()> {
    let run =
        PathBuf::from(std::env::var_os("FLYENV_TEST_ETCD_LEGACY_ROOT").unwrap()).canonicalize()?;
    let config = run.join("server/etcd/etcd.yaml");
    let yaml = fs::read_to_string(&config)?;
    let tmp = tempfile::tempdir()?;
    for version in [V, "3.6.14"] {
        let profile = tmp
            .path()
            .canonicalize()?
            .join("etcd/profiles")
            .join(version);
        fs::create_dir_all(&profile)?;
        let bin = run
            .join("app/etcd")
            .join(version)
            .join(releases::Publisher::EXECUTABLE);
        let settings = settings::effective(&yaml, &bin, &profile, Some(&bin))?;
        let data = settings.legacy.as_ref().expect("no default legacy member");
        let plan = Member::open(&profile, data, &bin, &config, version, &settings)?;
        plan.check()?;
        store::inspect(data, |path, _| open_read(path))?;
        assert!(fs::read_dir(&profile)?.next().is_none());
        println!("Verified original {version} layout without starting or registering it");
    }
    Ok(())
}

#[test]
fn registration_does_not_hide_in_place_truncation_or_unreachable_pages() -> Result<()> {
    let sample = Sample::new()?;
    let member = sample.open()?;
    member.bind(|| Ok(()))?;
    let db = sample.data.join("member/snap/db");
    let wal = fs::read_dir(sample.data.join("member/wal"))?
        .next()
        .unwrap()?
        .path();
    for (path, keep) in [(&db, 8192), (&wal, 40)] {
        let bytes = fs::read(path)?;
        fs::write(path, &bytes[..keep])?;
        member.check()?;
        assert!(member.before_spawn().is_err());
        fs::write(path, bytes)?;
        member.before_spawn()?;
    }
    let original = fs::read(&db)?;
    for (start, value) in [(32, 4_u64), (4096 + 48, 5), (56, u64::MAX)] {
        let mut bytes = original.clone();
        bytes[start..start + 8].copy_from_slice(&value.to_le_bytes());
        fs::write(&db, bytes)?;
        assert!(member.before_spawn().is_err());
    }
    fs::write(&db, original)?;
    member.before_spawn()
}

#[test]
fn publication_rechecks_the_plan_before_the_atomic_rename() -> Result<()> {
    use std::cell::Cell;
    let sample = Sample::new()?;
    let plan = sample.open()?;
    let calls = Cell::new(0);
    let result = plan.bind(|| {
        calls.set(calls.get() + 1);
        if calls.get() > 1 {
            return Err(Error::new("installationChanged", "executable replaced"));
        }
        Ok(())
    });
    assert_eq!(result.unwrap_err().code, "installationChanged");
    assert!(fs::read_dir(&sample.profile)?.next().is_none());
    Ok(())
}
