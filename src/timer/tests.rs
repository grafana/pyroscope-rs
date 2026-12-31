use super::{Timer, TimerSignal};
use assert_matches::assert_matches;
use std::{
    sync::mpsc::{channel, Receiver},
    time::{Duration, Instant},
};

fn start(interval: Duration) -> (Timer, Receiver<TimerSignal>) {
    let mut timer = Timer::initialize(interval).unwrap();
    let (tx, rx) = channel();
    timer.attach_listener(tx).unwrap();
    (timer, rx)
}

fn stop(mut timer: Timer) {
    timer.drop_listeners().unwrap();
    timer.handle.unwrap().join().unwrap().unwrap();
}

fn wait(rx: &Receiver<TimerSignal>) -> Instant {
    let signal = rx.recv_timeout(Duration::from_secs(10)).unwrap();
    assert_matches!(signal, TimerSignal::NextSnapshot);
    Instant::now()
}

#[test]
fn timer_fires_within_the_first_interval_and_then_once_per_interval() {
    let slack = Duration::from_millis(500);
    // Fractional intervals are not rounded to whole seconds.
    let interval = Duration::from_millis(1500);
    let started = Instant::now();
    let (timer, rx) = start(interval);

    let first = wait(&rx);
    assert!(first - started < interval + slack);

    let third = {
        wait(&rx);
        wait(&rx)
    };
    stop(timer);
    let elapsed = third - first;
    assert!(elapsed > 2 * interval - slack, "{elapsed:?}");
    assert!(elapsed < 2 * interval + slack, "{elapsed:?}");
}

#[test]
fn timers_started_together_do_not_fire_together() {
    let started = Instant::now();
    let timers: Vec<_> = (0..16).map(|_| start(Duration::from_secs(2))).collect();
    let handles: Vec<_> = timers
        .into_iter()
        .map(|(timer, rx)| {
            std::thread::spawn(move || {
                let fired = wait(&rx) - started;
                stop(timer);
                fired
            })
        })
        .collect();
    let fired: Vec<Duration> = handles.into_iter().map(|h| h.join().unwrap()).collect();

    let spread = *fired.iter().max().unwrap() - *fired.iter().min().unwrap();
    // 16 uniform points all within a quarter of the range: p < 1e-7
    assert!(spread > Duration::from_millis(500), "{fired:?}");
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
#[test]
fn timer_closes_its_descriptors() {
    // Count descriptors in a separate process so parallel tests cannot change the count.
    const CHILD: &str = "PYROSCOPE_TIMER_DESCRIPTOR_TEST";
    if std::env::var_os(CHILD).is_none() {
        let output = std::process::Command::new(std::env::current_exe().unwrap())
            .arg("--exact")
            .arg(std::thread::current().name().unwrap())
            .env(CHILD, "1")
            .output()
            .unwrap();
        assert!(output.status.success(), "{output:?}");
        return;
    }

    let open_descriptor_count = || std::fs::read_dir("/dev/fd").unwrap().count();
    let before = open_descriptor_count();
    let (timer, rx) = start(Duration::from_secs(1));
    wait(&rx);
    stop(timer);
    assert_eq!(open_descriptor_count(), before);
}
