// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The Conic Nexus dialog — its four screens,
//! the session it drives and the peers it polls.
//!
//! One module holds what five did: the events turn the poll thread's notices into
//! state, the extension's download runs through the task centre, and a download
//! snapshot becomes the progress bar's numbers. The state is a field and the
//! service travels with it.
//!
//! The crate reports through sinks that may be called on a worker thread, so both
//! streams — the session's notices and the download's ticks — land in channels and
//! reach the shell as one subscription.

use std::sync::{Arc, Mutex, OnceLock};

use download::progress::DownloadSnapshot;
use futures::channel::mpsc;
use iced::Subscription;
use multiplayer::{NexusService, PeerInfo, SessionEvent, SessionState};
use serde_json::Value;
use shared::task::{TaskKind, TaskSpec, TaskTarget};

use crate::overlays::multiplayer::{
    Component, MultiplayerDownloadProgress, MultiplayerExtension, MultiplayerExtensionMessage,
    MultiplayerManager, MultiplayerManagerMessage, MultiplayerPlayer,
};
use crate::services::tasks::center::{CancelDecision, TaskCenter, TaskHandle};
use crate::support::generation::{Gate, Token};
use iced::Task;
use shared::task::{TaskProgress, TaskStage};

/// Whether the Conic Nexus library is present and valid, which decides the
/// screen the dialog opens on.
async fn library_ready() -> bool {
    // The library logs a checksum mismatch itself; this covers the rest, so a
    // dialog stuck on its download screen has a cause in the log.
    match multiplayer::check_library().await {
        Ok(()) => true,
        Err(error) => {
            log::debug!(
                "the Conic Nexus library is not ready, so the dialog will offer to download it: \
                 {error}"
            );
            false
        }
    }
}

/// How often the peer list is asked for: slowly once the local peer's NAT code is
/// known, quickly until it is.
const NAT_POLL_KNOWN: std::time::Duration = std::time::Duration::from_secs(60);
const NAT_POLL_UNKNOWN: std::time::Duration = std::time::Duration::from_secs(10);

/// `MultiplayerState.component`, as a value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum Screen {
    /// `""`: nothing mounted.
    #[default]
    None,
    /// `"downloadDescription"`.
    Description,
    /// `"downloadProgress"`.
    Progress,
    /// `"multiplayerManager"`.
    Manager,
}

impl Screen {
    fn component(self) -> Component {
        match self {
            Self::None => Component::None,
            Self::Description => Component::DownloadDescription,
            Self::Progress => Component::DownloadProgress,
            Self::Manager => Component::MultiplayerManager,
        }
    }
}

/// `MultiplayerState.download-*`: the progress bar's numbers and its headline.
#[derive(Debug, Clone, Default, PartialEq)]
struct Download {
    /// `"prepare"` | `"downloading"` | `"finished"`.
    phase: &'static str,
    loading: bool,
    value: f32,
    max: f32,
    value_text: String,
    max_text: String,
}

impl Download {
    /// `download-phase-text`.
    fn phase_text(&self) -> &'static str {
        match self.phase {
            "finished" => crate::i18n::multiplayer::multiplayer::done(),
            "downloading" => crate::i18n::multiplayer::multiplayer::downloading_the_conic_nexus_extension(),
            _ => crate::i18n::multiplayer::multiplayer::preparing_to_download_the_conic_nexus_extension(),
        }
    }

    /// `show-download-bytes`: the counter is drawn only once both are known.
    fn show_bytes(&self) -> bool {
        self.value > 0.0 && self.max > 0.0
    }
}

