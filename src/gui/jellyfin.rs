//! Nonblocking onboarding. One worker owns all API calls; cancelled replies are discarded.
use super::{
    artwork::Artwork,
    editor::{self, Editor},
    home::{self, Home},
    preferences::{self, Preferences, View},
    server_settings, system_info, HomeRow, MediaCard, MenuWindow,
};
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

#[derive(Clone)]
enum Task {
    Discover,
    Probe(String),
    Login(String),
    Logout(String),
    Browse(String, usize, usize),
    Home([usize; home::ROWS]),
    Shelf(usize, usize, usize),
    Series(String, usize),
    Detail(String),
    Play(String, u64),
    Prepare(Box<Item>, u64, bool),
}
impl Task {
    fn heading(&self) -> &'static str {
        match self {
            Self::Discover => "Server suchen",
            Self::Probe(_) => "Verbindung herstellen",
            Self::Login(_) => "Anmeldung vorbereiten",
            Self::Logout(_) => "Abmelden",
            Self::Browse(..) => "Bibliothek laden",
            Self::Home(_) => "Startseite laden",
            Self::Shelf(..) => "Rubrik laden",
            Self::Series(..) => "Serie laden",
            Self::Detail(_) => "Titeldetails laden",
            Self::Prepare(..) | Self::Play(..) => "Wiedergabe vorbereiten",
        }
    }
}
enum Event {
    Waiting(usize),
    Servers(Vec<Discovered>),
    Ready(ServerInfo, bool),
    Code(String),
    Connected(Box<Connection>),
    SignedOut,
    Items(Items),
    Home([Vec<Item>; home::ROWS]),
    Shelf(usize, usize, Items),
    Series(String, usize, Box<Item>, Items),
    Detail(Box<Item>),
    Prepared(Box<Playback>),
    Playing(Box<Item>, Box<Playback>),
    Failed(Error),
}
struct Job {
    handle: JoinHandle<()>,
    cancel: Arc<AtomicBool>,
    receiver: mpsc::Receiver<Event>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Page {
    Management,
    Edit,
    Remove,
    Local,
    Settings,
    SettingsRoot,
    Remote,
    HomeSettings,
    Home,
    Shelf,
    Series,
    Help,
    SystemInfo,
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
struct HomeOrigin {
    home: Home,
    items: Vec<Item>,
}
struct Shelf {
    row: usize,
    start: usize,
    loaded_start: usize,
    focus: usize,
    loaded: bool,
    random: Vec<Item>,
}
struct Series {
    item: Item,
    origin_items: Vec<Item>,
    origin_total: usize,
    seasons: Vec<Item>,
    total: usize,
    start: usize,
    focus: usize,
    description: usize,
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
    home: Option<Home>,
    home_origin: Option<HomeOrigin>,
    shelf: Option<Shelf>,
    series: Option<Series>,
    folders: Vec<(String, String, usize, usize)>,
    detail: Option<Item>,
    description_page: usize,
    playback: Option<Playback>,
    reports: Vec<crate::jellyfin::Reporter>,
    shutdown_requested: bool,
    cec_requested: bool,
    connection_text: Option<String>,
    error: bool,
    enabled: bool,
    preferences: Preferences,
    draft: Preferences,
    draft_scope: usize,
    preference_path: PathBuf,
    preference_notice: Option<&'static str>,
    settings_origin: Page,
    settings_active: bool,
    settings_page_changed: bool,
    home_stale: bool,
    settings_focus: usize,
    media_focus: usize,
    media_first: usize,
    artwork: Artwork,
    server_path: PathBuf,
    server_notice: Option<String>,
    editor: Option<Editor>,
    nav_focus: Option<usize>,
    hero_focus: Option<usize>,
    system_info: system_info::Monitor,
    nav_active: usize,
}
fn description_pages(value: &str) -> Vec<String> {
    let normalized = value.split_whitespace().collect::<Vec<_>>().join(" ");
    if normalized.is_empty() {
        return vec!["Keine Beschreibung vorhanden.".into()];
    }
    let chars: Vec<_> = normalized.chars().collect();
    let mut pages = Vec::new();
    let mut start = 0;
    while start < chars.len() {
        let mut end = (start + 320).min(chars.len());
        if end < chars.len() {
            if let Some(space) = chars[start..end]
                .iter()
                .rposition(|c| c.is_whitespace())
                .filter(|v| *v > 160)
            {
                end = start + space;
            }
        }
        pages.push(
            chars[start..end]
                .iter()
                .collect::<String>()
                .trim()
                .to_owned(),
        );
        start = end;
        while start < chars.len() && chars[start].is_whitespace() {
            start += 1;
        }
    }
    pages
}
fn cancelled(cancel: &AtomicBool) -> bool {
    cancel.load(Ordering::Relaxed)
}
impl Connector {
    fn cancel_requests(&mut self) {
        if let Some(job) = &self.job {
            job.cancel.store(true, Ordering::Relaxed);
        }
        self.pending = None;
    }
    fn save_address(&mut self) {
        if self.url.is_empty() {
            return;
        }
        if let Ok(url) = server_settings::address(&self.url) {
            self.url = url;
        }
        if server_settings::load(&self.server_path)
            .ok()
            .flatten()
            .and_then(|v| v.address)
            .as_ref()
            == Some(&self.url)
        {
            return;
        }
        if server_settings::save(&self.server_path, Some(self.url.clone())).is_err() {
            self.server_notice = Some(
                "Serveradresse konnte nicht gespeichert werden. Bitte Dateirechte prüfen.".into(),
            );
        }
    }
    fn management(&mut self) {
        self.cancel_requests();
        self.editor = None;
        self.visible = true;
        self.nav_active = 5;
        let body = format!(
            "Aktiver Server: {}\n{}{}",
            if self.url.is_empty() {
                "Keiner"
            } else {
                &self.url
            },
            self.connection_text
                .as_deref()
                .unwrap_or("Server verbinden und anschließend per Quick Connect anmelden."),
            self.server_notice
                .as_ref()
                .map(|n| format!("\n{n}"))
                .unwrap_or_default()
        );
        self.content(
            Page::Management,
            "Server und Anmeldung",
            body,
            vec![
                "Server verbinden / erneut prüfen".into(),
                "Automatisch suchen".into(),
                "Adresse manuell eingeben".into(),
                "Quick Connect starten".into(),
                "Abmelden".into(),
                "Gespeicherten Server entfernen".into(),
                "Zurück".into(),
            ],
        );
    }
    fn edit(&mut self, search: bool) {
        self.cancel_requests();
        self.editor = Some(Editor::new(
            if search {
                String::new()
            } else {
                self.url.clone()
            },
            search,
        ));
        self.content(Page::Edit,if search {"Suche"} else {"Serveradresse eingeben"},
            if search {"Suchbegriff eingeben und Suchen wählen."} else {"IP oder Hostname, optional mit Port. Ohne Protokoll gilt HTTP auf Port 8096; HTTPS und Unterpfade können vollständig angegeben werden."}.into(),vec![]);
    }
    pub fn input_text(&mut self, text: &str, delete: bool) {
        if text == "\n" && self.editor.is_some() {
            self.editor.as_mut().expect("editor").selected = 47;
            self.editor_action(Action::Select);
            return;
        }
        if let Some(editor) = &mut self.editor {
            if delete {
                editor.delete();
            } else {
                editor.text(text);
            }
            self.error = false;
            self.dirty = true;
        }
    }
    pub fn editing(&self) -> bool {
        self.editor.is_some()
    }
    fn editor_action(&mut self, action: Action) {
        let result = self.editor.as_mut().expect("editor").action(action);
        match result {
            editor::Result::Changed => {}
            editor::Result::Cancel => {
                let search = self.editor.take().expect("editor").search;
                if search && self.connection_text.is_some() {
                    self.show_libraries();
                } else {
                    self.management();
                }
            }
            editor::Result::Accept => {
                let editor = self.editor.as_ref().expect("editor");
                if editor.search {
                    let term = editor.value.trim().to_owned();
                    if term.is_empty() {
                        self.body = "Bitte einen Suchbegriff eingeben.".into();
                        self.error = true;
                    } else {
                        self.editor = None;
                        self.folders =
                            vec![(format!("@Search:{term}"), format!("Suche: {term}"), 0, 0)];
                        self.load_folder();
                    }
                } else {
                    match server_settings::address(&editor.value).and_then(|url| {
                        server_settings::save(&self.server_path, Some(url.clone()))?;
                        Ok(url)
                    }) {
                        Ok(url) => {
                            self.editor = None;
                            self.url = url;
                            self.server_notice = None;
                            self.folders.clear();
                            self.start(Task::Probe(self.url.clone()));
                        }
                        Err(error) => {
                            self.body = error.to_string();
                            self.error = true;
                        }
                    }
                }
            }
        }
        self.dirty = true;
    }
    fn management_action(&mut self, action: Action) {
        match action {
            Action::Up => self.selected=self.selected.saturating_sub(1),
            Action::Down => self.selected=(self.selected+1).min(self.last_action()),
            Action::Back => if self.settings_active {self.show_settings_root(2);} else if self.connection_text.is_some() {self.show_libraries();} else {self.hide();},
            Action::Select if self.selected==0 || self.selected==3 => {
                if self.url.is_empty() {self.edit(false);}
                else if self.selected==3 {self.start(Task::Login(self.url.clone()));}
                else {self.start(Task::Probe(self.url.clone()));}
            }
            Action::Select if self.selected==1 => self.start(Task::Discover),
            Action::Select if self.selected==2 => self.edit(false),
            Action::Select if self.selected==4 && !self.url.is_empty() => self.start(Task::Logout(self.url.clone())),
            Action::Select if self.selected==5 => self.content(Page::Remove,"Server entfernen?",
                "Gespeicherte Adresse und Anmeldung auf diesem Gerät entfernen. Der Jellyfin-Server und seine Medien bleiben erhalten.".into(),vec!["Abbrechen".into(),"Server entfernen".into()]),
            Action::Select if self.selected==6 => if self.settings_active {self.show_settings_root(2);} else if self.connection_text.is_some() {self.show_libraries();} else {self.hide();},
            Action::Select if self.selected==self.labels.len() && self.footer_shutdown() => self.shutdown_requested=true,
            _ => {}
        }
        self.dirty = true;
    }
    fn remove_server(&mut self) -> Result<(), Error> {
        let session = self.store.load()?;
        self.store.forget()?;
        if let Err(error) = server_settings::save(&self.server_path, None) {
            if let Some(session) = session {
                self.store.save(&session)?;
            }
            return Err(error);
        }
        self.url.clear();
        self.connection_text = None;
        self.libraries.clear();
        self.folders.clear();
        self.items.clear();
        self.artwork.clear();
        self.server_notice = None;
        Ok(())
    }
    fn navigate(&mut self, index: usize) {
        if index == 6 {
            if self.page == Page::Busy {
                self.management();
            }
            self.nav_focus = Some(6);
            self.shutdown_requested = true;
            return;
        }
        self.cancel_requests();
        if index != 5 {
            self.shelf = None;
            self.home_origin = None;
        }
        if index != 5 {
            self.series = None;
        }
        self.nav_focus = None;
        self.nav_active = index;
        if index != 5 {
            self.settings_active = false;
        }
        match index {
            5 => self.open_settings(),
            6 => self.shutdown_requested = true,
            _ if self.connection_text.is_none() => {
                if index == 0 && !self.url.is_empty() {
                    self.start(Task::Probe(self.url.clone()));
                } else {
                    self.management();
                }
            }
            0 => {
                self.folders.clear();
                self.load_home();
            }
            1..=3 => {
                let (kind, title) = match index {
                    1 => ("Movie", "Filme"),
                    2 => ("BoxSet", "Sammlungen"),
                    _ => ("Series", "Serien"),
                };
                self.folders = vec![(format!("@{kind}"), title.into(), 0, 0)];
                self.load_folder();
            }
            4 => self.edit(true),
            _ => {}
        }
    }
    fn hero_item(&self) -> Option<&Item> {
        if self.page != Page::Items {
            return None;
        }
        self.items
            .get(self.media_focus)
            .filter(|item| item.playable())
    }
    fn hero_labels(&self) -> Vec<String> {
        let Some(item) = self.hero_item() else {
            return vec![];
        };
        let mut labels = vec!["Abspielen".into()];
        if item.user_data.playback_position_ticks > 0 {
            labels.push("Fortsetzen".into());
        }
        labels.push("Details".into());
        labels
    }
    fn top_action(&mut self, action: Action) -> bool {
        if self.editor.is_some() || self.page == Page::Remove {
            return false;
        }
        if let Some(index) = self.nav_focus {
            match action {
                Action::Left => self.nav_focus = Some(index.saturating_sub(1)),
                Action::Right => self.nav_focus = Some((index + 1).min(6)),
                Action::Down => {
                    if self.page == Page::Home && self.items.is_empty() {
                        return true;
                    }
                    self.nav_focus = None;
                    if self.hero_item().is_some() {
                        self.hero_focus = Some(0);
                    }
                }
                Action::Back if self.page == Page::Home && self.items.is_empty() => {}
                Action::Back => self.nav_focus = None,
                Action::Select => self.navigate(index),
                _ => {}
            }
            self.dirty = true;
            return true;
        }
        if let Some(index) = self.hero_focus {
            let labels = self.hero_labels();
            match action {
                Action::Left => self.hero_focus = Some(index.saturating_sub(1)),
                Action::Right => {
                    self.hero_focus = Some((index + 1).min(labels.len().saturating_sub(1)))
                }
                Action::Up => {
                    self.hero_focus = None;
                    self.nav_focus = Some(self.nav_active);
                }
                Action::Down | Action::Back => {
                    self.hero_focus = None;
                    self.selected = self.media_focus;
                }
                Action::Select => {
                    if let Some(item) = self.hero_item().cloned() {
                        if let Some(folder) = self.folders.last_mut() {
                            folder.3 = self.media_focus;
                        }
                        if index + 1 == labels.len() {
                            self.start(Task::Detail(item.id));
                        } else {
                            let start = if index == 1 {
                                item.user_data.playback_position_ticks / 10_000_000
                            } else {
                                0
                            };
                            self.start(Task::Play(item.id, start));
                        }
                    }
                }
                _ => {}
            }
            self.dirty = true;
            return true;
        }
        let first = if self.page == Page::Items {
            (self.selected < self.items.len() && self.selected < self.display().grid().0)
                || (self.items.is_empty() && self.selected == 0)
        } else {
            self.selected == 0
        };
        if action == Action::Up && first {
            if self.selected < self.items.len() && self.page == Page::Items {
                self.media_focus = self.selected;
            }
            if self.hero_item().is_some() {
                self.hero_focus = Some(usize::from(self.hero_labels().len() == 3));
            } else {
                self.nav_focus = Some(self.nav_active);
            }
            self.dirty = true;
            return true;
        }
        false
    }
}
fn wait(cancel: &AtomicBool, seconds: usize) -> bool {
    for _ in 0..seconds * 10 {
        if cancelled(cancel) {
            return false;
        }
        thread::sleep(Duration::from_millis(100));
    }
    !cancelled(cancel)
}
fn work(
    task: Task,
    store: Store,
    sender: &mpsc::Sender<Event>,
    cancel: &AtomicBool,
) -> Result<(), Error> {
    if matches!(task, Task::Discover) {
        for attempt in 0..4 {
            let servers = match jellyfin::discover() {
                Ok(servers) => servers,
                Err(Error::Network) if attempt < 3 => vec![],
                Err(error) => return Err(error),
            };
            if cancelled(cancel) {
                return Ok(());
            }
            if !servers.is_empty() || attempt == 3 {
                let _ = sender.send(Event::Servers(servers));
                break;
            }
            let delay = 2usize << attempt;
            let _ = sender.send(Event::Waiting(delay));
            if !wait(cancel, delay) {
                return Ok(());
            }
        }
        return Ok(());
    }
    if matches!(
        task,
        Task::Home(_)
            | Task::Shelf(..)
            | Task::Series(..)
            | Task::Browse(..)
            | Task::Detail(..)
            | Task::Prepare(..)
            | Task::Play(..)
    ) {
        let session = store.load()?.ok_or(Error::Unauthorized)?;
        let client = Client::new(&session.server, &session.device_id)?;
        let event = match task {
            Task::Shelf(row, start, limit) => {
                Event::Shelf(row, start, client.home_page(&session, row, start, limit)?)
            }
            Task::Home(counts) => {
                let mut rows: [Vec<Item>; home::ROWS] = Default::default();
                for (row, items) in rows.iter_mut().enumerate() {
                    if cancelled(cancel) {
                        return Ok(());
                    }
                    *items = client.home_items(&session, row, counts[row])?;
                }
                Event::Home(rows)
            }
            Task::Browse(parent, start, limit) => {
                Event::Items(if let Some(scope) = parent.strip_prefix('@') {
                    let (kind, search) = scope.split_once(':').unwrap_or((scope, ""));
                    client.catalog(&session, kind, search, start, limit)?
                } else {
                    client.items(&session, &parent, start, limit)?
                })
            }
            Task::Series(id, start) => {
                let item = client.item(&session, &id)?;
                if item.id != id || item.kind != "Series" {
                    return Err(Error::Response);
                }
                let seasons = client.items(&session, &id, start, 25)?;
                if seasons.items.iter().any(|i| i.kind != "Season") {
                    return Err(Error::Response);
                }
                Event::Series(id, start, Box::new(item), seasons)
            }
            Task::Detail(item) => Event::Detail(Box::new(client.item(&session, &item)?)),
            Task::Play(id, start) => {
                let item = client.item(&session, &id)?;
                let playback = client.playback(&session, &item, start)?;
                Event::Playing(Box::new(item), Box::new(playback))
            }
            Task::Prepare(item, start, paused) => {
                let mut playback = client.playback(&session, &item, start)?;
                playback.paused = paused;
                Event::Prepared(Box::new(playback))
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
    #[cfg(test)]
    pub(super) fn layout_fixture(mode: &str) -> Self {
        let mut value = Self::idle(PathBuf::from("/nonexistent-jellybox-layout/session.json"));
        value.enabled = true;
        value.libraries = vec![
            Library {
                id: "aa".into(),
                name: "Filme".into(),
            },
            Library {
                id: "bb".into(),
                name: "Serien".into(),
            },
        ];
        value.connection_text = Some("Testserver · Testkonto".into());
        value.show_libraries();
        if mode.starts_with("navigation") {
            value.nav_focus = Some(if mode == "navigation-power" { 6 } else { 5 });
            return value;
        }
        if matches!(
            mode,
            "management" | "address" | "search" | "remove" | "waiting"
        ) {
            value.url = "http://192.0.2.10:8096".into();
            value.management();
            match mode {
                "address" => value.edit(false),
                "search" => {
                    value.edit(true);
                    value.input_text("Testfilm", false);
                }
                "remove" => {
                    value.selected = 5;
                    value.action(Action::Select);
                }
                "waiting" => {
                    value.content(
                        Page::Busy,
                        "Verbindung herstellen",
                        "Netzwerk oder Server noch nicht bereit. Neuer Versuch in 4 Sekunden."
                            .into(),
                        vec!["Abbrechen".into()],
                    );
                }
                _ => {}
            }
            return value;
        }
        if matches!(
            mode,
            "settings"
                | "settings-root"
                | "settings-cec"
                | "help"
                | "system-info"
                | "settings-system"
                | "settings-actions"
        ) {
            value.open_settings();
            match mode {
                "settings" => value.show_settings(),
                "settings-actions" => {
                    value.show_settings();
                    value.selected = 5;
                }
                "settings-cec" => {
                    value.selected = 3;
                    value.settings_action(Action::Select);
                }
                "settings-system" => value.selected = 4,
                "help" => value.show_help(),
                "system-info" => {
                    value.selected = 4;
                    value.settings_action(Action::Select);
                    value.body="Modell: Raspberry Pi 4 Model B Rev 1.5\nSystem: Debian GNU/Linux 13 (trixie)\nTemperatur: 48.5 °C\nRAM: 1.8 GiB gesamt · 1.2 GiB verfügbar\nSystemlaufwerk: 29.0 GiB gesamt · 12.0 GiB frei\nBetriebszeit: 1 Tage · 2 Std. 15 Min.\n\nAktualisierung alle 5 Sekunden.".into();
                }
                _ => {}
            }
            return value;
        }
        if mode == "error" {
            value.event(Event::Failed(Error::Network));
            return value;
        }
        if mode.starts_with("series") {
            value.folders = vec![("@Series".into(), "Serien".into(), 0, 0)];
            let item:Item=serde_json::from_value(serde_json::json!({"Id":"abc","Name":"Nordlicht – Eine Reise durch den Norden","Type":"Series","IsFolder":true,"ProductionYear":2026,"Genres":["Abenteuer"],"OfficialRating":"FSK 12","Overview":if mode=="series-empty"{String::new()}else{"Eine Serie über Freundschaft, mutige Entscheidungen und die unberührte Landschaft im Norden. ".repeat(12)},"ImageTags":{"Primary":"fixture","Thumb":"fixture"}})).unwrap();
            value.open_series(item.clone());
            value.cancel_requests();
            let items=(0..if mode=="series-empty"{0}else{18}).map(|i|serde_json::from_value(serde_json::json!({"Id":format!("bb{i:04x}"),"Name":format!("Staffel {}",i+1),"Type":"Season","IsFolder":true})).unwrap()).collect();
            value.event(Event::Series(
                "abc".into(),
                0,
                Box::new(item),
                Items {
                    items,
                    total_record_count: if mode == "series-empty" { 0 } else { 18 },
                },
            ));
            if mode == "series-last" {
                value.selected = 17;
                value.series.as_mut().unwrap().focus = 17;
            }
            return value;
        }
        if mode.starts_with("home") {
            let rows = std::array::from_fn(|r| {
                (0..if mode=="home-empty" {0} else {8-r*2}).map(|i|
                serde_json::from_value(serde_json::json!({"Id":format!("{:08x}",r*20+i),"Name":format!("Film {} – {}",r+1,i+1),"Type":"Movie","RunTimeTicks":60000000000_u64,"UserData":{"PlaybackPositionTicks":if r==0 {20000000000_u64} else {0}}})).unwrap()).collect()
            });
            value.event(Event::Home(rows));
            if mode == "home-favorites" || mode == "home-random" {
                value.selected = value
                    .home
                    .as_ref()
                    .unwrap()
                    .start(if mode == "home-random" { 3 } else { 2 });
                value.home.as_mut().unwrap().reveal(value.selected);
            }
            if mode == "home-more" || mode.starts_with("home-all") {
                let more = value.home.as_ref().unwrap().more_index(0);
                value.selected = more;
                value.home.as_mut().unwrap().reveal(more);
                if mode.starts_with("home-all") {
                    let home = value.home.take().unwrap();
                    let items = std::mem::take(&mut value.items);
                    let template = items[0].clone();
                    value.home_origin = Some(HomeOrigin { home, items });
                    value.shelf = Some(Shelf {
                        row: 0,
                        start: 0,
                        loaded_start: 0,
                        focus: 0,
                        loaded: false,
                        random: Vec::new(),
                    });
                    let items = (0..23)
                        .map(|i| {
                            let mut item = template.clone();
                            item.id = format!("aa{i:06x}");
                            item.name = format!("Film {}", i + 1);
                            item
                        })
                        .collect();
                    value.receive_shelf(
                        0,
                        0,
                        Items {
                            items,
                            total_record_count: 23,
                        },
                    );
                }
            }
            if mode == "home-settings" {
                value.open_settings();
                value.show_home_settings();
            }
            if mode == "home-all-large" {
                value.shelf.as_mut().unwrap().loaded_start = 100000;
                value.shelf.as_mut().unwrap().start = 100000;
                value.total = 999999;
                value.show_shelf();
            }
            return value;
        }
        if mode == "libraries" || mode == "local" || mode == "confirmation" {
            return value;
        }
        value.preferences.view = if mode.starts_with("list") {
            View::List
        } else if mode.starts_with("poster") {
            View::Poster
        } else {
            View::Cards
        };
        value.preferences.columns = if mode.ends_with("dense") {
            10
        } else if mode.ends_with("large") {
            2
        } else {
            4
        };
        value.preferences.page_size = 200;
        value.folders = vec![("aa".into(), "Filme".into(), 0, 0)];
        let count: usize = if mode == "empty" {
            0
        } else if mode == "short" {
            2
        } else {
            200
        };
        let items=(0..count).map(|i|serde_json::from_value(serde_json::json!({"Id":format!("{i:08x}"),"Name":if i==3 {"Ein besonders langer Filmtitel für die Prüfung der Textbegrenzung".to_owned()} else {format!("Film {}",i+1)},"Type":"Movie","RunTimeTicks":60000000000_u64,"ProductionYear":2026,"Genres":["Science-Fiction"],"OfficialRating":"FSK 12","UserData":{"PlaybackPositionTicks":i as u64*1000000000},"ImageTags":if mode=="posters-missing" {serde_json::json!({})} else {serde_json::json!({"Primary":"fixture","Thumb":"fixture"})}})).unwrap()).collect();
        value.event(Event::Items(Items {
            items,
            total_record_count: 413,
        }));
        value.media_focus = if mode == "cards-last" || mode == "list-last" {
            199
        } else {
            3.min(count.saturating_sub(1))
        };
        value.selected = value.media_focus;
        if mode == "hero" {
            value.hero_focus = Some(1);
        }
        if mode == "hero-new" {
            value.items[3].user_data.playback_position_ticks = 0;
            value.hero_focus = Some(0);
        }
        if mode == "detail" || mode == "detail-missing" {
            value.detail = value.items.get(3).cloned();
            value.detail.as_mut().unwrap().overview = Some("Ein Film über eine Reise durch die Nacht. Jahr, Genre, Laufzeit und Fortschritt kommen von Jellyfin. ".repeat(18));
            value.show_detail(None);
            if let Some(request) = value
                .detail
                .as_ref()
                .and_then(|item| item.artwork(false, 384))
            {
                let mut pixels = slint::SharedPixelBuffer::<slint::Rgba8Pixel>::new(160, 240);
                for pixel in pixels.make_mut_slice() {
                    *pixel = slint::Rgba8Pixel {
                        r: 40,
                        g: 90,
                        b: 130,
                        a: 255,
                    };
                }
                value
                    .artwork
                    .seed(&request, slint::Image::from_rgba8(pixels));
            }
            if mode == "detail-missing" {
                value.artwork.clear();
                let item = value.detail.as_mut().unwrap();
                item.image_tags.clear();
                item.overview = None;
                value.show_detail(None);
            }
            return value;
        }
        let (cols, rows) = value.preferences.grid();
        let start = (value.media_focus / cols).saturating_sub(rows - 1) * cols;
        let end = (start + cols * rows + 1).min(value.items.len());
        let width = ((1824 - 16 * (cols - 1)) / cols) as u32;
        for (index, item) in value.items[start..end].iter().enumerate() {
            if let Some(request) = item.artwork(value.preferences.view == View::Cards, width) {
                let (w, h) = if value.preferences.view == View::Poster {
                    (160, 240)
                } else {
                    (320, 180)
                };
                let mut pixels = slint::SharedPixelBuffer::<slint::Rgba8Pixel>::new(w, h);
                for (offset, pixel) in pixels.make_mut_slice().iter_mut().enumerate() {
                    let y = offset as u32 / w;
                    let x = offset as u32 % w;
                    *pixel = slint::Rgba8Pixel {
                        r: ((x + index as u32 * 37) % 140 + 15) as u8,
                        g: ((y + index as u32 * 23) % 130 + 25) as u8,
                        b: ((x / 2 + y / 2) % 140 + 70) as u8,
                        a: 255,
                    };
                }
                value
                    .artwork
                    .seed(&request, slint::Image::from_rgba8(pixels));
            }
        }
        value
    }
    pub fn local(path: PathBuf) -> Self {
        let mut connector = Self::idle(path.with_file_name("jellyfin-session.json"));
        connector.preference_path = path;
        connector.visible = false;
        connector.page = Page::Local;
        connector
    }
    pub fn release_artwork(&mut self) {
        self.artwork.clear();
    }
    fn display_scope(&self) -> Option<usize> {
        match self.folders.first().map(|f| f.0.as_str()) {
            Some("@Movie") => Some(0),
            Some("@BoxSet") => Some(1),
            Some("@Series") => Some(2),
            _ => Some(0),
        }
    }
    fn display(&self) -> preferences::Display {
        self.display_scope()
            .map_or(self.preferences.display(), |i| self.preferences.scoped(i))
    }
    fn footer_shutdown(&self) -> bool {
        matches!(self.page, Page::Libraries | Page::Items | Page::Detail) && !self.settings_active
    }
    fn last_action(&self) -> usize {
        self.labels
            .len()
            .saturating_sub(usize::from(!self.footer_shutdown()))
    }
    fn settings_index(&self) -> Option<usize> {
        match self.page {
            Page::Items => Some(self.labels.len().saturating_sub(1)),
            Page::Libraries => Some(self.libraries.len()),
            Page::Connected => Some(4),
            _ => None,
        }
    }
    pub fn open_settings(&mut self) {
        self.nav_active = 5;
        if self.settings_active {
            self.show_settings_root(0);
            return;
        }
        self.settings_origin = if self.visible { self.page } else { Page::Local };
        self.settings_focus = if self.page == Page::Items {
            self.media_focus
        } else {
            self.selected
        };
        self.settings_active = true;
        self.settings_page_changed = false;
        self.draft = self.preferences;
        self.draft.migrate_scopes();
        self.draft_scope = self.display_scope().unwrap_or(0);
        self.visible = true;
        self.show_settings_root(0);
    }
    fn show_settings(&mut self) {
        let selected = if self.page == Page::Settings {
            self.selected
        } else {
            0
        };
        let display = self.draft.scoped(self.draft_scope);
        self.content(Page::Settings,"Darstellung und Bibliothek",self.preference_notice.unwrap_or("←/→ ändert den Wert. Bereich wechseln erhält Entwürfe. Speichern übernimmt alle drei Bereiche; Verwerfen und Zurück verwerfen sie.").into(),vec![
            format!("Bereich: {}",preferences::SCOPES[self.draft_scope]),format!("Ansicht: {}",display.view.label()),format!("Kacheln pro Zeile: {}",display.columns),format!("Titel pro Seite: {}",display.page_size),"Speichern".into(),"Verwerfen".into(),"Zurück".into()]);
        self.selected = selected;
    }
    fn return_from_settings(&mut self, changed_page: bool) {
        let page_size = self.display().page_size;
        self.settings_active = false;
        match self.settings_origin {
            Page::Home
            | Page::Series
            | Page::Shelf
            | Page::Items
            | Page::Detail
            | Page::Libraries
            | Page::Connected
                if self.connection_text.is_none() =>
            {
                self.management()
            }
            Page::Shelf => {
                if changed_page {
                    if let Some(s) = self.shelf.as_mut() {
                        let absolute = s.loaded_start + self.settings_focus;
                        s.start = absolute / page_size * page_size;
                        s.focus = absolute % page_size;
                    }
                    self.load_shelf();
                } else {
                    self.show_shelf();
                    self.selected = self.settings_focus.min(self.labels.len().saturating_sub(1));
                }
            }
            Page::Home => {
                if self.home_stale || self.home.is_none() {
                    self.load_home();
                } else {
                    self.show_home();
                    self.selected = self.settings_focus.min(self.labels.len());
                }
            }
            Page::Series => {
                self.show_series();
                self.selected = self.settings_focus.min(self.labels.len().saturating_sub(1));
            }
            Page::Detail => self.show_detail(None),
            Page::Items => {
                if let Some(folder) = self.folders.last_mut() {
                    let absolute = folder.2 + self.settings_focus;
                    if changed_page {
                        folder.2 = absolute / page_size * page_size;
                    }
                    folder.3 = absolute.saturating_sub(folder.2);
                }
                if changed_page {
                    self.load_folder();
                } else {
                    self.show_items();
                }
            }
            Page::Libraries => {
                self.show_libraries();
                self.selected = self.settings_focus.min(self.labels.len());
            }
            Page::Connected => {
                self.show_connection();
                self.selected = self.settings_focus.min(self.labels.len());
            }
            Page::Management => self.management(),
            _ if self.enabled => self.management(),
            _ => {
                self.visible = false;
                self.page = Page::Local;
                self.dirty = true;
            }
        }
    }
    fn show_home_settings(&mut self) {
        let selected = if self.page == Page::HomeSettings {
            self.selected
        } else {
            0
        };
        let mut labels: Vec<String> = home::TITLES
            .iter()
            .enumerate()
            .map(|(i, title)| format!("{title}: {} Titel", self.draft.home_counts[i]))
            .collect();
        labels.extend(["Speichern".into(), "Verwerfen".into()]);
        self.content(Page::HomeSettings,"Startseite", "Titelzahl je Rubrik: 1–20. ←/→ ändert den Wert; OK erhöht ihn. Weniger verfügbare Titel werden vollständig angezeigt.".into(),labels);
        self.selected = selected;
    }
    fn show_settings_root(&mut self, selected: usize) {
        self.content(
            Page::SettingsRoot,
            "Einstellungen",
            "Bereich auswählen. › öffnet eine eigene Seite.".into(),
            vec![
                "Darstellung und Bibliothek ›".into(),
                "Startseite ›".into(),
                "Server und Anmeldung ›".into(),
                "Fernbedienung ›".into(),
                "Pi und System ›".into(),
                "Hilfe und Bedienung ›".into(),
                "Zurück".into(),
            ],
        );
        self.selected = selected;
    }
    fn settings_preview(&self) -> &'static str {
        match self.selected {
            0=>"Darstellung und Bibliothek\n\nAnsicht\nKacheln pro Zeile\nTitel pro Seite\n\nSpeichern / Verwerfen",
            1=>"Startseite\n\nAngefangene Filme\nNeu auf dem Server\nFavoriten\nZufällig entdecken\n\nTitelzahl je Rubrik festlegen",
            2=>"Server und Anmeldung\n\nServer suchen oder Adresse eingeben\nVerbindung prüfen\nQuick Connect und Abmelden",
            3=>"Fernbedienung\n\nTV-Fernbedienung über HDMI-CEC erneut verbinden\n\nUSB-Tastatur bleibt verfügbar",
            4=>"Pi und System\n\nModell, Temperatur und Betriebszeit\nArbeitsspeicher\nFreier Laufwerksplatz",
            5=>"Hilfe und Bedienung\n\nPfeiltasten und OK\nWiedergabe und Kapitel\nSpeichern und Ausschalten",
            6=>"Zurück\n\nZum vorherigen Inhalt zurückkehren",
            _=>"Ausschalten\n\nFährt den Pi nach einer weiteren Bestätigung herunter"
        }
    }
    fn settings_action(&mut self, action: Action) {
        if self.page == Page::SettingsRoot {
            match action {
                Action::Up=>self.selected=self.selected.saturating_sub(1),
                Action::Down=>self.selected=(self.selected+1).min(self.last_action()),
                Action::Back=>self.return_from_settings(self.settings_page_changed),
                Action::Select=>match self.selected {
                    0=>self.show_settings(),1=>self.show_home_settings(),2=>self.management(),
                    3=>self.content(Page::Remote,"Fernbedienung","HDMI-CEC verbindet die TV-Fernbedienung. USB-Tastatur bleibt verfügbar. Aktueller Status unter Hilfe und Bedienung.".into(),vec!["TV-Fernbedienung jetzt verbinden".into(),"Zurück".into()]),
                    4=>{self.system_info.refresh();self.content(Page::SystemInfo,"Pi und System","Systemdaten werden gelesen …".into(),vec!["Aktualisieren".into(),"Zurück".into()]);},
                    5=>self.show_help(),6=>self.return_from_settings(self.settings_page_changed),
                    _=>{}
                },_=>{}
            }
            return;
        }
        if self.page == Page::Remote || self.page == Page::SystemInfo || self.page == Page::Help {
            let root_index = match self.page {
                Page::Remote => 3,
                Page::SystemInfo => 4,
                _ => 5,
            };
            let back = if self.page == Page::Help { 0 } else { 1 };
            match action {
                Action::Back => self.show_settings_root(root_index),
                Action::Up => self.selected = self.selected.saturating_sub(1),
                Action::Down => self.selected = (self.selected + 1).min(self.last_action()),
                Action::Select if self.selected == back => self.show_settings_root(root_index),
                Action::Select if self.selected == 0 && self.page == Page::Remote => {
                    self.cec_requested = true;
                    self.body =
                        "CEC-Anmeldung angefordert. Der Status steht unter Hilfe und Bedienung."
                            .into();
                }
                Action::Select if self.selected == 0 && self.page == Page::SystemInfo => {
                    self.system_info.refresh();
                    self.body = "Systemdaten werden gelesen …".into();
                }
                Action::Select if self.footer_shutdown() => self.shutdown_requested = true,
                _ => {}
            }
            return;
        }
        let is_home = self.page == Page::HomeSettings;
        let fields = if is_home { home::ROWS } else { 4 };
        match action {
            Action::Up => self.selected = self.selected.saturating_sub(1),
            Action::Down => self.selected = (self.selected + 1).min(self.last_action()),
            Action::Left | Action::Right | Action::Select if self.selected < fields => {
                if is_home {
                    let delta = if action == Action::Left { -1 } else { 1 };
                    self.draft.home_counts[self.selected] =
                        (self.draft.home_counts[self.selected] as i32 + delta).clamp(1, 20)
                            as usize;
                } else if self.selected == 0 {
                    self.draft_scope = if action == Action::Select {
                        (self.draft_scope + 1) % 3
                    } else {
                        (self.draft_scope as i32 + if action == Action::Left { -1 } else { 1 })
                            .clamp(0, 2) as usize
                    };
                } else {
                    self.draft.migrate_scopes();
                    let d = &mut self.draft.scopes.as_mut().unwrap()[self.draft_scope];
                    if action == Action::Select {
                        d.cycle(self.selected - 1);
                    } else {
                        d.adjust(
                            self.selected - 1,
                            if action == Action::Left { -1 } else { 1 },
                        );
                    }
                }
                if is_home {
                    self.show_home_settings();
                } else {
                    self.show_settings();
                }
            }
            Action::Back | Action::Select
                if action == Action::Back
                    || self.selected == fields + 1
                    || (!is_home && self.selected == fields + 2) =>
            {
                self.draft = self.preferences;
                self.show_settings_root(usize::from(is_home));
            }
            Action::Select if self.selected == fields => {
                let candidate = if is_home {
                    Preferences {
                        home_counts: self.draft.home_counts,
                        ..self.preferences
                    }
                } else {
                    Preferences {
                        home_counts: self.preferences.home_counts,
                        ..self.draft
                    }
                };
                match preferences::save(&self.preference_path, candidate) {
                    Ok(()) => {
                        self.settings_page_changed |= self
                            .display_scope()
                            .map_or(candidate.page_size, |i| candidate.scoped(i).page_size)
                            != self.display().page_size;
                        self.home_stale |= candidate.home_counts != self.preferences.home_counts;
                        self.preferences = candidate;
                        self.draft = candidate;
                        self.preference_notice = None;
                        self.show_settings_root(usize::from(is_home));
                    }
                    Err(message) => {
                        self.body = message.into();
                        self.error = true;
                    }
                }
            }
            Action::Select if self.footer_shutdown() => self.shutdown_requested = true,
            _ => {}
        }
    }

    fn show_help(&mut self) {
        self.content(
            Page::Help,
            "Hilfe und Bedienung",
            concat!(
                "Menüs: ↑/↓ auswählen · OK/Enter bestätigen · Zurück/Esc zurück\n",
                "Menüzeile: oben ↑; ←/→ Aktion wählen; ↓ zurück zum Inhalt\n",
                "Unterer Aktionsbereich: ←/→ auswählen · ↑ zurück zum Film\n",
                "Über den Filmen: Abspielen, Fortsetzen und Details; ↑ zur Aktionszeile\n\n",
                "Wiedergabe: Leertaste oder Play/Pause pausiert und setzt fort\n",
                "Erster Pfeildruck zeigt die Leiste und markiert die Aktion, ohne Sprung\n",
                "In der Leiste: ←/→ Aktion wählen, OK führt sie aus\n",
                "↑ nächstes / ↓ voriges Kapitel; weiße Striche zeigen die Kapitelpositionen\n",
                "Spulaktion halten: Zielbalken bewegen; erst Loslassen springt\n",
                "Auch Kapitel springen beim Loslassen; Zurück verwirft das Ziel\n",
                "Spultasten: Halten beschleunigt; Bild ↑/↓ wählt Kapitel\n",
                "Zurück/Esc schließt erst die Leiste, danach stoppt es das Video\n\n",
                "Einstellungen: ←/→ Wert ändern; Speichern übernimmt, Verwerfen verwirft\n",
                "Ausschalten erfordert eine Bestätigung; Abbrechen ist vorausgewählt"
            )
            .into(),
            vec!["Zurück".into()],
        );
    }
    fn media_direction(&mut self, action: Action) {
        let count = self.items.len();
        let (columns, _) = self.display().grid();
        if self.selected < count {
            self.media_focus = self.selected;
        }
        if self.display().view == View::List {
            match action {
                Action::Up if self.selected == 0 => self.selected = self.labels.len() - 1,
                Action::Up => self.selected = self.selected.saturating_sub(1),
                Action::Down => self.selected = (self.selected + 1).min(self.last_action()),
                Action::Left if self.selected >= count => {
                    self.selected = self.selected.saturating_sub(1).max(count)
                }
                Action::Right if self.selected >= count => {
                    self.selected = (self.selected + 1).min(self.last_action())
                }
                _ => {}
            }
        } else if self.selected < count {
            match action {
                Action::Up if self.selected < columns => self.selected = self.labels.len() - 1,
                Action::Up => self.selected -= columns,
                Action::Down if self.selected + columns < count => self.selected += columns,
                Action::Down if self.selected / columns < (count - 1) / columns => {
                    self.selected = count - 1
                }
                Action::Down => self.selected = count,
                Action::Left if self.selected % columns > 0 => self.selected -= 1,
                Action::Right
                    if self.selected % columns + 1 < columns && self.selected + 1 < count =>
                {
                    self.selected += 1
                }
                _ => {}
            }
        } else {
            match action {
                Action::Up if count > 0 => self.selected = self.media_focus.min(count - 1),
                Action::Left => self.selected = self.selected.saturating_sub(1).max(count),
                Action::Right => self.selected = (self.selected + 1).min(self.last_action()),
                _ => {}
            }
        }
        if self.selected < count {
            self.media_focus = self.selected;
        }
    }
    pub fn new(url: Option<String>, path: PathBuf) -> Self {
        let mut connector = Self::idle(path);
        connector.enabled = true;
        let fallback = connector
            .store
            .load()
            .ok()
            .flatten()
            .map(|session| session.server)
            .or(url);
        let chosen = match server_settings::load(&connector.server_path) {
            Ok(Some(settings)) => settings.address,
            Ok(None) => fallback,
            Err(_) => {
                connector.server_notice = Some("Gespeicherte Serveradresse ist ungültig. Bitte in der Server und Anmeldung prüfen.".into());
                None
            }
        };
        if let Some(url) = chosen {
            match server_settings::address(&url) {
                Ok(url) => {
                    connector.url = url.clone();
                    connector.start(Task::Probe(url));
                }
                Err(_) => connector.management(),
            }
        } else {
            // An explicit removal must not re-import an image default or session.
            if connector.server_path.exists() {
                connector.management();
            } else {
                connector.start(Task::Discover);
            }
        }
        connector
    }
    fn idle(path: PathBuf) -> Self {
        let server_path = path.with_file_name("server-settings.json");
        let preference_path = preferences::state_path(Some(&path));
        let loaded = preferences::load(&preference_path);
        let preferences = loaded.unwrap_or_default();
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
            home: None,
            home_origin: None,
            shelf: None,
            series: None,
            folders: vec![],
            detail: None,
            description_page: 0,
            playback: None,
            reports: vec![],
            shutdown_requested: false,
            cec_requested: false,
            connection_text: None,
            error: false,
            enabled: false,
            preferences,
            draft: preferences,
            draft_scope: 0,
            preference_path,
            preference_notice: loaded.err(),
            settings_origin: Page::Local,
            settings_active: false,
            settings_page_changed: false,
            home_stale: false,
            settings_focus: 0,
            media_focus: 0,
            media_first: 0,
            artwork: Artwork::new(),
            server_path,
            server_notice: None,
            editor: None,
            nav_focus: None,
            hero_focus: None,
            system_info: system_info::Monitor::new(),
            nav_active: 0,
        }
    }
    fn content(&mut self, page: Page, title: &str, body: String, labels: Vec<String>) {
        if page != Page::Items {
            self.artwork.request(self.store.clone(), vec![]);
        }
        eprintln!("JELLYBOX_PAGE page={page:?} actions={}", labels.len());
        self.page = page;
        self.nav_focus = None;
        self.hero_focus = None;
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
            self.artwork.clear();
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
            for attempt in 0..4 {
                match work(task.clone(), store.clone(), &sender, &cancelled) {
                    Err(Error::Network | Error::Http(408 | 502 | 503 | 504))
                        if matches!(task, Task::Probe(_)) && attempt < 3 =>
                    {
                        let delay = 2usize << attempt;
                        let _ = sender.send(Event::Waiting(delay));
                        if !wait(&cancelled, delay) {
                            break;
                        }
                    }
                    Err(error) => {
                        if !cancelled.load(Ordering::Relaxed) {
                            let _ = sender.send(Event::Failed(error));
                        }
                        break;
                    }
                    Ok(()) => break,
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
        if !self.enabled {
            self.open_settings();
            return;
        }
        self.visible = true;
        if self.connection_text.is_some() {
            self.management();
        } else if self.url.is_empty() {
            self.start(Task::Discover);
        } else {
            self.start(Task::Probe(self.url.clone()));
        }
    }
    fn event(&mut self, event: Event) {
        match event {
            Event::Waiting(seconds) => {
                self.body = format!("Netzwerk oder Server noch nicht bereit. Neuer Versuch in {seconds} Sekunden. Abbrechen ist jederzeit möglich.");
                self.dirty = true;
            }
            Event::Servers(servers) => {
                let mut labels: Vec<_> = servers
                    .iter()
                    .map(|s| format!("{} · {}", s.name, s.address))
                    .collect();
                labels.extend([
                    "Erneut suchen".into(),
                    "Adresse manuell eingeben".into(),
                    "Server und Anmeldung".into(),
                ]);
                let body = if servers.is_empty() {
                    "Kein Server gefunden. Eine bekannte Serveradresse kann manuell eingegeben werden."
                } else {
                    "Verfügbaren Jellyfin-Server auswählen."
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
                self.nav_active = 5;
                self.save_address();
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
                    "Server und Anmeldung · Anmeldung",
                    text,
                    vec![
                        if enabled {
                            "Quick Connect starten"
                        } else {
                            "Erneut prüfen"
                        }
                        .into(),
                        "Server und Anmeldung".into(),
                        "Lokale Testvideos".into(),
                    ],
                );
            }
            Event::Code(code) => {
                self.content(Page::Code,"Anmeldung bestätigen","In einem bereits angemeldeten Jellyfin-Client:\nEinstellungen → Quick Connect öffnen und diesen Code bestätigen.".into(),vec!["Abbrechen".into(),"Neuen Code anfordern".into()]);
                self.code = code;
            }
            Event::Connected(connection) => {
                self.enabled = true;
                self.artwork.clear();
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
                if let Ok(url) = server_settings::address(&self.url) {
                    self.url = url;
                }
                self.save_address();
                self.connection_text = Some(text);
                self.folders.clear();
                self.items.clear();
                self.load_home();
                eprintln!(
                    "JELLYBOX_SERVER connected=true libraries={}",
                    connection.libraries.len()
                );
            }
            Event::Shelf(row, start, result) => self.receive_shelf(row, start, result),
            Event::Home(rows) => {
                self.home = Some(Home {
                    lengths: rows.each_ref().map(Vec::len),
                    ..Default::default()
                });
                self.items = rows.into_iter().flatten().collect();
                self.show_home();
            }
            Event::Series(id, start, item, result) => {
                if !self.at_series()
                    || self
                        .series
                        .as_ref()
                        .is_none_or(|s| s.item.id != id || s.start != start)
                {
                    return;
                }
                let s = self.series.as_mut().unwrap();
                s.item = *item;
                s.seasons = result.items.clone();
                s.total = result.total_record_count;
                self.items = result.items;
                self.total = result.total_record_count;
                self.show_series();
            }
            Event::Items(result) => {
                self.items = result.items;
                self.total = result.total_record_count;
                self.show_items();
            }
            Event::Detail(item) => {
                self.description_page = 0;
                self.detail = Some(*item);
                self.show_detail(None);
            }
            Event::Playing(item, playback) => {
                self.description_page = 0;
                self.detail = Some(*item);
                self.event(Event::Prepared(playback));
            }
            Event::Prepared(playback) => {
                self.artwork.clear();
                self.playback = Some(*playback);
                self.visible = false;
                self.dirty = true;
            }
            Event::SignedOut => {
                self.series = None;
                self.shelf = None;
                self.home_origin = None;
                self.connection_text = None;
                self.libraries.clear();
                self.folders.clear();
                self.items.clear();
                self.detail = None;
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
                        "Server und Anmeldung".into(),
                        "Lokale Testvideos".into(),
                    ],
                );
                self.error = true;
            }
        }
    }
    pub fn poll(&mut self) {
        if self.page == Page::SystemInfo {
            if let Some(snapshot) = self.system_info.poll() {
                self.body = snapshot;
                self.dirty = true;
            }
        }
        if self.artwork.poll() {
            self.dirty = true;
        }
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
        if self.editor.is_some() {
            self.editor_action(action);
            return;
        }
        if self.page == Page::Remove {
            match action {
                Action::Back => self.management(),
                Action::Left | Action::Up => self.selected = self.selected.saturating_sub(1),
                Action::Right | Action::Down => self.selected = (self.selected + 1).min(1),
                Action::Select if self.selected == 0 => self.management(),
                Action::Select if self.job.is_some() => {
                    self.body="Der vorherige Verbindungsauftrag wird beendet. Danach Entfernen erneut wählen.".into();
                    self.error = false;
                }
                Action::Select => match self.remove_server() {
                    Ok(()) => self.management(),
                    Err(error) => {
                        self.body = error.to_string();
                        self.error = true;
                    }
                },
                _ => {}
            }
            self.dirty = true;
            return;
        }
        if self.top_action(action) {
            return;
        }
        if action == Action::Select && self.selected >= self.labels.len() && !self.footer_shutdown()
        {
            return;
        }
        if self.page == Page::Management {
            self.management_action(action);
            return;
        }
        if matches!(
            self.page,
            Page::SettingsRoot
                | Page::Settings
                | Page::HomeSettings
                | Page::Remote
                | Page::Help
                | Page::SystemInfo
        ) {
            self.settings_action(action);
            self.dirty = true;
            return;
        }
        if self.page == Page::Series {
            self.series_action(action);
            return;
        }
        if matches!(self.page, Page::Busy | Page::Error) && self.at_series() {
            if action == Action::Back {
                self.leave_series();
                return;
            }
            if action == Action::Select && self.page == Page::Error && self.selected == 0 {
                let s = self.series.as_ref().unwrap();
                self.start(Task::Series(s.item.id.clone(), s.start));
                return;
            }
        }
        if self.page == Page::Shelf {
            self.shelf_action(action);
            return;
        }
        if matches!(self.page, Page::Busy | Page::Error) && self.shelf.is_some() {
            if action == Action::Back {
                self.cancel_requests();
                if self.shelf.as_ref().is_some_and(|s| s.loaded) {
                    if let Some(s) = self.shelf.as_mut() {
                        s.start = s.loaded_start;
                    }
                    self.show_shelf();
                } else {
                    self.return_home_origin();
                }
                self.dirty = true;
                return;
            }
            if action == Action::Select && self.page == Page::Error && self.selected == 0 {
                self.load_shelf();
                return;
            }
        }
        if self.page == Page::Home {
            self.home_action(action);
            return;
        }
        if action == Action::Select && self.selected == self.labels.len() && self.footer_shutdown()
        {
            self.shutdown_requested = true;
            return;
        }
        if action == Action::Select && self.settings_index() == Some(self.selected) {
            self.open_settings();
            return;
        }
        if self.page == Page::Items
            && matches!(
                action,
                Action::Up | Action::Down | Action::Left | Action::Right
            )
        {
            self.media_direction(action);
            self.dirty = true;
            return;
        }
        match action {
            Action::Up => self.selected = self.selected.saturating_sub(1),
            Action::Down => self.selected = (self.selected + 1).min(self.last_action()),
            Action::Left if self.page == Page::Detail => {
                self.selected = self.selected.saturating_sub(1)
            }
            Action::Right if self.page == Page::Detail => {
                self.selected = (self.selected + 1).min(self.last_action())
            }
            Action::Back => self.back(),
            Action::Select => match self.page {
                Page::Busy => self.management(),
                Page::Servers if self.selected < self.servers.len() => {
                    self.url = self.servers[self.selected].address.clone();
                    self.start(Task::Probe(self.url.clone()));
                }
                Page::Servers if self.selected == self.servers.len() => self.start(Task::Discover),
                Page::Servers if self.selected == self.servers.len() + 1 => self.edit(false),
                Page::Servers => self.management(),
                Page::Ready if self.selected == 0 && self.quick_enabled => {
                    self.start(Task::Login(self.url.clone()))
                }
                Page::Ready | Page::Error if self.selected == 0 => {
                    self.start(Task::Probe(self.url.clone()))
                }
                Page::Ready | Page::Error if self.selected == 1 => self.management(),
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
    fn open_shelf(&mut self, row: usize) {
        if row >= home::ROWS || self.home.as_ref().is_none_or(|h| h.lengths[row] == 0) {
            return;
        }
        self.home_origin = self.home.take().map(|home| HomeOrigin {
            home,
            items: std::mem::take(&mut self.items),
        });
        self.shelf = Some(Shelf {
            row,
            start: 0,
            loaded_start: 0,
            focus: 0,
            loaded: false,
            random: Vec::new(),
        });
        self.load_shelf();
    }
    fn load_shelf(&mut self) {
        let page_size = self.display().page_size;
        let Some(shelf) = self.shelf.as_ref() else {
            return;
        };
        if shelf.row == 3 && !shelf.random.is_empty() {
            let start = shelf.start;
            self.items = shelf
                .random
                .iter()
                .skip(start)
                .take(page_size)
                .cloned()
                .collect();
            if let Some(s) = self.shelf.as_mut() {
                s.loaded_start = start;
                s.loaded = true;
            }
            self.show_shelf();
        } else {
            self.start(Task::Shelf(
                shelf.row,
                shelf.start,
                if shelf.row == 3 { 200 } else { page_size },
            ));
        }
    }
    fn receive_shelf(&mut self, row: usize, start: usize, result: Items) {
        let page_size = self.display().page_size;
        if self
            .shelf
            .as_ref()
            .is_none_or(|s| s.row != row || s.start != start)
        {
            return;
        }
        let shelf = self.shelf.as_mut().unwrap();
        if row == 3 {
            let mut selected = Vec::new();
            if let Some(origin) = self.home_origin.as_ref() {
                let begin = origin.home.start(row);
                selected.extend(
                    origin.items[begin..begin + origin.home.lengths[row]]
                        .iter()
                        .cloned(),
                );
            }
            selected.extend(result.items);
            let mut seen = std::collections::HashSet::new();
            shelf.random = selected
                .into_iter()
                .filter(|item| seen.insert(item.id.clone()))
                .take(200)
                .collect();
            self.total = shelf.random.len();
            self.items = shelf.random.iter().take(page_size).cloned().collect();
        } else {
            self.total = result.total_record_count;
            self.items = result.items;
        }
        shelf.loaded_start = start;
        shelf.loaded = true;
        self.show_shelf();
    }
    fn show_shelf(&mut self) {
        let Some(s) = self.shelf.as_ref() else {
            return;
        };
        let row = s.row;
        let start = s.loaded_start;
        let focus = s.focus;
        let mut labels: Vec<_> = self.items.iter().map(Item::label).collect();
        if start + self.items.len() < self.total {
            labels.push("Weitere Titel →".into());
        }
        if start > 0 {
            labels.push("← Vorherige Titel".into());
        }
        labels.push("Zurück zur Startseite".into());
        self.nav_active = 0;
        self.content(
            Page::Shelf,
            home::TITLES[row],
            if self.items.is_empty() {
                "Keine Filme in dieser Rubrik."
            } else if row == 3 {
                "Zufällige Auswahl von bis zu 200 Filmen."
            } else {
                "Alle Filme dieser Rubrik."
            }
            .into(),
            labels,
        );
        self.selected = focus.min(self.items.len().saturating_sub(1));
    }
    fn return_home_origin(&mut self) {
        self.cancel_requests();
        self.shelf = None;
        if let Some(mut origin) = self.home_origin.take() {
            if let Some(detail) = self.detail.as_ref() {
                for item in origin.items.iter_mut().filter(|item| item.id == detail.id) {
                    item.user_data = detail.user_data.clone();
                }
            }
            self.items = origin.items;
            self.home = Some(origin.home);
            if self.home_stale {
                self.load_home();
            } else {
                self.show_home();
            }
        } else {
            self.load_home();
        }
    }
    fn shelf_action(&mut self, action: Action) {
        let page_size = self.display().page_size;
        let count = self.items.len();
        let selected = self.selected;
        if action == Action::Back {
            self.return_home_origin();
            return;
        }
        match action {
            Action::Up if selected < count && selected < home::COLUMNS => self.nav_focus = Some(0),
            Action::Up if selected < count => self.selected -= home::COLUMNS,
            Action::Down if selected < count && selected + home::COLUMNS < count => {
                self.selected += home::COLUMNS
            }
            Action::Down
                if selected < count && selected / home::COLUMNS < (count - 1) / home::COLUMNS =>
            {
                self.selected = count - 1
            }
            Action::Down if selected < count => self.selected = count,
            Action::Left if selected < count && selected % home::COLUMNS > 0 => self.selected -= 1,
            Action::Right
                if selected < count
                    && selected % home::COLUMNS + 1 < home::COLUMNS
                    && selected + 1 < count =>
            {
                self.selected += 1
            }
            Action::Up if count > 0 => {
                self.selected = self.shelf.as_ref().map_or(0, |s| s.focus).min(count - 1)
            }
            Action::Up => self.nav_focus = Some(0),
            Action::Left if selected >= count => {
                self.selected = self.selected.saturating_sub(1).max(count)
            }
            Action::Right if selected >= count => {
                self.selected = (self.selected + 1).min(self.labels.len().saturating_sub(1))
            }
            Action::Select if selected < count => {
                if let Some(s) = self.shelf.as_mut() {
                    s.focus = selected;
                }
                self.start(Task::Detail(self.items[selected].id.clone()));
            }
            Action::Select => {
                let s = self.shelf.as_mut().unwrap();
                let next = s.loaded_start + count < self.total;
                let extra = selected - count;
                if next && extra == 0 {
                    s.start = s.loaded_start + page_size;
                    s.focus = 0;
                    self.load_shelf();
                } else if s.loaded_start > 0 && extra == usize::from(next) {
                    s.start = s.loaded_start.saturating_sub(page_size);
                    s.focus = 0;
                    self.load_shelf();
                } else {
                    self.return_home_origin();
                }
            }
            _ => {}
        }
        if self.page == Page::Shelf && self.selected < count {
            if let Some(s) = self.shelf.as_mut() {
                s.focus = self.selected;
            }
        }
        self.dirty = true;
    }
    fn home_card(
        &self,
        item: &Item,
        index: usize,
    ) -> (MediaCard, Option<crate::jellyfin::Artwork>) {
        let request = item.artwork(true, 352);
        let image = request
            .as_ref()
            .map(|q| self.artwork.image(&q.key()))
            .unwrap_or_default();
        let duration = item.run_time_ticks.unwrap_or(0);
        (
            MediaCard {
                index: index as i32,
                title: item.label().into(),
                metadata: item.metadata().into(),
                has_image: image.size().width > 0,
                image,
                is_more: false,
                progress: if duration > 0 {
                    (item.user_data.playback_position_ticks as f64 / duration as f64)
                        .clamp(0.0, 1.0) as f32
                } else {
                    0.0
                },
            },
            request,
        )
    }
    fn draw_shelf(&mut self, window: &MenuWindow) {
        let Some(s) = self.shelf.as_ref() else {
            return;
        };
        let count = self.items.len();
        let focus = if self.selected < count {
            self.selected
        } else {
            s.focus
        };
        let first = (focus / home::COLUMNS).saturating_sub(1) * home::COLUMNS;
        let mut rows = Vec::new();
        let mut requests = Vec::new();
        for r in 0..2 {
            let begin = (first + r * home::COLUMNS).min(count);
            let end = (begin + home::COLUMNS).min(count);
            let mut cards = Vec::new();
            for i in begin..end {
                let (card, request) = self.home_card(&self.items[i], i);
                cards.push(card);
                requests.extend(request);
            }
            rows.push(HomeRow {
                title: "".into(),
                position: "".into(),
                cards: ModelRc::new(VecModel::from(cards)),
            });
        }
        window.set_shelf_position(
            format!(
                "{}–{} von {}",
                if count == 0 {
                    0
                } else {
                    s.loaded_start + first + 1
                },
                if count == 0 {
                    0
                } else {
                    s.loaded_start + (first + home::COLUMNS * 2).min(count)
                },
                self.total
            )
            .into(),
        );
        window.set_shelf_total_rows(count.div_ceil(home::COLUMNS) as i32);
        window.set_home_top((first / home::COLUMNS) as i32);
        window.set_home_count(count as i32);
        window.set_home_rows(ModelRc::new(VecModel::from(rows)));
        window.set_shelf_actions(ModelRc::new(VecModel::from(
            self.labels[count..]
                .iter()
                .map(|s| s.as_str().into())
                .collect::<Vec<SharedString>>(),
        )));
        self.artwork.request(self.store.clone(), requests);
    }

    fn open_series(&mut self, item: Item) {
        let id = item.id.clone();
        let name = item.name.clone();
        let origin_items = std::mem::take(&mut self.items);
        let origin_total = self.total;
        self.series = Some(Series {
            item,
            origin_items,
            origin_total,
            seasons: Vec::new(),
            total: 0,
            start: 0,
            focus: 0,
            description: 0,
        });
        self.folders.push((id.clone(), name, 0, 0));
        self.start(Task::Series(id, 0));
    }
    fn at_series(&self) -> bool {
        self.series
            .as_ref()
            .is_some_and(|s| self.folders.last().is_some_and(|f| f.0 == s.item.id))
    }
    fn show_series(&mut self) {
        let Some(s) = self.series.as_ref() else {
            return;
        };
        let title = s.item.name.clone();
        let focus = s.focus;
        let mut labels: Vec<_> = self.items.iter().map(Item::label).collect();
        if description_pages(s.item.overview.as_deref().unwrap_or_default()).len() > 1 {
            labels.push("Beschreibung weiter".into());
        }
        if s.start + self.items.len() < s.total {
            labels.push("Weitere Staffeln →".into());
        }
        if s.start > 0 {
            labels.push("← Vorherige Staffeln".into());
        }
        labels.push("Zurück zu den Serien".into());
        self.content(
            Page::Series,
            &title,
            if self.items.is_empty() {
                "Keine Staffeln vorhanden."
            } else {
                "Staffel wählen und mit OK öffnen."
            }
            .into(),
            labels,
        );
        self.selected = focus.min(self.items.len().saturating_sub(1));
    }
    fn leave_series(&mut self) {
        self.cancel_requests();
        if let Some(s) = self.series.take() {
            while self.folders.last().is_some_and(|f| f.0 != s.item.id) {
                self.folders.pop();
            }
            self.folders.pop();
            self.items = s.origin_items;
            self.total = s.origin_total;
            if self.folders.is_empty() {
                self.show_libraries();
            } else {
                self.show_items();
            }
        }
    }
    fn series_action(&mut self, action: Action) {
        let count = self.items.len();
        let more = self.series.as_ref().is_some_and(|s| {
            description_pages(s.item.overview.as_deref().unwrap_or_default()).len() > 1
        });
        let footer = count + usize::from(more);
        let last = self.labels.len().saturating_sub(1);
        match action {
            Action::Back => {
                self.leave_series();
                return;
            }
            Action::Up => {
                self.selected = if self.selected >= footer {
                    count.saturating_sub(1)
                } else {
                    self.selected.saturating_sub(1)
                };
            }
            Action::Down => {
                self.selected = if self.selected < count {
                    if self.selected + 1 < count {
                        self.selected + 1
                    } else {
                        footer
                    }
                } else {
                    (self.selected + 1).min(last)
                };
            }
            Action::Right if self.selected < count && more => self.selected = count,
            Action::Left if self.selected == count && more => {
                self.selected = self
                    .series
                    .as_ref()
                    .unwrap()
                    .focus
                    .min(count.saturating_sub(1))
            }
            Action::Right if self.selected >= footer => {
                self.selected = (self.selected + 1).min(last)
            }
            Action::Left if self.selected >= footer => {
                self.selected = if self.selected == footer {
                    count.saturating_sub(1)
                } else {
                    self.selected - 1
                }
            }
            Action::Select if self.selected < count => {
                let item = self.items[self.selected].clone();
                if let Some(s) = self.series.as_mut() {
                    s.focus = self.selected;
                }
                self.folders.last_mut().unwrap().3 = self.selected;
                self.folders.push((item.id, item.name, 0, 0));
                self.load_folder();
                return;
            }
            Action::Select if self.selected == count && more => {
                let s = self.series.as_mut().unwrap();
                let pages = description_pages(s.item.overview.as_deref().unwrap_or_default());
                s.description = (s.description + 1) % pages.len();
            }
            Action::Select => {
                let label = self.labels.get(self.selected).cloned().unwrap_or_default();
                let s = self.series.as_mut().unwrap();
                if label.starts_with("Weitere Staffeln") {
                    s.start += 25;
                    s.focus = 0;
                } else if label.starts_with("← Vorherige Staffeln") {
                    s.start = s.start.saturating_sub(25);
                    s.focus = 0;
                } else {
                    self.leave_series();
                    return;
                }
                let id = s.item.id.clone();
                let start = s.start;
                self.folders.last_mut().unwrap().2 = start;
                self.start(Task::Series(id, start));
                return;
            }
            _ => {}
        }
        if self.selected < count {
            self.series.as_mut().unwrap().focus = self.selected;
        }
        self.dirty = true;
    }
    fn draw_series(&mut self, window: &MenuWindow) {
        window.set_series_page(self.page == Page::Series);
        if self.page != Page::Series {
            return;
        }
        let s = self.series.as_ref().unwrap();
        let count = self.items.len();
        let pages = description_pages(s.item.overview.as_deref().unwrap_or_default());
        let more = pages.len() > 1;
        let focus = if self.selected < count {
            self.selected
        } else {
            s.focus
        };
        let first = focus.saturating_sub(5);
        window.set_series_first(first as i32);
        window.set_series_count(count as i32);
        window.set_series_names(ModelRc::new(VecModel::from(
            self.items
                .iter()
                .map(|i| SharedString::from(i.label()))
                .collect::<Vec<_>>(),
        )));
        window.set_series_actions(ModelRc::new(VecModel::from(
            self.labels
                .iter()
                .skip(count + usize::from(more))
                .map(|l| SharedString::from(l.as_str()))
                .collect::<Vec<_>>(),
        )));
        window.set_series_footer((count + usize::from(more)) as i32);
        window.set_series_description_action(
            if more {
                format!(
                    "Beschreibung weiter ({}/{})",
                    s.description + 1,
                    pages.len()
                )
            } else {
                String::new()
            }
            .into(),
        );
        window.set_series_description(pages[s.description.min(pages.len() - 1)].clone().into());
        window.set_series_metadata(s.item.metadata().into());
        window.set_series_position(
            format!(
                "{}–{} von {} Staffeln",
                if count == 0 { 0 } else { s.start + 1 },
                s.start + count,
                s.total
            )
            .into(),
        );
        let art = s
            .item
            .artwork(true, 768)
            .or_else(|| s.item.artwork(false, 384));
        self.artwork
            .request(self.store.clone(), art.clone().into_iter().collect());
        window.set_series_image(
            art.as_ref()
                .map(|r| self.artwork.image(&r.key()))
                .unwrap_or_default(),
        );
    }

    fn load_home(&mut self) {
        self.shelf = None;
        self.home_origin = None;
        self.settings_active = false;
        self.settings_page_changed = false;
        self.home_stale = false;
        self.home = None;
        self.folders.clear();
        self.start(Task::Home(self.preferences.home_counts));
    }
    fn return_media(&mut self) {
        let page_size = self.display().page_size;
        if self.shelf.is_some() {
            self.show_shelf();
            return;
        }
        if self.home.is_some() {
            if self.home_stale {
                self.load_home();
            } else {
                self.show_home();
            }
        } else if self.settings_page_changed {
            if let Some(folder) = self.folders.last_mut() {
                let absolute = folder.2 + folder.3;
                folder.2 = absolute / page_size * page_size;
                folder.3 = absolute - folder.2;
            }
            self.load_folder();
        } else {
            self.show_items();
        }
    }
    fn show_home(&mut self) {
        self.nav_active = 0;
        let mut labels: Vec<_> = self.items.iter().map(Item::label).collect();
        if !self.items.is_empty() {
            labels.extend((0..home::ROWS).map(|_| "Alle Anzeigen".into()));
        }
        self.content(
            Page::Home,
            "Startseite",
            "←/→ Titel wählen · ↓ nächste Rubrik · OK Details / Fortsetzen".into(),
            labels,
        );
        self.selected = self
            .home
            .as_ref()
            .and_then(|h| h.selected_row(h.focus).map(|_| h.focus))
            .unwrap_or(0);
        if self.items.is_empty() {
            self.nav_focus = Some(0);
        }
    }
    fn home_action(&mut self, action: Action) {
        let count = self.items.len();
        let Some(h) = self.home.as_mut() else {
            return;
        };
        let row = h.selected_row(self.selected);
        let more = h.is_more(self.selected);
        match action {
            Action::Back => self.nav_focus = Some(0),
            Action::Left if row.is_some() => {
                let r = row.unwrap();
                self.selected = if more {
                    h.start(r) + h.lengths[r] - 1
                } else {
                    self.selected.saturating_sub(1).max(h.start(r))
                };
            }
            Action::Right if row.is_some() => {
                let r = row.unwrap();
                if !more {
                    self.selected = if self.selected + 1 == h.start(r) + h.lengths[r] {
                        h.more_index(r)
                    } else {
                        self.selected + 1
                    };
                }
            }
            Action::Up if row.is_some() => {
                if let Some(next) = h.vertical(self.selected, false) {
                    self.selected = next;
                } else {
                    self.nav_focus = Some(0);
                }
            }
            Action::Down if row.is_some() => {
                if let Some(next) = h.vertical(self.selected, true) {
                    self.selected = next;
                }
            }
            Action::Up => self.nav_focus = Some(0),
            Action::Select if more => self.open_shelf(row.unwrap()),
            Action::Select if self.selected < count => {
                self.start(Task::Detail(self.items[self.selected].id.clone()))
            }
            _ => {}
        }
        if self.page == Page::Home {
            if let Some(h) = self.home.as_mut() {
                h.reveal(self.selected);
            }
        }
        self.dirty = true;
    }
    fn show_libraries(&mut self) {
        self.nav_active = 0;
        let mut labels: Vec<_> = self.libraries.iter().map(|l| l.name.clone()).collect();
        labels.push("Einstellungen".into());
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
                "Einstellungen".into(),
            ],
        );
    }
    fn load_folder(&mut self) {
        let page_size = self.display().page_size;
        if self.at_series() {
            let s = self.series.as_ref().unwrap();
            self.items = s.seasons.clone();
            self.total = s.total;
            self.show_series();
            return;
        }
        self.settings_page_changed = false;
        self.home = None;
        if let Some((id, _, start, _)) = self.folders.last() {
            self.start(Task::Browse(id.clone(), *start, page_size));
        }
    }
    fn show_items(&mut self) {
        self.nav_active = match self.folders.first().map(|f| f.0.as_str()) {
            Some("@Movie") => 1,
            Some("@BoxSet") => 2,
            Some("@Series") => 3,
            Some(value) if value.starts_with("@Search:") => 4,
            _ => 0,
        };
        let (_, name, start, focus) = self.folders.last().cloned().expect("folder");
        let mut labels: Vec<_> = self.items.iter().map(Item::label).collect();
        if start + self.items.len() < self.total {
            labels.push("Weitere Titel →".into());
        }
        if start > 0 {
            labels.push("← Vorherige Titel".into());
        }
        labels.push("Zurück".into());
        labels.push("Einstellungen".into());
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
        eprintln!(
            "JELLYBOX_LIBRARY items={} start={} limit={} view={} columns={}",
            self.items.len(),
            start,
            self.display().page_size,
            self.display().view.index(),
            self.display().columns
        );
        self.selected = focus.min(self.items.len().saturating_sub(1));
        self.media_focus = self.selected;
    }
    fn select_item(&mut self) {
        let page_size = self.display().page_size;
        if let Some(folder) = self.folders.last_mut() {
            folder.3 = self.selected;
        }
        if let Some(item) = self.items.get(self.selected).cloned() {
            if item.kind == "Series" {
                self.open_series(item);
            } else if item.is_folder {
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
            folder.2 += page_size;
            folder.3 = 0;
            self.load_folder();
        } else if folder.2 > 0 && extra == usize::from(next) {
            folder.2 = folder.2.saturating_sub(page_size);
            folder.3 = 0;
            self.load_folder();
        } else {
            self.back();
        }
    }
    fn show_detail(&mut self, message: Option<&str>) {
        if let Some(detail) = &self.detail {
            for item in self.items.iter_mut().filter(|item| item.id == detail.id) {
                item.user_data = detail.user_data.clone();
            }
        }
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
        labels.push("Von Anfang an abspielen".into());
        let pages = description_pages(item.overview.as_deref().unwrap_or_default());
        if pages.len() > 1 {
            labels.push(format!(
                "Beschreibung weiter ({}/{})",
                self.description_page + 1,
                pages.len()
            ));
        }
        labels.push("Zurück zur Titelliste".into());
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
            self.start(Task::Prepare(Box::new(item), start, false));
        } else if self
            .labels
            .get(self.selected)
            .is_some_and(|s| s.starts_with("Beschreibung weiter"))
        {
            let pages = description_pages(item.overview.as_deref().unwrap_or_default());
            self.description_page = (self.description_page + 1) % pages.len();
            let focus = self.selected;
            self.show_detail(None);
            self.selected = focus;
        } else {
            self.return_media();
        }
    }
    fn back(&mut self) {
        match self.page {
            Page::Busy | Page::Servers | Page::Ready | Page::Code => self.management(),
            Page::Detail => self.return_media(),
            Page::Items => {
                self.folders.pop();
                if self.folders.is_empty() {
                    self.show_libraries();
                } else {
                    self.load_folder();
                }
            }
            Page::Libraries => {
                self.nav_focus = Some(0);
                self.dirty = true;
            }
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
    pub fn take_cec_request(&mut self) -> bool {
        std::mem::take(&mut self.cec_requested)
    }
    pub fn shutdown_ready(&self) -> bool {
        self.reports.is_empty() && self.job.is_none() && self.pending.is_none()
    }
    pub fn seek(&mut self, position: u64, paused: bool) {
        if let Some(item) = self.detail.clone() {
            self.visible = false;
            self.start(Task::Prepare(Box::new(item), position, paused));
        }
    }
    pub fn seek_failed(&self) -> bool {
        self.error && self.job.is_none() && self.pending.is_none()
    }
    pub fn abort_seek(&mut self) {
        self.hide();
        self.playback = None;
        self.show_detail(None);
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
            Page::Shelf | Page::Busy | Page::Error if self.shelf.is_some() => format!(
                "Startseite › {}",
                home::TITLES[self.shelf.as_ref().unwrap().row]
            ),
            Page::Detail if self.shelf.is_some() => format!(
                "Startseite › {} › {}",
                home::TITLES[self.shelf.as_ref().unwrap().row],
                self.title
            ),
            Page::Series => self
                .folders
                .iter()
                .map(|f| f.1.as_str())
                .collect::<Vec<_>>()
                .join(" › "),
            Page::Home => "Startseite".into(),
            Page::HomeSettings => "Einstellungen › Startseite".into(),
            Page::Detail if self.home.is_some() => format!("Startseite › {}", self.title),
            Page::SettingsRoot => "Einstellungen".into(),
            Page::Remote => "Einstellungen › Fernbedienung".into(),
            Page::Settings => "Einstellungen › Darstellung und Bibliothek".into(),
            Page::Help => "Einstellungen › Hilfe und Bedienung".into(),
            Page::SystemInfo => "Einstellungen › Pi und System".into(),
            Page::Libraries => "Startseite › Bibliotheken".into(),
            Page::Management | Page::Remove => "Einstellungen › Server und Anmeldung".into(),
            Page::Ready | Page::Code => "Einstellungen › Server und Anmeldung › Anmeldung".into(),
            Page::Edit => if self.editor.as_ref().is_some_and(|e| e.search) {
                "Suche"
            } else {
                "Einstellungen › Server und Anmeldung › Adresse"
            }
            .into(),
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
            Page::Settings | Page::HomeSettings => 4,
            Page::SettingsRoot => self.labels.len().saturating_sub(1),
            Page::Libraries => self.libraries.len(),
            Page::Items => self.items.len(),
            Page::Servers => self.servers.len(),
            Page::Connected | Page::Ready | Page::Error => 0,
            Page::Detail => self.labels.len().saturating_sub(1),
            _ => 0,
        }
    }
    fn selection_position(&self) -> String {
        match self.page {
            Page::Management => {
                format!(
                    "Aktion {} von {}",
                    self.selected + 1,
                    self.labels.len() + usize::from(self.footer_shutdown())
                )
            }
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
    fn artwork_requests(
        &self,
        first: usize,
        end: usize,
        width: u32,
    ) -> Vec<crate::jellyfin::Artwork> {
        if self.display().view == View::List {
            return vec![];
        }
        let last = end
            .saturating_add(self.display().grid().0)
            .min(self.items.len());
        self.items[first.min(last)..last]
            .iter()
            .filter_map(|item| item.artwork(self.display().view == View::Cards, width))
            .collect()
    }
    fn draw_home(&mut self, window: &MenuWindow) {
        if self.page == Page::Shelf {
            self.draw_shelf(window);
            return;
        }
        if self.page != Page::Home {
            window.set_home_rows(ModelRc::new(VecModel::<HomeRow>::default()));
            return;
        }
        let Some(h) = self.home.as_ref() else {
            return;
        };
        let top = h.top;
        let mut rows = Vec::new();
        let mut requests = Vec::new();
        for r in top..(top + 2).min(home::ROWS) {
            let len = h.lengths[r];
            let first = h.first[r].min(len.saturating_sub(1));
            let start = h.start(r);
            let end = (first + home::COLUMNS).min(len + usize::from(len > 0));
            let mut cards = Vec::new();
            for col in first..end {
                if col == len {
                    cards.push(MediaCard {
                        index: h.more_index(r) as i32,
                        title: "Alle Anzeigen".into(),
                        metadata: "".into(),
                        is_more: true,
                        has_image: false,
                        image: Default::default(),
                        progress: 0.0,
                    });
                } else {
                    let (card, request) = self.home_card(&self.items[start + col], start + col);
                    cards.push(card);
                    requests.extend(request);
                }
            }
            rows.push(HomeRow {
                title: home::TITLES[r].into(),
                position: if len == 0 {
                    "Keine Filme in dieser Rubrik".into()
                } else {
                    format!("{}–{} von {}", first + 1, end.min(len), len).into()
                },
                cards: ModelRc::new(VecModel::from(cards)),
            });
        }
        self.artwork.request(self.store.clone(), requests);
        window.set_home_rows(ModelRc::new(VecModel::from(rows)));
        window.set_home_top(top as i32);
        window.set_home_count(self.items.len() as i32);
    }
    pub fn draw(&mut self, window: &MenuWindow) {
        if !self.dirty {
            return;
        }
        window.set_jellyfin_visible(self.visible);
        window.set_nav_selected(self.nav_focus.map_or(-1, |i| i as i32));
        window.set_nav_active(self.nav_active as i32);
        window.set_editor_page(self.editor.is_some());
        window.set_editor_value(
            self.editor
                .as_ref()
                .map(|e| format!("{}│", e.value))
                .unwrap_or_default()
                .into(),
        );
        window.set_editor_keys(ModelRc::new(VecModel::from(
            self.editor
                .as_ref()
                .map(|e| {
                    e.keys()
                        .into_iter()
                        .map(SharedString::from)
                        .collect::<Vec<_>>()
                })
                .unwrap_or_default(),
        )));
        window.set_home_page(self.page == Page::Home);
        window.set_shelf_page(self.page == Page::Shelf);
        self.draw_home(window);
        self.draw_series(window);
        window.set_media_page(self.page == Page::Items);
        window.set_hero_title(
            self.items
                .get(self.media_focus)
                .filter(|_| self.page == Page::Items)
                .map(Item::label)
                .unwrap_or_else(|| self.title.clone())
                .into(),
        );
        window.set_hero_metadata(
            self.items
                .get(self.media_focus)
                .filter(|_| self.page == Page::Items)
                .map(Item::metadata)
                .unwrap_or_default()
                .into(),
        );
        window.set_hero_actions(ModelRc::new(VecModel::from(
            self.hero_labels()
                .into_iter()
                .map(SharedString::from)
                .collect::<Vec<_>>(),
        )));
        window.set_hero_selected(self.hero_focus.map_or(-1, |v| v as i32));
        window.set_help_page(self.page == Page::Help);
        window.set_system_info_page(self.page == Page::SystemInfo);
        window.set_settings_root(self.page == Page::SettingsRoot);
        window.set_settings_preview(self.settings_preview().into());
        window.set_settings_page(matches!(
            self.page,
            Page::SettingsRoot | Page::Settings | Page::HomeSettings
        ));
        if self.page == Page::Items {
            let (columns, rows) = self.display().grid();
            let focus = self.media_focus.min(self.items.len().saturating_sub(1));
            self.media_first = self.media_first / columns * columns;
            if focus < self.media_first {
                self.media_first = focus / columns * columns;
            } else if focus >= self.media_first + columns * rows {
                self.media_first = (focus / columns + 1 - rows) * columns;
            }
            let first = self.media_first;
            let end = (first + columns * rows).min(self.items.len());
            let width = ((1824 - 16 * (columns.saturating_sub(1))) / columns.max(1)) as u32;
            let landscape = self.display().view == View::Cards;
            // Visible images come first; only the next row of this server page is prefetched.
            let requests = self.artwork_requests(first, end, width);
            self.artwork.request(self.store.clone(), requests);
            let cards: Vec<MediaCard> = self.items[first..end]
                .iter()
                .enumerate()
                .map(|(index, item)| {
                    let image = item
                        .artwork(landscape, width)
                        .map(|request| self.artwork.image(&request.key()))
                        .unwrap_or_default();
                    let seconds = item.run_time_ticks.unwrap_or(0) / 10_000_000;
                    let metadata = [
                        item.production_year.map(|v| v.to_string()),
                        (seconds > 0).then(|| crate::player_controls::time_label(seconds)),
                    ]
                    .into_iter()
                    .flatten()
                    .collect::<Vec<_>>()
                    .join(" · ");
                    MediaCard {
                        is_more: false,
                        index: (first + index) as i32,
                        title: item.label().into(),
                        metadata: metadata.into(),
                        has_image: image.size().width > 0,
                        image,
                        progress: if seconds > 0 {
                            (item.user_data.playback_position_ticks as f64
                                / 10_000_000.0
                                / seconds as f64)
                                .clamp(0.0, 1.0) as f32
                        } else {
                            0.0
                        },
                    }
                })
                .collect();
            window.set_media_cards(ModelRc::new(VecModel::from(cards)));
            window.set_media_count(self.items.len() as i32);
            let actions: Vec<SharedString> = self
                .labels
                .iter()
                .skip(self.items.len())
                .map(|v| v.as_str().into())
                .chain(
                    self.footer_shutdown()
                        .then(|| "JellyBox ausschalten".into()),
                )
                .collect();
            window.set_media_actions(ModelRc::new(VecModel::from(actions)));
            window.set_media_view(self.display().view.index());
            window.set_media_columns(columns as i32);
            window.set_media_rows(rows as i32);
            window.set_media_first_row((self.media_first / columns) as i32);
            window.set_media_total_rows(self.items.len().div_ceil(columns) as i32);
            let summary = self
                .items
                .get(focus)
                .map(Item::label)
                .unwrap_or_else(|| "Keine Videoinhalte in diesem Ordner.".into());
            window.set_media_summary(summary.into());
            let (start, total) = (self.folders.last().map_or(0, |folder| folder.2), self.total);
            window.set_media_position(
                format!(
                    "{}–{} von {} · Seite {} / {}",
                    if self.items.is_empty() { 0 } else { start + 1 },
                    start + self.items.len(),
                    total,
                    start / self.display().page_size + 1,
                    total.div_ceil(self.display().page_size).max(1)
                )
                .into(),
            );
        } else {
            window.set_media_cards(ModelRc::new(VecModel::<MediaCard>::default()));
        }
        window.set_jellyfin_heading(self.title.clone().into());
        window.set_jellyfin_path(self.navigation_path().into());
        window.set_jellyfin_list_page(matches!(self.page, Page::Libraries | Page::Items));
        window.set_jellyfin_system_start(self.system_start() as i32);
        window.set_jellyfin_position(self.selection_position().into());
        let (duration, position, progress) = self.detail_metadata();
        window.set_jellyfin_detail(self.page == Page::Detail);
        let detail = self.detail.as_ref().filter(|_| self.page == Page::Detail);
        let poster = detail.and_then(|item| item.artwork(false, 384));
        if self.page == Page::Detail {
            self.artwork
                .request(self.store.clone(), poster.clone().into_iter().collect());
        }
        window.set_detail_poster(
            poster
                .as_ref()
                .map(|request| self.artwork.image(&request.key()))
                .unwrap_or_default(),
        );
        window.set_detail_info(detail.map(Item::metadata).unwrap_or_default().into());
        let pages = description_pages(
            detail
                .and_then(|item| item.overview.as_deref())
                .unwrap_or_default(),
        );
        window.set_detail_description(
            pages
                .get(self.description_page.min(pages.len() - 1))
                .cloned()
                .unwrap_or_default()
                .into(),
        );
        window.set_detail_duration(duration.into());
        window.set_detail_position(position.into());
        window.set_detail_progress_known(progress.is_some());
        window.set_detail_progress(progress.unwrap_or(0.0));
        window.set_jellyfin_primary_index(if self.page == Page::Detail { 0 } else { -1 });
        window.set_jellyfin_help(self.help().into());
        window.set_jellyfin_error(self.error);
        window.set_jellyfin_body(self.body.clone().into());
        window.set_jellyfin_code(self.code.clone().into());
        let labels: Vec<SharedString> = if matches!(
            self.page,
            Page::Items | Page::Home | Page::Shelf | Page::Series
        ) {
            vec![]
        } else {
            self.labels
                .iter()
                .map(|s| s.as_str().into())
                .chain(
                    self.footer_shutdown()
                        .then(|| "JellyBox ausschalten".into()),
                )
                .collect()
        };
        window.set_jellyfin_actions(ModelRc::new(VecModel::from(labels)));
        window.set_jellyfin_selected(if let Some(editor) = &self.editor {
            editor.selected as i32
        } else if self.nav_focus.is_some() || self.hero_focus.is_some() {
            -1
        } else {
            self.selected as i32
        });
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
    #[test]
    fn settings_return_after_sign_out_uses_management_instead_of_stale_media() {
        use super::*;
        let mut c = Connector::layout_fixture("cards");
        c.open_settings();
        c.connection_text = None;
        c.folders.clear();
        c.items.clear();
        c.action(Action::Back);
        assert_eq!(c.page, Page::Management);
        assert!(!c.settings_active);
        assert!(!c.take_shutdown_request());
    }
    #[test]
    fn series_keeps_season_focus_across_episodes_and_leaving_restores_catalog() {
        let mut c = Connector::layout_fixture("series");
        c.selected = 7;
        c.series_action(Action::Select);
        assert_eq!(c.folders.len(), 3);
        assert!(matches!(c.pending, Some(Task::Browse(_, 0, 25))));
        c.cancel_requests();
        c.event(Event::Items(Items {
            items: Vec::new(),
            total_record_count: 0,
        }));
        assert_eq!(c.page, Page::Items);
        c.back();
        assert_eq!((c.page, c.selected, c.items.len()), (Page::Series, 7, 18));
        c.series_action(Action::Back);
        assert_eq!(c.page, Page::Items);
        assert_eq!(c.folders.len(), 1);
        assert!(c.series.is_none());
        assert!(!c.shutdown_requested);
    }
    #[test]
    fn series_description_empty_state_and_late_results_have_safe_routes() {
        let mut c = Connector::layout_fixture("series");
        c.series_action(Action::Right);
        assert_eq!(c.selected, 18);
        c.series_action(Action::Select);
        assert_eq!(c.series.as_ref().unwrap().description, 1);
        c.series_action(Action::Left);
        assert_eq!(c.selected, 0);
        let item = c.series.as_ref().unwrap().item.clone();
        c.series_action(Action::Back);
        c.event(Event::Series(
            "abc".into(),
            0,
            Box::new(item),
            Items {
                items: Vec::new(),
                total_record_count: 0,
            },
        ));
        assert_eq!(c.page, Page::Items);
        assert!(c.series.is_none());
        let mut empty = Connector::layout_fixture("series-empty");
        assert_eq!(empty.labels.len(), 1);
        empty.series_action(Action::Select);
        assert_eq!(empty.page, Page::Items);
    }
    #[test]
    fn series_pages_and_error_back_preserve_catalog_context() {
        let mut c = Connector::layout_fixture("series");
        c.series.as_mut().unwrap().total = 70;
        c.show_series();
        c.selected = c.items.len() + 1;
        c.series_action(Action::Select);
        assert!(matches!(c.pending, Some(Task::Series(_, 25))));
        c.cancel_requests();
        c.event(Event::Failed(Error::Network));
        c.action(Action::Back);
        assert_eq!(c.page, Page::Items);
        assert_eq!(c.folders.len(), 1);
        assert!(c.series.is_none());
    }
    #[test]
    fn detail_return_refreshes_changed_page_size_and_home_counts() {
        use super::*;
        let mut c = Connector::layout_fixture("cards-last");
        c.detail = c.items.get(199).cloned();
        c.folders[0].3 = 199;
        c.show_detail(None);
        c.open_settings();
        c.preferences.page_size = 50;
        c.settings_page_changed = true;
        c.action(Action::Back);
        assert_eq!(c.page, Page::Detail);
        c.action(Action::Back);
        assert_eq!(c.page, Page::Busy);
        assert_eq!((c.folders[0].2, c.folders[0].3), (150, 49));
        assert!(!c.settings_page_changed);
        let mut h = Connector::layout_fixture("home");
        h.detail = h.items.first().cloned();
        h.show_detail(None);
        h.open_settings();
        h.home_stale = true;
        h.action(Action::Back);
        assert_eq!(h.page, Page::Detail);
        h.action(Action::Back);
        assert_eq!(h.page, Page::Busy);
        assert_eq!(h.title, "Startseite laden");
    }
    #[test]
    fn saved_home_counts_return_to_category_then_refresh_home() {
        use super::*;
        let dir =
            std::env::temp_dir().join(format!("jellybox-home-settings-{}", std::process::id()));
        let path = dir.join("ui-settings.json");
        let mut c = Connector::layout_fixture("home-settings");
        c.preference_path = path.clone();
        c.draft.view = View::List;
        c.action(Action::Right);
        c.selected = 4;
        c.action(Action::Select);
        assert_eq!((c.page, c.selected), (Page::SettingsRoot, 1));
        assert_eq!(preferences::load(&path).unwrap().home_counts, [9, 8, 8, 8]);
        assert_eq!(c.preferences.view, View::Cards);
        c.action(Action::Back);
        assert_eq!(c.page, Page::Busy);
        assert_eq!(c.title, "Startseite laden");
        drop(c);
        std::fs::remove_file(path).unwrap();
        std::fs::remove_dir(dir).unwrap();
    }
    #[test]
    fn failed_submenu_save_preserves_preferences_and_allows_discard() {
        use super::*;
        let mut c = Connector::layout_fixture("home-settings");
        c.preference_path = PathBuf::from("/proc/jellybox-impossible/ui.json");
        c.action(Action::Right);
        c.selected = 4;
        c.action(Action::Select);
        assert_eq!(c.page, Page::HomeSettings);
        assert!(c.error);
        assert_eq!(c.preferences.home_counts, [8; 4]);
        assert_eq!(c.draft.home_counts, [9, 8, 8, 8]);
        c.action(Action::Back);
        assert_eq!((c.page, c.selected), (Page::SettingsRoot, 1));
        assert_eq!(c.draft.home_counts, [8; 4]);
    }
    #[test]
    fn category_indicators_and_detail_return_keep_one_navigation_level() {
        use super::*;
        let mut c = Connector::layout_fixture("detail");
        c.open_settings();
        assert!(c.labels[..6].iter().all(|l| l.ends_with('›')));
        assert!(!c.labels[6].ends_with('›'));
        c.selected = 1;
        c.action(Action::Select);
        assert_eq!(c.page, Page::HomeSettings);
        c.action(Action::Back);
        assert_eq!((c.page, c.selected), (Page::SettingsRoot, 1));
        c.action(Action::Back);
        assert_eq!(c.page, Page::Detail);
        assert!(!c.take_shutdown_request());
    }

    #[test]
    fn home_rows_restore_focus_without_removed_actions_and_empty_home_keeps_header() {
        use super::*;
        let mut c = Connector::layout_fixture("home");
        assert_eq!(c.home.as_ref().unwrap().lengths, [8, 6, 4, 2]);
        c.action(Action::Right);
        c.action(Action::Down);
        c.action(Action::Down);
        assert_eq!(c.selected, 15);
        c.detail = c.items.get(c.selected).cloned();
        c.show_detail(None);
        c.action(Action::Back);
        assert_eq!(c.page, Page::Home);
        assert_eq!(c.selected, 15);
        c.action(Action::Down);
        assert_eq!(c.selected, 19);
        c.action(Action::Down);
        assert_eq!(c.selected, 19);
        assert_eq!(c.labels.len(), c.items.len() + home::ROWS);
        c.action(Action::Back);
        for _ in 0..5 {
            c.action(Action::Right);
        }
        c.action(Action::Select);
        assert_eq!(c.page, Page::SettingsRoot);
        c.action(Action::Back);
        assert_eq!(c.page, Page::Home);
        let mut empty = Connector::layout_fixture("home-empty");
        assert!(empty.labels.is_empty());
        empty.action(Action::Down);
        empty.action(Action::Back);
        assert_eq!(empty.nav_focus, Some(0));
        for _ in 0..5 {
            empty.action(Action::Right);
        }
        empty.action(Action::Select);
        assert_eq!(empty.page, Page::SettingsRoot);
        assert!(!empty.take_shutdown_request());
    }
    #[test]
    fn shelf_details_and_back_restore_terminal_home_card() {
        use super::*;
        let mut c = Connector::layout_fixture("home-all");
        assert_eq!((c.page, c.items.len(), c.total), (Page::Shelf, 23, 23));
        c.action(Action::Right);
        c.action(Action::Right);
        assert_eq!(c.selected, 2);
        c.detail = c.items.get(c.selected).cloned();
        c.show_detail(None);
        c.action(Action::Back);
        assert_eq!((c.page, c.selected), (Page::Shelf, 2));
        c.action(Action::Back);
        assert_eq!(c.page, Page::Home);
        assert!(c.home.as_ref().unwrap().is_more(c.selected));
        assert_eq!(c.home.as_ref().unwrap().selected_row(c.selected), Some(0));
        assert!(!c.take_shutdown_request());
    }
    #[test]
    fn leaving_pending_shelf_discards_late_response_without_media_id_action() {
        use super::*;
        let mut c = Connector::layout_fixture("home-more");
        let ids = c.items.iter().map(|i| i.id.clone()).collect::<Vec<_>>();
        c.action(Action::Select);
        assert_eq!(c.title, "Rubrik laden");
        c.action(Action::Back);
        assert_eq!(c.page, Page::Home);
        c.event(Event::Shelf(
            0,
            0,
            Items {
                items: Vec::new(),
                total_record_count: 0,
            },
        ));
        assert_eq!(c.page, Page::Home);
        assert_eq!(
            c.items.iter().map(|i| i.id.clone()).collect::<Vec<_>>(),
            ids
        );
        assert!(c.home.as_ref().unwrap().is_more(c.selected));
        assert!(!c.take_shutdown_request());
    }
    #[test]
    fn random_shelf_pages_keep_one_snapshot_without_new_request() {
        use super::*;
        let mut c = Connector::layout_fixture("home-all");
        let template = c.items[0].clone();
        let movies = (0..60)
            .map(|i| {
                let mut item = template.clone();
                item.id = format!("cc{i:06x}");
                item
            })
            .collect::<Vec<_>>();
        let ids = movies.iter().map(|i| i.id.clone()).collect::<Vec<_>>();
        c.total = 60;
        c.items = movies[..25].to_vec();
        let shelf = c.shelf.as_mut().unwrap();
        shelf.row = 3;
        shelf.random = movies;
        c.show_shelf();
        c.selected = c.items.len();
        c.action(Action::Select);
        assert_eq!(c.shelf.as_ref().unwrap().loaded_start, 25);
        assert_eq!(c.items[0].id, ids[25]);
        assert!(c.job.is_none());
        c.selected = c.items.len() + 1;
        c.action(Action::Select);
        assert_eq!(c.shelf.as_ref().unwrap().loaded_start, 0);
        assert_eq!(c.items[0].id, ids[0]);
        assert_eq!(
            c.shelf
                .as_ref()
                .unwrap()
                .random
                .iter()
                .map(|i| i.id.clone())
                .collect::<Vec<_>>(),
            ids
        );
        assert!(c.job.is_none());
    }
    #[test]
    fn random_row_count_is_independent_and_back_preserves_its_focus() {
        let mut c = Connector::layout_fixture("home-random");
        assert_eq!(c.home.as_ref().unwrap().row, 3);
        let selected = c.selected;
        c.detail = c.items.get(selected).cloned();
        c.show_detail(None);
        c.action(Action::Back);
        assert_eq!(c.selected, selected);
        c.open_settings();
        c.show_home_settings();
        c.selected = 3;
        c.action(Action::Right);
        assert_eq!(c.draft.home_counts, [8, 8, 8, 9]);
        c.action(Action::Back);
        assert_eq!(c.draft.home_counts, [8; 4]);
        assert!(!c.take_shutdown_request());
    }
    #[test]
    fn home_count_draft_is_discarded_on_back() {
        use super::*;
        let mut c = Connector::layout_fixture("home-settings");
        c.action(Action::Right);
        assert_eq!(c.draft.home_counts, [9, 8, 8, 8]);
        c.action(Action::Back);
        assert_eq!(c.draft.home_counts, c.preferences.home_counts);
        assert_eq!(c.preferences.home_counts, [8; 4]);
        c.action(Action::Back);
        assert_eq!(c.page, Page::Home);
    }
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
        assert_eq!(connector.page, Page::Busy);
        assert_eq!(connector.title, "Startseite laden");
        connector.cancel_requests();
        if let Some(job) = connector.job.take() {
            job.handle.join().unwrap();
        }
        connector.show_libraries();
        connector
    }
    #[test]
    fn successful_connection_loads_home_and_keeps_libraries_and_account_controls_reachable() {
        let mut connector = connected(vec![Library {
            id: "aa".into(),
            name: "Filme".into(),
        }]);
        assert_eq!(connector.page, Page::Libraries);
        assert_eq!(connector.selected, 0);
        assert_eq!(connector.labels[0], "Filme");
        connector.action(Action::Back);
        assert_eq!(connector.nav_focus, Some(0));
        connector.navigate(5);
        connector.selected = 2;
        connector.action(Action::Select);
        assert_eq!(connector.page, Page::Management);
        assert!(connector.labels.iter().any(|label| label == "Abmelden"));
        assert!(connector.job.is_none());
        connector.selected = 6;
        connector.action(Action::Select);
        assert_eq!(connector.page, Page::SettingsRoot);
        connector.action(Action::Back);
        assert_eq!(connector.page, Page::Libraries);
    }
    #[test]
    fn an_empty_library_list_still_has_connection_controls_and_shutdown() {
        let mut connector = connected(vec![]);
        assert_eq!(connector.page, Page::Libraries);
        assert_eq!(
            connector.labels,
            vec!["Einstellungen", "Verbindung und Konto"]
        );
        connector.action(Action::Down);
        connector.action(Action::Down);
        connector.action(Action::Select);
        assert!(connector.take_shutdown_request());
        connector.action(Action::Up);
        connector.action(Action::Select);
        assert_eq!(connector.page, Page::Management);
        assert!(connector.job.is_none());
    }
    #[test]
    fn navigation_path_tracks_parent_folders_and_account_page() {
        let mut connector = connected(vec![]);
        assert_eq!(connector.navigation_path(), "Startseite › Bibliotheken");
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
        connector.preferences.view = View::List;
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
        connector.event(Event::Detail(Box::new(item)));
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
    fn descriptions_are_paged_without_losing_unicode_and_return_keeps_selection() {
        let text = "Äöü Ω ".repeat(300);
        let pages = description_pages(&text);
        assert!(pages.len() > 1);
        assert!(pages.iter().all(|page| page.chars().count() <= 320));
        assert_eq!(pages.join(" "), text.trim());
        assert_eq!(description_pages(""), ["Keine Beschreibung vorhanden."]);
        let mut connector = Connector::layout_fixture("cards");
        connector.folders.last_mut().unwrap().3 = 3;
        connector.detail = connector.items.get(3).cloned();
        connector.detail.as_mut().unwrap().overview = Some(text);
        connector.show_detail(None);
        connector.selected = connector
            .labels
            .iter()
            .position(|v| v.starts_with("Beschreibung weiter"))
            .unwrap();
        connector.action(Action::Select);
        assert_eq!(connector.description_page, 1);
        assert!(connector.job.is_none());
        connector.playback_done(42, None);
        assert_eq!(
            connector.items[3].user_data.playback_position_ticks,
            42 * 10_000_000
        );
        connector.action(Action::Back);
        assert_eq!(connector.page, Page::Items);
        assert_eq!(connector.selected, 3);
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
    #[test]
    fn grid_navigation_keeps_partial_rows_actions_and_return_focus_reachable() {
        let mut connector = Connector::layout_fixture("cards");
        connector.items.truncate(7);
        connector.show_items();
        connector.selected = 3;
        connector.action(Action::Down);
        assert_eq!(connector.selected, 6);
        connector.action(Action::Right);
        assert_eq!(connector.selected, 6);
        connector.action(Action::Down);
        assert_eq!(connector.selected, 7);
        connector.action(Action::Right);
        assert_eq!(connector.selected, 8);
        connector.action(Action::Up);
        assert_eq!(connector.selected, 6);
        connector.action(Action::Up);
        assert_eq!(connector.selected, 2);
        connector.action(Action::Up);
        assert!(connector.hero_focus.is_some());
        connector.action(Action::Up);
        assert_eq!(connector.nav_focus, Some(0));
        for _ in 0..5 {
            connector.action(Action::Right);
        }
        connector.action(Action::Select);
        assert_eq!(connector.page, Page::SettingsRoot);
        connector.action(Action::Back);
        assert_eq!(connector.page, Page::Items);
        assert_eq!(connector.selected, 2);
    }
    #[test]
    fn short_grid_returns_from_actions_to_media_before_header() {
        let mut connector = Connector::layout_fixture("cards");
        connector.items.truncate(1);
        connector.show_items();
        connector.selected = 1;
        connector.action(Action::Up);
        assert_eq!(connector.selected, 0);
        assert!(connector.nav_focus.is_none());
        connector.action(Action::Up);
        assert!(connector.hero_focus.is_some());
        connector.action(Action::Up);
        assert!(connector.nav_focus.is_some());
        connector.action(Action::Down);
        assert!(connector.hero_focus.is_some());
        connector.action(Action::Down);
        assert!(connector.nav_focus.is_none());
        assert_eq!(connector.selected, 0);
    }
    #[test]
    fn hero_actions_distinguish_restart_resume_and_details_without_losing_media() {
        let mut connector = Connector::layout_fixture("cards");
        assert_eq!(
            connector.hero_labels(),
            ["Abspielen", "Fortsetzen", "Details"]
        );
        connector.action(Action::Up);
        assert_eq!(connector.hero_focus, Some(1));
        connector.action(Action::Right);
        assert_eq!(connector.hero_focus, Some(2));
        connector.action(Action::Back);
        assert_eq!(connector.selected, 3);
        assert!(connector.hero_focus.is_none());
        connector.items[3].user_data.playback_position_ticks = 0;
        assert_eq!(connector.hero_labels(), ["Abspielen", "Details"]);
        connector.action(Action::Up);
        assert_eq!(connector.hero_focus, Some(0));
        connector.items[3].is_folder = true;
        assert!(connector.hero_labels().is_empty());
    }
    #[test]
    fn artwork_prefetches_one_row_after_visible_images_and_stops_at_page_end() {
        let mut connector = Connector::layout_fixture("cards");
        let (columns, rows) = connector.preferences.grid();
        let visible = columns * rows;
        let requests = connector.artwork_requests(0, visible, 400);
        assert_eq!(requests.len(), visible + columns);
        assert_eq!(requests[0].item, connector.items[0].id);
        assert_eq!(requests[visible].item, connector.items[visible].id);
        let first = connector.items.len() - columns;
        assert_eq!(
            connector
                .artwork_requests(first, connector.items.len(), 400)
                .len(),
            columns
        );
        connector.preferences.view = View::List;
        assert!(connector.artwork_requests(0, 6, 400).is_empty());
        connector.items.clear();
        connector.preferences.view = View::Cards;
        assert!(connector.artwork_requests(0, 0, 400).is_empty());
    }
    #[test]
    fn help_retains_draft_and_root_back_does_not_save_preferences() {
        let mut c = Connector::layout_fixture("libraries");
        let original = c.preferences;
        c.open_settings();
        c.action(Action::Select);
        c.selected = 1;
        c.action(Action::Left);
        assert_ne!(c.draft.scoped(0).view, original.view);
        c.navigate(5);
        c.selected = 5;
        c.action(Action::Select);
        assert_eq!(c.page, Page::Help);
        c.action(Action::Back);
        assert_eq!((c.page, c.selected), (Page::SettingsRoot, 5));
        assert_ne!(c.draft.scoped(0).view, original.view);
        c.action(Action::Back);
        assert_eq!(c.page, Page::Libraries);
        assert_eq!(c.preferences, original);
        assert!(c.job.is_none());
    }
    #[test]
    fn system_information_returns_to_its_category_without_saving_or_losing_draft() {
        let mut c = Connector::layout_fixture("settings");
        let original = c.preferences;
        c.action(Action::Left);
        let draft = c.draft;
        c.navigate(5);
        c.selected = 4;
        c.action(Action::Select);
        assert_eq!(c.page, Page::SystemInfo);
        c.action(Action::Select);
        assert!(!c.take_shutdown_request());
        c.action(Action::Back);
        assert_eq!((c.page, c.selected), (Page::SettingsRoot, 4));
        assert_eq!(c.draft, draft);
        assert_eq!(c.preferences, original);
        assert!(c.job.is_none());
    }
    #[test]
    fn cec_connection_submenu_is_separate_from_save_and_shutdown() {
        let mut c = Connector::layout_fixture("libraries");
        let original = c.preferences;
        c.open_settings();
        c.selected = 3;
        c.action(Action::Select);
        assert_eq!(c.page, Page::Remote);
        assert!(!c.take_cec_request());
        c.action(Action::Select);
        assert!(c.take_cec_request());
        assert!(!c.take_cec_request());
        assert!(!c.take_shutdown_request());
        assert_eq!(c.preferences, original);
        c.action(Action::Back);
        assert_eq!((c.page, c.selected), (Page::SettingsRoot, 3));
        c.selected = 2;
        c.action(Action::Select);
        assert_eq!(c.page, Page::Management);
        c.action(Action::Back);
        assert_eq!((c.page, c.selected), (Page::SettingsRoot, 2));
        c.selected = c.labels.len();
        c.action(Action::Select);
        assert!(!c.take_shutdown_request());
        c.navigate(6);
        assert!(c.take_shutdown_request());
    }
    #[test]
    fn scoped_drafts_save_all_three_together_and_follow_subfolders() {
        let dir = std::env::temp_dir().join(format!("jellybox-scopes-{}", std::process::id()));
        let path = dir.join("ui.json");
        let mut c = Connector::layout_fixture("settings");
        c.preference_path = path.clone();
        c.selected = 1;
        c.action(Action::Left);
        let film = c.draft.scoped(0);
        c.selected = 0;
        c.action(Action::Right);
        c.selected = 2;
        c.action(Action::Right);
        let collection = c.draft.scoped(1);
        c.selected = 0;
        c.action(Action::Right);
        c.selected = 3;
        c.action(Action::Right);
        let series = c.draft.scoped(2);
        c.selected = 0;
        c.action(Action::Left);
        c.action(Action::Left);
        assert_eq!(c.draft.scoped(0), film);
        c.selected = 4;
        c.action(Action::Select);
        assert_eq!(c.page, Page::SettingsRoot);
        assert_eq!(
            preferences::load(&path).unwrap().scopes,
            Some([film, collection, series])
        );
        for (root, expected) in [
            ("@Movie", film),
            ("@BoxSet", collection),
            ("@Series", series),
        ] {
            c.folders = vec![
                (root.into(), "Bereich".into(), 0, 0),
                ("abc".into(), "Unterordner".into(), 0, 0),
            ];
            assert_eq!(c.display(), expected);
        }
        c.open_settings();
        c.show_settings();
        let original = c.preferences;
        c.selected = 1;
        c.action(Action::Left);
        c.selected = 6;
        c.action(Action::Select);
        assert_eq!(c.preferences, original);
        assert_eq!(preferences::load(&path).unwrap(), original);
        std::fs::remove_file(path).unwrap();
        std::fs::remove_dir(dir).unwrap();
    }
    #[test]
    fn failed_scope_save_retains_all_drafts_and_last_good_preferences() {
        let mut c = Connector::layout_fixture("settings");
        c.preference_path = PathBuf::from("/proc/jellybox-impossible/ui.json");
        let original = c.preferences;
        c.selected = 1;
        c.action(Action::Left);
        c.selected = 0;
        c.action(Action::Right);
        c.selected = 2;
        c.action(Action::Right);
        let draft = c.draft;
        c.selected = 4;
        c.action(Action::Select);
        assert_eq!(c.page, Page::Settings);
        assert!(c.error);
        assert_eq!(c.preferences, original);
        assert_eq!(c.draft, draft);
        c.action(Action::Back);
        assert_eq!(c.preferences, original);
        assert_eq!(c.draft, original);
    }
    #[test]
    fn settings_and_server_pages_have_no_hidden_shutdown_action() {
        let management = Connector::layout_fixture("management");
        assert_eq!(management.selection_position(), "Aktion 1 von 7");
        for mode in [
            "settings-root",
            "settings",
            "home-settings",
            "settings-cec",
            "help",
            "system-info",
            "management",
            "waiting",
        ] {
            let mut c = Connector::layout_fixture(mode);
            assert!(!c.footer_shutdown(), "{mode}");
            for _ in 0..30 {
                c.action(Action::Down);
            }
            assert!(c.selected < c.labels.len(), "{mode}");
            c.selected = c.labels.len();
            c.action(Action::Select);
            assert!(!c.take_shutdown_request(), "{mode}");
            c.navigate(6);
            assert!(c.take_shutdown_request(), "{mode}");
        }
        let c = Connector::layout_fixture("cards");
        assert!(c.footer_shutdown());
    }
    #[test]
    fn saved_page_size_aligns_current_page_and_survives_recreating_controller() {
        let dir = std::env::temp_dir().join(format!("jellybox-controller-{}", std::process::id()));
        let path = dir.join("ui-settings.json");
        let mut connector = Connector::layout_fixture("cards-last");
        connector.preference_path = path.clone();
        connector.folders[0].2 = 200;
        connector.open_settings();
        connector.action(Action::Select);
        connector.draft.scopes.as_mut().unwrap()[0].page_size = 50;
        connector.selected = 4;
        connector.action(Action::Select);
        assert_eq!(connector.page, Page::SettingsRoot);
        connector.action(Action::Back);
        assert_eq!((connector.folders[0].2, connector.folders[0].3), (350, 49));
        assert_eq!(connector.page, Page::Busy);
        drop(connector);
        let restored = Connector::local(path.clone());
        assert_eq!(restored.preferences.scoped(0).page_size, 50);
        std::fs::remove_file(path).unwrap();
        std::fs::remove_dir(dir).unwrap();
    }
    #[test]
    fn delayed_server_start_retries_and_can_be_cancelled() {
        use std::{
            io::{Read, Write},
            net::TcpListener,
        };
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let endpoint = listener.local_addr().unwrap();
        let dir = std::env::temp_dir().join(format!("jellybox-retry-{}", std::process::id()));
        let worker = thread::spawn(move || {
            listener.set_nonblocking(true).unwrap();
            let deadline = Instant::now() + Duration::from_secs(8);
            let mut replies = 0;
            while Instant::now() < deadline && replies < 3 {
                if let Ok((mut stream, _)) = listener.accept() {
                    stream
                        .set_read_timeout(Some(Duration::from_secs(2)))
                        .unwrap();
                    let mut request = [0; 4096];
                    let size = stream.read(&mut request).unwrap();
                    let text = String::from_utf8_lossy(&request[..size]);
                    let body = if text.contains("System/Info/Public") {
                        r#"{"Id":"server-a","ServerName":"Late server","Version":"10.11.8","ProductName":"Jellyfin Server"}"#
                    } else {
                        "true"
                    };
                    let status = if replies == 0 { 503 } else { 200 };
                    write!(stream,"HTTP/1.1 {status} Test\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",body.len()).unwrap();
                    replies += 1;
                } else {
                    thread::sleep(Duration::from_millis(10));
                }
            }
            assert_eq!(replies, 3);
        });
        let mut connector =
            Connector::new(Some(format!("http://{endpoint}")), dir.join("session.json"));
        let deadline = Instant::now() + Duration::from_secs(8);
        let mut waited = false;
        while Instant::now() < deadline && connector.page != Page::Ready {
            connector.poll();
            waited |= connector.body.contains("Neuer Versuch");
            thread::sleep(Duration::from_millis(20));
        }
        assert_eq!(connector.page, Page::Ready);
        assert!(waited);
        worker.join().unwrap();
        drop(connector);
        let mut cancelled =
            Connector::new(Some("http://127.0.0.1:1".into()), dir.join("cancel.json"));
        cancelled.management();
        let start = Instant::now();
        while cancelled.job.is_some() && start.elapsed() < Duration::from_secs(2) {
            cancelled.poll();
            thread::sleep(Duration::from_millis(10));
        }
        assert!(cancelled.job.is_none());
        assert_eq!(cancelled.page, Page::Management);
        drop(cancelled);
        std::fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn removing_server_requires_confirmation_and_blocks_default_reimport() {
        let dir = std::env::temp_dir().join(format!("jellybox-remove-{}", std::process::id()));
        let mut connector = Connector::idle(dir.join("session.json"));
        connector.url = "http://192.0.2.1:8096".into();
        connector.management();
        connector.selected = 5;
        connector.action(Action::Select);
        assert_eq!(connector.page, Page::Remove);
        assert_eq!(connector.selected, 0);
        connector.action(Action::Select);
        assert_eq!(connector.url, "http://192.0.2.1:8096");
        connector.selected = 5;
        connector.action(Action::Select);
        connector.action(Action::Right);
        connector.action(Action::Select);
        assert!(connector.url.is_empty());
        drop(connector);
        let restored = Connector::new(
            Some("http://192.0.2.1:8096".into()),
            dir.join("session.json"),
        );
        assert!(restored.url.is_empty());
        assert!(restored.job.is_none());
        assert_eq!(restored.page, Page::Management);
        drop(restored);
        std::fs::remove_dir_all(dir).unwrap();
    }
}
