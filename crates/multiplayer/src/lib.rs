// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The Conic Nexus cross-LAN multiplayer session.
//!
//! [`NexusService`] owns the session, its background poll loop, and the
//! reconciler. The download task's abort handle is owned by the app, which
//! aborts the tokio task it spawned.

use std::{
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::Duration,
};

use log::{info, warn};

use crate::{error::Result, library::check_library_valid, metadata::LIBRARY};

pub mod error;
pub mod library;
mod metadata;
pub mod nexus;
mod nodes;
pub mod room_code;

pub use error::Error;
pub use library::{
    LibrarySink, check_library_valid as check_library, download_library, is_supported, library_dir,
};
pub use nexus::{NexusSession, PeerInfo, SessionConfig, SessionEvent, SessionState};
pub use room_code::is_room_code_valid;

/// The channel name the app routes Conic Nexus notices under, through its
/// [`EventSink`].
pub const EVENT_CHANNEL: &str = "conic-nexus://event";
/// `CONIC_NEXUS_EVENT_STATE_CHANGED` is the one event type the poll loop reads a
/// version out of when it reconciles.
pub const CONIC_NEXUS_EVENT_STATE_CHANGED: i32 = 0;
pub const EVENT_POLL_INTERVAL: Duration = Duration::from_millis(100);
pub const RECONCILE_EVERY: u32 = 5;

/// Called from the poll thread, so whatever it closes over has to be
/// `Send + Sync`; the app marshals the event onto its own event loop.
pub type EventSink = shared::Sink<SessionEvent>;

pub struct NexusService {
    session: Mutex<Option<Arc<NexusSession>>>,
    poll_thread: Mutex<Option<thread::JoinHandle<()>>>,
    shutdown_flag: Arc<AtomicBool>,
    last_state_version: Arc<Mutex<u64>>,
    events: EventSink,
}

impl NexusService {
    pub fn new(events: EventSink) -> Self {
        NexusService {
            session: Mutex::new(None),
            poll_thread: Mutex::new(None),
            shutdown_flag: Arc::new(AtomicBool::new(false)),
            last_state_version: Arc::new(Mutex::new(0)),
            events,
        }
    }

    /// Stopping is called on the app's exit event; the poll thread must be
    /// joined before the session is destroyed.
    pub fn shutdown(&self) {
        info!("Shutting down multiplayer plugin");
        self.shutdown_flag.store(true, Ordering::SeqCst);
        if let Some(handle) = self.poll_thread.lock().expect("Internal error").take() {
            info!("Joining poll thread");
            // A panicking poll thread was discarded in silence; the join is the
            // only place that can tell.
            if handle.join().is_err() {
                warn!("The Conic Nexus poll thread panicked");
            }
        }
        if let Some(session) = self.session.lock().expect("Internal error").take() {
            info!("Destroy nexus session");
            session.destroy();
        }
        info!("Plugin stopped");
    }

    /// The session, loading the library and starting the poll loop on first
    /// use. Idempotent and race-safe.
    pub async fn session(&self) -> Result<Arc<NexusSession>> {
        if let Some(session) = self.session.lock().expect("Internal error").as_ref() {
            return Ok(session.clone());
        }

        check_library_valid().await?;
        let library = LIBRARY.ok_or(Error::UnsupportedPlatform)?;
        let path = library_dir().join(library.filename);
        let session = NexusSession::load(&path).await?;
        session.configure(&SessionConfig {
            public_nodes: nodes::fetch_public_nodes().await,
            data_dir: Some(library_dir()),
            motd: None,
        })?;

        let session = Arc::new(session);
        {
            let mut slot = self.session.lock().expect("Internal error");
            if let Some(existing) = slot.as_ref() {
                session.destroy();
                return Ok(existing.clone());
            }
            *slot = Some(session.clone());
        }

        self.spawn_poll_thread(session.clone());
        Ok(session)
    }

    pub async fn ensure_started(&self) -> Result<()> {
        self.session().await.map(|_| ())
    }

