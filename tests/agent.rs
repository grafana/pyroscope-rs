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
    use pyroscope::{
        backend::{Backend, BackendImpl, ReportBatch},
        pyroscope::PyroscopeAgentBuilder,
        PyroscopeError, Result,
    };
    use std::{
        sync::{
            atomic::{AtomicBool, Ordering},
            mpsc, Arc,
        },
        thread,
        time::Duration,
    };

    struct FailingBackend(Arc<AtomicBool>);

    impl Backend for FailingBackend {
        fn initialize(&mut self) -> Result<()> {
            Ok(())
        }

        fn shutdown(self: Box<Self>) -> Result<()> {
            self.0.store(true, Ordering::Relaxed);
            Ok(())
        }

        fn report(&mut self) -> Result<ReportBatch> {
            Err(PyroscopeError::new("backend report failed"))
        }
    }

    let shutdown = Arc::new(AtomicBool::new(false));
    let agent = PyroscopeAgentBuilder::new(
        "http://localhost:4040",
        "stop-test",
        100,
        "test",
        "0",
        BackendImpl::new(Box::new(FailingBackend(shutdown.clone()))),
    )
    .upload_interval(Duration::from_secs(1))
    .build()
    .unwrap()
    .start()
    .unwrap();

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
    assert!(error.to_string().contains("backend report failed"));
    assert!(shutdown.load(Ordering::Relaxed));
}
