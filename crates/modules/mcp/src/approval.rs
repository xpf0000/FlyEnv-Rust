use super::*;
use std::{collections::VecDeque, sync::mpsc, time::Duration};

#[derive(Default)]
pub(super) struct Queue(Mutex<VecDeque<Pending>>);
struct Pending {
    request: Prompt,
    sender: mpsc::SyncSender<Decision>,
}
struct Decision {
    choice: String,
    ack: mpsc::SyncSender<bool>,
}
#[derive(Clone, Serialize)]
pub(super) struct Prompt {
    id: String,
    name: String,
    detail: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Answer {
    id: String,
    answer: String,
}
impl Queue {
    pub fn cancel(&self) {
        if let Ok(mut queue) = self.0.lock() {
            queue.clear()
        }
    }
    pub fn disable(&self, name: &str) {
        if let Ok(mut queue) = self.0.lock() {
            queue.retain(|p| p.request.name != name);
        }
    }
    pub fn pending(&self) -> Result<Vec<Prompt>> {
        Ok(lock(&self.0)?
            .front()
            .map(|p| p.request.clone())
            .into_iter()
            .collect())
    }
    pub fn answer(&self, reply: Answer) -> Result<bool> {
        if !matches!(reply.answer.as_str(), "cancel" | "once" | "always") {
            return Err(Error::new("argument", "Invalid MCP approval"));
        }
        let mut queue = lock(&self.0)?;
        if queue.front().is_none_or(|p| p.request.id != reply.id) {
            return Ok(false);
        }
        let pending = queue.pop_front();
        drop(queue);
        // Only refresh the native controls after the worker has merged the
        // policy. Never hold the queue lock while it checks cancellation.
        let (ack, done) = mpsc::sync_channel(1);
        let decision = Decision {
            choice: reply.answer,
            ack,
        };
        if pending.is_none_or(|p| p.sender.send(decision).is_err()) {
            return Ok(false);
        }
        Ok(done.recv_timeout(Duration::from_secs(5)).unwrap_or(false))
    }
    fn wait(&self, name: &str, args: &Value) -> Result<Decision> {
        let (sender, receiver) = mpsc::sync_channel(1);
        let detail = args
            .as_object()
            .into_iter()
            .flatten()
            .map(|(key, value)| {
                let text = value
                    .as_str()
                    .map(str::to_owned)
                    .unwrap_or_else(|| value.to_string());
                format!("{key}: {text}")
            })
            .collect::<Vec<_>>()
            .join("\n");
        let id = uuid::Uuid::new_v4().simple().to_string();
        let request = Prompt {
            id: id.clone(),
            name: name.to_owned(),
            detail,
        };
        lock(&self.0)?.push_back(Pending { request, sender });
        let outcome = loop {
            if let Err(e) = check_active() {
                break Err(e.into());
            }
            match receiver.recv_timeout(Duration::from_millis(40)) {
                Ok(choice) => break Ok(choice),
                Err(mpsc::RecvTimeoutError::Timeout) => continue,
                Err(mpsc::RecvTimeoutError::Disconnected) => {
                    break Err(Error::new("cancel", "MCP request cancelled"));
                }
            }
        };
        lock(&self.0)?.retain(|p| p.request.id != id);
        outcome
    }
}
impl Runtime {
    pub(super) fn approve(&self, name: &str, args: &Value, epoch: u64) -> Result<()> {
        self.approve_current(name, args, epoch, &|| true)
    }
    pub(super) fn approve_current(
        &self,
        name: &str,
        args: &Value,
        epoch: u64,
        current: &dyn Fn() -> bool,
    ) -> Result<()> {
        check_active()?;
        let answer = self.queue.wait(name, args)?;
        check_active()?;
        if epoch != self.epoch.load(Ordering::Acquire)
            || !self.config()?.enabled_tools.iter().any(|n| n == name)
        {
            return Err(Error::new("cancel", "MCP request is no longer active"));
        }
        let result = match answer.choice.as_str() {
            "always" => {
                // An outstanding prompt cannot grant a replacement installation
                // automatic permission. Dispatch separately checks its captured token.
                if current() {
                    let _ = self.always(name);
                }
                Ok(())
            }
            "once" => Ok(()),
            _ => Err(Error::new(
                "cancel",
                format!("Tool {name} was cancelled by user"),
            )),
        };
        answer.ack.send(true).unwrap_or_else(|_| {
            // The recipient is gone. Its cancellation does not change the worker result.
        });
        result
    }
}