/// What the dialog reports.
#[derive(Debug, Clone)]
pub enum Message {
    /// The title bar's globe: the library decides which screen opens.
    Open,
    /// `MultiplayerState.close`: hides the dialog while the session keeps its
    /// state, as a press on the scrim does.
    Close,
    /// The library probe came back.
    Library(bool),
    /// A screen's own press.
    Extension(MultiplayerExtensionMessage),
    /// The session state came back.
    Session(Box<Result<SessionState, String>>),
    /// The peer list came back.
    Peers(Result<Vec<PeerInfo>, String>),
    /// One notice off the library's event stream.
    Noticed(SessionEvent),
    /// One reading of the download's progress.
    Tick(download::progress::DownloadSnapshot),
    /// The download finished; `true` when the library is now there.
    Downloaded(bool),
    /// The poll clock: ask for the peers again.
    Poll,
}

/// The multiplayer dialog: its state, its service and the two channels the crate
/// reports through.
pub struct Multiplayer {
    visible: bool,
    screen: Screen,
    /// `MultiplayerState.state`.
    state: &'static str,
    /// `MultiplayerState.room-code`.
    room_code: String,
    /// `MultiplayerState.players`, already in the card's own shape so the overlay
    /// can borrow it.
    players: Vec<MultiplayerPlayer>,
    /// `MultiplayerState.url`: the address a guest is handed.
    url: String,
    /// `MultiplayerState.has-fault` with its code and message.
    fault: Option<(i32, String)>,
    /// `MultiplayerState.code-input`, `-open` and `-valid`.
    code_input: String,
    code_input_open: bool,
    /// `MultiplayerState.code-copied`.
    copied: bool,
    /// `MultiplayerState.has-local-peer` and `local-nat-code`.
    has_local_peer: bool,
    local_nat_code: i32,
    /// `MultiplayerState.download-*`.
    download: Download,
    /// The service, built once: a dialog that opened before it existed would have
    /// no session to drive.
    service: Arc<NexusService>,
    /// The running download's card in the task centre.
    download_task: Option<i32>,
    /// The download's claim on the interface, so a superseded run's ticks are
    /// dropped.
    download_gate: Gate,
    /// The last token issued, kept so the cancel can invalidate the right run.
    download_token: Option<Token>,
    /// The peer list as the crate reported it, for the local peer's NAT code.
    peers: Vec<PeerInfo>,
}

impl Multiplayer {
    pub fn new() -> Self {
        let (notice_tx, notice_rx) = mpsc::unbounded();
        NOTICES.set(Mutex::new(Some(notice_rx))).ok();

        let (tick_tx, tick_rx) = mpsc::unbounded();
        TICKS.set(Mutex::new(Some(tick_rx))).ok();
        DOWNLOAD_TICKS.set(tick_tx).ok();

        NOTICE_SENDER.set(notice_tx).ok();
        let sink: multiplayer::EventSink = Arc::new(move |event| {
            if let Some(notices) = NOTICE_SENDER.get() {
                let _ = notices.unbounded_send(event);
            }
        });

        Self {
            visible: false,
            screen: Screen::None,
            state: "waiting",
            room_code: String::new(),
            players: Vec::new(),
            url: String::new(),
            fault: None,
            code_input: String::new(),
            code_input_open: false,
            copied: false,
            has_local_peer: false,
            local_nat_code: -1,
            download: Download {
                phase: "prepare",
                loading: true,
                ..Download::default()
            },
            service: Arc::new(NexusService::new(sink)),
            download_task: None,
            download_gate: Gate::new(),
            download_token: None,
            peers: Vec::new(),
        }
    }

    /// `MultiplayerState.visible`.
    pub fn visible(&self) -> bool {
        self.visible
    }

