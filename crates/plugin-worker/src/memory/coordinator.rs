//! Reserve admission on the reader, resolve project aliases in request order,
//! then release unrelated groups while a previous operation is still pending.
use std::{
    collections::{HashMap, VecDeque},
    sync::{Arc, Condvar, Mutex, MutexGuard},
};
#[derive(Default)]
struct State {
    serial: u64,
    admitting: VecDeque<u64>,
    queues: HashMap<String, VecDeque<u64>>,
    count: usize,
    running: usize,
}
#[derive(Default)]
pub struct Coordinator {
    state: Mutex<State>,
    changed: Condvar,
}
pub struct Ticket {
    owner: Arc<Coordinator>,
    id: u64,
    keys: Vec<String>,
    running: bool,
}
impl Coordinator {
    fn wait(&self, predicate: impl FnMut(&mut State) -> bool) -> MutexGuard<'_, State> {
        let mut predicate = predicate;
        let mut state = self
            .state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        while predicate(&mut state) {
            state = self
                .changed
                .wait(state)
                .unwrap_or_else(std::sync::PoisonError::into_inner);
        }
        state
    }
    pub fn reserve(self: &Arc<Self>) -> Ticket {
        let mut state = self.wait(|s| s.count >= 64);
        state.serial += 1;
        let id = state.serial;
        state.count += 1;
        state.admitting.push_back(id);
        Ticket {
            owner: self.clone(),
            id,
            keys: vec![],
            running: false,
        }
    }
    pub fn drain(&self) {
        drop(self.wait(|s| s.count > 0))
    }
}
impl Ticket {
    pub fn enter(&self) {
        drop(self.owner.wait(|s| s.admitting.front() != Some(&self.id)));
    }
    // Later tickets cannot pass enter until this ticket has been dropped.
    pub fn exclusive(&self) {
        drop(self.owner.wait(|s| !s.queues.is_empty() || s.running != 0));
    }
    pub fn run(&mut self, mut keys: Vec<String>) {
        keys.sort();
        keys.dedup();
        let owner = &self.owner;
        self.keys = keys;
        let mut state = owner
            .state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        assert_eq!(state.admitting.pop_front(), Some(self.id));
        for key in &self.keys {
            state
                .queues
                .entry(key.clone())
                .or_default()
                .push_back(self.id);
        }
        drop(state);
        owner.changed.notify_all();
        let mut state = owner.wait(|s| {
            s.running >= 4
                || self
                    .keys
                    .iter()
                    .any(|k| s.queues[k].front() != Some(&self.id))
        });
        state.running += 1;
        self.running = true;
    }
}
impl Drop for Ticket {
    fn drop(&mut self) {
        let mut state = self
            .owner
            .state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        state.admitting.retain(|id| *id != self.id);
        for key in &self.keys {
            if let Some(queue) = state.queues.get_mut(key) {
                queue.retain(|id| *id != self.id);
                if queue.is_empty() {
                    state.queues.remove(key);
                }
            }
        }
        if self.running {
            state.running -= 1
        }
        state.count -= 1;
        drop(state);
        self.owner.changed.notify_all();
    }
}

#[test]
fn unrelated_scopes_progress_while_a_group_waits() {
    use std::{sync::mpsc, thread, time::Duration};
    let queue = Arc::new(Coordinator::default());
    let mut first = queue.reserve();
    first.enter();
    first.run(vec!["a".into()]);
    let mut group = queue.reserve();
    let mut independent = queue.reserve();
    let (tx, rx) = mpsc::channel();
    let finish = tx.clone();
    let blocked = thread::spawn(move || {
        group.enter();
        group.run(vec!["b".into(), "a".into()]);
        finish.send("group").unwrap()
    });
    let free = thread::spawn(move || {
        independent.enter();
        independent.run(vec!["c".into()]);
        tx.send("free").unwrap()
    });
    assert_eq!(rx.recv_timeout(Duration::from_secs(3)).unwrap(), "free");
    drop(first);
    assert_eq!(rx.recv_timeout(Duration::from_secs(3)).unwrap(), "group");
    free.join().unwrap();
    blocked.join().unwrap();
    queue.drain();
    assert!(
        queue
            .state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .queues
            .is_empty()
    );
}
