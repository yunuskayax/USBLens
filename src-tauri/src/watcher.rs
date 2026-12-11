//! Keeps one directory watcher per connected USB drive letter and turns their
//! raw change bursts into file-activity log entries.

use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use crate::files::{self, FileEvent, RawChange};
use crate::model::{DeviceKind, UsbDevice};
use crate::platform;

/// A burst is written once the drive has been quiet this long…
const QUIET: Duration = Duration::from_secs(2);
/// …or at the latest after this long (very long copies).
const MAX_AGE: Duration = Duration::from_secs(60);

struct Active {
    id: u64,
    stop: platform::Stopper,
    instance_id: String,
    name: String,
}

#[derive(Default)]
struct Inner {
    active: Mutex<HashMap<String, Active>>,
    next_id: AtomicU64,
}

#[derive(Clone)]
pub struct FileWatch {
    inner: Arc<Inner>,
    tx: Sender<(String, Vec<RawChange>)>,
}

impl FileWatch {
    /// `on_flush` gets the merged entries (already filtered) on a worker thread.
    pub fn new(on_flush: impl Fn(Vec<FileEvent>) + Send + 'static) -> Self {
        let inner = Arc::new(Inner::default());
        let (tx, rx) = mpsc::channel::<(String, Vec<RawChange>)>();
        let lookup = inner.clone();
        std::thread::spawn(move || {
            // letter -> (first change, last change, changes)
            let mut pending: HashMap<String, (Instant, Instant, Vec<RawChange>)> = HashMap::new();
            loop {
                match rx.recv_timeout(Duration::from_millis(500)) {
                    Ok((letter, changes)) => {
                        let now = Instant::now();
                        let e = pending.entry(letter).or_insert_with(|| (now, now, Vec::new()));
                        e.1 = now;
                        e.2.extend(changes);
                    }
                    Err(RecvTimeoutError::Timeout) => {}
                    Err(RecvTimeoutError::Disconnected) => break,
                }
                let ready: Vec<String> = pending
                    .iter()
                    .filter(|(_, (first, last, _))| last.elapsed() >= QUIET || first.elapsed() >= MAX_AGE)
                    .map(|(k, _)| k.clone())
                    .collect();
                for letter in ready {
                    let Some((_, _, raw)) = pending.remove(&letter) else { continue };
                    let (instance_id, name) = lookup
                        .active
                        .lock()
                        .ok()
                        .and_then(|a| a.get(&letter).map(|x| (x.instance_id.clone(), x.name.clone())))
                        .unwrap_or_default();
                    let at = chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Secs, true);
                    let user = std::env::var(if cfg!(windows) { "USERNAME" } else { "USER" }).unwrap_or_default();
                    let events = files::to_events(files::coalesce(&raw), &at, &letter, &instance_id, &name, &user);
                    if !events.is_empty() {
                        on_flush(events);
                    }
                }
            }
        });
        Self { inner, tx }
    }

    /// Start watching new USB drive letters and stop the ones that are gone.
    /// With `enabled == false` every watcher is stopped.
    pub fn sync(&self, devices: &[UsbDevice], enabled: bool) {
        let mut wanted: HashMap<String, (String, String)> = HashMap::new();
        if enabled {
            for d in devices.iter().filter(|d| d.kind == DeviceKind::Storage && d.connected && !d.disabled) {
                for l in &d.drive_letters {
                    wanted.insert(l.to_ascii_uppercase(), (d.instance_id.clone(), d.name.clone()));
                }
            }
        }
        let Ok(mut active) = self.inner.active.lock() else { return };

        let gone: Vec<String> = active.keys().filter(|k| !wanted.contains_key(*k)).cloned().collect();
        for k in gone {
            if let Some(a) = active.remove(&k) {
                (a.stop)();
            }
        }

        for (letter, (instance_id, name)) in wanted {
            if let Some(a) = active.get_mut(&letter) {
                // Same letter, maybe a different stick now: keep the watcher, update the owner.
                a.instance_id = instance_id;
                a.name = name;
                continue;
            }
            let id = self.inner.next_id.fetch_add(1, Ordering::Relaxed);
            let tx = self.tx.clone();
            let l = letter.clone();
            let on_changes = Box::new(move |c: Vec<RawChange>| {
                let _ = tx.send((l.clone(), c));
            });
            let inner = self.inner.clone();
            let l = letter.clone();
            let on_exit = Box::new(move || {
                if let Ok(mut a) = inner.active.lock() {
                    if a.get(&l).map(|x| x.id) == Some(id) {
                        a.remove(&l);
                    }
                }
            });
            match platform::watch_drive(&letter, on_changes, on_exit) {
                Ok(stop) => {
                    active.insert(letter, Active { id, stop, instance_id, name });
                }
                Err(e) => eprintln!("file watch {letter}: {e}"),
            }
        }
    }
}
