//! Shared shell interaction rules. Product code controls presentation and ownership.

mod back;
pub use back::{BackTrail, system_back_script};

mod ret;
pub use ret::{MAX_RETURN_SPOTS, ReturnTrail};

/// JavaScript declarations for gesture snapping and dismissal. Evaluate in
/// the scope of the host gesture script.
pub const SHEET_STOPS_JS: &str = include_str!("sheet-stops.js");

/// Settings keyboard boundary installed for the lifetime of the app's dialog.
pub const SETTINGS_DIALOG_JS: &str = include_str!("settings-dialog.js");

/// Copy handler that puts only plain text on the clipboard, and a right-click
/// guard for the desktop WebView. Wrap it with [`plain_copy_script`].
pub const PLAIN_COPY_JS: &str = include_str!("plain-copy.js");

/// Whether this target guards the right-click menu: the desktop WebView only.
/// Android pages have no menu, and a long press there must stay free to
/// select text; on the web the browser's own menu stays as it is.
pub const GUARD_CONTEXT_MENU: bool = cfg!(not(any(target_os = "android", target_arch = "wasm32")));

/// The plain-copy script for this target, to evaluate once at app start.
///
/// Copying selected page text (Cmd/Ctrl+C, the Edit menu, right-click or
/// long-press Copy) writes only `text/plain`; text fields keep their own
/// copy. On the desktop the system right-click menu shows only over a
/// selection or a text field, so the host can launch with
/// `with_disable_context_menu(false)` without exposing Reload.
pub fn plain_copy_script() -> String {
    plain_copy_script_for(GUARD_CONTEXT_MENU)
}

/// [`plain_copy_script`] with an explicit right-click guard setting. The
/// script is a block, so evaluating it again only updates the setting.
pub fn plain_copy_script_for(guard_menu: bool) -> String {
    format!("{{\nconst MENU = {guard_menu};\n{PLAIN_COPY_JS}\n}}")
}

#[cfg(test)]
mod plain_copy_tests {
    use super::*;

    #[test]
    fn the_script_carries_its_menu_setting() {
        assert!(plain_copy_script_for(true).contains("const MENU = true;"));
        assert!(plain_copy_script_for(false).contains("const MENU = false;"));
        let script = plain_copy_script();
        assert!(script.starts_with('{') && script.ends_with('}'));
    }

    #[test]
    fn copy_writes_plain_text_only() {
        assert!(PLAIN_COPY_JS.contains(r#"setData("text/plain""#));
        assert!(!PLAIN_COPY_JS.contains("text/html"));
        assert!(PLAIN_COPY_JS.contains(r#"addEventListener("copy""#));
    }
}
