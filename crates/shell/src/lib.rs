//! Shared shell interaction rules. Product code controls presentation and ownership.

mod back;
pub use back::{BackTrail, system_back_script};

/// JavaScript declarations for gesture snapping and dismissal. Evaluate in
/// the scope of the host gesture script.
pub const SHEET_STOPS_JS: &str = include_str!("sheet-stops.js");

/// Settings keyboard boundary installed for the lifetime of the app's dialog.
pub const SETTINGS_DIALOG_JS: &str = include_str!("settings-dialog.js");
