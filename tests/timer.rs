use assert_matches::assert_matches;
use pyroscope::timer::{Timer, TimerSignal};
use std::time::Duration;

#[test]
fn test_timer() {
    // This integration test runs alone in its process.
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    let before = open_descriptor_count();

    // Initialize Timer
    let mut timer = Timer::initialize(Duration::from_secs(2)).unwrap();

    // Attach a listener
    let (tx, rx) = std::sync::mpsc::channel();
    timer.attach_listener(tx).unwrap();

    let planned = rx.recv_timeout(Duration::from_secs(5)).unwrap();
    assert_matches!(planned, TimerSignal::NextSnapshot(planned) => {
        // Get current time
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();

        assert!(planned.abs_diff(now) < 5);
        assert_eq!(planned % 2, 0);
    });

    timer.drop_listeners().unwrap();
    timer.handle.take().unwrap().join().unwrap().unwrap();
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    assert_eq!(open_descriptor_count(), before);
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
fn open_descriptor_count() -> usize {
    std::fs::read_dir("/dev/fd").unwrap().count()
}
