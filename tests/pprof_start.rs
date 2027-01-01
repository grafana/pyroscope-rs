#![cfg(feature = "backend-pprof-rs")]
//! Has its own test binary: a process can have only one pprof-rs profiler.

use std::{
    hint::black_box,
    time::{Duration, Instant},
};

use prost::Message;
use pyroscope::{
    backend::{pprof_backend, BackendConfig, PprofConfig},
    encode::gen::google::Profile,
    pyroscope::PyroscopeAgentBuilder,
};

#[allow(dead_code)]
#[path = "support/push_receiver.rs"]
mod push_receiver;

fn burn(duration: Duration) {
    let start = Instant::now();
    while start.elapsed() < duration {
        black_box(());
    }
}

#[test]
fn first_profile_has_no_samples_from_before_start() {
    let before_start = Duration::from_secs(1);
    let receiver = push_receiver::PushReceiver::start();
    let agent = PyroscopeAgentBuilder::new(
        &receiver.url,
        "pprof-start-test",
        100,
        "test-rs",
        "1",
        pprof_backend(PprofConfig::default(), BackendConfig::default()),
    )
    // Only `stop()` uploads.
    .upload_interval(Duration::from_secs(24 * 3600))
    .build()
    .unwrap();
    burn(before_start);

    let agent = agent.start().unwrap();
    burn(Duration::from_millis(300));
    drop(agent.stop().unwrap());

    let captured = receiver.finish();
    let p = Profile::decode(captured.request.series[0].samples[0].raw_profile.as_slice()).unwrap();
    let cpu: i64 = p.sample.iter().map(|sample| sample.value[0]).sum();
    let cpu = Duration::from_nanos(cpu as u64);
    assert!(cpu > Duration::ZERO, "no samples after the start");
    assert!(
        cpu < before_start,
        "{cpu:?} of CPU time in a profile of {:?}",
        Duration::from_nanos(p.duration_nanos as u64)
    );
}
