use super::TimerSignal;
use crate::{
    utils::{check_err, random_initial_delay},
    PyroscopeError, Result,
};

use std::sync::{
    mpsc::{channel, Sender},
    Arc, Mutex,
};
use std::{
    os::fd::{AsRawFd, FromRawFd, OwnedFd},
    thread::{self, JoinHandle},
    time::Duration,
};

const LOG_TAG: &str = "Pyroscope::Timer";

/// A thread that sends a notification once per interval
///
/// Timer will send an event to attached listeners (mpsc::Sender) once per
/// interval. The first event comes after a random part of the interval, so
/// processes that start together do not fire together.
///
/// The Timer thread will run continously until all Senders are dropped.
/// The Timer thread will be joined when all Senders are dropped.

#[derive(Debug)]
pub(crate) struct Timer {
    /// A vector to store listeners
    txs: Arc<Mutex<Vec<Sender<TimerSignal>>>>,

    /// Thread handle
    pub(crate) handle: Option<JoinHandle<Result<()>>>,
}

impl Timer {
    /// Initialize Timer and run a thread to send events to attached listeners
    /// once per `interval`, which is at least one second
    pub(crate) fn initialize(interval: Duration) -> Result<Self> {
        log::info!(target: LOG_TAG, "Initializing Timer");

        let cycle = interval.max(Duration::from_secs(1));

        let txs = Arc::new(Mutex::new(Vec::new()));

        // Add a dummy tx so the below thread does not terminate early
        let (tx, _rx) = channel();
        txs.lock()?.push(tx);

        let timer_fd = Timer::set_timerfd(cycle)?;
        let epoll_fd = Timer::create_epollfd(&timer_fd)?;

        let handle = Some({
            let txs = txs.clone();
            thread::spawn(move || {
                loop {
                    // Exit thread if there are no listeners
                    if txs.lock()?.is_empty() {
                        log::info!(target: LOG_TAG, "Timer thread terminated");

                        return Ok::<_, PyroscopeError>(());
                    }

                    // Wait for the next event
                    let res = Timer::epoll_wait(&timer_fd, &epoll_fd);
                    if matches!(&res, Err(PyroscopeError::Io(err)) if err.kind() == std::io::ErrorKind::Interrupted)
                    {
                        continue;
                    }
                    res?;

                    log::trace!(target: LOG_TAG, "Timer fired");

                    // Iterate through Senders
                    txs.lock()?.iter().for_each(|tx| {
                        // Send event to attached Sender
                        match tx.send(TimerSignal::NextSnapshot) {
                            Ok(_) => {
                                log::trace!(target: LOG_TAG, "Sent event to listener @ {:?}", tx)
                            }
                            Err(_e) => {} // There could be a less confusing message, or this
                                          // refactored to avoid a first sender
                                          //log::warn!(
                                          //target: LOG_TAG,
                                          //"Failed to send event to listener @ {:?} - {}",
                                          //&tx,
                                          //e
                                          //),
                        }
                    });
                }
            })
        });

        Ok(Self { handle, txs })
    }

    /// create and set a timer file descriptor
    fn set_timerfd(cycle: Duration) -> Result<OwnedFd> {
        // System time changes must not move the upload cycle.
        let clockid: libc::clockid_t = libc::CLOCK_MONOTONIC;
        // Non-blocking file descriptor
        let clock_flags = libc::TFD_NONBLOCK | libc::TFD_CLOEXEC;

        let tfd = timerfd_create(clockid, clock_flags)?;

        let first_fire = random_initial_delay(cycle);

        // new_value sets the Timer
        let mut new_value = libc::itimerspec {
            it_interval: libc::timespec {
                tv_sec: cycle.as_secs() as libc::c_long,
                tv_nsec: cycle.subsec_nanos() as libc::c_long,
            },
            it_value: libc::timespec {
                tv_sec: first_fire.as_secs() as libc::c_long,
                tv_nsec: first_fire.subsec_nanos() as libc::c_long,
            },
        };

        // Empty itimerspec object
        let mut old_value = libc::itimerspec {
            it_interval: libc::timespec {
                tv_sec: 0,
                tv_nsec: 0,
            },
            it_value: libc::timespec {
                tv_sec: 0,
                tv_nsec: 0,
            },
        };

        // it_value is relative to now
        let set_flags = 0;

        // Set the timer
        timerfd_settime(tfd.as_raw_fd(), set_flags, &mut new_value, &mut old_value)?;

        // Return file descriptor
        Ok(tfd)
    }