    /// The dialog, composed from the state the binding holds.
    pub fn overlay(&self) -> MultiplayerExtension {
        use crate::overlays::multiplayer::MultiplayerConnect;

        let nat = nat_label(self.local_nat_code);
        let (fault_code, fault_message) = self
            .fault
            .as_ref()
            .map_or((0, ""), |(code, message)| (*code, message.as_str()));

        let mut extension = MultiplayerExtension::new().component(self.screen.component());
        let mut connect = MultiplayerConnect::new()
            .shown(self.screen.component())
            // The panel's own size, which the slide and the screens measure from.
            .content_width(extension.content_width())
            .phase(crate::graphics::widgets::containers::slide_transition::Phase::Shown)
            .manager(
                MultiplayerManager::new()
                    .shown(crate::overlays::multiplayer::multiplayer_manager::screen(
                        self.state,
                        self.code_input_open,
                    ))
                    .local_nat_label(nat.to_owned())
                    .show_nat(self.has_local_peer)
                    .room_code(self.room_code.clone())
                    .code_copied(self.copied)
                    .players(self.players.clone())
                    .code_input(self.code_input.clone())
                    .code_input_valid(multiplayer::is_room_code_valid(&self.code_input))
                    .has_fault(self.fault.is_some())
                    .fault_code(fault_code)
                    .fault_message(fault_message.to_owned()),
            )
            .progress(
                MultiplayerDownloadProgress::new()
                    .download_phase_text(self.download.phase_text().to_owned())
                    .show_download_bytes(self.download.show_bytes())
                    .download_value_text(self.download.value_text.clone())
                    .download_max_text(self.download.max_text.clone())
                    .download_loading(self.download.loading)
                    .download_value(self.download.value)
                    .download_max(self.download.max),
            );

        let width = extension.content_width();
        connect = connect.progress(
            MultiplayerDownloadProgress::new()
                .content_width(width)
                .download_phase_text(self.download.phase_text().to_owned())
                .show_download_bytes(self.download.show_bytes())
                .download_value_text(self.download.value_text.clone())
                .download_max_text(self.download.max_text.clone())
                .download_loading(self.download.loading)
                .download_value(self.download.value)
                .download_max(self.download.max),
        );

        extension = extension.connect(connect);

        extension
    }

    /// The title bar's globe: the library decides whether the dialog opens on its
    /// own download screen or on the session.
    pub fn open(&mut self) -> iced::Task<Message> {
        iced::Task::perform(library_ready(), Message::Library)
    }

    /// Applies what the services reported.
    pub fn update(
        &mut self,
        message: Message,
        shared: &mut crate::shared::Shared,
        centre: &Arc<TaskCenter>,
    ) -> iced::Task<Message> {
        match message {
            Message::Open => self.open(),
            Message::Close => {
                self.visible = false;

                iced::Task::none()
            }
            Message::Library(ready) => {
                self.visible = true;
                self.screen = if ready {
                    Screen::Manager
                } else {
                    Screen::Description
                };

                match ready {
                    true => self.refresh(),
                    false => iced::Task::none(),
                }
            }
            Message::Extension(message) => self.extension(message, shared, centre),
            Message::Session(state) => match *state {
                Ok(session) => {
                    self.apply_session(&session);
                    self.poll_peers()
                }
                Err(error) => {
                    log::warn!(target: "multiplayer", "failed to read the session state: {error}");

                    iced::Task::none()
                }
            },
            Message::Peers(peers) => {
                match peers {
                    Ok(peers) => self.apply_peers(&peers),
                    Err(error) => {
                        log::warn!(target: "multiplayer", "failed to ask for the peers: {error}");
                    }
                }

                iced::Task::none()
            }
            Message::Noticed(event) => self.noticed(&event),
            Message::Tick(snapshot) => {
                // A run that was cancelled or replaced has no claim on the bar.
                if self.download_token.as_ref().is_some_and(Token::is_current) {
                    self.download = download_view(&snapshot);
                }

                iced::Task::none()
            }
            Message::Downloaded(ok) => {
                self.download_task = None;
                if ok {
                    self.download.phase = "finished";
                    self.download.loading = false;
                    self.download.value = self.download.max;
                    self.download.value_text = self.download.max_text.clone();
                    self.screen = Screen::Manager;
                }

                iced::Task::none()
            }
            Message::Poll => self.poll_peers(),
        }
    }

