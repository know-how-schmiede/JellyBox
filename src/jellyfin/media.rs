//! Bounded library queries, negotiated H.264/AAC streams and ordered playback reports.
use super::*;
use serde_json::{json, Value};
use std::sync::{Arc, Condvar, Mutex};
use std::thread::{self, JoinHandle};

pub const PAGE_SIZES: [usize; 4] = [25, 50, 100, 200];
const TICKS: u64 = 10_000_000;
fn empty_if_null<'de, D, T>(deserializer: D) -> Result<T, D::Error>
where
    D: serde::Deserializer<'de>,
    T: Deserialize<'de> + Default,
{
    Ok(Option::<T>::deserialize(deserializer)?.unwrap_or_default())
}
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct UserData {
    #[serde(default)]
    pub playback_position_ticks: u64,
}
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct Item {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub is_folder: bool,
    #[serde(default, rename = "Type")]
    pub kind: String,
    pub run_time_ticks: Option<u64>,
    #[serde(default)]
    pub user_data: UserData,
    pub series_name: Option<String>,
    pub index_number: Option<u32>,
    pub parent_index_number: Option<u32>,
    pub production_year: Option<u32>,
    #[serde(default, deserialize_with = "empty_if_null")]
    pub genres: Vec<String>,
    pub official_rating: Option<String>,
    pub overview: Option<String>,
    #[serde(default, deserialize_with = "empty_if_null")]
    pub image_tags: std::collections::HashMap<String, String>,
    #[serde(default, deserialize_with = "empty_if_null")]
    pub backdrop_image_tags: Vec<String>,
    #[serde(default, deserialize_with = "empty_if_null")]
    pub chapters: Vec<Chapter>,
}
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct Chapter {
    pub start_position_ticks: Option<i64>,
}
impl Item {
    pub fn metadata(&self) -> String {
        let seconds = self.run_time_ticks.unwrap_or(0) / TICKS;
        let mut parts = Vec::new();
        if let Some(year) = self.production_year {
            parts.push(year.to_string());
        }
        parts.extend(
            self.genres
                .iter()
                .filter(|v| !v.trim().is_empty())
                .take(3)
                .cloned(),
        );
        if let Some(rating) = self
            .official_rating
            .as_ref()
            .filter(|v| !v.trim().is_empty())
        {
            parts.push(rating.clone());
        }
        if seconds > 0 {
            let minutes = seconds.div_ceil(60);
            parts.push(if minutes >= 60 {
                format!("{} Std. {:02} Min.", minutes / 60, minutes % 60)
            } else {
                format!("{minutes} Min.")
            });
        }
        parts.join(" · ")
    }

