use dyscora_core::{DuplicateReport, ScanSnapshot};
use std::sync::{Arc, Mutex};
use std::sync::atomic::AtomicBool;

#[derive(Default)]
pub struct AppState {
    pub snapshot: Mutex<Option<Arc<ScanSnapshot>>>,
    pub duplicates: Mutex<Option<Arc<DuplicateReport>>>,
    pub scan_cancel: Mutex<Option<Arc<AtomicBool>>>,
    pub duplicate_cancel: Mutex<Option<Arc<AtomicBool>>>,
}