    /// The three screens' own presses.
    fn extension(
        &mut self,
        message: MultiplayerExtensionMessage,
        shared: &mut crate::shared::Shared,
        centre: &Arc<TaskCenter>,
    ) -> iced::Task<Message> {
        match message {
            MultiplayerExtensionMessage::Description(description) => {
                use crate::overlays::multiplayer::MultiplayerDownloadDescriptionMessage as Description;

                match description {
                    Description::Close => {
                        self.visible = false;

                        iced::Task::none()
                    }
                    Description::StartDownload => {
                        self.screen = Screen::Progress;

                        self.start_download(centre)
                    }
                }
            }
            MultiplayerExtensionMessage::Progress(progress) => {
                use crate::overlays::multiplayer::MultiplayerDownloadProgressMessage as Progress;

                match progress {
                    Progress::CancelDownload => {
                        // The card's own X goes through the same ten-second rule, so
                        // the two paths cannot disagree.
                        if let Some(id) = self.download_task.take() {
                            match centre.request_cancel(id) {
                                CancelDecision::Immediate => centre.cancel_now(id),
                                CancelDecision::NeedsConfirm(_) => {
                                    shared.dialogs.open =
                                        Some(crate::shared::Dialog::ConfirmCancelTask);
                                }
                                // The run already ended: nothing to stop.
                                CancelDecision::Unknown => {}
                            }
                        }
                        self.download_gate.invalidate();
                        self.screen = Screen::Description;
                        self.visible = false;

                        iced::Task::none()
                    }
                }
            }
            MultiplayerExtensionMessage::Manager(manager) => self.manager(manager, shared),
        }
    }

    fn manager(
        &mut self,
        message: MultiplayerManagerMessage,
        shared: &mut crate::shared::Shared,
    ) -> iced::Task<Message> {
        let player_name = shared
            .accounts
            .current
            .as_ref()
            .map(|current| current.name.clone())
            .unwrap_or_default();

        match message {
            MultiplayerManagerMessage::CreateRoom => {
                let service = Arc::clone(&self.service);
                self.fault = None;

                iced::Task::perform(
                    async move {
                        service
                            .create_room(Some(&player_name), None)
                            .await
                            .map_err(|error| error.to_string())
                    },
                    |result| match result {
                        Ok(()) => Message::Poll,
                        Err(error) => {
                            log::error!(target: "multiplayer", "failed to create a room: {error}");

                            Message::Poll
                        }
                    },
                )
            }
            MultiplayerManagerMessage::JoinRoom => {
                let code = self.code_input.trim().to_owned();
                if code.is_empty() {
                    return iced::Task::none();
                }
                let service = Arc::clone(&self.service);
                self.fault = None;

                iced::Task::perform(
                    async move {
                        service
                            .join_room(&code, Some(&player_name))
                            .await
                            .map_err(|error| error.to_string())
                    },
                    |result| match result {
                        Ok(()) => {
                            // The field closes on success; the screen follows the
                            // session's own state from there.
                            Message::Poll
                        }
                        Err(error) => {
                            log::error!(target: "multiplayer", "failed to join a room: {error}");

                            Message::Poll
                        }
                    },
                )
            }
            MultiplayerManagerMessage::LeaveRoom => self.leave(),
            MultiplayerManagerMessage::CopyRoomCode => {
                // iced's own clipboard write is a task, so the "copied" flag is set
                // here and the platform puts the code where the reader can paste it.
                self.copied = true;
                let code = self.room_code.clone();

                iced::Task::batch([iced::clipboard::write(code), iced::Task::none()])
            }
            MultiplayerManagerMessage::CodeInput(code) => {
                self.code_input = code;

                iced::Task::none()
            }
            MultiplayerManagerMessage::OpenCodeInput => {
                self.code_input_open = true;
                self.code_input.clear();

                iced::Task::none()
            }
            MultiplayerManagerMessage::CloseCodeInput => {
                self.code_input_open = false;
                self.code_input.clear();

                iced::Task::none()
            }
        }
    }

