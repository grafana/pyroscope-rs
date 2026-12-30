use std::{
    sync::mpsc::{sync_channel, Receiver, SyncSender},
    thread::{self, JoinHandle},
    time::Duration,
};

use crate::encode::gen::push::{PushRequest, RawProfileSeries, RawSample};
use crate::encode::gen::types::LabelPair;
use crate::utils::rustc_version;
use crate::{
    backend::{ReportBatch, ReportData},
    pyroscope::PyroscopeConfig,
    utils::get_time_range,
    PyroscopeError, Result,
};
use prost::Message;
use reqwest::Url;
use uuid::Uuid;

mod encoding;

const LOG_TAG: &str = "Pyroscope::Session";
const MAX_RETAINED_PROTOBUF_CAPACITY: usize = 256 * 1024;
const LABEL_SCOPE_NAME: &str = "otel.scope.name";
const LABEL_SCOPE_VERSION: &str = "otel.scope.version";
const LABEL_PROCESS_RUNTIME_NAME: &str = "process.runtime.name";
const LABEL_PROCESS_RUNTIME_VERSION: &str = "process.runtime.version";
const LABEL_SERVICE_NAME: &str = "service_name";
const LABEL_PROFILE_NAME: &str = "__name__";
const SCOPE_NAME: &str = "com.grafana.pyroscope/rust";

/// Session Signal
///
/// This enum is used to send data to the session thread. It can also kill the session thread.
pub enum SessionSignal {
    /// Send session data to the session thread.
    Session(Box<Session>),
    /// Kill the session thread.
    Kill,
}

/// Manage sessions and send data to the server.
#[derive(Debug)]
pub struct SessionManager {
    /// The SessionManager thread.
    pub handle: Option<JoinHandle<Result<()>>>,
    /// Channel to send data to the SessionManager thread.
    pub tx: SyncSender<SessionSignal>,
}

fn same_upload_origin(initial: &Url, destination: &Url) -> bool {
    initial.scheme() == destination.scheme()
        && initial.host() == destination.host()
        && initial.port_or_known_default() == destination.port_or_known_default()
}

#[test]
fn upload_redirect_preserves_the_initial_origin() {
    let initial = Url::parse("https://profiles.example/initial").unwrap();
    for (destination, expected) in [
        ("https://PROFILES.example:443/next", true),
        ("http://profiles.example/next", false),
        ("https://profiles.example:8443/next", false),
        ("https://other.example/next", false),
    ] {
        assert_eq!(
            same_upload_origin(&initial, &Url::parse(destination).unwrap()),
            expected,
            "{destination}"
        );
    }
}

impl SessionManager {
    /// Follow profile upload redirects only within the configured HTTP(S) origin.
    ///
    /// To troubleshoot a trusted server, set `PYROSCOPE_LOG_UPLOAD_RESPONSE=1`
    /// and enable DEBUG for `pyroscope::upload_response`. The first 4 KiB may
    /// contain sensitive data reflected by the server.
    pub fn new() -> Result<Self> {
        log::info!(target: LOG_TAG, "Creating SessionManager");

        // Create a channel for sending and receiving sessions
        let (tx, rx): (SyncSender<SessionSignal>, Receiver<SessionSignal>) = sync_channel(10);

        // Create a thread for the SessionManager
        let handle = Some(thread::spawn(move || {
            let mut protobuf = Vec::new();
            log::trace!(target: LOG_TAG, "Started");
            let client = reqwest::blocking::Client::builder()
                .redirect(reqwest::redirect::Policy::custom(|attempt| {
                    if matches!(attempt.previous().first(), Some(initial) if same_upload_origin(initial, attempt.url())) {
                        reqwest::redirect::Policy::default().redirect(attempt)
                    } else {
                        attempt.stop()
                    }
                }))
                .build()?;
            while let Ok(signal) = rx.recv() {
                match signal {
                    SessionSignal::Session(session) => {
                        // Send the session
                        // Matching is done here (instead of ?) to avoid breaking
                        // the SessionManager thread if the server is not available.
                        match (*session).push(&client, &mut protobuf) {
                            Ok(_) => log::trace!("SessionManager - Session sent"),
                            Err(e) => log::error!("SessionManager - Failed to send session: {e}"),
                        }
                    }
                    SessionSignal::Kill => {
                        // Kill the session manager
                        log::trace!(target: LOG_TAG, "Kill signal received");
                        return Ok(());
                    }
                }
            }
            Ok(())
        }));

        Ok(SessionManager { handle, tx })
    }

