//! Jellyfin connection adapter. Requests never expose transport errors or secrets to logs.
mod media;
mod store;
pub use media::{Item, Items, Playback, Reporter};
pub fn media_page_size() -> usize {
    media::PAGE_SIZE
}
use reqwest::{
    blocking::{Client as HttpClient, RequestBuilder, Response},
    header::{HeaderValue, AUTHORIZATION},
    Method, Url,
};
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use std::{
    io::Read,
    net::UdpSocket,
    time::{Duration, Instant},
};
pub use store::Store;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    Address,
    Network,
    Unauthorized,
    NotFound,
    Expired,
    Redirect,
    Response,
    Storage,
    WrongServer,
    Disabled,
    Http(u16),
}
impl std::fmt::Display for Error {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(match self {
            Self::Address => "Ungültige Serveradresse. HTTP oder HTTPS ohne Zugangsdaten angeben.",
            Self::Network => {
                "Server nicht erreichbar oder TLS-Verbindung nicht möglich. Erneut versuchen."
            }
            Self::Unauthorized => "Sitzung nicht mehr gültig. Bitte neu anmelden.",
            Self::Expired => "Der Anmeldecode ist abgelaufen. Bitte einen neuen Code anfordern.",
            Self::NotFound => "Der Serverdienst wurde unter dieser Adresse nicht gefunden.",
            Self::Redirect => {
                "Der Server leitet um. Bitte seine vollständige Zieladresse verwenden."
            }
            Self::Storage => "Die Sitzung konnte nicht sicher gelesen oder gespeichert werden.",
            Self::WrongServer => {
                "Die gespeicherte Sitzung gehört zu einem anderen Server oder Benutzer."
            }
            Self::Disabled => "Quick Connect ist auf diesem Server deaktiviert.",
            Self::Response => "Der Server hat eine unerwartete Antwort geliefert.",
            Self::Http(_) => "Der Server konnte die Anfrage nicht ausführen.",
        })
    }
}
impl std::error::Error for Error {}

