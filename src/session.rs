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
    Result,
};
use prost::Message;
use reqwest::Url;
use uuid::Uuid;

mod encoding;

const LOG_TAG: &str = "Pyroscope::Session";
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

impl SessionManager {
    /// Create a new SessionManager.
    ///
    /// Enable debug logging for `pyroscope::upload_response` only when diagnosing
    /// a trusted server. Its response may contain sensitive request details.
    pub fn new() -> Result<Self> {
        log::info!(target: LOG_TAG, "Creating SessionManager");

        // Create a channel for sending and receiving sessions
        let (tx, rx): (SyncSender<SessionSignal>, Receiver<SessionSignal>) = sync_channel(10);

        // Create a thread for the SessionManager
        let handle = Some(thread::spawn(move || {
            log::trace!(target: LOG_TAG, "Started");
            let client = reqwest::blocking::Client::new();
            while let Ok(signal) = rx.recv() {
                match signal {
                    SessionSignal::Session(session) => {
                        // Send the session
                        // Matching is done here (instead of ?) to avoid breaking
                        // the SessionManager thread if the server is not available.
                        match (*session).push(&client) {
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
        let summary = format!("Pyroscope upload returned HTTP {}", status.as_u16());
        if log::log_enabled!(target: "pyroscope::upload_response", log::Level::Debug) {
            if let Some(detail) = response_preview(response) {
                log::debug!(target: "pyroscope::upload_response", "{summary}: {detail}");
            }
        }
        return Err(crate::PyroscopeError::AdHoc(summary));
    }

    _ = response.copy_to(&mut std::io::sink());
    Ok(())
}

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
fn upload_errors_omit_reflected_secrets_and_request_urls() {
    use std::io::{Read, Write};
    use std::net::TcpListener;

    let server = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}/upload?key=private", server.local_addr().unwrap());
    let worker = thread::spawn(move || {
        let (mut stream, _) = server.accept().unwrap();
        stream
            .set_read_timeout(Some(Duration::from_secs(5)))
            .unwrap();
        let mut request = [0; 1024];
        assert!(stream.read(&mut request).unwrap() > 0);
        let body = b"tenant limit exceeded\r\nretry later?key=private";
        write!(
            stream,
            "HTTP/1.1 503 Service Unavailable\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
            body.len()
        )
        .unwrap();
        stream.write_all(body).unwrap();
    });
    let client = reqwest::blocking::Client::builder()
        .no_proxy()
        .build()
        .unwrap();
    let error = send_upload(client.post(&url)).unwrap_err();
    worker.join().unwrap();
    assert!(error.to_string().contains("503"));
    assert!(!error.to_string().contains("private"));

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

    fn push(self, client: &reqwest::blocking::Client) -> Result<()> {
        log::info!(target: LOG_TAG, "Sending Session: {} - {}", self.from, self.until);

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

        let labels = labels_for_profile(&self.config, profile_type);
        let request = PushRequest {
            series: vec![RawProfileSeries {
                labels,
                samples: vec![RawSample {
                    raw_profile,
                    id: Uuid::new_v4().to_string(),
                }],
            }],
        };

        // Release both source buffers before waiting for the HTTP response.
        let body = {
            let protobuf = request.encode_to_vec();
            drop(request);
            encoding::gzip(&protobuf)?
        };

        let mut url = Url::parse(&self.config.url)?;
        url.path_segments_mut()
            .unwrap()
            .push("push.v1.PusherService")
            .push("Push");

        let mut req_builder = client
            .post(url.as_str())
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
            req_builder = req_builder.basic_auth(
                basic_auth.username.clone(),
                Some(basic_auth.password.clone()),
            );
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

fn labels_for_profile(config: &PyroscopeConfig, profile_type: String) -> Vec<LabelPair> {
    let mut labels: Vec<LabelPair> = Vec::with_capacity(6 + config.tags.len());
    labels.push(LabelPair {
        name: LABEL_PROFILE_NAME.to_string(),
        value: profile_type,
    });
    for (k, v) in &config.tags {
        if k == LABEL_PROFILE_NAME {
            continue;
        }
        labels.push(LabelPair {
            name: k.clone(),
            value: v.clone(),
        })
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