    /// Push a new session into the SessionManager
    pub fn push(&self, session: SessionSignal) -> Result<()> {
        // Push the session into the SessionManager
        self.tx.send(session)?;

        log::trace!(target: LOG_TAG, "SessionSignal pushed");

        Ok(())
    }
}

pub struct Session {
    pub config: PyroscopeConfig,
    pub batch: ReportBatch,
    // unix time todo remove comment, use types
    pub from: u64,
    // unix time todo remove comment, use types
    pub until: u64,
}

fn send_upload(request: reqwest::blocking::RequestBuilder) -> Result<()> {
    let mut response = request
        .timeout(Duration::from_secs(10))
        .send()
        .map_err(reqwest::Error::without_url)?;

    let status = response.status();
    if !status.is_success() {
        use std::io::Read;

        // Consume ordinary error responses for HTTP/1.1 reuse. Bound the total
        // read, including any preview, even when Content-Length is unknown.
        let mut body = response.take(ERROR_BODY_DRAIN_LIMIT);
        let summary = format!("Pyroscope upload returned HTTP {}", status.as_u16());
        if log::log_enabled!(target: "pyroscope::upload_response", log::Level::Debug)
            && std::env::var("PYROSCOPE_LOG_UPLOAD_RESPONSE").as_deref() == Ok("1")
        {
            if let Some(detail) = response_preview(&mut body) {
                log::debug!(target: "pyroscope::upload_response", "{summary}: {detail}");
            }
        }
        let _ = std::io::copy(&mut body, &mut std::io::sink());
        return Err(crate::PyroscopeError::AdHoc(summary));
    }

    _ = response.copy_to(&mut std::io::sink());
    Ok(())
}

const ERROR_BODY_DRAIN_LIMIT: u64 = 64 * 1024;
const ERROR_BODY_LIMIT: usize = 4096;

fn response_preview(body: impl std::io::Read) -> Option<String> {
    use std::io::Read;

    let mut bytes = Vec::new();
    // Read one extra byte to distinguish an exact fit from a truncated response.
    body.take(ERROR_BODY_LIMIT as u64 + 1)
        .read_to_end(&mut bytes)
        .ok()?;
    if bytes.is_empty() {
        return None;
    }

    let suffix = if bytes.len() > ERROR_BODY_LIMIT {
        bytes.truncate(ERROR_BODY_LIMIT);
        " [truncated]"
    } else {
        ""
    };
    let detail = String::from_utf8_lossy(&bytes);
    // Debug formatting escapes control characters in server-provided text.
    Some(format!("{detail:?}{suffix}"))
}

#[test]
fn response_preview_bounds_reads_and_escapes_control_characters() {
    let data = vec![b'x'; ERROR_BODY_LIMIT + 64];
    let mut remaining = data.as_slice();
    let preview = response_preview(&mut remaining).unwrap();
    assert!(preview.ends_with("[truncated]"));
    assert_eq!(remaining.len(), 63);
    let exact = response_preview(&data[..ERROR_BODY_LIMIT]).unwrap();
    assert!(!exact.contains("[truncated]"));
    assert!(exact.contains(&"x".repeat(ERROR_BODY_LIMIT)));
    assert!(response_preview(std::io::empty()).is_none());
    assert!(response_preview(&b"bad\xff"[..])
        .unwrap()
        .contains("bad\u{fffd}"));
    let detail = response_preview(&b"tenant limit exceeded\r\nretry later"[..]).unwrap();
    assert!(detail.contains(r"tenant limit exceeded\r\nretry later"));
    assert!(!detail.contains(['\r', '\n']));
}