pub fn address(value: &str) -> Result<Url, Error> {
    let mut url = Url::parse(value.trim()).map_err(|_| Error::Address)?;
    if !matches!(url.scheme(), "http" | "https")
        || url.host_str().is_none()
        || !url.username().is_empty()
        || url.password().is_some()
        || url.query().is_some()
        || url.fragment().is_some()
    {
        return Err(Error::Address);
    }
    if !url.path().ends_with('/') {
        url.set_path(&format!("{}/", url.path()));
    }
    Ok(url)
}
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct ServerInfo {
    pub id: String,
    pub server_name: String,
    pub version: String,
    pub product_name: String,
}
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct User {
    pub id: String,
    pub name: String,
}
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct Library {
    pub id: String,
    pub name: String,
}
#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct Views {
    items: Vec<Library>,
}
#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct QuickRequest {
    secret: String,
    pub code: String,
    authenticated: bool,
}
#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct Authentication {
    user: User,
    access_token: String,
    server_id: Option<String>,
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Session {
    pub schema: u8,
    pub server: String,
    pub server_id: String,
    pub device_id: String,
    pub user_id: String,
    pub user_name: String,
    token: String,
}
impl Session {
    pub fn valid(&self) -> bool {
        self.schema == 1
            && address(&self.server).is_ok()
            && !self.server_id.is_empty()
            && !self.user_id.is_empty()
            && auth_value(&self.device_id).is_ok()
            && auth_value(&self.token).is_ok()
    }
}
pub struct Connection {
    pub info: ServerInfo,
    pub user: User,
    pub libraries: Vec<Library>,
    pub session: Session,
}
pub struct Client {
    http: HttpClient,
    base: Url,
    device_id: String,
}
fn auth_value(value: &str) -> Result<(), Error> {
    if value.is_empty()
        || value.len() > 4096
        || value
            .chars()
            .any(|c| c.is_control() || matches!(c, '"' | '\\'))
        || !value.is_ascii()
    {
        return Err(Error::Response);
    }
    Ok(())
}
impl Client {
    pub fn new(server: &str, device_id: &str) -> Result<Self, Error> {
        auth_value(device_id)?;
        let http = HttpClient::builder()
            .connect_timeout(Duration::from_secs(3))
            .timeout(Duration::from_secs(6))
            .redirect(reqwest::redirect::Policy::none())
            .no_proxy()
            .build()
            .map_err(|_| Error::Network)?;
        Ok(Self {
            http,
            base: address(server)?,
            device_id: device_id.into(),
        })
    }
    pub fn base(&self) -> &str {
        self.base.as_str()
    }
    fn request(
        &self,
        method: Method,
        path: &str,
        token: Option<&str>,
    ) -> Result<RequestBuilder, Error> {
        let mut auth=format!("MediaBrowser Client=\"JellyBox\", Device=\"Raspberry Pi\", DeviceId=\"{}\", Version=\"{}\"",self.device_id,crate::VERSION);
        if let Some(token) = token {
            auth_value(token)?;
            auth.push_str(&format!(", Token=\"{token}\""));
        }
        let mut header = HeaderValue::from_str(&auth).map_err(|_| Error::Response)?;
        header.set_sensitive(true);
        Ok(self
            .http
            .request(method, self.base.join(path).map_err(|_| Error::Address)?)
            .header(AUTHORIZATION, header)
            .header("Accept", "application/json"))
    }
    fn send(request: RequestBuilder) -> Result<Response, Error> {
        let response = request.send().map_err(|_| Error::Network)?;
        match response.status().as_u16() {
            200..=299 => Ok(response),
            300..=399 => Err(Error::Redirect),
            401 | 403 => Err(Error::Unauthorized),
            404 => Err(Error::NotFound),
            code => Err(Error::Http(code)),
        }
    }
    fn json<T: DeserializeOwned>(request: RequestBuilder) -> Result<T, Error> {
        let response = Self::send(request)?;
        let mut bytes = Vec::new();
        response
            .take(1_048_577)
            .read_to_end(&mut bytes)
            .map_err(|_| Error::Network)?;
        if bytes.len() > 1_048_576 {
            return Err(Error::Response);
        }
        serde_json::from_slice(&bytes).map_err(|_| Error::Response)
    }
    pub fn info(&self) -> Result<ServerInfo, Error> {
        let info: ServerInfo =
            Self::json(self.request(Method::GET, "System/Info/Public", None)?)?;
        if info.id.is_empty() || info.product_name != "Jellyfin Server" {
            return Err(Error::Response);
        }
        Ok(info)
    }
    pub fn quick_enabled(&self) -> Result<bool, Error> {
        Self::json(self.request(Method::GET, "QuickConnect/Enabled", None)?)
    }
    pub fn initiate(&self) -> Result<QuickRequest, Error> {
        if !self.quick_enabled()? {
            return Err(Error::Disabled);
        }
        let result = Self::json(
            self.request(Method::POST, "QuickConnect/Initiate", None)?
                .body(""),
        );
        let quick: QuickRequest = match result {
            Err(Error::Http(405)) => {
                Self::json(self.request(Method::GET, "QuickConnect/Initiate", None)?)?
            }
            other => other?,
        };
        if quick.code.len() != 6
            || !quick.code.bytes().all(|c| c.is_ascii_alphanumeric())
            || quick.secret.is_empty()
        {
            return Err(Error::Response);
        }
        Ok(quick)
    }
    pub fn authorized(&self, quick: &QuickRequest) -> Result<bool, Error> {
        let result: QuickRequest = Self::json(
            self.request(Method::GET, "QuickConnect/Connect", None)?
                .query(&[("secret", quick.secret.as_str())]),
        )
        .map_err(|error| {
            if error == Error::NotFound {
                Error::Expired
            } else {
                error
            }
        })?;
        Ok(result.authenticated)
    }
    fn libraries(&self, session: &Session) -> Result<Vec<Library>, Error> {
        // The user ID comes only from an authenticated response, never from a URI.
        if !session
            .user_id
            .bytes()
            .all(|b| b.is_ascii_hexdigit() || b == b'-')
        {
            return Err(Error::Response);
        }
        let path = format!("Users/{}/Views", session.user_id);
        let result: Result<Views, Error> =
            Self::json(self.request(Method::GET, &path, Some(&session.token))?);
        let views = match result {
            Err(Error::NotFound) => Self::json(
                self.request(Method::GET, "UserViews", Some(&session.token))?
                    .query(&[("userId", session.user_id.as_str())]),
            )?,
            other => other?,
        };
        Ok(views.items)
    }
    pub fn authenticate(
        &self,
        info: ServerInfo,
        quick: &QuickRequest,
    ) -> Result<Connection, Error> {
        let auth: Authentication = Self::json(
            self.request(Method::POST, "Users/AuthenticateWithQuickConnect", None)?
                .json(&serde_json::json!({"Secret":quick.secret})),
        )?;
        if auth.server_id.as_deref().is_some_and(|id| id != info.id) {
            return Err(Error::WrongServer);
        }
        let session = Session {
            schema: 1,
            server: self.base.to_string(),
            server_id: info.id.clone(),
            device_id: self.device_id.clone(),
            user_id: auth.user.id.clone(),
            user_name: auth.user.name.clone(),
            token: auth.access_token,
        };
        if !session.valid() {
            return Err(Error::Response);
        }
        let libraries = self.libraries(&session)?;
        Ok(Connection {
            info,
            user: auth.user,
            libraries,
            session,
        })
    }
    pub fn restore(&self, mut session: Session) -> Result<Connection, Error> {
        let info = self.info()?;
        if session.server_id != info.id || session.device_id != self.device_id || !session.valid() {
            return Err(Error::WrongServer);
        }
        let user: User =
            Self::json(self.request(Method::GET, "Users/Me", Some(&session.token))?)?;
        if user.id != session.user_id {
            return Err(Error::WrongServer);
        }
        session.server = self.base.to_string();
        session.user_name = user.name.clone();
        let libraries = self.libraries(&session)?;
        Ok(Connection {
            info,
            user,
            libraries,
            session,
        })
    }
    pub fn logout(&self, session: &Session) -> Result<(), Error> {
        Self::send(
            self.request(Method::POST, "Sessions/Logout", Some(&session.token))?
                .body(""),
        )?;
        Ok(())
    }
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct Discovered {
    pub address: String,
    pub id: String,
    pub name: String,
}
fn add_discovered(found: &mut Vec<Discovered>, bytes: &[u8]) {
    if let Ok(server) = serde_json::from_slice::<Discovered>(bytes) {
        if found.len() < 16
            && address(&server.address).is_ok()
            && !server.id.is_empty()
            && !found.iter().any(|s| s.id == server.id)
        {
            found.push(server);
        }
    }
}
pub fn discover() -> Result<Vec<Discovered>, Error> {
    let socket = UdpSocket::bind("0.0.0.0:0").map_err(|_| Error::Network)?;
    socket.set_broadcast(true).map_err(|_| Error::Network)?;
    socket
        .set_read_timeout(Some(Duration::from_millis(200)))
        .map_err(|_| Error::Network)?;
    socket
        .send_to(b"Who is JellyfinServer?", "255.255.255.255:7359")
        .map_err(|_| Error::Network)?;
    let deadline = Instant::now() + Duration::from_secs(3);
    let mut found: Vec<Discovered> = Vec::new();
    while Instant::now() < deadline && found.len() < 16 {
        let mut bytes = [0u8; 8192];
        if let Ok((size, _)) = socket.recv_from(&mut bytes) {
            add_discovered(&mut found, &bytes[..size]);
        }
    }
    found.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(found)
}

#[cfg(test)]
mod tests;
