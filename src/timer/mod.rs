/// A signal sent to the timer.
///
/// Either schedules another wake-up, or asks
/// the timer thread to terminate.
#[derive(Debug, Clone, Copy)]
pub(crate) enum TimerSignal {
    // Thread termination was requested.
    Terminate,
    // Take the next snapshot using the `Backend` now.
    NextSnapshot,
}

impl std::fmt::Display for TimerSignal {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            Self::Terminate => write!(f, "Terminate"),
            Self::NextSnapshot => write!(f, "NextSnapshot"),
        }
    }
}

// Possibly: ios, netbsd, openbsd, freebsd
#[cfg(target_os = "macos")]
mod kqueue;

#[cfg(target_os = "macos")]
pub(crate) use kqueue::Timer;

// Possibly: android
#[cfg(target_os = "linux")]
mod epoll;
#[cfg(target_os = "linux")]
pub(crate) use epoll::Timer;

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
mod sleep;
#[cfg(not(any(target_os = "linux", target_os = "macos")))]
pub(crate) use sleep::Timer;

#[cfg(test)]
mod tests;
