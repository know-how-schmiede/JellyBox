//! Nonblocking onboarding. One worker owns all API calls; cancelled replies are discarded.
use super::MenuWindow;
use crate::{
    input::Action,
    jellyfin::{
        self, Client, Connection, Discovered, Error, Item, Items, Library, Playback, ServerInfo,
        Session, Store,
    },
};
use slint::{ModelRc, SharedString, VecModel};
use std::{
    path::PathBuf,
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc, Arc,
    },
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

enum Task {
    Discover,
    Probe(String),
    Login(String),
    Logout(String),
    Browse(String, usize),
    Detail(String),
    Prepare(Item, u64),
}
impl Task {
    fn heading(&self) -> &'static str {
        match self {
            Self::Discover => "Server suchen",
            Self::Probe(_) => "Verbindung herstellen",
            Self::Login(_) => "Anmeldung vorbereiten",
            Self::Logout(_) => "Abmelden",
            Self::Browse(..) => "Bibliothek laden",
            Self::Detail(_) => "Titeldetails laden",
            Self::Prepare(..) => "Wiedergabe vorbereiten",
        }
    }
}
enum Event {
    Servers(Vec<Discovered>),
    Ready(ServerInfo, bool),
    Code(String),
    Connected(Box<Connection>),
    SignedOut,
    Items(Items),
    Detail(Item),
    Prepared(Box<Playback>),
    Failed(Error),
}
struct Job {
    handle: JoinHandle<()>,
    cancel: Arc<AtomicBool>,
    receiver: mpsc::Receiver<Event>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Page {
    Busy,
    Servers,
    Ready,
    Code,
    Connected,
    Libraries,
    Items,
    Detail,
    Error,
}
pub struct Connector {
    pub visible: bool,
    page: Page,
    title: String,
    body: String,
    code: String,
    labels: Vec<String>,
    selected: usize,
    servers: Vec<Discovered>,
    url: String,
    quick_enabled: bool,
    store: Store,
    job: Option<Job>,
    pending: Option<Task>,
    dirty: bool,
    libraries: Vec<Library>,
    items: Vec<Item>,
    total: usize,
    folders: Vec<(String, String, usize, usize)>,
    detail: Option<Item>,
    playback: Option<Playback>,
    reports: Vec<crate::jellyfin::Reporter>,
    shutdown_requested: bool,
    connection_text: Option<String>,
    error: bool,
}
fn cancelled(cancel: &AtomicBool) -> bool {
    cancel.load(Ordering::Relaxed)
}
fn work(
    task: Task,
    store: Store,
    sender: &mpsc::Sender<Event>,
    cancel: &AtomicBool,
) -> Result<(), Error> {
    if matches!(task, Task::Discover) {
        let servers = jellyfin::discover()?;
        if !cancelled(cancel) {
            let _ = sender.send(Event::Servers(servers));
        }
        return Ok(());
    }
    if matches!(
        task,
        Task::Browse(..) | Task::Detail(..) | Task::Prepare(..)
    ) {
        let session = store.load()?.ok_or(Error::Unauthorized)?;
        let client = Client::new(&session.server, &session.device_id)?;
        let event = match task {
            Task::Browse(parent, start) => Event::Items(client.items(&session, &parent, start)?),
            Task::Detail(item) => Event::Detail(client.item(&session, &item)?),
            Task::Prepare(item, start) => {
                Event::Prepared(Box::new(client.playback(&session, &item, start)?))
            }
            _ => unreachable!(),
        };
        if !cancelled(cancel) {
            let _ = sender.send(event);
        }
        return Ok(());
    }
    let url = match &task {
        Task::Probe(url) | Task::Login(url) | Task::Logout(url) => url,
        _ => unreachable!(),
    };
    let client = Client::new(url, &store.device_id()?)?;
    if matches!(task, Task::Logout(_)) {
        let session = store.load()?;
        store.forget()?;
        if let Some(session) = session {
            if client.info().is_ok_and(|info| info.id == session.server_id) {
                let _ = client.logout(&session);
            }
        }
        if !cancelled(cancel) {
            let _ = sender.send(Event::SignedOut);
        }
        return Ok(());
    }
    let info = client.info()?;
    if cancelled(cancel) {
        return Ok(());
    }
    match task {
        Task::Probe(_) => {
            if let Some(session) = store.load()? {
                if session.server_id == info.id {
                    match client.restore(session) {
                        Ok(connection) => {
                            if !cancelled(cancel) {
                                store.save(&connection.session)?;
                                let _ = sender.send(Event::Connected(Box::new(connection)));
                            }
                            return Ok(());
                        }
                        Err(Error::Unauthorized) => {
                            store.forget()?;
                            return Err(Error::Unauthorized);
                        }
                        Err(error) => return Err(error),
                    }
                }
            }
            let enabled = client.quick_enabled()?;
            if !cancelled(cancel) {
                let _ = sender.send(Event::Ready(info, enabled));
            }
        }
        Task::Login(_) => {
            let request = client.initiate()?;
            if cancelled(cancel) {
                return Ok(());
            }
            let _ = sender.send(Event::Code(request.code.clone()));
            let deadline = Instant::now() + Duration::from_secs(300);
            while Instant::now() < deadline && !cancelled(cancel) {
                if client.authorized(&request)? {
                    let connection = client.authenticate(info, &request)?;
                    if !cancelled(cancel) {
                        store.save(&connection.session)?;
                        let _ = sender.send(Event::Connected(Box::new(connection)));
                    }
                    return Ok(());
                }
                for _ in 0..20 {
                    if cancelled(cancel) {
                        return Ok(());
                    }
                    thread::sleep(Duration::from_millis(100));
                }
            }
            if !cancelled(cancel) {
                return Err(Error::Expired);
            }
        }
        Task::Logout(_) => unreachable!(),
        _ => unreachable!(),
    }
    Ok(())
}
impl Connector {
    pub fn new(url: Option<String>, path: PathBuf) -> Self {
        let mut connector = Self::idle(path);
        let chosen = connector
            .store
            .load()
            .ok()
            .flatten()
            .map(|session| session.server)
            .or(url);
        if let Some(url) = chosen {
            connector.url = url.clone();
            connector.start(Task::Probe(url));
        } else {
            connector.start(Task::Discover);
        }
        connector
    }
    fn idle(path: PathBuf) -> Self {
        Self {
            visible: true,
            page: Page::Busy,
            title: String::new(),
            body: String::new(),
            code: String::new(),
            labels: vec![],
            selected: 0,
            servers: vec![],
            url: String::new(),
            quick_enabled: false,
            store: Store::new(path),
            job: None,
            pending: None,
            dirty: true,
            libraries: vec![],
            items: vec![],
            total: 0,
            folders: vec![],
            detail: None,
            playback: None,
            reports: vec![],
            shutdown_requested: false,
            connection_text: None,
            error: false,
        }
    }
    fn content(&mut self, page: Page, title: &str, body: String, labels: Vec<String>) {
        eprintln!("JELLYBOX_PAGE page={page:?} actions={}", labels.len());
        self.page = page;
        self.error = false;
        self.title = title.into();
        self.body = body;
        self.code.clear();
        self.labels = labels;
        self.selected = 0;
        self.dirty = true;
    }
    fn start(&mut self, task: Task) {
        if matches!(&task, Task::Probe(_) | Task::Login(_) | Task::Logout(_)) {
            self.connection_text = None;
        }
        self.content(
            Page::Busy,
            task.heading(),
            "Bitte warten.".into(),
            vec!["Abbrechen".into()],
        );
        if let Some(job) = &self.job {
            job.cancel.store(true, Ordering::Relaxed);
            self.pending = Some(task);
            return;
        }
        let cancel = Arc::new(AtomicBool::new(false));
        let cancelled = cancel.clone();
        let store = self.store.clone();
        let (sender, receiver) = mpsc::channel();
        let reports = std::mem::take(&mut self.reports);
        let handle = thread::spawn(move || {
            for reporter in reports {
                reporter.finish();
            }
            if cancelled.load(Ordering::Relaxed) {
                return;
            }
            if let Err(error) = work(task, store, &sender, &cancelled) {
                if !cancelled.load(Ordering::Relaxed) {
                    let _ = sender.send(Event::Failed(error));
                }
            }
        });
        self.job = Some(Job {
            handle,
            cancel,
            receiver,
        });
    }
    fn hide(&mut self) {
        if let Some(job) = &self.job {
            job.cancel.store(true, Ordering::Relaxed);
        }
        self.pending = None;
        self.visible = false;
        self.code.clear();
        self.dirty = true;
    }
    pub fn show(&mut self) {
        self.visible = true;
        if self.connection_text.is_some() {
            self.show_connection();
        } else if self.url.is_empty() {
            self.start(Task::Discover);
        } else {
            self.start(Task::Probe(self.url.clone()));
        }
    }
    fn event(&mut self, event: Event) {
        match event {
            Event::Servers(servers) => {
                let mut labels: Vec<_> = servers
                    .iter()
                    .map(|s| format!("{} · {}", s.name, s.address))
                    .collect();
                labels.extend(["Erneut suchen".into(), "Lokale Testvideos".into()]);
                let body = if servers.is_empty() {
                    "Kein Server gefunden. Netzwerk prüfen oder die Serveradresse bei der Einrichtung angeben."
                } else {
                    "Server mit den Pfeiltasten auswählen und mit OK verbinden."
                };
                self.servers = servers;
                self.content(
                    Page::Servers,
                    "Jellyfin-Server auswählen",
                    body.into(),
                    labels,
                );
            }
            Event::Ready(info, enabled) => {
                self.quick_enabled = enabled;
                let transport = if self.url.starts_with("http://") {
                    "\nHTTP-Verbindung: Anmeldung und Daten werden unverschlüsselt übertragen."
                } else {
                    ""
                };
                let text = format!(
                    "{} · Jellyfin {}\n{}{}",
                    info.server_name,
                    info.version,
                    if enabled {
                        "Anmelden per Quick Connect. Kein Passwort am Pi erforderlich."
                    } else {
                        "Quick Connect ist auf dem Server deaktiviert."
                    },
                    transport
                );
                self.content(
                    Page::Ready,
                    "Mit Jellyfin anmelden",
                    text,
                    vec![
                        if enabled {
                            "Quick Connect starten"
                        } else {
                            "Erneut prüfen"
                        }
                        .into(),
                        "Anderen Server suchen".into(),
                        "Lokale Testvideos".into(),
                    ],
                );
            }
            Event::Code(code) => {
                self.content(Page::Code,"Anmeldung bestätigen","In einem bereits angemeldeten Jellyfin-Client:\nEinstellungen → Quick Connect öffnen und diesen Code bestätigen.".into(),vec!["Abbrechen".into(),"Neuen Code anfordern".into()]);
                self.code = code;
            }
            Event::Connected(connection) => {
                let names: Vec<_> = connection
                    .libraries
                    .iter()
                    .take(8)
                    .map(|view| view.name.as_str())
                    .collect();
                let libraries = if names.is_empty() {
                    "Keine Bibliotheken freigegeben.".into()
                } else {
                    names.join(" · ")
                };
                let text=format!("{}\nAngemeldet als {}\n\nBibliotheken: {}\n\nSitzung auf diesem Gerät gespeichert.",connection.info.server_name,connection.user.name,libraries);
                self.libraries = connection.libraries.clone();
                self.url = connection.session.server.clone();
                self.connection_text = Some(text);
                self.folders.clear();
                self.items.clear();
                self.show_libraries();
                eprintln!(
                    "JELLYBOX_SERVER connected=true libraries={}",
                    connection.libraries.len()
                );
            }
            Event::Items(result) => {
                self.items = result.items;
                self.total = result.total_record_count;
                self.show_items();
            }
            Event::Detail(item) => {
                self.detail = Some(item);
                self.show_detail(None);
            }
            Event::Prepared(playback) => {
                self.playback = Some(*playback);
                self.visible = false;
                self.dirty = true;
            }
            Event::SignedOut => {
                self.connection_text = None;
                self.libraries.clear();
                self.start(Task::Probe(self.url.clone()));
            }
            Event::Failed(error) => {
                eprintln!("JELLYBOX_SERVER request_failed=true");
                self.content(
                    Page::Error,
                    "Verbindung fehlgeschlagen",
                    error.to_string(),
                    vec![
                        "Erneut versuchen".into(),
                        "Server suchen".into(),
                        "Lokale Testvideos".into(),
                    ],
                );
                self.error = true;
            }
        }
    }
    pub fn poll(&mut self) {
        self.reports.retain(|reporter| !reporter.finished());
        if let Some(job) = &self.job {
            let events: Vec<_> = if cancelled(&job.cancel) {
                vec![]
            } else {
                job.receiver.try_iter().collect()
            };
            let finished = job.handle.is_finished();
            for event in events {
                self.event(event);
            }
            if finished {
                if let Some(job) = self.job.take() {
                    if job.handle.join().is_err() {
                        self.event(Event::Failed(Error::Network));
                    }
                }
                if let Some(task) = self.pending.take() {
                    self.start(task);
                }
            }
        }
    }
    pub fn action(&mut self, action: Action) {
        if action == Action::Select && self.selected == self.labels.len() {
            self.shutdown_requested = true;
            return;
        }
        match action {
            Action::Up => self.selected = self.selected.saturating_sub(1),
            Action::Down => self.selected = (self.selected + 1).min(self.labels.len()),
            Action::Left if self.page == Page::Detail => {
                self.selected = self.selected.saturating_sub(1)
            }
            Action::Right if self.page == Page::Detail => {
                self.selected = (self.selected + 1).min(self.labels.len())
            }
            Action::Back => self.back(),
            Action::Select => match self.page {
                Page::Busy => self.hide(),
                Page::Servers if self.selected < self.servers.len() => {
                    self.url = self.servers[self.selected].address.clone();
                    self.start(Task::Probe(self.url.clone()));
                }
                Page::Servers if self.selected == self.servers.len() => self.start(Task::Discover),
                Page::Servers => self.hide(),
                Page::Ready if self.selected == 0 && self.quick_enabled => {
                    self.start(Task::Login(self.url.clone()))
                }
                Page::Ready | Page::Error if self.selected == 0 => {
                    self.start(Task::Probe(self.url.clone()))
                }
                Page::Ready | Page::Error if self.selected == 1 => self.start(Task::Discover),
                Page::Connected if self.selected == 0 => self.show_libraries(),
                Page::Connected if self.selected == 1 => self.start(Task::Probe(self.url.clone())),
                Page::Connected if self.selected == 2 => self.start(Task::Logout(self.url.clone())),
                Page::Libraries if self.selected < self.libraries.len() => {
                    let library = &self.libraries[self.selected];
                    self.folders = vec![(library.id.clone(), library.name.clone(), 0, 0)];
                    self.load_folder();
                }
                Page::Libraries => self.show(),
                Page::Items => self.select_item(),
                Page::Detail => self.select_detail(),
                Page::Code if self.selected == 1 => self.start(Task::Login(self.url.clone())),
                _ => self.hide(),
            },
            _ => {}
        }
        self.dirty = true;
    }
    fn show_libraries(&mut self) {
        let mut labels: Vec<_> = self.libraries.iter().map(|l| l.name.clone()).collect();
        labels.push("Verbindung und Konto".into());
        self.content(
            Page::Libraries,
            "Bibliotheken",
            if self.libraries.is_empty() {
                "Für dieses Konto sind keine Bibliotheken freigegeben. Verbindung und Konto bleiben erreichbar."
            } else {
                "Filme oder Serien auswählen."
            }.into(),
            labels,
        );
    }
    fn show_connection(&mut self) {
        self.content(
            Page::Connected,
            "Verbindung und Konto",
            self.connection_text.clone().unwrap_or_default(),
            vec![
                "Bibliotheken öffnen".into(),
                "Verbindung aktualisieren".into(),
                "Abmelden".into(),
                "Lokale Testvideos".into(),
            ],
        );
    }
    fn load_folder(&mut self) {
        if let Some((id, _, start, _)) = self.folders.last() {
            self.start(Task::Browse(id.clone(), *start));
        }
    }
    fn show_items(&mut self) {
        let (_, name, start, focus) = self.folders.last().cloned().expect("folder");
        let mut labels: Vec<_> = self.items.iter().map(Item::label).collect();
        if start + self.items.len() < self.total {
            labels.push("Weitere Titel →".into());
        }
        if start > 0 {
            labels.push("← Vorherige Titel".into());
        }
        labels.push("Zurück".into());
        let body = if self.items.is_empty() {
            "Keine unterstützten Videoinhalte in diesem Ordner.".into()
        } else {
            format!(
                "Titel {}–{} von {}",
                start + 1,
                start + self.items.len(),
                self.total
            )
        };
        self.content(Page::Items, &name, body, labels);
        self.selected = focus.min(self.labels.len().saturating_sub(1));
    }
    fn select_item(&mut self) {
        if let Some(folder) = self.folders.last_mut() {
            folder.3 = self.selected;
        }
        if let Some(item) = self.items.get(self.selected).cloned() {
            if item.is_folder {
                self.folders.push((item.id, item.name, 0, 0));
                self.load_folder();
            } else if item.playable() {
                self.start(Task::Detail(item.id));
            }
            return;
        }
        let folder = self.folders.last_mut().expect("folder");
        let next = folder.2 + self.items.len() < self.total;
        let extra = self.selected - self.items.len();
        if next && extra == 0 {
            folder.2 += crate::jellyfin::media_page_size();
            folder.3 = 0;
            self.load_folder();
        } else if folder.2 > 0 && extra == usize::from(next) {
            folder.2 = folder.2.saturating_sub(crate::jellyfin::media_page_size());
            folder.3 = 0;
            self.load_folder();
        } else {
            self.back();
        }
    }
    fn show_detail(&mut self, message: Option<&str>) {
        let Some(item) = &self.detail else {
            self.show_libraries();
            return;
        };
        let position = item.user_data.playback_position_ticks / 10_000_000;
        let title = item.label();
        let body = message.unwrap_or_default().to_owned();
        let mut labels = vec![];
        if position > 0 {
            labels.push(format!(
                "Fortsetzen bei {}",
                crate::player_controls::time_label(position)
            ));
        }
        labels.extend([
            "Von Anfang an abspielen".into(),
            "Zurück zur Titelliste".into(),
        ]);
        self.content(Page::Detail, &title, body, labels);
        self.error = message.is_some();
    }
    fn select_detail(&mut self) {
        let Some(item) = self.detail.clone() else {
            return;
        };
        let resume = item.user_data.playback_position_ticks / 10_000_000;
        if self.selected == 0 || (resume > 0 && self.selected == 1) {
            let start = if resume > 0 && self.selected == 0 {
                resume
            } else {
                0
            };
            self.start(Task::Prepare(item, start));
        } else {
            self.load_folder();
        }
    }
    fn back(&mut self) {
        match self.page {
            Page::Detail => self.load_folder(),
            Page::Items => {
                self.folders.pop();
                if self.folders.is_empty() {
                    self.show_libraries();
                } else {
                    self.load_folder();
                }
            }
            Page::Libraries => self.show(),
            Page::Error if !self.folders.is_empty() => self.load_folder(),
            _ => self.hide(),
        }
    }
    pub fn retire_reporter(&mut self, reporter: crate::jellyfin::Reporter) {
        self.reports.push(reporter);
    }
    pub fn take_shutdown_request(&mut self) -> bool {
        std::mem::take(&mut self.shutdown_requested)
    }
    pub fn shutdown_ready(&self) -> bool {
        self.reports.is_empty() && self.job.is_none() && self.pending.is_none()
    }
    pub fn seek(&mut self, position: u64) {
        if let Some(item) = self.detail.clone() {
            self.visible = true;
            self.start(Task::Prepare(item, position));
        }
    }
    pub fn take_playback(&mut self) -> Option<Playback> {
        self.playback.take()
    }
    pub fn playback_session(&self) -> Result<Session, Error> {
        self.store.load()?.ok_or(Error::Unauthorized)
    }
    pub fn playback_done(&mut self, position: u64, error: Option<&str>) {
        if let Some(item) = &mut self.detail {
            item.user_data.playback_position_ticks = position.saturating_mul(10_000_000);
        }
        self.visible = true;
        self.show_detail(error);
    }
    fn navigation_path(&self) -> String {
        match self.page {
            Page::Libraries => "Mediathek".into(),
            Page::Connected => "Einstellungen › Verbindung und Konto".into(),
            Page::Items | Page::Detail | Page::Busy | Page::Error if !self.folders.is_empty() => {
                let mut parts = vec!["Bibliotheken".to_owned()];
                parts.extend(self.folders.iter().map(|folder| folder.1.clone()));
                if self.page == Page::Detail {
                    if let Some(item) = &self.detail {
                        parts.push(item.name.clone());
                    }
                }
                parts.join(" › ")
            }
            _ => "Jellyfin".into(),
        }
    }
    fn help(&self) -> &'static str {
        match self.page {
            Page::Busy => "↑/↓ Auswählen · OK/Enter Bestätigen · Zurück/Esc Abbrechen",
            Page::Detail => "←/→ Auswählen · OK/Enter Bestätigen · Zurück/Esc Titelliste",
            Page::Libraries => "↑/↓ Auswählen · OK/Enter Bestätigen · Zurück/Esc Konto",
            Page::Items => "↑/↓ Auswählen · OK/Enter Bestätigen · Zurück/Esc Eine Ebene zurück",
            Page::Error if !self.folders.is_empty() => {
                "↑/↓ Auswählen · OK/Enter Bestätigen · Zurück/Esc Titelliste"
            }
            _ => "↑/↓ Auswählen · OK/Enter Bestätigen · Zurück/Esc Lokale Videos",
        }
    }
    fn detail_metadata(&self) -> (String, String, Option<f32>) {
        let Some(item) = self.detail.as_ref().filter(|_| self.page == Page::Detail) else {
            return (String::new(), String::new(), None);
        };
        let duration = item.run_time_ticks.unwrap_or(0) / 10_000_000;
        let position = item.user_data.playback_position_ticks / 10_000_000;
        (
            if duration > 0 {
                crate::player_controls::time_label(duration)
            } else {
                "Unbekannt".into()
            },
            if position > 0 {
                crate::player_controls::time_label(position)
            } else {
                "Noch nicht begonnen".into()
            },
            (duration > 0).then(|| (position as f64 / duration as f64).clamp(0.0, 1.0) as f32),
        )
    }
    fn system_start(&self) -> usize {
        match self.page {
            Page::Libraries => self.libraries.len(),
            Page::Items => self.items.len(),
            Page::Servers => self.servers.len(),
            Page::Connected | Page::Ready | Page::Error => 1.min(self.labels.len()),
            Page::Detail => self.labels.len().saturating_sub(1),
            _ => self.labels.len(),
        }
    }
    fn selection_position(&self) -> String {
        match self.page {
            Page::Libraries if self.selected < self.libraries.len() => format!(
                "Bibliothek {} von {}",
                self.selected + 1,
                self.libraries.len()
            ),
            Page::Items if self.selected < self.items.len() => format!(
                "Eintrag {} von {}",
                self.folders.last().map_or(0, |folder| folder.2) + self.selected + 1,
                self.total
            ),
            Page::Libraries | Page::Items => "Weitere Aktionen".into(),
            _ => String::new(),
        }
    }
    pub fn draw(&mut self, window: &MenuWindow) {
        if !self.dirty {
            return;
        }
        window.set_jellyfin_visible(self.visible);
        window.set_jellyfin_heading(self.title.clone().into());
        window.set_jellyfin_path(self.navigation_path().into());
        window.set_jellyfin_list_page(matches!(self.page, Page::Libraries | Page::Items));
        window.set_jellyfin_system_start(self.system_start() as i32);
        window.set_jellyfin_position(self.selection_position().into());
        let (duration, position, progress) = self.detail_metadata();
        window.set_jellyfin_detail(self.page == Page::Detail);
        window.set_detail_duration(duration.into());
        window.set_detail_position(position.into());
        window.set_detail_progress_known(progress.is_some());
        window.set_detail_progress(progress.unwrap_or(0.0));
        window.set_jellyfin_primary_index(if self.page == Page::Detail { 0 } else { -1 });
        window.set_jellyfin_help(self.help().into());
        window.set_jellyfin_error(self.error);
        window.set_jellyfin_body(self.body.clone().into());
        window.set_jellyfin_code(self.code.clone().into());
        let labels: Vec<SharedString> = self
            .labels
            .iter()
            .map(|s| s.as_str().into())
            .chain(std::iter::once("JellyBox ausschalten".into()))
            .collect();
        window.set_jellyfin_actions(ModelRc::new(VecModel::from(labels)));
        window.set_jellyfin_selected(self.selected as i32);
        self.dirty = false;
    }
}
impl Drop for Connector {
    fn drop(&mut self) {
        for reporter in self.reports.drain(..) {
            reporter.finish();
        }
        if let Some(job) = self.job.take() {
            job.cancel.store(true, Ordering::Relaxed);
            let _ = job.handle.join();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::jellyfin::User;
    fn connected(libraries: Vec<Library>) -> Connector {
        let mut connector =
            Connector::idle(PathBuf::from("/nonexistent-jellybox-ui-test/session.json"));
        let session: Session = serde_json::from_value(serde_json::json!({
            "schema":1,"server":"http://example.test/","server_id":"synthetic-server",
            "device_id":"synthetic-device","user_id":"synthetic-user","user_name":"Testkonto","token":"synthetic-token"
        })).unwrap();
        connector.event(Event::Connected(Box::new(Connection {
            info: ServerInfo {
                id: "synthetic-server".into(),
                server_name: "Testserver".into(),
                version: "test".into(),
                product_name: "Jellyfin".into(),
            },
            user: User {
                id: "synthetic-user".into(),
                name: "Testkonto".into(),
            },
            session,
            libraries,
        })));
        connector
    }
    #[test]
    fn successful_connection_opens_libraries_and_back_keeps_account_controls_reachable() {
        let mut connector = connected(vec![Library {
            id: "aa".into(),
            name: "Filme".into(),
        }]);
        assert_eq!(connector.page, Page::Libraries);
        assert_eq!(connector.selected, 0);
        assert_eq!(connector.labels[0], "Filme");
        connector.action(Action::Back);
        assert_eq!(connector.page, Page::Connected);
        assert!(connector.labels.iter().any(|label| label == "Abmelden"));
        assert!(connector.job.is_none());
        connector.action(Action::Select);
        assert_eq!(connector.page, Page::Libraries);
    }
    #[test]
    fn an_empty_library_list_still_has_connection_controls_and_shutdown() {
        let mut connector = connected(vec![]);
        assert_eq!(connector.page, Page::Libraries);
        assert_eq!(connector.labels, vec!["Verbindung und Konto"]);
        connector.action(Action::Down);
        connector.action(Action::Select);
        assert!(connector.take_shutdown_request());
        connector.action(Action::Up);
        connector.action(Action::Select);
        assert_eq!(connector.page, Page::Connected);
        assert!(connector.job.is_none());
    }
    #[test]
    fn navigation_path_tracks_parent_folders_and_account_page() {
        let mut connector = connected(vec![]);
        assert_eq!(connector.navigation_path(), "Mediathek");
        connector.folders = vec![
            ("aa".into(), "Serien".into(), 0, 0),
            ("bb".into(), "Eine Serie".into(), 0, 0),
        ];
        connector.page = Page::Items;
        assert_eq!(
            connector.navigation_path(),
            "Bibliotheken › Serien › Eine Serie"
        );
        connector.folders.pop();
        assert_eq!(connector.navigation_path(), "Bibliotheken › Serien");
        connector.show_connection();
        assert_eq!(
            connector.navigation_path(),
            "Einstellungen › Verbindung und Konto"
        );
    }
    #[test]
    fn list_position_tracks_pages_and_extra_actions_without_losing_shutdown() {
        let mut connector = connected(vec![Library {
            id: "aa".into(),
            name: "Filme".into(),
        }]);
        assert_eq!(connector.selection_position(), "Bibliothek 1 von 1");
        assert_eq!(connector.system_start(), 1);
        connector.folders = vec![("aa".into(), "Filme".into(), 40, 0)];
        let items = (0..8).map(|i| serde_json::from_value(serde_json::json!({"Id":format!("{i:02x}"),"Name":format!("Titel {i}"),"Type":"Movie"})).unwrap()).collect();
        connector.event(Event::Items(Items {
            items,
            total_record_count: 80,
        }));
        connector.selected = 7;
        assert_eq!(connector.selection_position(), "Eintrag 48 von 80");
        assert_eq!(connector.system_start(), 8);
        connector.action(Action::Down);
        assert_eq!(connector.selection_position(), "Weitere Aktionen");
        for _ in 0..30 {
            connector.action(Action::Down);
        }
        assert_eq!(connector.selected, connector.labels.len());
        connector.action(Action::Select);
        assert!(connector.take_shutdown_request());
        assert!(connector.job.is_none());
    }
    #[test]
    fn detail_handles_unknown_duration_and_clamps_progress_with_independent_focus() {
        let mut connector = connected(vec![]);
        let item: Item =
            serde_json::from_value(serde_json::json!({"Id":"aa","Name":"Film","Type":"Movie"}))
                .unwrap();
        connector.event(Event::Detail(item));
        assert_eq!(
            connector.detail_metadata(),
            ("Unbekannt".into(), "Noch nicht begonnen".into(), None)
        );
        assert_eq!(connector.labels[0], "Von Anfang an abspielen");
        let item = connector.detail.as_mut().unwrap();
        item.run_time_ticks = Some(60 * 10_000_000);
        item.user_data.playback_position_ticks = 90 * 10_000_000;
        connector.show_detail(None);
        assert_eq!(connector.detail_metadata().2, Some(1.0));
        assert!(connector.labels[0].starts_with("Fortsetzen bei"));
        connector.action(Action::Right);
        assert_eq!(connector.selected, 1);
        connector.action(Action::Left);
        connector.action(Action::Left);
        assert_eq!(connector.selected, 0);
        assert!(connector.job.is_none());
        connector.show_libraries();
        assert_eq!(
            connector.detail_metadata(),
            (String::new(), String::new(), None)
        );
    }
    #[test]
    fn failures_are_distinct_and_navigation_clears_the_alert() {
        let mut connector = connected(vec![]);
        connector.event(Event::Failed(Error::Network));
        assert!(connector.error);
        assert_eq!(connector.page, Page::Error);
        assert_eq!(connector.labels[0], "Erneut versuchen");
        connector.show_libraries();
        assert!(!connector.error);
        assert!(connector.help().ends_with("Konto"));
        connector.page = Page::Detail;
        assert!(connector.help().starts_with("←/→"));
        assert!(connector.job.is_none());
    }
}