    pub fn chapter_positions(&self) -> Vec<u64> {
        let duration = self.run_time_ticks.unwrap_or(0) / TICKS;
        let mut positions: Vec<_> = self
            .chapters
            .iter()
            .filter_map(|c| c.start_position_ticks)
            .filter_map(|ticks| u64::try_from(ticks).ok())
            .map(|ticks| ticks / TICKS)
            .filter(|&v| v < duration)
            .take(1000)
            .collect();
        positions.sort_unstable();
        positions.dedup();
        positions
    }
    pub fn artwork(&self, landscape: bool, width: u32) -> Option<Artwork> {
        let (kind, tag) = if landscape {
            self.image_tags
                .get("Thumb")
                .map(|tag| ("Thumb", tag))
                .or_else(|| {
                    self.backdrop_image_tags
                        .first()
                        .map(|tag| ("Backdrop", tag))
                })
                .or_else(|| self.image_tags.get("Primary").map(|tag| ("Primary", tag)))?
        } else {
            ("Primary", self.image_tags.get("Primary")?)
        };
        if tag.is_empty()
            || tag.len() > 128
            || !tag
                .bytes()
                .all(|v| v.is_ascii_alphanumeric() || matches!(v, b'-' | b'_'))
        {
            return None;
        }
        let width = width.clamp(80, if landscape { 512 } else { 384 });
        Some(Artwork {
            item: self.id.clone(),
            kind: kind.into(),
            tag: tag.clone(),
            width,
            height: if landscape {
                width * 9 / 16
            } else {
                width * 3 / 2
            },
        })
    }
    pub fn label(&self) -> String {
        if self.kind == "Episode" {
            format!(
                "{} · S{:02} E{:02} · {}",
                self.series_name.as_deref().unwrap_or("Serie"),
                self.parent_index_number.unwrap_or(0),
                self.index_number.unwrap_or(0),
                self.name
            )
        } else if self.is_folder {
            format!("{}  ›", self.name)
        } else {
            self.name.clone()
        }
    }
    pub fn playable(&self) -> bool {
        !self.is_folder && matches!(self.kind.as_str(), "Movie" | "Episode" | "Video")
    }
}
#[derive(Clone, PartialEq, Eq)]
pub struct Artwork {
    pub item: String,
    pub kind: String,
    pub tag: String,
    pub width: u32,
    pub height: u32,
}
impl Artwork {
    pub fn key(&self) -> String {
        format!(
            "{}:{}:{}:{}:{}",
            self.item, self.kind, self.tag, self.width, self.height
        )
    }
}
#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct Items {
    pub items: Vec<Item>,
    pub total_record_count: usize,
}
fn id(value: &str) -> Result<&str, Error> {
    if value.is_empty()
        || value.len() > 64
        || !value.bytes().all(|b| b.is_ascii_hexdigit() || b == b'-')
    {
        return Err(Error::Response);
    }
    Ok(value)
}
pub fn device_profile() -> Value {
    let conditions: Vec<_> = [("Width", "1920"), ("Height", "1080"), ("VideoFramerate", "30"), ("VideoBitDepth", "8"), ("VideoLevel", "41")].iter().map(|(property,value)| json!({"Condition":"LessThanEqual","Property":property,"Value":value,"IsRequired":true})).collect();
    json!({"Name":"JellyBox Pi4 H264", "MaxStreamingBitrate":12000000,"MaxStaticBitrate":12000000,
        "DirectPlayProfiles":[{"Container":"mp4","Type":"Video","VideoCodec":"h264","AudioCodec":"aac"}],
        "TranscodingProfiles":[{"Container":"ts","Type":"Video","VideoCodec":"h264","AudioCodec":"aac","Protocol":"http","Context":"Streaming","MaxAudioChannels":"2","CopyTimestamps":false}],
        "CodecProfiles":[{"Type":"Video","Codec":"h264","Conditions":conditions},
            {"Type":"VideoAudio","Codec":"aac","Conditions":[{"Condition":"LessThanEqual","Property":"AudioChannels","Value":"2","IsRequired":true}]}]})
}
// No Debug: URI and header are private, even when supplied by the server.
pub struct Playback {
    pub title: String,
    pub start_seconds: u64,
    pub duration_seconds: u64,
    pub chapters: Vec<u64>,
    pub paused: bool,
    pub transport_stream: bool,
    pub(crate) uri: String,
    pub(crate) authorization: String,
    pub(super) item_id: String,
    pub(super) source_id: String,
    pub(super) play_session_id: String,
    pub(super) method: &'static str,
}
fn stream_url(base: &Url, supplied: &str) -> Result<Url, Error> {
    let mut url = base.join(supplied).map_err(|_| Error::Response)?;
    if url.origin() != base.origin()
        || !url.path().starts_with(base.path())
        || !url.username().is_empty()
        || url.password().is_some()
        || url.fragment().is_some()
    {
        return Err(Error::Response);
    }
    let pairs: Vec<_> = url
        .query_pairs()
        .filter(|(k, _)| {
            !matches!(
                k.to_ascii_lowercase().as_str(),
                "api_key" | "apikey" | "access_token" | "token"
            )
        })
        .map(|(k, v)| (k.into_owned(), v.into_owned()))
        .collect();
    url.set_query(None);
    url.query_pairs_mut().extend_pairs(pairs);
    Ok(url)
}
impl Client {
    /// User-scoped, bounded movie rows for the home page (resume, latest, favorites, random).
    pub fn home_items(
        &self,
        session: &Session,
        row: usize,
        limit: usize,
    ) -> Result<Vec<Item>, Error> {
        if !(1..=20).contains(&limit) {
            return Err(Error::Response);
        }
        Ok(self.home_page(session, row, 0, limit)?.items)
    }
    /// Full shelf query, bounded per request; random snapshots are requested once.
    pub fn home_page(
        &self,
        session: &Session,
        row: usize,
        start: usize,
        limit: usize,
    ) -> Result<Items, Error> {
        if row > 3
            || !(1..=200).contains(&limit)
            || start.checked_add(limit).is_none()
            || (row == 3 && start != 0)
        {
            return Err(Error::Response);
        }
        let suffix = if row == 0 { "/Resume" } else { "" };
        let mut query = vec![
            ("Limit", limit.to_string()),
            ("StartIndex", start.to_string()),
            ("EnableTotalRecordCount", "true".into()),
            ("Recursive", "true".into()),
            ("IncludeItemTypes", "Movie".into()),
            ("EnableUserData", "true".into()),
            ("EnableImages", "true".into()),
            ("EnableImageTypes", "Primary,Thumb,Backdrop".into()),
            ("ImageTypeLimit", "1".into()),
            ("Fields", "RunTimeTicks,Genres".into()),
        ];
        if row == 1 {
            query.extend([
                ("SortBy", "DateCreated".into()),
                ("SortOrder", "Descending".into()),
            ]);
        }
        if row == 2 {
            query.extend([
                ("Filters", "IsFavorite".into()),
                ("SortBy", "SortName".into()),
                ("SortOrder", "Ascending".into()),
            ]);
        }
        if row == 3 {
            query.push(("SortBy", "Random".into()));
        }
        let result: Items = Self::json(
            self.request(
                Method::GET,
                &format!("Users/{}/Items{suffix}", id(&session.user_id)?),
                Some(&session.token),
            )?
            .query(&query),
        )?;
        if result.items.len() > limit {
            return Err(Error::Response);
        }
        let mut seen = std::collections::HashSet::new();
        for item in &result.items {
            id(&item.id)?;
            if !item.playable() || item.kind != "Movie" || !seen.insert(item.id.as_str()) {
                return Err(Error::Response);
            }
        }
        Ok(result)
    }
    pub fn artwork(&self, session: &Session, image: &Artwork) -> Result<Vec<u8>, Error> {
        if !matches!(image.kind.as_str(), "Primary" | "Thumb" | "Backdrop")
            || image.tag.is_empty()
            || image.tag.len() > 128
            || !image
                .tag
                .bytes()
                .all(|v| v.is_ascii_alphanumeric() || matches!(v, b'-' | b'_'))
            || image.width == 0
            || image.height == 0
            || image.width > 512
            || image.height > 768
        {
            return Err(Error::Response);
        }
        let mut response = Self::send(
            self.request(
                Method::GET,
                &format!(
                    "Items/{}/Images/{}{}",
                    id(&image.item)?,
                    image.kind,
                    if image.kind == "Backdrop" { "/0" } else { "" }
                ),
                Some(&session.token),
            )?
            .header("Accept", "image/png")
            .timeout(std::time::Duration::from_secs(2))
            .query(&[
                ("tag", image.tag.clone()),
                ("maxWidth", image.width.to_string()),
                ("maxHeight", image.height.to_string()),
                ("format", "Png".into()),
            ]),
        )?;
        let mut bytes = Vec::new();
        response
            .by_ref()
            .take(2_097_153)
            .read_to_end(&mut bytes)
            .map_err(|_| Error::Network)?;
        if bytes.len() > 2_097_152 {
            return Err(Error::Response);
        }
        Ok(bytes)
    }
    pub fn stop_encoding(&self, session: &Session, playback: &Playback) -> Result<(), Error> {
        Self::send(
            self.request(
                Method::DELETE,
                "Videos/ActiveEncodings",
                Some(&session.token),
            )?
            .query(&[
                ("deviceId", session.device_id.as_str()),
                ("playSessionId", playback.play_session_id.as_str()),
            ]),
        )?;
        Ok(())
    }
    pub fn items(
        &self,
        session: &Session,
        parent: &str,
        start: usize,
        limit: usize,
    ) -> Result<Items, Error> {
        if !PAGE_SIZES.contains(&limit) {
            return Err(Error::Response);
        }
        let path = format!("Users/{}/Items", id(&session.user_id)?);
        let result: Items = Self::json(
            self.request(Method::GET, &path, Some(&session.token))?
                .query(&[
                    ("ParentId", id(parent)?.to_owned()),
                    ("StartIndex", start.to_string()),
                    ("Limit", limit.to_string()),
                    ("EnableImages", "true".into()),
                    ("EnableImageTypes", "Primary,Thumb,Backdrop".into()),
                    ("ImageTypeLimit", "1".into()),
                    ("SortBy", "SortName".into()),
                    ("SortOrder", "Ascending".into()),
                    ("Fields", "RunTimeTicks,Genres".into()),
                    ("EnableUserData", "true".into()),
                    (
                        "IncludeItemTypes",
                        "Movie,Series,Season,Episode,Video,Folder,BoxSet,CollectionFolder".into(),
                    ),
                ]),
        )?;
        if result.items.len() > limit {
            return Err(Error::Response);
        }
        for item in &result.items {
            id(&item.id)?;
        }
        Ok(result)
    }
    pub fn catalog(
        &self,
        session: &Session,
        kind: &str,
        search: &str,
        start: usize,
        limit: usize,
    ) -> Result<Items, Error> {
        if !PAGE_SIZES.contains(&limit)
            || !matches!(kind, "Movie" | "Series" | "BoxSet" | "Search")
            || search.len() > 128
            || search.chars().any(char::is_control)
        {
            return Err(Error::Response);
        }
        let types = if kind == "Search" {
            "Movie,Series,BoxSet,Episode,Video"
        } else {
            kind
        };
        let result: Items = Self::json(
            self.request(
                Method::GET,
                &format!("Users/{}/Items", id(&session.user_id)?),
                Some(&session.token),
            )?
            .query(&[
                ("Recursive", "true".to_owned()),
                ("IncludeItemTypes", types.into()),
                ("StartIndex", start.to_string()),
                ("Limit", limit.to_string()),
                ("SearchTerm", search.into()),
                ("SortBy", "SortName".into()),
                ("SortOrder", "Ascending".into()),
                ("EnableImages", "true".into()),
                ("EnableImageTypes", "Primary,Thumb,Backdrop".into()),
                ("ImageTypeLimit", "1".into()),
                ("Fields", "RunTimeTicks,Genres".into()),
                ("EnableUserData", "true".into()),
            ]),
        )?;
        if result.items.len() > limit {
            return Err(Error::Response);
        }
        for item in &result.items {
            id(&item.id)?;
        }
        Ok(result)
    }
    pub fn item(&self, session: &Session, item_id: &str) -> Result<Item, Error> {
        Self::json(self.request(
            Method::GET,
            &format!("Users/{}/Items/{}", id(&session.user_id)?, id(item_id)?),
            Some(&session.token),
        )?)
    }
    pub fn playback(
        &self,
        session: &Session,
        item: &Item,
        start_seconds: u64,
    ) -> Result<Playback, Error> {
        if !item.playable() {
            return Err(Error::Response);
        }
        let response: Value = Self::json(self.request(Method::POST,&format!("Items/{}/PlaybackInfo",id(&item.id)?),Some(&session.token))?.json(&json!({
            "UserId":session.user_id,"DeviceProfile":device_profile(),"IsPlayback":true,"AutoOpenLiveStream":false,
            "EnableDirectPlay":true,"EnableDirectStream":true,"EnableTranscoding":true,
            "MaxStreamingBitrate":12000000,"MaxAudioChannels":2,"StartTimeTicks":start_seconds.saturating_mul(TICKS),"SubtitleStreamIndex":-1
        })))?;
        let source = response["MediaSources"]
            .as_array()
            .and_then(|sources| {
                sources
                    .iter()
                    .find(|s| s["SupportsDirectPlay"].as_bool() == Some(true))
                    .or_else(|| {
                        sources
                            .iter()
                            .find(|s| s["TranscodingUrl"].as_str().is_some())
                    })
            })
            .ok_or(Error::Response)?;
        let source_id = source["Id"].as_str().ok_or(Error::Response)?.to_owned();
        id(&source_id)?;
        let play_session_id = response["PlaySessionId"]
            .as_str()
            .ok_or(Error::Response)?
            .to_owned();
        id(&play_session_id)?;
        let direct = source["SupportsDirectPlay"].as_bool() == Some(true);
        let url = if direct {
            let mut url = self
                .base
                .join(&format!("Videos/{}/stream.mp4", id(&item.id)?))
                .map_err(|_| Error::Response)?;
            url.query_pairs_mut().extend_pairs([
                ("Static", "true"),
                ("MediaSourceId", source_id.as_str()),
                ("PlaySessionId", play_session_id.as_str()),
                ("DeviceId", session.device_id.as_str()),
            ]);
            url
        } else {
            if source["TranscodingContainer"].as_str() != Some("ts")
                || source["TranscodingSubProtocol"].as_str() != Some("http")
            {
                return Err(Error::Response);
            }
            stream_url(
                &self.base,
                source["TranscodingUrl"].as_str().ok_or(Error::Response)?,
            )?
        };
        auth_value(&session.token)?;
        auth_value(&session.device_id)?;
        Ok(Playback {title:item.label(),start_seconds,duration_seconds:item.run_time_ticks.unwrap_or(0)/TICKS,chapters:item.chapter_positions(),paused:false,
            transport_stream:!direct,uri:url.into(),authorization:format!("MediaBrowser Client=\"JellyBox\", Device=\"Raspberry Pi\", DeviceId=\"{}\", Version=\"{}\", Token=\"{}\"",session.device_id,crate::VERSION,session.token),
            item_id:item.id.clone(),source_id,play_session_id,method:if direct {"DirectPlay"} else {"Transcode"}})
    }
}
#[derive(Clone, Copy)]
struct Position {
    seconds: u64,
    paused: bool,
}
struct Reports {
    latest: Position,
    stop: bool,
    ready: bool,
    revision: u64,
}
pub struct Reporter {
    state: Arc<(Mutex<Reports>, Condvar)>,
    worker: Option<JoinHandle<()>>,
}
impl Reporter {
    pub fn new(session: Session, playback: &Playback) -> Self {
        Self::new_after(session, playback, None)
    }
    pub fn new_after(session: Session, playback: &Playback, previous: Option<Self>) -> Self {
        let item_id = playback.item_id.clone();
        let source_id = playback.source_id.clone();
        let play_session_id = playback.play_session_id.clone();
        let method = playback.method;
        let state = Arc::new((
            Mutex::new(Reports {
                latest: Position {
                    seconds: playback.start_seconds,
                    paused: playback.paused,
                },
                stop: false,
                ready: false,
                revision: 0,
            }),
            Condvar::new(),
        ));
        let shared = state.clone();
        let worker = thread::spawn(move || {
            if let Some(previous) = previous {
                previous.finish();
            }
            shared.0.lock().expect("reports").ready = true;
            let Ok(client) = Client::new(&session.server, &session.device_id) else {
                return;
            };
            let send = |kind: &str, position: Position| {
                let result=client.request(Method::POST,&format!("Sessions/Playing{kind}"),Some(&session.token)).and_then(|request|Client::send(request.timeout(Duration::from_secs(2)).json(&json!({"ItemId":item_id,"MediaSourceId":source_id,"PlaySessionId":play_session_id,"PositionTicks":position.seconds.saturating_mul(TICKS),"IsPaused":position.paused,"CanSeek":true,"PlayMethod":method,"EventName":"TimeUpdate","VolumeLevel":100,"IsMuted":false}))).map(|_|()));
                if result.is_err() {
                    eprintln!("JELLYBOX_REPORT delivered=false");
                }
            };
            let (lock, wake) = &*shared;
            let mut seen = 0;
            let initial = lock.lock().expect("reports").latest;
            send("", initial);
            loop {
                let mut reports = lock.lock().expect("reports");
                while !reports.stop && reports.revision == seen {
                    reports = wake.wait(reports).expect("reports");
                }
                let position = reports.latest;
                let stop = reports.stop;
                seen = reports.revision;
                drop(reports);
                send(if stop { "/Stopped" } else { "/Progress" }, position);
                if stop {
                    if method != "DirectPlay" {
                        let _ = client
                            .request(
                                Method::DELETE,
                                "Videos/ActiveEncodings",
                                Some(&session.token),
                            )
                            .and_then(|r| {
                                Client::send(r.timeout(Duration::from_secs(2)).query(&[
                                    ("deviceId", session.device_id.as_str()),
                                    ("playSessionId", play_session_id.as_str()),
                                ]))
                                .map(|_| ())
                            });
                    }
                    break;
                }
            }
        });
        Self {
            state,
            worker: Some(worker),
        }
    }
    pub fn progress(&self, seconds: u64, paused: bool) {
        let (lock, wake) = &*self.state;
        let mut state = lock.lock().expect("reports");
        state.latest = Position { seconds, paused };
        state.revision += 1;
        wake.notify_one();
    }
    pub fn stop(&self, seconds: u64, paused: bool) {
        let (lock, wake) = &*self.state;
        let mut state = lock.lock().expect("reports");
        state.latest = Position { seconds, paused };
        state.stop = true;
        wake.notify_one();
    }
    pub fn finished(&self) -> bool {
        self.worker
            .as_ref()
            .is_none_or(|worker| worker.is_finished())
    }
    pub fn ready(&self) -> bool {
        self.state.0.lock().expect("reports").ready
    }
    pub fn finish(mut self) {
        {
            let (lock, wake) = &*self.state;
            lock.lock().expect("reports").stop = true;
            wake.notify_one();
        }
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}
impl Drop for Reporter {
    fn drop(&mut self) {
        let (lock, wake) = &*self.state;
        lock.lock().expect("reports").stop = true;
        wake.notify_one();
        // The worker is bounded by HTTP timeouts; it owns the final report independently.
        self.worker.take();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn chapters_accept_missing_null_and_filter_invalid_or_duplicate_positions() {
        for extra in [json!({}), json!({"Chapters":null}), json!({"Chapters":[]})] {
            let mut value = json!({"Id":"aa","Name":"Film","RunTimeTicks":1000000000});
            value
                .as_object_mut()
                .unwrap()
                .extend(extra.as_object().unwrap().clone());
            let item: Item = serde_json::from_value(value).unwrap();
            assert!(item.chapter_positions().is_empty());
        }
        let item: Item =
            serde_json::from_value(json!({"Id":"aa","Name":"Film","RunTimeTicks":1000000000,
            "Chapters":[{"StartPositionTicks":500000000},{"StartPositionTicks":0},
            {"StartPositionTicks":500000001},{"StartPositionTicks":1000000000},
            {"StartPositionTicks":-1},{"Name":"Ohne Position"}]}))
            .unwrap();
        assert_eq!(item.chapter_positions(), vec![0, 50]);
    }
    #[test]
    fn stream_credentials_stay_in_headers_and_origin_is_pinned() {
        let base = address("https://server.example/jellyfin").unwrap();
        let url = stream_url(
            &base,
            "Videos/aa/stream.ts?api_key=synthetic&StartTimeTicks=70",
        )
        .unwrap();
        assert_eq!(
            url.as_str(),
            "https://server.example/jellyfin/Videos/aa/stream.ts?StartTimeTicks=70"
        );
        for bad in [
            "https://other.example/stream.ts",
            "http://server.example/jellyfin/a",
            "/Videos/a",
            "//user@server.example/jellyfin/a",
        ] {
            assert!(stream_url(&base, bad).is_err());
        }
    }
    #[test]
    fn only_video_items_are_playable_and_ids_cannot_inject_paths() {
        for bad in ["", "../a", "a?b", "a/b"] {
            assert!(id(bad).is_err());
        }
        let item:Item=serde_json::from_value(json!({"Id":"aa","Name":"Film","Type":"Movie","UserData":{"PlaybackPositionTicks":150000000}})).unwrap();
        assert!(item.playable());
        assert_eq!(item.user_data.playback_position_ticks / TICKS, 15);
        let folder: Item = serde_json::from_value(
            json!({"Id":"ab","Name":"Serie","Type":"Series","IsFolder":true}),
        )
        .unwrap();
        assert!(!folder.playable());
    }
}

#[cfg(test)]
mod metadata_tests {
    use super::*;
    #[test]
    fn metadata_handles_missing_null_and_full_film_fields() {
        let empty: Item =
            serde_json::from_value(json!({"Id":"aa","Name":"Film","Genres":null})).unwrap();
        assert_eq!(empty.metadata(), "");
        let movie: Item = serde_json::from_value(json!({"Id":"aa","Name":"Film","ProductionYear":2026,"Genres":["Science-Fiction"],"OfficialRating":"FSK 12","RunTimeTicks":64800000000_u64})).unwrap();
        assert_eq!(
            movie.metadata(),
            "2026 · Science-Fiction · FSK 12 · 1 Std. 48 Min."
        );
    }
}