    /// Create a new epoll file descriptor and add the timer to its interests
    fn create_epollfd(timer_fd: &OwnedFd) -> Result<OwnedFd> {
        let epoll_fd = epoll_create1(libc::EPOLL_CLOEXEC)?;

        // event to pull
        let mut event = libc::epoll_event {
            events: libc::EPOLLIN as u32,
            u64: 1,
        };

        let epoll_flags = libc::EPOLL_CTL_ADD;

        // add event to the epoll
        epoll_ctl(
            epoll_fd.as_raw_fd(),
            epoll_flags,
            timer_fd.as_raw_fd(),
            &mut event,
        )?;

        // return epoll fd
        Ok(epoll_fd)
    }

    /// Wait for an event on the epoll file descriptor
    fn epoll_wait(timer_fd: &OwnedFd, epoll_fd: &OwnedFd) -> Result<()> {
        let mut event = libc::epoll_event { events: 0, u64: 0 };

        // SAFETY: event has storage for the one event requested.
        unsafe {
            epoll_wait(epoll_fd.as_raw_fd(), &mut event, 1, -1)?;
        }

        // read the value from the timerfd. This is required to re-arm the timer.
        let mut buffer: u64 = 0;
        let bufptr: *mut _ = &mut buffer;
        unsafe {
            read(timer_fd.as_raw_fd(), bufptr as *mut libc::c_void, 8)?;
        }

        Ok(())
    }

    /// Attach an mpsc::Sender to Timer
    ///
    /// Timer will dispatch an event to all attached senders once per interval
    pub(crate) fn attach_listener(&mut self, tx: Sender<TimerSignal>) -> Result<()> {
        // Push Sender to a Vector of Sender(s)
        let txs = Arc::clone(&self.txs);
        txs.lock()?.push(tx);

        Ok(())
    }

    /// Clear the listeners (txs) from Timer. This will shutdown the Timer thread
    pub(crate) fn drop_listeners(&mut self) -> Result<()> {
        let txs = Arc::clone(&self.txs);
        txs.lock()?.clear();

        Ok(())
    }
}

// Wrapper for libc functions.
//
// Error wrapper for some libc functions used by the library. This only does
// Error (-1 return) wrapping. Alternatively, the nix crate could be used
// instead of expanding this wrappers (if more functions and types are used
// from libc)

// libc::timerfd wrapper
fn timerfd_create(clockid: libc::clockid_t, clock_flags: libc::c_int) -> Result<OwnedFd> {
    let fd = check_err(unsafe { libc::timerfd_create(clockid, clock_flags) })?;
    // SAFETY: timerfd_create returned a new, valid descriptor on success.
    Ok(unsafe { OwnedFd::from_raw_fd(fd) })
}

/// libc::timerfd_settime wrapper
fn timerfd_settime(
    timer_fd: i32,
    set_flags: libc::c_int,
    new_value: &mut libc::itimerspec,
    old_value: &mut libc::itimerspec,
) -> Result<()> {
    check_err(unsafe { libc::timerfd_settime(timer_fd, set_flags, new_value, old_value) })?;
    Ok(())
}

/// libc::epoll_create1 wrapper
fn epoll_create1(epoll_flags: libc::c_int) -> Result<OwnedFd> {
    let fd = check_err(unsafe { libc::epoll_create1(epoll_flags) })?;
    // SAFETY: epoll_create1 returned a new, valid descriptor on success.
    Ok(unsafe { OwnedFd::from_raw_fd(fd) })
}

/// libc::epoll_ctl wrapper
fn epoll_ctl(
    epoll_fd: i32,
    epoll_flags: libc::c_int,
    timer_fd: i32,
    event: &mut libc::epoll_event,
) -> Result<()> {
    check_err(unsafe { libc::epoll_ctl(epoll_fd, epoll_flags, timer_fd, event) })?;
    Ok(())
}

