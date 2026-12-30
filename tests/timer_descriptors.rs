#![cfg(any(target_os = "linux", target_os = "macos"))]
//! Has its own test binary: it counts the open descriptors of the process.

use assert_matches::assert_matches;
use pyroscope::timer::{Timer, TimerSignal};
use std::{sync::mpsc::channel, time::Duration};

#[test]
fn timer_closes_its_descriptors() {
    let before = open_descriptor_count();

    let mut timer = Timer::initialize(Duration::from_secs(1)).unwrap();
    let (tx, rx) = channel();
    timer.attach_listener(tx).unwrap();
    let signal = rx.recv_timeout(Duration::from_secs(5)).unwrap();
    assert_matches!(signal, TimerSignal::NextSnapshot);

    timer.drop_listeners().unwrap();
    timer.handle.take().unwrap().join().unwrap().unwrap();
    assert_eq!(open_descriptor_count(), before);
}

fn open_descriptor_count() -> usize {
    std::fs::read_dir("/dev/fd").unwrap().count()
}
