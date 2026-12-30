use std::{
    fmt,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

use crate::{error::Result, PyroscopeError};

/// Error Wrapper for libc return. Only check for errors.
pub fn check_err<T: Ord + Default>(num: T) -> Result<T> {
    if num < T::default() {
        return Err(PyroscopeError::from(std::io::Error::last_os_error()));
    }
    Ok(num)
}

#[cfg(test)]
mod check_err_tests {
    use crate::utils::check_err;

    #[test]
    fn check_err_success() {
        assert_eq!(check_err(1).unwrap(), 1)
    }

    #[test]
    fn check_err_error() {
        assert!(check_err(-1).is_err())
    }
}

#[derive(Debug, Eq, PartialEq, Hash, Clone)]
pub struct ThreadId {
    pthread: libc::pthread_t,
}

// SAFETY: pthread_t is an opaque thread identifier used as a handle,
// never dereferenced. On musl it's *mut c_void, on glibc it's c_ulong.
unsafe impl Send for ThreadId {}
unsafe impl Sync for ThreadId {}

impl From<libc::pthread_t> for ThreadId {
    fn from(value: libc::pthread_t) -> Self {
        Self { pthread: value }
    }
}
impl ThreadId {
    pub fn pthread_self() -> Self {
        Self {
            pthread: unsafe { libc::pthread_self() },
        }
    }
}

impl fmt::Display for ThreadId {
    #[cfg(target_env = "musl")]
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", { self.pthread as libc::uintptr_t })
    }
    #[cfg(not(target_env = "musl"))]
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", { self.pthread })
    }
}

/// Unix timestamp in nanoseconds. Times before the epoch are reported as 0.
pub(crate) fn unix_nanos(time: SystemTime) -> u64 {
    time.duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos() as u64
}

/// The same moment on the wall clock and on the monotonic clock
#[derive(Debug, Clone, Copy)]
pub(crate) struct Moment {
    pub(crate) wall: SystemTime,
    monotonic: Instant,
}

impl Moment {
    pub(crate) fn now() -> Self {
        Self {
            wall: SystemTime::now(),
            monotonic: Instant::now(),
        }
    }

    /// Wall-clock start of the interval from `start` to `self`.
    ///
    /// Normally `start.wall`, so that consecutive intervals are contiguous. If
    /// the wall clock was set in between, the start is derived from the
    /// monotonic clock instead: the interval keeps its real duration.
    pub(crate) fn interval_start(&self, start: &Moment) -> SystemTime {
        // Well above the slewing by NTP within an upload interval.
        const CLOCK_STEP: Duration = Duration::from_secs(1);

        let duration = self.monotonic.saturating_duration_since(start.monotonic);
        let measured = self.wall.checked_sub(duration).unwrap_or(UNIX_EPOCH);
        let difference = match measured.duration_since(start.wall) {
            Ok(difference) => difference,
            Err(error) => error.duration(),
        };
        if start.wall <= self.wall && difference < CLOCK_STEP {
            start.wall
        } else {
            measured
        }
    }
}

/// Random delay before the first snapshot, uniformly distributed over
/// `[1ms, interval)`.
///
/// Later snapshots follow at a fixed `interval`, so this delay is the phase of
/// the upload cycle. Randomizing it keeps processes that start together from
/// uploading together for as long as they live.
pub(crate) fn random_initial_delay(interval: Duration) -> Duration {
    // Version 4 UUIDs come from the OS random source; the low 32 bits hold no
    // version or variant bits.
    let random = uuid::Uuid::new_v4().as_u128() as u32;
    let fraction = f64::from(random) / (f64::from(u32::MAX) + 1.0);
    // The timers have millisecond resolution at best, and zero disarms a timerfd.
    interval.mul_f64(fraction).max(Duration::from_millis(1))
}

#[cfg(test)]
mod time_tests {
    use super::{random_initial_delay, unix_nanos, Moment};
    use std::{
        collections::HashSet,
        time::{Duration, Instant, SystemTime, UNIX_EPOCH},
    };

    #[test]
    fn unix_nanos_keeps_sub_second_precision() {
        let time = UNIX_EPOCH + Duration::new(1644194479, 123_456_789);
        assert_eq!(unix_nanos(time), 1_644_194_479_123_456_789);
        assert_eq!(unix_nanos(UNIX_EPOCH - Duration::from_secs(1)), 0);
    }

    #[test]
    fn interval_start_survives_clock_steps() {
        let duration = Duration::from_secs(10);
        let start = Moment {
            wall: UNIX_EPOCH + Duration::new(1_644_194_479, 123_456_789),
            monotonic: Instant::now(),
        };
        let end = |wall: SystemTime| Moment {
            wall,
            monotonic: start.monotonic + duration,
        };
        let hour = Duration::from_secs(3600);

        // A slewed clock must not open a gap to the previous interval.
        for wall in [
            start.wall + duration,
            start.wall + duration + Duration::from_millis(5),
            start.wall + duration - Duration::from_millis(5),
        ] {
            assert_eq!(end(wall).interval_start(&start), start.wall);
        }
        for wall in [start.wall + duration + hour, start.wall + duration - hour] {
            assert_eq!(end(wall).interval_start(&start), wall - duration);
        }

        // A small step back within a short interval must not turn it around.
        let short = Duration::from_millis(100);
        let end = Moment {
            wall: start.wall - Duration::from_millis(400),
            monotonic: start.monotonic + short,
        };
        assert_eq!(end.interval_start(&start), end.wall - short);
    }

    #[test]
    fn random_initial_delay_spreads_over_the_interval() {
        let interval = Duration::from_secs(10);
        let delays: Vec<Duration> = (0..1000).map(|_| random_initial_delay(interval)).collect();
        assert!(delays
            .iter()
            .all(|d| *d >= Duration::from_millis(1) && *d < interval));
        // Every one-second slice of the interval gets some of the load.
        let slices: HashSet<u64> = delays.iter().map(Duration::as_secs).collect();
        assert_eq!(slices.len(), 10);
    }
}

pub(crate) fn rustc_version() -> Option<&'static str> {
    option_env!("PYROSCOPE__RUSTC_VERSION")
}

#[cfg(test)]
mod rustc_version_tests {

    #[test]
    fn rustc_version_verify() {
        let version = super::rustc_version().expect("build.rs provided COMPILER_VERSION");
        // println!("{}", version); // "rustc 1.96.0 (ac68faa20 2026-05-25)"
        let fields: Vec<_> = version.split(" ").collect();
        let compiler = fields[0];
        let version = fields[1];
        assert_eq!("rustc", compiler);
        assert_eq!(3, version.split(".").count());
    }
}