/// libc::epoll_wait wrapper
///
/// # Safety
/// This function is a wrapper for libc::epoll_wait.
unsafe fn epoll_wait(
    epoll_fd: i32,
    events: *mut libc::epoll_event,
    maxevents: libc::c_int,
    timeout: libc::c_int,
) -> Result<()> {
    check_err(libc::epoll_wait(epoll_fd, events, maxevents, timeout))?;
    Ok(())
}

/// libc::read wrapper
///
/// # Safety
/// This function is a wrapper for libc::read.
unsafe fn read(timer_fd: i32, bufptr: *mut libc::c_void, count: libc::size_t) -> Result<()> {
    check_err(libc::read(timer_fd, bufptr, count))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use claims::assert_ok;

    #[test]
    fn timer_descriptors_are_close_on_exec() {
        let timer = Timer::set_timerfd(Duration::from_secs(1)).unwrap();
        let epoll = Timer::create_epollfd(&timer).unwrap();
        for fd in [&timer, &epoll] {
            // SAFETY: Both descriptors remain open and F_GETFD takes no argument.
            let flags = unsafe { libc::fcntl(fd.as_raw_fd(), libc::F_GETFD) };
            assert!(flags >= 0);
            assert_ne!(flags & libc::FD_CLOEXEC, 0);
        }
    }

    #[test]
    fn test_timerfd_create() {
        let timer_fd = timerfd_create(libc::CLOCK_REALTIME, libc::TFD_NONBLOCK).unwrap();
        assert!(timer_fd.as_raw_fd() >= 0);
    }

    #[test]
    fn test_timerfd_settime() {
        let mut new_value = libc::itimerspec {
            it_interval: libc::timespec {
                tv_sec: 10,
                tv_nsec: 0,
            },
            it_value: libc::timespec {
                tv_sec: 0,
                tv_nsec: 0,
            },
        };

        let mut old_value = libc::itimerspec {
            it_interval: libc::timespec {
                tv_sec: 0,
                tv_nsec: 0,
            },
            it_value: libc::timespec {
                tv_sec: 0,
                tv_nsec: 0,
            },
        };

        let timer_fd = timerfd_create(libc::CLOCK_REALTIME, libc::TFD_NONBLOCK).unwrap();
        assert_ok!(timerfd_settime(
            timer_fd.as_raw_fd(),
            libc::TFD_TIMER_ABSTIME,
            &mut new_value,
            &mut old_value,
        ));
    }

    #[test]
    fn test_epoll_create1() {
        let epoll_fd = epoll_create1(0).unwrap();
        assert!(epoll_fd.as_raw_fd() >= 0);
    }

    #[test]
    fn test_epoll_ctl() {
        let mut event = libc::epoll_event {
            events: libc::EPOLLIN as u32,
            u64: 1,
        };

        let epoll_fd = epoll_create1(0).unwrap();
        let timer_fd = timerfd_create(libc::CLOCK_REALTIME, libc::TFD_NONBLOCK).unwrap();
        assert_ok!(epoll_ctl(
            epoll_fd.as_raw_fd(),
            libc::EPOLL_CTL_ADD,
            timer_fd.as_raw_fd(),
            &mut event
        ));
    }

    #[test]
    fn test_epoll_wait() {
        let mut event = libc::epoll_event {
            events: libc::EPOLLIN as u32,
            u64: 1,
        };

        let epoll_fd = epoll_create1(0).unwrap();
        let timer_fd = timerfd_create(libc::CLOCK_REALTIME, libc::TFD_NONBLOCK).unwrap();
        epoll_ctl(
            epoll_fd.as_raw_fd(),
            libc::EPOLL_CTL_ADD,
            timer_fd.as_raw_fd(),
            &mut event,
        )
        .unwrap();

        // SAFETY: event has storage for the one event requested.
        assert_ok!(unsafe { epoll_wait(epoll_fd.as_raw_fd(), &mut event, 1, 1) });
    }
}