    /// Creates a room, minting a code when none is given.
    pub async fn create_room(
        &self,
        player_name: Option<&str>,
        room_code: Option<&str>,
    ) -> Result<()> {
        let session = self.session().await?;
        session.create_room(player_name, room_code)
    }

    pub async fn join_room(&self, room_code: &str, player_name: Option<&str>) -> Result<()> {
        let session = self.session().await?;
        session.join_room(room_code, player_name)
    }

    /// Leaves the room and returns the session to waiting.
    pub async fn leave_room(&self) -> Result<()> {
        let session = self.session().await?;
        session.reset_to_waiting()
    }

    pub async fn get_session_state(&self) -> Result<SessionState> {
        let session = self.session().await?;
        session.get_state()
    }

    pub async fn query_peers(&self) -> Result<Vec<PeerInfo>> {
        let session = self.session().await?;
        session.query_peers()
    }

    pub async fn recent_logs(&self, limit: Option<u32>) -> Result<Vec<String>> {
        let session = self.session().await?;
        session.recent_logs(limit.unwrap_or(100))
    }

    /// Whether `room_code` is well-formed, using the library's own check, as
    /// opposed to the standalone [`is_room_code_valid`] the UI uses.
    pub async fn room_code_is_valid(&self, room_code: &str) -> Result<bool> {
        let session = self.session().await?;
        Ok(session.room_code_is_valid(room_code))
    }

    pub async fn version(&self) -> Result<String> {
        let session = self.session().await?;
        Ok(session.version())
    }

    pub async fn configure(&self, config: &SessionConfig) -> Result<()> {
        let session = self.session().await?;
        session.configure(config)
    }

    fn spawn_poll_thread(&self, session: Arc<NexusSession>) {
        let mut slot = self.poll_thread.lock().expect("Internal error");
        if slot.is_some() {
            return;
        }
        *slot = Some(thread::spawn({
            let shutdown = self.shutdown_flag.clone();
            let last_state_version = self.last_state_version.clone();
            let events = self.events.clone();
            move || poll_loop(session, shutdown, last_state_version, events)
        }));
    }
}

impl Drop for NexusService {
    fn drop(&mut self) {
        self.shutdown();
    }
}

/// Drains the event queue and hands every notice to the sink. The periodic
/// `get_state` reconciliation synthesises a STATE_CHANGED notice for events the
/// bounded queue dropped.
fn poll_loop(
    session: Arc<NexusSession>,
    shutdown: Arc<AtomicBool>,
    last_state_version: Arc<Mutex<u64>>,
    events: EventSink,
) {
    let mut reconcile_ticks: u32 = 0;
    while !shutdown.load(Ordering::SeqCst) {
        loop {
            match session.poll_event() {
                Ok(Some(event)) => {
                    if event.r#type == CONIC_NEXUS_EVENT_STATE_CHANGED
                        && let Some(version) = event.payload.get("version").and_then(|v| v.as_u64())
                    {
                        let mut last = last_state_version.lock().expect("Internal error");
                        if version > *last {
                            *last = version;
                        }
                    }
                    events(event);
                }
                Ok(None) => break,
                Err(error) => {
                    log::error!("Conic Nexus poll_event failed: {error}");
                    break;
                }
            }
        }

        reconcile_ticks += 1;
        if reconcile_ticks >= RECONCILE_EVERY {
            reconcile_ticks = 0;
            match session.get_state() {
                Ok(state) => {
                    let mut last = last_state_version.lock().expect("Internal error");
                    if state.version > *last {
                        *last = state.version;
                        let event = SessionEvent {
                            sequence: 0,
                            r#type: CONIC_NEXUS_EVENT_STATE_CHANGED,
                            payload: serde_json::json!({
                                "state": state.state,
                                "version": state.version,
                            }),
                        };
                        events(event);
                    }
                }
                Err(error) => {
                    log::debug!("the Conic Nexus session state could not be read: {error}")
                }
            }
        }

        thread::sleep(EVENT_POLL_INTERVAL);
    }
}
