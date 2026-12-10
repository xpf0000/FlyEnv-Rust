use flyenv_shared::directory_batch::DirectoryBatch;
use std::{
    fs, io,
    sync::{Barrier, mpsc},
    thread,
    time::Duration,
};

#[test]
fn concurrent_readers_share_one_enumeration_and_batches_start_fresh() {
    let tmp = tempfile::tempdir().unwrap();
    fs::create_dir(tmp.path().join("old")).unwrap();
    let batch = DirectoryBatch::default();
    let start = Barrier::new(8);
    thread::scope(|s| {
        for _ in 0..8 {
            s.spawn(|| {
                start.wait();
                let entries = batch.listing(tmp.path(), || Ok(())).unwrap();
                assert_eq!(entries.directories().count(), 1);
            });
        }
    });
    let stats = batch.stats();
    assert_eq!((stats.reads, stats.hits), (1, 7));
    eprintln!(
        "eight simultaneous lookups: reads={} hits={} (87.5%)",
        stats.reads, stats.hits
    );

    fs::rename(tmp.path().join("old"), tmp.path().join("new")).unwrap();
    let entries = batch.listing(tmp.path(), || Ok(())).unwrap();
    assert!(entries.directories().next().unwrap().ends_with("new"));
    assert_eq!(batch.stats().reads, 2);
    fs::remove_dir(tmp.path().join("new")).unwrap();
    let next = DirectoryBatch::default();
    assert_eq!(
        next.listing(tmp.path(), || Ok(()))
            .unwrap()
            .directories()
            .count(),
        0
    );
    assert_eq!((next.stats().reads, next.stats().hits), (1, 0));
}

#[test]
fn cancelled_waiter_does_not_poison_owner_and_partial_enumerations_retry() {
    let tmp = tempfile::tempdir().unwrap();
    fs::create_dir(tmp.path().join("first")).unwrap();
    let batch = DirectoryBatch::default();
    let (ready, started) = mpsc::sync_channel(0);
    let (done, released) = mpsc::sync_channel(0);
    thread::scope(|s| {
        let b = &batch;
        let root = tmp.path();
        let worker = s.spawn(move || {
            let count = std::cell::Cell::new(0);
            b.listing(root, || {
                count.set(count.get() + 1);
                if count.get() == 2 {
                    ready.send(()).unwrap();
                    released.recv_timeout(Duration::from_secs(3)).unwrap();
                }
                Ok(())
            })
            .unwrap();
        });
        started.recv_timeout(Duration::from_secs(3)).unwrap();
        let count = std::cell::Cell::new(0);
        let cancelled = batch.listing(root, || {
            count.set(count.get() + 1);
            if count.get() > 1 {
                Err(io::ErrorKind::Interrupted.into())
            } else {
                Ok(())
            }
        });
        assert_eq!(cancelled.err().unwrap().kind(), io::ErrorKind::Interrupted);
        done.send(()).unwrap();
        worker.join().unwrap();
    });
    assert_eq!(
        batch
            .listing(tmp.path(), || Ok(()))
            .unwrap()
            .directories()
            .count(),
        1
    );
    assert_eq!((batch.stats().reads, batch.stats().hits), (1, 1));
    let batch = DirectoryBatch::default();
    let count = std::cell::Cell::new(0);
    assert!(
        batch
            .listing(tmp.path(), || {
                count.set(count.get() + 1);
                if count.get() > 1 {
                    Err(io::ErrorKind::TimedOut.into())
                } else {
                    Ok(())
                }
            })
            .is_err()
    );
    assert_eq!(
        batch
            .listing(tmp.path(), || Ok(()))
            .unwrap()
            .directories()
            .count(),
        1
    );
    assert_eq!((batch.stats().reads, batch.stats().hits), (2, 0));
}

#[cfg(unix)]
#[test]
fn canonical_alias_shares_entries_and_symlink_child_type_is_checked_live() {
    use std::os::unix::fs::symlink;
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().join("root");
    let target = tmp.path().join("target");
    let alias = tmp.path().join("alias");
    fs::create_dir(&root).unwrap();
    fs::create_dir(&target).unwrap();
    symlink(&root, &alias).unwrap();
    symlink(&target, root.join("child")).unwrap();
    let batch = DirectoryBatch::default();
    assert_eq!(
        batch
            .listing(&root, || Ok(()))
            .unwrap()
            .directories()
            .count(),
        1
    );
    fs::remove_dir(&target).unwrap();
    fs::write(&target, "file").unwrap();
    assert_eq!(
        batch
            .listing(&alias, || Ok(()))
            .unwrap()
            .directories()
            .count(),
        0
    );
    assert_eq!((batch.stats().reads, batch.stats().hits), (1, 1));
    fs::remove_file(&alias).unwrap();
    symlink(&target, &alias).unwrap();
    assert!(batch.listing(&alias, || Ok(())).is_err());
}
