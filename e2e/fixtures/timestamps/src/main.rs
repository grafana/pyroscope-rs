//! One instance of the profiled application for TestProfileTimestamps.
//!
//! Profiles its own CPU usage and prints the wall clock around the start of
//! collection. The Go harness starts several instances and owns all assertions.

use std::{
    env,
    hint::black_box,
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

use pyroscope::{
    backend::{pprof_backend, BackendConfig, PprofConfig},
    pyroscope::PyroscopeAgentBuilder,
};

fn main() {
    let var = |name: &str| env::var(name).unwrap_or_else(|_| panic!("{name} is not set"));
    let millis = |name: &str| Duration::from_millis(var(name).parse().unwrap());
    let workload = match var("WORKLOAD").as_str() {
        "a" => timestamps_workload_a,
        "b" => timestamps_workload_b,
        other => panic!("unknown workload {other}"),
    };
    let run_for = millis("RUN_FOR_MS");

    let before = unix_nanos();
    let mut builder = PyroscopeAgentBuilder::new(
        var("PYROSCOPE_TEST_URL"),
        var("PYROSCOPE_TEST_SERVICE"),
        100,
        "pyroscope-rs",
        env!("CARGO_PKG_VERSION"),
        pprof_backend(PprofConfig::default(), BackendConfig::default()),
    );
    // Without the variable the SDK default applies.
    if env::var_os("UPLOAD_INTERVAL_MS").is_some() {
        builder = builder.upload_interval(millis("UPLOAD_INTERVAL_MS"));
    }
    let agent = builder.build().expect("build agent");
    let agent = agent.start().expect("start agent");
    println!("collecting {before} {}", unix_nanos());

    let started = Instant::now();
    while started.elapsed() < run_for {
        workload();
        thread::sleep(Duration::from_millis(10));
    }
    agent.stop().expect("upload the last profile").shutdown();
}

fn unix_nanos() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos()
}

// The instances differ only in the name of the busy function, so each profile
// in the merged query result can be traced to its instance.
#[inline(never)]
fn timestamps_workload_a() {
    burn();
    black_box("a");
}

#[inline(never)]
fn timestamps_workload_b() {
    burn();
    black_box("b");
}

#[inline(always)]
fn burn() {
    let started = Instant::now();
    let mut n = 0u64;
    while started.elapsed() < Duration::from_millis(10) {
        for _ in 0..1000 {
            n = black_box(n.wrapping_mul(31).wrapping_add(7));
        }
    }
}
