//! Nonblocking onboarding. One worker owns all API calls; cancelled replies are discarded.
use super::MenuWindow;
use crate::{
    input::Action,
    jellyfin::{self, Client, Connection, Discovered, Error, ServerInfo, Store},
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
}
enum Event {
    Servers(Vec<Discovered>),
    Ready(ServerInfo, bool),
    Code(String),
    Connected(Box<Connection>),
    SignedOut,
    Failed(Error),
}
struct Job {
    handle: JoinHandle<()>,
    cancel: Arc<AtomicBool>,
    receiver: mpsc::Receiver<Event>,
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum Page {
    Busy,
    Servers,
    Ready,
    Code,
    Connected,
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
    let url = match &task {
        Task::Probe(url) | Task::Login(url) | Task::Logout(url) => url,
        Task::Discover => unreachable!(),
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
        Task::Discover => unreachable!(),
    }
    Ok(())
}
impl Connector {
    pub fn new(url: Option<String>, path: PathBuf) -> Self {
        let store = Store::new(path);
        let chosen = store
            .load()
            .ok()
            .flatten()
            .map(|session| session.server)
            .or(url);
        let mut connector = Self {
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
            store,
            job: None,
            pending: None,
            dirty: true,
        };
        if let Some(url) = chosen {
            connector.url = url.clone();
            connector.start(Task::Probe(url));
        } else {
            connector.start(Task::Discover);
        }
        connector
    }
    fn content(&mut self, page: Page, title: &str, body: String, labels: Vec<String>) {
        self.page = page;
        self.title = title.into();
        self.body = body;
        self.code.clear();
        self.labels = labels;
        self.selected = 0;
        self.dirty = true;
    }
    fn start(&mut self, task: Task) {
        self.content(
            Page::Busy,
            "Jellyfin verbinden",
            "Bitte warten. Escape bricht ab; die Oberfläche bleibt bedienbar.".into(),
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
        let handle = thread::spawn(move || {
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
        if self.url.is_empty() {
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
                self.content(Page::Code,"Anmeldung bestätigen","In einem bereits angemeldeten Jellyfin-Client:\nEinstellungen → Quick Connect öffnen und diesen Code bestätigen.\nEscape bricht ab.".into(),vec!["Abbrechen".into(),"Neuen Code anfordern".into()]);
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
                let text=format!("{}\nAngemeldet als {}\n\nBibliotheken: {}\n\nDie Anmeldung bleibt nach einem Neustart erhalten.",connection.info.server_name,connection.user.name,libraries);
                self.url = connection.session.server.clone();
                self.content(
                    Page::Connected,
                    "Jellyfin verbunden",
                    text,
                    vec![
                        "Bibliotheken aktualisieren".into(),
                        "Abmelden".into(),
                        "Lokale Testvideos".into(),
                    ],
                );
                eprintln!(
                    "JELLYBOX_SERVER connected=true libraries={}",
                    connection.libraries.len()
                );
            }
            Event::SignedOut => self.start(Task::Probe(self.url.clone())),
            Event::Failed(error) => {
                eprintln!("JELLYBOX_SERVER request_failed=true");
                self.content(
                    Page::Error,
                    "Verbindung prüfen",
                    error.to_string(),
                    vec![
                        "Erneut versuchen".into(),
                        "Server suchen".into(),
                        "Lokale Testvideos".into(),
                    ],
                );
            }
        }
    }
    pub fn poll(&mut self) {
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
        match action {
            Action::Up => self.selected = self.selected.saturating_sub(1),
            Action::Down => {
                self.selected = (self.selected + 1).min(self.labels.len().saturating_sub(1))
            }
            Action::Back => self.hide(),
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
                Page::Ready | Page::Connected | Page::Error if self.selected == 0 => {
                    self.start(Task::Probe(self.url.clone()))
                }
                Page::Ready | Page::Error if self.selected == 1 => self.start(Task::Discover),
                Page::Connected if self.selected == 1 => self.start(Task::Logout(self.url.clone())),
                Page::Code if self.selected == 1 => self.start(Task::Login(self.url.clone())),
                _ => self.hide(),
            },
            _ => {}
        }
        self.dirty = true;
    }
    pub fn draw(&mut self, window: &MenuWindow) {
        if !self.dirty {
            return;
        }
        window.set_jellyfin_visible(self.visible);
        window.set_jellyfin_heading(self.title.clone().into());
        window.set_jellyfin_body(self.body.clone().into());
        window.set_jellyfin_code(self.code.clone().into());
        let labels: Vec<SharedString> = self.labels.iter().map(|s| s.as_str().into()).collect();
        window.set_jellyfin_actions(ModelRc::new(VecModel::from(labels)));
        window.set_jellyfin_selected(self.selected as i32);
        self.dirty = false;
    }
}
impl Drop for Connector {
    fn drop(&mut self) {
        if let Some(job) = self.job.take() {
            job.cancel.store(true, Ordering::Relaxed);
            let _ = job.handle.join();
        }
    }
}