#[test]
fn upload_errors_preserve_keepalive_and_omit_reflected_secrets() {
    use std::io::{BufRead, BufReader, Write};
    use std::net::TcpListener;

    struct Capture;
    static PREVIEW: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);

    impl log::Log for Capture {
        fn enabled(&self, _: &log::Metadata<'_>) -> bool {
            true
        }

        fn log(&self, record: &log::Record<'_>) {
            if record.target() == "pyroscope::upload_response" {
                *PREVIEW.lock().unwrap() = Some(record.args().to_string());
            }
        }

        fn flush(&self) {}
    }

    log::set_logger(&Capture).unwrap();
    log::set_max_level(log::LevelFilter::Debug);

    let server = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}/upload?key=private", server.local_addr().unwrap());
    let worker = thread::spawn(move || {
        let (mut stream, _) = server.accept().unwrap();
        // A second connection must fail so the next upload proves reuse.
        drop(server);
        stream
            .set_read_timeout(Some(Duration::from_secs(5)))
            .unwrap();
        let mut reader = BufReader::new(stream.try_clone().unwrap());
        let mut read_post = || {
            let mut lines = (&mut reader).lines();
            assert!(lines
                .next()
                .expect("expected another POST on the same socket")
                .unwrap()
                .starts_with("POST "));
            while !lines.next().unwrap().unwrap().is_empty() {}
        };
        read_post();
        let mut body = b"tenant limit exceeded\r\nretry later?key=private".to_vec();
        body.resize(32 * 1024, b'x');
        write!(
            stream,
            "HTTP/1.1 503 Service Unavailable\r\nContent-Length: {}\r\n\r\n",
            body.len()
        )
        .unwrap();
        stream.write_all(&body).unwrap();
        read_post();
        stream
            .write_all(b"HTTP/1.1 204 No Content\r\nConnection: close\r\n\r\n")
            .unwrap();
    });
    let client = reqwest::blocking::Client::builder()
        .no_proxy()
        .http1_only()
        .build()
        .unwrap();
    let error = send_upload(client.post(&url)).unwrap_err();
    send_upload(client.post(&url)).expect("reuse the connection after a 503");
    worker.join().unwrap();
    assert!(error.to_string().contains("503"));
    assert!(!error.to_string().contains("private"));

    let preview = PREVIEW.lock().unwrap().take();
    if std::env::var("PYROSCOPE_LOG_UPLOAD_RESPONSE").as_deref() == Ok("1")
        && log::STATIC_MAX_LEVEL >= log::Level::Debug
    {
        assert!(preview
            .unwrap()
            .contains(r"tenant limit exceeded\r\nretry later"));
    } else {
        assert!(
            preview.is_none(),
            "global DEBUG alone must not log response bodies"
        );
    }

    // The listener has been dropped, so this request fails during transport.
    let error = send_upload(client.post(&url)).unwrap_err();
    assert!(matches!(&error, crate::PyroscopeError::Reqwest(e) if e.url().is_none()));
    assert!(!error.to_string().contains("private"));
}

impl Session {
    /// Create a new Session
    /// # Example
    /// ```ignore
    /// let config = PyroscopeConfig::new("https://localhost:8080", "my-app", 100, "pyspy", "0.8.16");
    /// let report = vec![1, 2, 3];
    /// let until = 154065120;
    /// let session = Session::new(until, config, report)?;
    /// ```
    pub fn new(until: u64, config: PyroscopeConfig, batch: ReportBatch) -> Result<Self> {
        log::info!(target: LOG_TAG, "Creating Session");

        // get_time_range should be used with "from". We balance this by reducing
        // one upload interval (one bucket) from the returned range.
        let time_range = get_time_range(until, config.upload_interval)?;
        let bucket = time_range.until - time_range.from;

        Ok(Self {
            config,
            batch,
            from: time_range.from - bucket,
            until: time_range.until - bucket,
        })
    }

    fn push(mut self, client: &reqwest::blocking::Client, protobuf: &mut Vec<u8>) -> Result<()> {
        log::info!(target: LOG_TAG, "Sending Session: {} - {}", self.from, self.until);

        let url = upload_url(&self.config.url)?;
        let ReportBatch { profile_type, data } = self.batch;

        let raw_profile = match data {
            ReportData::RawPprof(pprof_bytes) => {
                if self.config.func.is_some() {
                    log::warn!(target: LOG_TAG, "report transform function is not supported with raw pprof backends (e.g. jemalloc)");
                }
                pprof_bytes
            }
            ReportData::Reports(reports) => encoding::encode_reports(
                reports,
                self.config.func,
                self.config.sample_rate,
                self.from * 1_000_000_000,
                (self.until - self.from) * 1_000_000_000,
            ),
        };

        let labels = labels_for_profile(&mut self.config, profile_type);
        let request = PushRequest {
            series: vec![RawProfileSeries {
                labels,
                samples: vec![RawSample {
                    raw_profile,
                    id: Uuid::new_v4().to_string(),
                }],
            }],
        };

        let body = gzip_push_request(request, protobuf)?;

        let mut req_builder = client
            .post(url)
            .header(
                "User-Agent",
                format!(
                    "pyroscope-rs/{}/{} reqwest",
                    self.config.spy_name, self.config.spy_version
                ),
            )
            .header("Content-Type", "application/proto")
            .header("Content-Encoding", "gzip");

        if let Some(basic_auth) = &self.config.basic_auth {
            req_builder = req_builder.basic_auth(&basic_auth.username, Some(&basic_auth.password));
        }
        if let Some(tenant_id) = &self.config.tenant_id {
            req_builder = req_builder.header("X-Scope-OrgID", tenant_id);
        }
        for (k, v) in &self.config.http_headers {
            req_builder = req_builder.header(k, v);
        }

        send_upload(req_builder.body(body))
    }
}

