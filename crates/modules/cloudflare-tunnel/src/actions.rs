use super::*;
use std::time::{Duration, Instant};
const LIMIT: Duration = Duration::from_secs(360);
pub(super) fn timeout() -> Error {
    Error::new("timeout", "Tunnel operation timed out")
}
fn account_lock(gate: &Mutex<()>, until: Instant) -> Result<std::sync::MutexGuard<'_, ()>> {
    loop {
        flyenv_platform::command::check_active()?;
        if Instant::now() >= until {
            return Err(timeout());
        }
        match gate.try_lock() {
            Ok(guard) => return Ok(guard),
            Err(std::sync::TryLockError::WouldBlock) => {
                std::thread::sleep(Duration::from_millis(50))
            }
            Err(_) => return Err(busy()),
        }
    }
}
#[test]
fn account_deadline_does_not_release_another_holder() {
    let gate = Mutex::new(());
    let _active = gate.lock().unwrap();
    assert_eq!(
        account_lock(&gate, Instant::now()).unwrap_err().code,
        "timeout"
    );
    assert!(gate.try_lock().is_err());
}

use sha2::{Digest, Sha256};
use std::{
    io::Write,
    process::{Command, Stdio},
};

fn check(entry: &Entry, revision: &str) -> Result<()> {
    if entry.item.revision != revision {
        return Err(Error::new("stale", "Tunnel changed. Refresh and retry."));
    }
    Ok(())
}
fn permit() -> Error {
    Error::new(
        "license",
        "Activation required to add another tunnel or rule",
    )
}
fn position(entries: &[Entry], id: &str, revision: &str) -> Result<usize> {
    let index = entries
        .iter()
        .position(|e| e.item.id == id)
        .ok_or_else(missing)?;
    check(&entries[index], revision)?;
    Ok(index)
}
impl Tunnels {
    fn account(&self, id: &str) -> Result<Arc<Mutex<()>>> {
        Ok(lock(&self.accounts)?
            .entry(id.to_owned())
            .or_default()
            .clone())
    }
    pub(super) fn zones(&self, req: Zones) -> Result<Vec<Zone>> {
        self.open()?;
        let token = if req.id.is_empty() {
            req.api_token
        } else {
            self.entry(&req.id)?.api_token
        };
        if token.len() < 24 {
            return Ok(vec![]);
        }
        let key: [u8; 32] = Sha256::digest(token.as_bytes()).into();
        if let Some(rows) = lock(&self.zones)?.get(&key) {
            return Ok(rows.clone());
        }
        let rows = api::zones(&token)?;
        let mut cache = lock(&self.zones)?;
        if cache.len() >= 128 {
            cache.clear()
        }
        cache.insert(key, rows.clone());
        Ok(rows)
    }
    pub(super) fn copy_token(&self, req: CopyToken) -> Result<bool> {
        let row = self.entry(&req.id)?;
        check(&row, &req.revision)?;
        let mut copy = Command::new("/usr/bin/pbcopy")
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()?;
        let result = copy
            .stdin
            .take()
            .ok_or_else(missing)?
            .write_all(row.api_token.as_bytes());
        let status = copy.wait()?;
        result?;
        Ok(status.success())
    }
    pub(super) fn add(&self, mut req: Add) -> Result<bool> {
        let _add = self.adding.try_lock().map_err(|_| busy())?;
        self.open()?;
        let mut preview = lock(&self.items)?.clone();
        if !preview.is_empty() && !(self.licensed)()? {
            return Err(permit());
        }
        let _lease = (self.client)(Path::new(&req.cloudflared_bin))?;
        req.rule.id = uid();
        req.rule.protocol = "http".into();
        let mut entry = Entry {
            api_token: req.api_token,
            item: Tunnel {
                id: uid(),
                revision: uid(),
                cloudflared_bin: req.cloudflared_bin,
                account_id: req.account_id,
                dns: vec![req.rule],
                tunnel_name: String::new(),
                tunnel_id: String::new(),
                pid: None,
                busy: false,
            },
        };
        preview.push(entry.clone());
        validate(&preview)?;
        let gate = self.account(&entry.item.account_id)?;
        let _account = account_lock(&gate, Instant::now() + LIMIT)?;
        self.open()?;
        let remote = api::fetch(&entry.api_token, &entry.item.account_id)?;
        entry.item.tunnel_id = remote.id;
        entry.item.tunnel_name = remote.name;
        self.save(|items| {
            items.insert(0, entry);
            Ok(())
        })?;
        Ok(true)
    }
    pub(super) fn edit(&self, req: Edit) -> Result<bool> {
        let instance = self.instance(&req.id)?;
        let _service = instance.try_lock().map_err(|_| busy())?;
        let _lease = (self.client)(Path::new(&req.cloudflared_bin))?;
        self.save(|items| {
            let i = position(items, &req.id, &req.revision)?;
            items[i].item.cloudflared_bin = req.cloudflared_bin;
            items[i].item.revision = uid();
            Ok(())
        })?;
        Ok(true)
    }
    pub(super) fn change(&self, mut req: Change) -> Result<bool> {
        let instance = self.instance(&req.id)?;
        let mut service = instance.try_lock().map_err(|_| busy())?;
        let active = service.pid()?.is_some();
        self.save(|items| {
            let i = position(items, &req.id, &req.revision)?;
            let item = &mut items[i].item;
            if req.rule.id.is_empty() {
                if !item.dns.is_empty() && !(self.licensed)()? {
                    return Err(permit());
                }
                req.rule.id = uid();
                item.dns.insert(0, req.rule);
            } else {
                let old = item
                    .dns
                    .iter_mut()
                    .find(|r| r.id == req.rule.id)
                    .ok_or_else(missing)?;
                *old = req.rule;
            }
            item.revision = uid();
            Ok(())
        })?;
        if active {
            self.run(&mut service, &req.id, Action::Restart)
                .map_err(|e| {
                    Error::new(
                        "savedRestart",
                        format!("Rule saved. Restart failed. {}", e.message),
                    )
                })?;
        }
        Ok(true)
    }
    pub(super) fn delete(&self, req: Delete) -> Result<bool> {
        let instance = self.instance(&req.id)?;
        let mut service = instance.try_lock().map_err(|_| busy())?;
        check(&self.entry(&req.id)?, &req.revision)?;
        if req.rule_id.is_empty() {
            service.stop()?
        }
        self.save(|items| {
            let i = position(items, &req.id, &req.revision)?;
            if req.rule_id.is_empty() {
                items.remove(i);
            } else {
                let item = &mut items[i].item;
                let j = item
                    .dns
                    .iter()
                    .position(|r| r.id == req.rule_id)
                    .ok_or_else(missing)?;
                item.dns.remove(j);
                item.revision = uid();
            }
            Ok(())
        })?;
        if req.rule_id.is_empty() {
            lock(&self.services)?.remove(&req.id);
        }
        Ok(true)
    }
    pub(super) fn control(&self, req: Control) -> Result<bool> {
        let instance = self.instance(&req.id)?;
        let mut service = instance.try_lock().map_err(|_| busy())?;
        self.run(&mut service, &req.id, req.action)?;
        Ok(true)
    }
    fn run(&self, service: &mut Runtime, id: &str, action: Action) -> Result<()> {
        self.open()?;
        let until = Instant::now() + LIMIT;
        let entry = self.entry(id)?;
        match action {
            Action::Stop => return service.stop(),
            Action::Restart => service.stop()?,
            Action::Start if service.pid()?.is_some() => return Ok(()),
            _ => {}
        }
        let item = entry.item;
        if item.dns.is_empty() {
            return Err(Error::new("rules", "Add a tunnel rule first"));
        }
        let bin = Path::new(&item.cloudflared_bin);
        let lease = (self.client)(bin)?;
        let gate = self.account(&item.account_id)?;
        let _account = account_lock(&gate, until)?;
        self.open()?;
        lease()?;
        // Keep enough time for cloudflared's two-second early-exit check.
        let cutoff = until - Duration::from_secs(2);
        let remaining = cutoff
            .checked_duration_since(Instant::now())
            .ok_or_else(timeout)?;
        let remote = api::prepare(&entry.api_token, &item.account_id, &item.dns, remaining)?;
        self.open()?;
        flyenv_platform::command::check_active()?;
        if Instant::now() >= cutoff {
            return Err(timeout());
        }
        service.start(&self.owner.path, id, bin, &remote.token, lease)?;
        if item.tunnel_id != remote.id || item.tunnel_name != remote.name {
            self.save(|items| {
                let index = position(items, id, &item.revision)?;
                items[index].item.tunnel_id = remote.id;
                items[index].item.tunnel_name = remote.name;
                items[index].item.revision = uid();
                Ok(())
            })
            .map_err(|e| {
                Error::new(
                    "runningSave",
                    format!("Tunnel started. Could not save metadata. {}", e.message),
                )
            })?;
        }
        Ok(())
    }
}
