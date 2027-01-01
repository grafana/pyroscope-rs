#![allow(clippy::module_inception)]

use crate::error::{PyroscopeError, Result};
use std::{
    fmt::Debug,
    sync::{Arc, Mutex},
};

use super::{ReportBatch, ThreadTag};

/// Backend Config
#[derive(Debug, Copy, Clone, Default)]
pub struct BackendConfig {
    pub report_thread_id: bool,
    pub report_thread_name: bool,
    pub report_pid: bool,
}

/// Backend Trait
pub trait Backend: Send {
    /// Initialize the backend.
    fn initialize(&mut self) -> Result<()>;
    /// Drop the backend.
    fn shutdown(self: Box<Self>) -> Result<()>;
    /// Generate profiling report
    fn report(&mut self) -> Result<ReportBatch>;
    /// Discard the samples collected so far. The agent calls this when it
    /// starts, so that the first report has no samples from before that.
    /// Backends that do not implement it keep them.
    fn discard_samples(&mut self) -> Result<()> {
        Ok(())
    }
    /// Add a thread tag. Backends without thread-tag support ignore it.
    fn add_tag(&self, _tag: ThreadTag) -> Result<()> {
        Ok(())
    }
    /// Remove a thread tag. Backends without thread-tag support ignore it.
    fn remove_tag(&self, _tag: ThreadTag) -> Result<()> {
        Ok(())
    }
}

/// Marker struct for Empty BackendImpl
#[derive(Debug)]
pub struct BackendBare;

/// Marker struct for Uninitialized Backend
#[derive(Debug)]
pub struct BackendUninitialized;

/// Marker struct for Initialized Backend
#[derive(Debug)]
pub struct BackendReady;

/// Backend State Trait
pub trait BackendState {}
impl BackendState for BackendBare {}
impl BackendState for BackendUninitialized {}
impl BackendState for BackendReady {}

/// Backend Accessibility Trait
pub trait BackendAccessible: BackendState {}
impl BackendAccessible for BackendUninitialized {}
impl BackendAccessible for BackendReady {}

/// Precursor Backend Implementation
/// This struct is used to implement the Backend trait. It serves two purposes:
/// 1. It enforces state transitions using the Type System.
/// 2. It manages the lifetime of the backend through an `Arc<Mutex<T>>`.
pub struct BackendImpl<S: BackendState + ?Sized> {
    /// Backend
    pub backend: Arc<Mutex<Option<Box<dyn Backend>>>>,

    /// Backend State
    _state: std::marker::PhantomData<S>,
}

impl BackendImpl<BackendBare> {
    /// Create a new BackendImpl instance
    pub fn new(backend_box: Box<dyn Backend>) -> BackendImpl<BackendUninitialized> {
        BackendImpl {
            backend: Arc::new(Mutex::new(Some(backend_box))),
            _state: std::marker::PhantomData,
        }
    }
}

impl BackendImpl<BackendUninitialized> {
    /// Initialize the backend
    pub fn initialize(self) -> Result<BackendImpl<BackendReady>> {
        let backend = self.backend.clone();

        // Initialize the backend
        backend
            .lock()?
            .as_mut()
            .ok_or(PyroscopeError::BackendImpl)?
            .initialize()?;

        // Transition to BackendReady
        Ok(BackendImpl {
            backend,
            _state: std::marker::PhantomData,
        })
    }
}

impl<S: BackendAccessible> BackendImpl<S> {
    pub fn add_tag(&self, tag: ThreadTag) -> Result<()> {
        self.backend
            .lock()?
            .as_ref()
            .ok_or(PyroscopeError::BackendImpl)?
            .add_tag(tag)
    }

    pub fn remove_tag(&self, rule: ThreadTag) -> Result<()> {
        self.backend
            .lock()?
            .as_ref()
            .ok_or(PyroscopeError::BackendImpl)?
            .remove_tag(rule)
    }
}

impl BackendImpl<BackendReady> {
    /// Shutdown the backend and destroy BackendImpl
    pub fn shutdown(self) -> Result<()> {
        // A report panic can poison the lock. Recover only to take ownership
        // for teardown, then release the lock before calling backend code.
        let backend = self
            .backend
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .take()
            .ok_or(PyroscopeError::BackendImpl)?;
        backend.shutdown()
    }

    /// Generate profiling report
    pub fn report(&mut self) -> Result<ReportBatch> {
        self.backend
            .lock()?
            .as_mut()
            .ok_or(PyroscopeError::BackendImpl)?
            .report()
    }
}
