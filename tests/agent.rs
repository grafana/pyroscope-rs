use pyroscope::pyroscope::PyroscopeConfig;

#[test]
fn test_config_new() {
    let config = PyroscopeConfig::new("http://localhost:8080", "myapp", 100, "testspy", "1.2.3");
    assert_eq!(config.url, "http://localhost:8080");
    assert_eq!(config.application_name, "myapp");
    assert_eq!(config.sample_rate, 100u32);
    assert_eq!(config.tags.len(), 0);
}

#[test]
fn test_config_constructor_values() {
    let config = PyroscopeConfig::new("http://localhost:8080", "myapp", 10, "testspy", "1.2.3");
    assert_eq!(config.sample_rate, 10u32);
    assert_eq!(config.spy_name, "testspy");
    assert_eq!(config.spy_version, "1.2.3");
}

#[test]
fn test_config_tags_empty() {
    let config = PyroscopeConfig::new("http://localhost:8080", "myapp", 100, "testspy", "1.2.3");
    assert_eq!(config.tags.len(), 0);
}

#[test]
fn test_config_tags() {
    let config = PyroscopeConfig::new("http://localhost:8080", "myapp", 100, "testspy", "1.2.3")
        .tags([("tag", "value")].to_vec());
    assert_eq!(config.tags.len(), 1);
    assert_eq!(config.tags.get("tag"), Some(&"value".to_owned()));
}

#[test]
fn test_config_tags_multiple() {
    let config = PyroscopeConfig::new("http://localhost:8080", "myapp", 100, "testspy", "1.2.3")
        .tags([("tag1", "value1"), ("tag2", "value2")].to_vec());
    assert_eq!(config.tags.len(), 2);
    assert_eq!(config.tags.get("tag1"), Some(&"value1".to_owned()));
    assert_eq!(config.tags.get("tag2"), Some(&"value2".to_owned()));
}

#[test]
fn stopping_after_report_failure_returns_the_error_and_cleans_up() {
    check_failed_report(false, "backend report failed");
}

#[test]
fn stopping_after_report_panic_shuts_down_with_live_tag_wrappers() {
    check_failed_report(true, "Profiler worker panicked");
}

fn check_failed_report(panic_on_report: bool, expected_error: &str) {
    use pyroscope::{
        backend::{Backend, BackendImpl, ReportBatch},
        pyroscope::PyroscopeAgentBuilder,
        PyroscopeError, Result,
    };
    use std::{
        sync::{
            atomic::{AtomicUsize, Ordering},
            mpsc, Arc,
        },
        thread,
        time::Duration,
    };

    struct FailingBackend {
        shutdowns: Arc<AtomicUsize>,
        panic_on_report: bool,
    }

    impl Backend for FailingBackend {
        fn initialize(&mut self) -> Result<()> {
            Ok(())
        }

        fn shutdown(self: Box<Self>) -> Result<()> {
            self.shutdowns.fetch_add(1, Ordering::Relaxed);
            Ok(())
        }

        fn report(&mut self) -> Result<ReportBatch> {
            if self.panic_on_report {
                panic!("backend report panicked");
            }
            Err(PyroscopeError::new("backend report failed"))
        }
    }

    let shutdowns = Arc::new(AtomicUsize::new(0));
    let agent = PyroscopeAgentBuilder::new(
        "http://localhost:4040",
        "stop-test",
        100,
        "test",
        "0",
        BackendImpl::new(Box::new(FailingBackend {
            shutdowns: shutdowns.clone(),
            panic_on_report,
        })),
    )
    .upload_interval(Duration::from_secs(1))
    .build()
    .unwrap()
    .start()
    .unwrap();

    let (add_tag, remove_tag) = agent.tag_wrapper();
    let (tx, rx) = mpsc::channel();
    let worker = thread::spawn(move || {
        let result = agent.stop().map(|ready| ready.shutdown());
        tx.send(result).unwrap();
    });
    let error = rx
        .recv_timeout(Duration::from_secs(10))
        .expect("stop should return after the worker exits")
        .unwrap_err();
    worker.join().unwrap();
    assert!(error.to_string().contains(expected_error), "{error}");
    assert_eq!(shutdowns.load(Ordering::Relaxed), 1);
    assert!(add_tag("key".into(), "value".into()).is_err());
    assert!(remove_tag("key".into(), "value".into()).is_err());
}