fn gzip_push_request(request: PushRequest, protobuf: &mut Vec<u8>) -> Result<Vec<u8>> {
    protobuf.clear();
    protobuf.reserve_exact(request.encoded_len());
    request.encode(&mut *protobuf).map_err(|error| {
        PyroscopeError::new_with_source("Failed to encode profile upload", error)
    })?;
    drop(request);

    let body = encoding::gzip(protobuf);
    if protobuf.capacity() > MAX_RETAINED_PROTOBUF_CAPACITY {
        *protobuf = Vec::new();
    } else {
        protobuf.clear();
    }
    Ok(body?)
}

fn upload_url(value: &str) -> Result<Url> {
    let mut url = Url::parse(value)?;
    if !matches!(url.scheme(), "http" | "https") {
        return Err(PyroscopeError::new(
            "Expected an HTTP(S) profile upload URL",
        ));
    }
    url.path_segments_mut()
        .map_err(|_| PyroscopeError::new("Expected an HTTP(S) profile upload URL"))?
        .push("push.v1.PusherService")
        .push("Push");
    Ok(url)
}

fn labels_for_profile(config: &mut PyroscopeConfig, profile_type: String) -> Vec<LabelPair> {
    let mut labels: Vec<LabelPair> = Vec::with_capacity(6 + config.tags.len());
    labels.push(LabelPair {
        name: LABEL_PROFILE_NAME.to_string(),
        value: profile_type,
    });
    for (name, value) in config.tags.drain() {
        if name != LABEL_PROFILE_NAME {
            labels.push(LabelPair { name, value });
        }
    }
    push_label_if_absent(&mut labels, LABEL_SERVICE_NAME, &config.application_name);
    push_label_if_absent(&mut labels, LABEL_SCOPE_NAME, SCOPE_NAME);
    push_label_if_absent(&mut labels, LABEL_SCOPE_VERSION, &config.spy_version);
    push_label_if_absent(&mut labels, LABEL_PROCESS_RUNTIME_NAME, "rust");
    if let Some(rustc_version) = rustc_version() {
        push_label_if_absent(&mut labels, LABEL_PROCESS_RUNTIME_VERSION, rustc_version);
    }

    labels
}

fn push_label_if_absent(labels: &mut Vec<LabelPair>, name: &str, value: &str) {
    if labels.iter().any(|label| label.name == name) {
        return;
    }
    labels.push(LabelPair {
        name: name.to_string(),
        value: value.to_string(),
    });
}

#[cfg(test)]
mod tests {
    use super::{
        gzip_push_request, upload_url, Message, PushRequest, RawProfileSeries, RawSample,
        MAX_RETAINED_PROTOBUF_CAPACITY,
    };
    use std::io::Read;

    #[test]
    fn upload_buffer_reuses_capacity_and_releases_large_profiles() {
        let request = |size| PushRequest {
            series: vec![RawProfileSeries {
                labels: Vec::new(),
                samples: vec![RawSample {
                    raw_profile: vec![42; size],
                    id: String::new(),
                }],
            }],
        };

        let mut buffer = Vec::new();
        gzip_push_request(request(8_192), &mut buffer).unwrap();
        let retained_capacity = buffer.capacity();
        assert!(retained_capacity >= 8_192);

        let expected = request(128);
        let body = gzip_push_request(expected.clone(), &mut buffer).unwrap();
        let mut decoded = Vec::new();
        flate2::read::GzDecoder::new(body.as_slice())
            .read_to_end(&mut decoded)
            .unwrap();
        assert_eq!(PushRequest::decode(decoded.as_slice()).unwrap(), expected);
        assert!(buffer.is_empty());
        assert_eq!(buffer.capacity(), retained_capacity);

        gzip_push_request(request(MAX_RETAINED_PROTOBUF_CAPACITY), &mut buffer).unwrap();
        assert_eq!(buffer.capacity(), 0);
    }

    #[test]
    fn upload_url_validates_the_scheme_and_preserves_the_configured_path() {
        assert!(upload_url("mailto:profiles@example.com").is_err());
        assert!(upload_url("file:///profiles").is_err());
        let url = upload_url("https://profiles.example/prefix?source=sdk").unwrap();
        assert_eq!(url.path(), "/prefix/push.v1.PusherService/Push");
        assert_eq!(url.query(), Some("source=sdk"));
    }
}