    /// `leave-room`: the session goes back to waiting and everything it filled in
    /// goes with it, because a stale room code would be shown to the next guest.
    fn leave(&mut self) -> iced::Task<Message> {
        let service = Arc::clone(&self.service);

        iced::Task::perform(
            async move {
                service
                    .leave_room()
                    .await
                    .map_err(|error| error.to_string())
            },
            |result| match result {
                Ok(()) => Message::Session(Box::new(Err(String::new()))),
                Err(error) => {
                    log::error!(target: "multiplayer", "failed to leave the room: {error}");

                    Message::Poll
                }
            },
        )
    }

    /// `push-refresh`: the session state.
    fn refresh(&mut self) -> iced::Task<Message> {
        let service = Arc::clone(&self.service);

        iced::Task::perform(
            async move {
                service
                    .get_session_state()
                    .await
                    .map_err(|error| error.to_string())
            },
            |state| Message::Session(Box::new(state)),
        )
    }

    /// `push-refresh-peers`: the mesh's peers, which is where the NAT code comes
    /// from.
    fn poll_peers(&mut self) -> iced::Task<Message> {
        let service = Arc::clone(&self.service);

        iced::Task::perform(
            async move {
                service
                    .query_peers()
                    .await
                    .map_err(|error| error.to_string())
            },
            Message::Peers,
        )
    }

    /// `start-download`: the extension's download, through the task centre so its
    /// card, its lane and its cancel rule are every other download's.
    fn start_download(&mut self, centre: &Arc<TaskCenter>) -> iced::Task<Message> {
        self.download = Download {
            phase: "prepare",
            loading: true,
            ..Download::default()
        };
        let token = self.download_gate.issue();
        self.download_token = Some(token.clone());

        let spec = TaskSpec {
            kind: TaskKind::LibraryDownload,
            subject: "Conic Nexus".to_owned(),
            context: String::new(),
            target: TaskTarget::MultiplayerLibrary,
        };

        let id = centre.submit(
            spec,
            Box::new(move |task: TaskHandle| {
                task.update(TaskStage::Preparing, TaskProgress::Indeterminate);
            }),
        );
        self.download_task = Some(id);

        iced::Task::perform(run_download(), Message::Downloaded)
    }

    fn apply_session(&mut self, session: &SessionState) {
        self.state = state_name(&Value::String(session.state.clone()));
        self.room_code = session.room_code.clone();

        let detail = &session.detail;
        if let Some(profiles) = detail.get("profiles").and_then(Value::as_array) {
            self.players = profiles
                .iter()
                .map(|profile| {
                    let text = |key: &str| {
                        profile
                            .get(key)
                            .and_then(Value::as_str)
                            .unwrap_or_default()
                            .to_owned()
                    };

                    MultiplayerPlayer {
                        machine_id: text("machine_id"),
                        name: text("name"),
                        vendor: text("vendor"),
                        kind: text("kind"),
                    }
                })
                .collect();
        }
        if let Some(url) = detail.get("url").and_then(Value::as_str) {
            self.url = url.to_owned();
        }
        if let Some(error) = detail.get("error") {
            self.fault = Some((
                error
                    .get("code")
                    .and_then(Value::as_i64)
                    .unwrap_or_default() as i32,
                error
                    .get("message")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_owned(),
            ));
        }
    }

    fn apply_peers(&mut self, peers: &[PeerInfo]) {
        self.peers = peers.to_vec();
        self.has_local_peer = false;
        self.local_nat_code = -1;

        for peer in peers {
            if peer.is_local {
                self.has_local_peer = true;
                self.local_nat_code = peer.nat;
            }
        }
    }

