use assert_matches::assert_matches;
use pyroscope::timer::{Timer, TimerSignal};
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
    let (_timer, rx) = start(interval);

    let first = wait(&rx);
    assert!(first - started < interval + slack);

    let third = {
        wait(&rx);
        wait(&rx)
    };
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
                drop(timer);
                fired
            })
        })
        .collect();
    let fired: Vec<Duration> = handles.into_iter().map(|h| h.join().unwrap()).collect();

    let spread = *fired.iter().max().unwrap() - *fired.iter().min().unwrap();
    // 16 uniform points all within a quarter of the range: p < 1e-7
    assert!(spread > Duration::from_millis(500), "{fired:?}");
}
