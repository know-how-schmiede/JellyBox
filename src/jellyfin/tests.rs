use super::*;
use std::os::unix::fs::PermissionsExt;
use std::{
    fs,
    io::{BufRead, BufReader, Write},
    net::TcpListener,
    sync::{Arc, Mutex},
    thread,
};
struct Mock {
    base: String,
    requests: Arc<Mutex<Vec<String>>>,
    worker: Option<thread::JoinHandle<()>>,
}
impl Mock {
    fn new(replies: Vec<(u16, String)>) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let base = format!("http://{}/base/", listener.local_addr().unwrap());
        listener.set_nonblocking(true).unwrap();
        let requests = Arc::new(Mutex::new(Vec::new()));
        let recorded = requests.clone();
        let worker = thread::spawn(move || {
            'requests: for (status, body) in replies {
                let deadline = Instant::now() + Duration::from_secs(3);
                let mut stream = loop {
                    match listener.accept() {
                        Ok((stream, _)) => break stream,
                        Err(_) if Instant::now() < deadline => {
                            thread::sleep(Duration::from_millis(5))
                        }
                        Err(_) => break 'requests,
                    }
                };
                stream
                    .set_read_timeout(Some(Duration::from_secs(2)))
                    .unwrap();
                let mut reader = BufReader::new(stream.try_clone().unwrap());
                let mut request = String::new();
                let mut size = 0;
                loop {
                    let mut line = String::new();
                    reader.read_line(&mut line).unwrap();
                    if line == "\r\n" {
                        break;
                    }
                    if let Some(value) = line.to_ascii_lowercase().strip_prefix("content-length:") {
                        size = value.trim().parse().unwrap();
                    }
                    request.push_str(&line);
                }
                let mut bytes = vec![0; size];
                reader.read_exact(&mut bytes).unwrap();
                request.push_str(&String::from_utf8(bytes).unwrap());
                recorded.lock().unwrap().push(request);
                let redirect = if status == 302 {
                    "Location: http://127.0.0.1:9/other\r\n"
                } else {
                    ""
                };
                write!(stream,"HTTP/1.1 {status} Test\r\n{redirect}Content-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",body.len()).unwrap();
            }
        });
        Self {
            base,
            requests,
            worker: Some(worker),
        }
    }
}
impl Drop for Mock {
    fn drop(&mut self) {
        if let Some(worker) = self.worker.take() {
            worker.join().unwrap();
        }
    }
}
fn info(id: &str) -> String {
    serde_json::json!({"Id":id,"ServerName":"Testserver","Version":"10.11.8","ProductName":"Jellyfin Server"}).to_string()
}
#[test]
fn home_rows_are_user_scoped_sorted_filtered_and_bounded() {
    let response = r#"{"Items":[],"TotalRecordCount":0}"#.to_owned();
    let mock = Mock::new(vec![
        (200, response.clone()),
        (200, response.clone()),
        (200, response.clone()),
        (200, response),
    ]);
    let client = Client::new(&mock.base, "test-device").unwrap();
    let session = session(&mock.base);
    for row in 0..4 {
        assert!(client.home_items(&session, row, 8).unwrap().is_empty());
    }
    assert!(client.home_items(&session, 0, 0).is_err());
    assert!(client.home_items(&session, 0, 21).is_err());
    assert!(client.home_items(&session, 4, 8).is_err());
    let requests = mock.requests.lock().unwrap();
    assert!(requests[0].contains("/Items/Resume?"));
    assert!(
        requests[1].contains("SortBy=DateCreated") && requests[1].contains("SortOrder=Descending")
    );
    assert!(requests[2].contains("Filters=IsFavorite"));
    assert!(requests[3].contains("SortBy=Random"));
    for request in requests.iter() {
        assert!(
            request.contains("IncludeItemTypes=Movie")
                && request.contains("Limit=8")
                && request.contains(&format!("Users/{}/Items", session.user_id))
        );
    }
}
#[test]
fn home_rejects_excess_items_invalid_ids_and_non_movie_results() {
    let responses = [
        serde_json::json!({"Items":[{"Id":"aa","Name":"A","Type":"Movie"},{"Id":"bb","Name":"B","Type":"Movie"}],"TotalRecordCount":2}),
        serde_json::json!({"Items":[{"Id":"../bad","Name":"A","Type":"Movie"}],"TotalRecordCount":1}),
        serde_json::json!({"Items":[{"Id":"aa","Name":"A","Type":"Series","IsFolder":true}],"TotalRecordCount":1}),
    ];
    let mock = Mock::new(
        responses
            .into_iter()
            .map(|value| (200, value.to_string()))
            .collect(),
    );
    let client = Client::new(&mock.base, "test-device").unwrap();
    for row in 0..3 {
        assert!(matches!(
            client.home_items(&session(&mock.base), row, 1),
            Err(Error::Response)
        ));
    }
}
#[test]
fn random_home_rejects_duplicate_movie_ids() {
    let response = serde_json::json!({"Items":[{"Id":"aa","Name":"A","Type":"Movie"},{"Id":"aa","Name":"A","Type":"Movie"}],"TotalRecordCount":2});
    let mock = Mock::new(vec![(200, response.to_string())]);
    let client = Client::new(&mock.base, "test-device").unwrap();
    assert!(matches!(
        client.home_items(&session(&mock.base), 3, 2),
        Err(Error::Response)
    ));
}
#[test]
fn full_home_shelves_use_bounded_user_scoped_pagination() {
    let response=serde_json::json!({"Items":[{"Id":"aa","Name":"Film","Type":"Movie"}],"TotalRecordCount":51}).to_string();
    let mock = Mock::new(vec![(200, response.clone()), (200, response)]);
    let client = Client::new(&mock.base, "test-device").unwrap();
    let login = session(&mock.base);
    assert_eq!(
        client
            .home_page(&login, 2, 25, 25)
            .unwrap()
            .total_record_count,
        51
    );
    assert_eq!(client.home_page(&login, 0, 50, 25).unwrap().items.len(), 1);
    assert!(client.home_page(&login, 4, 0, 25).is_err());
    assert!(client.home_page(&login, 0, 0, 201).is_err());
    assert!(client.home_page(&login, 0, usize::MAX, 25).is_err());
    assert!(client.home_page(&login, 3, 1, 25).is_err());
    let requests = mock.requests.lock().unwrap();
    assert!(
        requests[0].contains("Filters=IsFavorite")
            && requests[0].contains("StartIndex=25")
            && requests[0].contains("EnableTotalRecordCount=true")
    );
    assert!(requests[1].contains("/Items/Resume?") && requests[1].contains("StartIndex=50"));
}
fn synthetic() -> String {
    format!(
        "runtime{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    )
}
fn session(server: &str) -> Session {
    Session {
        schema: 1,
        server: server.into(),
        server_id: "server-a".into(),
        device_id: "test-device".into(),
        user_id: "a".repeat(32),
        user_name: "Testperson".into(),
        token: synthetic(),
    }
}

fn movie() -> Item {
    serde_json::from_value(serde_json::json!({"Id":"aa","Name":"Testfilm","Type":"Movie","RunTimeTicks":9000000000_u64})).unwrap()
}
#[test]
fn media_queries_are_paginated_and_invalid_ids_never_reach_the_server() {
    let server=Mock::new(vec![(200,serde_json::json!({"Items":[{"Id":"ab","Name":"Serie","Type":"Series","IsFolder":true}],"TotalRecordCount":83}).to_string())]);
    let client = Client::new(&server.base, "test-device").unwrap();
    let stored = session(&server.base);
    assert!(matches!(
        client.items(&stored, "../escape", 0, 50),
        Err(Error::Response)
    ));
    let result = client.items(&stored, "aa", 50, 50).unwrap();
    assert_eq!(result.total_record_count, 83);
    assert!(result.items[0].is_folder);
    let requests = server.requests.lock().unwrap();
    assert_eq!(requests.len(), 1);
    for expected in [
        "ParentId=aa",
        "StartIndex=50",
        "Limit=50",
        "EnableUserData=true",
    ] {
        assert!(requests[0].contains(expected));
    }
}
#[test]
fn navigation_catalogs_and_search_use_bounded_encoded_queries() {
    let response = serde_json::json!({"Items":[],"TotalRecordCount":0}).to_string();
    let server = Mock::new(vec![(200, response.clone()), (200, response)]);
    let client = Client::new(&server.base, "test-device").unwrap();
    let session = session(&server.base);
    assert!(matches!(
        client.catalog(&session, "Unknown", "", 0, 25),
        Err(Error::Response)
    ));
    assert!(matches!(
        client.catalog(&session, "Movie", "", 0, 999),
        Err(Error::Response)
    ));
    client.catalog(&session, "BoxSet", "", 50, 50).unwrap();
    client.catalog(&session, "Search", "A & B", 0, 25).unwrap();
    let requests = server.requests.lock().unwrap();
    assert_eq!(requests.len(), 2);
    assert!(
        requests[0].contains("IncludeItemTypes=BoxSet")
            && requests[0].contains("Recursive=true")
            && requests[0].contains("StartIndex=50")
    );
    assert!(requests[1].contains("SearchTerm=A+%26+B"));
}
#[test]
fn configured_page_sizes_are_sent_to_the_server_and_other_limits_are_rejected() {
    let server = Mock::new(
        PAGE_SIZES
            .iter()
            .map(|_| {
                (
                    200,
                    serde_json::json!({"Items":[],"TotalRecordCount":500}).to_string(),
                )
            })
            .collect(),
    );
    let client = Client::new(&server.base, "test-device").unwrap();
    let stored = session(&server.base);
    assert!(matches!(
        client.items(&stored, "aa", 0, 199),
        Err(Error::Response)
    ));
    for limit in PAGE_SIZES {
        client.items(&stored, "aa", limit, limit).unwrap();
    }
    let requests = server.requests.lock().unwrap();
    assert_eq!(requests.len(), 4);
    for (request, limit) in requests.iter().zip(PAGE_SIZES) {
        assert!(request.contains(&format!("Limit={limit}&")));
        assert!(request.contains(&format!("StartIndex={limit}&")));
    }
}
#[test]
fn image_requests_keep_auth_in_headers_and_never_follow_redirects() {
    for (status, body) in [(200, "pngbytes"), (302, "")] {
        let server = Mock::new(vec![(status, body.into())]);
        let client = Client::new(&server.base, "test-device").unwrap();
        let stored = session(&server.base);
        let request = Artwork {
            item: "aa".into(),
            kind: "Backdrop".into(),
            tag: "test-tag".into(),
            width: 320,
            height: 180,
        };
        let result = client.artwork(&stored, &request);
        if status == 200 {
            assert_eq!(result.unwrap(), b"pngbytes");
        } else {
            assert!(result.is_err());
        }
        let requests = server.requests.lock().unwrap();
        assert_eq!(requests.len(), 1);
        let line = requests[0].lines().next().unwrap();
        assert!(line.starts_with("GET /base/Items/aa/Images/Backdrop/0?"));
        assert!(line.contains("format=Png"));
        assert!(!line.contains(&stored.token));
        assert!(requests[0].contains(&stored.token));
    }
}
#[test]
fn absent_null_and_landscape_artwork_use_safe_fallbacks() {
    let mut item: Item = serde_json::from_value(
        serde_json::json!({"Id":"aa","Name":"Film","ImageTags":null,"BackdropImageTags":null}),
    )
    .unwrap();
    assert!(item.artwork(false, 300).is_none());
    assert!(item.artwork(true, 300).is_none());
    item.image_tags
        .insert("Primary".into(), "primary-tag".into());
    let portrait = item.artwork(false, 900).unwrap();
    assert_eq!((portrait.width, portrait.height), (384, 576));
    item.backdrop_image_tags.push("backdrop-tag".into());
    assert_eq!(item.artwork(true, 300).unwrap().kind, "Backdrop");
    item.image_tags.insert("Thumb".into(), "thumb-tag".into());
    assert_eq!(item.artwork(true, 300).unwrap().kind, "Thumb");
    item.image_tags.insert("Primary".into(), "../bad".into());
    assert!(item.artwork(false, 300).is_none());
}
#[test]
fn negotiated_direct_stream_has_no_token_in_the_uri() {
    let server=Mock::new(vec![(200,serde_json::json!({"PlaySessionId":"cc","MediaSources":[{"Id":"bb","SupportsDirectPlay":true}]}).to_string())]);
    let client = Client::new(&server.base, "test-device").unwrap();
    let stored = session(&server.base);
    let plan = client.playback(&stored, &movie(), 17).unwrap();
    assert!(!plan.transport_stream);
    assert_eq!(plan.start_seconds, 17);
    assert!(plan.uri.contains("/base/Videos/aa/stream.mp4?Static=true"));
    assert!(!plan.uri.contains(&stored.token));
    assert!(plan.authorization.contains(&stored.token));
    let requests = server.requests.lock().unwrap();
    assert!(requests[0].contains("\"StartTimeTicks\":170000000"));
    assert!(requests[0].contains("\"EnableDirectPlay\":true"));
}
#[test]
fn negotiated_transcode_accepts_only_same_server_progressive_ts() {
    for supplied in [
        "Videos/aa/stream.ts?api_key=synthetic&StartTimeTicks=100",
        "https://other.invalid/stream.ts",
    ] {
        let server=Mock::new(vec![(200,serde_json::json!({"PlaySessionId":"cc","MediaSources":[{"Id":"bb","SupportsDirectPlay":false,"TranscodingContainer":"ts","TranscodingSubProtocol":"http","TranscodingUrl":supplied}]}).to_string())]);
        let client = Client::new(&server.base, "test-device").unwrap();
        let stored = session(&server.base);
        let result = client.playback(&stored, &movie(), 10);
        if supplied.starts_with("https") {
            assert!(matches!(result, Err(Error::Response)));
        } else {
            let plan = result.unwrap();
            assert!(plan.transport_stream);
            assert!(!plan.uri.contains("synthetic"));
            assert_eq!(plan.duration_seconds, 900);
        }
    }
}
#[test]
fn playback_reports_start_then_latest_position_then_stop() {
    let server = Mock::new(vec![(200, "".into()), (200, "".into()), (200, "".into())]);
    let plan = Playback {
        title: "Testfilm".into(),
        start_seconds: 10,
        duration_seconds: 900,
        chapters: vec![],
        paused: true,
        transport_stream: false,
        uri: String::new(),
        authorization: String::new(),
        item_id: "aa".into(),
        source_id: "bb".into(),
        play_session_id: "cc".into(),
        method: "DirectPlay",
    };
    let reporter = Reporter::new(session(&server.base), &plan);
    let wait = |count| {
        let deadline = Instant::now() + Duration::from_secs(3);
        while server.requests.lock().unwrap().len() < count {
            assert!(Instant::now() < deadline);
            thread::sleep(Duration::from_millis(5));
        }
    };
    wait(1);
    reporter.progress(20, true);
    wait(2);
    reporter.stop(21, true);
    reporter.finish();
    let requests = server.requests.lock().unwrap();
    assert_eq!(requests.len(), 3);
    assert!(requests[0].starts_with("POST /base/Sessions/Playing "));
    assert!(requests[0].contains("\"IsPaused\":true"));
    assert!(requests[1].starts_with("POST /base/Sessions/Playing/Progress "));
    assert!(requests[1].contains("\"IsPaused\":true"));
    assert!(requests[2].starts_with("POST /base/Sessions/Playing/Stopped "));
    assert!(requests[2].contains("\"PositionTicks\":210000000"));
}

#[test]
fn addresses_keep_reverse_proxy_prefix_and_reject_credentials_or_non_http() {
    assert_eq!(
        address("https://example.test/jellyfin")
            .unwrap()
            .join("Users/Me")
            .unwrap()
            .as_str(),
        "https://example.test/jellyfin/Users/Me"
    );
    for bad in [
        "file:///tmp/x",
        "ftp://example.test",
        "http://person@host",
        "https://host/?token=x",
        "https://host/#x",
        "host:8096",
    ] {
        assert!(address(bad).is_err());
    }
}
#[test]
fn quick_connect_http_flow_legacy_initiation_and_restored_session_keep_basepath() {
    let secret = synthetic();
    let token = synthetic();
    let user = serde_json::json!({"Id":"a".repeat(32),"Name":"Testperson"});
    let quick = |authenticated| {
        serde_json::json!({"Code":"123456","Secret":secret,"Authenticated":authenticated})
            .to_string()
    };
    let views = serde_json::json!({"Items":[{"Id":"b".repeat(32),"Name":"Filme"}]}).to_string();
    let mock = Mock::new(vec![
        (200, info("server-a")),
        (200, "true".into()),
        (405, "".into()),
        (200, quick(false)),
        (200, quick(true)),
        (
            200,
            serde_json::json!({"User":user,"AccessToken":token,"ServerId":"server-a"}).to_string(),
        ),
        (200, views.clone()),
        (200, info("server-a")),
        (200, user.to_string()),
        (200, views),
        (204, "".into()),
    ]);
    let client = Client::new(&mock.base, "test-device").unwrap();
    let server = client.info().unwrap();
    let request = client.initiate().unwrap();
    assert_eq!(request.code, "123456");
    assert!(client.authorized(&request).unwrap());
    let connection = client.authenticate(server, &request).unwrap();
    assert_eq!(connection.libraries[0].name, "Filme");
    let restored = client.restore(connection.session).unwrap();
    assert_eq!(restored.user.name, "Testperson");
    client.logout(&restored.session).unwrap();
    let requests = mock.requests.lock().unwrap();
    assert_eq!(requests.len(), 11);
    assert!(requests[2].starts_with("POST /base/QuickConnect/Initiate "));
    assert!(requests[3].starts_with("GET /base/QuickConnect/Initiate "));
    assert!(requests[4].starts_with("GET /base/QuickConnect/Connect?secret="));
    assert!(requests[5].contains(&secret));
    assert!(requests[6].contains(&token));
    assert!(requests[8].contains(&token));
    assert!(!requests[0].contains(&token));
    assert!(!requests[7].contains(&token));
}
#[test]
fn session_is_never_sent_to_a_different_server_and_redirects_are_not_followed() {
    let mock = Mock::new(vec![(200, info("different-server"))]);
    let client = Client::new(&mock.base, "test-device").unwrap();
    let saved = session(&mock.base);
    assert!(matches!(
        client.restore(saved.clone()),
        Err(Error::WrongServer)
    ));
    assert!(!mock.requests.lock().unwrap()[0].contains(&saved.token));
    let redirect = Mock::new(vec![(302, "".into())]);
    assert!(matches!(
        Client::new(&redirect.base, "test-device").unwrap().info(),
        Err(Error::Redirect)
    ));
}
#[test]
fn malformed_disabled_expired_and_unauthorized_responses_have_safe_errors() {
    let mock = Mock::new(vec![
        (200, "false".into()),
        (200, "not-json".into()),
        (404, "".into()),
        (401, "".into()),
    ]);
    let client = Client::new(&mock.base, "test-device").unwrap();
    assert!(matches!(client.initiate(), Err(Error::Disabled)));
    assert!(matches!(client.info(), Err(Error::Response)));
    let request = QuickRequest {
        secret: synthetic(),
        code: "123456".into(),
        authenticated: false,
    };
    assert!(matches!(client.authorized(&request), Err(Error::Expired)));
    assert!(matches!(client.info(), Err(Error::Unauthorized)));
    assert!(!Error::Network.to_string().contains(&request.secret));
}
#[test]
fn same_server_at_a_changed_address_reuses_session_and_accepts_modern_views_route() {
    let user = serde_json::json!({"Id":"a".repeat(32),"Name":"Testperson"});
    let mock = Mock::new(vec![
        (200, info("server-a")),
        (200, user.to_string()),
        (404, "".into()),
        (200, "{\"Items\":[]}".into()),
    ]);
    let client = Client::new(&mock.base, "test-device").unwrap();
    let saved = session("https://previous-address.example/jellyfin/");
    let restored = client.restore(saved.clone()).unwrap();
    assert_eq!(restored.session.server, mock.base);
    assert!(restored.libraries.is_empty());
    let requests = mock.requests.lock().unwrap();
    assert!(!requests[0].contains(&saved.token));
    assert!(requests[1].contains(&saved.token));
    assert!(requests[3].starts_with("GET /base/UserViews?userId="));
}
#[test]
fn private_session_roundtrip_replacement_and_device_id_are_stable() {
    let folder = std::env::temp_dir().join(format!("jellybox-m2-{}", synthetic()));
    let path = folder.join("session.json");
    let store = Store::new(path.clone());
    assert!(store.load().unwrap().is_none());
    let id = store.device_id().unwrap();
    assert_eq!(store.device_id().unwrap(), id);
    let mut saved = session("http://example.test:8096/");
    saved.device_id = id;
    store.save(&saved).unwrap();
    assert_eq!(store.load().unwrap().unwrap().token, saved.token);
    assert_eq!(fs::metadata(&path).unwrap().permissions().mode() & 0o077, 0);
    saved.token = synthetic();
    store.save(&saved).unwrap();
    assert_eq!(store.load().unwrap().unwrap().token, saved.token);
    fs::set_permissions(&path, fs::Permissions::from_mode(0o644)).unwrap();
    assert!(matches!(store.load(), Err(Error::Storage)));
    store.forget().unwrap();
    assert!(store.load().unwrap().is_none());
    fs::remove_dir_all(folder).unwrap();
}
#[test]
fn discovery_deduplicates_server_ids_and_ignores_invalid_datagrams() {
    let mut found = Vec::new();
    add_discovered(&mut found, b"invalid");
    assert!(found.is_empty());
    let packet = |id: &str, address: &str| {
        serde_json::json!({"Id":id,"Name":"Testserver","Address":address}).to_string()
    };
    for (id, url) in [
        ("a", "http://example.test"),
        ("a", "http://other.test"),
        ("b", "https://second.test/prefix"),
        ("c", "file:///tmp/private"),
    ] {
        add_discovered(&mut found, packet(id, url).as_bytes());
    }
    assert_eq!(found.len(), 2);
    assert_eq!(found[0].id, "a");
    assert_eq!(found[1].id, "b");
}