    fn noticed(&mut self, event: &SessionEvent) -> iced::Task<Message> {
        match event.r#type {
            // state-changed: the name arrives as a key or as the library's code.
            0 => {
                if let Some(value) = event.payload.get("state") {
                    self.state = state_name(value);
                }
            }
            // player-joined / player-left / host-ready / guest-ready.
            1..=4 => {
                if event.r#type == 3
                    && let Some(room) = event.payload.get("room").and_then(Value::as_str)
                {
                    self.room_code = room.to_owned();
                }
                if event.r#type == 4
                    && let Some(url) = event.payload.get("url").and_then(Value::as_str)
                {
                    self.url = url.to_owned();
                }
            }
            // fault
            5 => {
                self.fault = Some((
                    event
                        .payload
                        .get("code")
                        .and_then(Value::as_i64)
                        .unwrap_or_default() as i32,
                    event
                        .payload
                        .get("message")
                        .and_then(Value::as_str)
                        .unwrap_or_default()
                        .to_owned(),
                ));
                self.state = "exception";
            }
            _ => return iced::Task::none(),
        }

        self.refresh()
    }

    /// The dialog's subscription: the crate's two streams, and the peer clock.
    pub fn subscription(&self) -> Subscription<Message> {
        let mut subscriptions = vec![notices(), ticks()];

        if self.visible && matches!(self.state, "host-ok" | "guest-ok") {
            let interval = if self.has_local_peer && self.local_nat_code != 0 {
                NAT_POLL_KNOWN
            } else {
                NAT_POLL_UNKNOWN
            };
            subscriptions.push(iced::time::every(interval).map(|_| Message::Poll));
        }

        Subscription::batch(subscriptions)
    }
}

impl Default for Multiplayer {
    fn default() -> Self {
        Self::new()
    }
}

/// Where the download's sink sends its readings, which the crate's closure cannot
/// Runs the download, reporting its result. The crate samples its own progress
/// through the sink the sender is built from.
async fn run_download() -> bool {
    {
        let sink: multiplayer::LibrarySink = Arc::new(|snapshot| {
            if let Some(sender) = DOWNLOAD_TICKS.get() {
                let _ = sender.unbounded_send(snapshot);
            }
        });

        match multiplayer::download_library(sink).await {
            Ok(()) => true,
            Err(error) => {
                log::error!(target: "multiplayer", "failed to download the library: {error}");

                false
            }
        }
    }
}

/// The channels' two producers and their two consumers. `OnceLock` because a
/// subscription is a fn that cannot borrow the binding: the sink the crate holds
/// pushes, and the stream `Subscription::run` builds is the only reader.
static NOTICE_SENDER: OnceLock<mpsc::UnboundedSender<SessionEvent>> = OnceLock::new();
static NOTICES: OnceLock<Mutex<Option<mpsc::UnboundedReceiver<SessionEvent>>>> = OnceLock::new();
static DOWNLOAD_TICKS: OnceLock<mpsc::UnboundedSender<DownloadSnapshot>> = OnceLock::new();
static TICKS: OnceLock<Mutex<Option<mpsc::UnboundedReceiver<DownloadSnapshot>>>> = OnceLock::new();

/// The session's notices, as the dialog's half of the subscription.
fn notices() -> Subscription<Message> {
    Subscription::run(notice_stream)
}

fn notice_stream() -> impl futures::Stream<Item = Message> {
    let receiver = NOTICES.get().and_then(|slot| slot.lock().ok()?.take());

    futures::stream::unfold(receiver, |receiver| async move {
        let mut receiver = receiver?;

        futures::StreamExt::next(&mut receiver)
            .await
            .map(|event| (Message::Noticed(event), Some(receiver)))
    })
}

/// The download's readings, likewise.
fn ticks() -> Subscription<Message> {
    Subscription::run(tick_stream)
}

fn tick_stream() -> impl futures::Stream<Item = Message> {
    let receiver = TICKS.get().and_then(|slot| slot.lock().ok()?.take());

    futures::stream::unfold(receiver, |receiver| async move {
        let mut receiver = receiver?;

        futures::StreamExt::next(&mut receiver)
            .await
            .map(|snapshot| (Message::Tick(snapshot), Some(receiver)))
    })
}

/// The session state machine's names, from the library's key or its numeric code.
fn state_name(value: &Value) -> &'static str {
    if let Some(name) = value.as_str() {
        return match name {
            "waiting" => "waiting",
            "host-scanning" => "host-scanning",
            "host-starting" => "host-starting",
            "host-ok" => "host-ok",
            "guest-connecting" => "guest-connecting",
            "guest-starting" => "guest-starting",
            "guest-ok" => "guest-ok",
            "exception" => "exception",
            _ => "unknown",
        };
    }

    match value.as_i64() {
        Some(0) => "waiting",
        Some(1) => "host-scanning",
        Some(2) => "host-starting",
        Some(3) => "host-ok",
        Some(4) => "guest-connecting",
        Some(5) => "guest-starting",
        Some(6) => "guest-ok",
        Some(7) => "exception",
        _ => "unknown",
    }
}

/// The library's own NAT names, which are left untranslated because they are the
/// mesh's vocabulary.
fn nat_label(code: i32) -> &'static str {
    match code {
        0 => "Unknown",
        1 => "OpenInternet",
        2 => "NoPAT",
        3 => "FullCone",
        4 => "Restricted",
        5 => "PortRestricted",
        6 => "Symmetric",
        7 => "SymUdpFirewall",
        8 => "SymmetricEasyInc",
        9 => "SymmetricEasyDec",
        -1 => "",
        _ => "NAT?",
    }
}

/// The download's numbers, as `presenter.rs` computed them: verification and a
/// download of unknown size prepare with a small bar, a counted one shows bytes.
fn download_view(snapshot: &download::progress::DownloadSnapshot) -> Download {
    use download::progress::DownloadPhase;

    let (phase, loading, value, max) = match snapshot.phase {
        DownloadPhase::VerifyExistingFiles => ("prepare", true, 0, 10),
        DownloadPhase::DownloadFiles => (
            if snapshot.total_bytes == 0 {
                "prepare"
            } else {
                "downloading"
            },
            snapshot.total_bytes == 0,
            snapshot.completed_bytes,
            snapshot.total_bytes,
        ),
    };

    Download {
        phase,
        loading,
        value: value as f32,
        max: max as f32,
        value_text: crate::support::formatting::bytes(value),
        max_text: crate::support::formatting::bytes(max),
    }
}

use crate::overlays::state::Message as OverlayMessage;
use crate::overlays::state::OverlayContext;
use crate::overlays::state::Overlays;
use crate::shell::Message as ShellMessage;

impl Overlays {
    pub(crate) fn multiplayer_message(
        &mut self,
        inner: crate::overlays::multiplayer::controller::Message,
        cx: &mut OverlayContext<'_>,
    ) -> Task<ShellMessage> {
        let mut dialog = std::mem::take(&mut self.multiplayer);
        let task = dialog.update(inner, &mut *cx.shared, &cx.services.centre);
        self.multiplayer = dialog;

        task.map(|inner| ShellMessage::Overlays(OverlayMessage::Multiplayer(inner)))
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{download_view, nat_label, state_name};

    #[test]
    fn a_state_arrives_as_a_key_or_as_a_code() {
        assert_eq!(state_name(&json!("host-ok")), "host-ok");
        assert_eq!(state_name(&json!(3)), "host-ok");
        assert_eq!(state_name(&json!(99)), "unknown");
    }

    #[test]
    fn the_nat_label_is_the_librarys_own_name() {
        assert_eq!(nat_label(6), "Symmetric");
        assert_eq!(nat_label(-1), "");
    }

    #[test]
    fn an_unknown_total_prepares_with_a_small_bar() {
        let view = download_view(&download::progress::DownloadSnapshot {
            phase: download::progress::DownloadPhase::DownloadFiles,
            completed_bytes: 0,
            total_bytes: 0,
        });

        // A count of zero is not a bar: the phase prepares and no byte counter is
        // drawn, which is what `show-download-bytes` asked for.
        assert_eq!(view.phase, "prepare");
        assert!(view.loading);
        assert_eq!(view.max, 0.0);
        assert!(!view.show_bytes());
    }
}
