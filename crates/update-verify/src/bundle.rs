//! App bundle staging and replacement. Signature policy and relaunch belong
//! to the application.

use std::fs;
use std::path::{Path, PathBuf};

/// The application bundle containing the current executable, if any.
pub fn running_bundle() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?.canonicalize().ok()?;
    bundle_of(&exe)
}

/// Whether `bundle` is the read-only copy macOS runs an app from while it is
/// still marked as downloaded (`…/AppTranslocation/<id>/d/Steps.app`): no
/// update can be written there.
pub fn translocated(bundle: &Path) -> bool {
    bundle
        .components()
        .any(|c| c.as_os_str() == "AppTranslocation")
}

/// Resolve the bundle of a `Contents/MacOS` executable.
pub fn bundle_of(exe: &Path) -> Option<PathBuf> {
    let macos = exe.parent()?;
    let contents = macos.parent()?;
    let app = contents.parent()?;
    (macos.file_name()? == "MacOS"
        && contents.file_name()? == "Contents"
        && app.extension()? == "app")
        .then(|| app.to_path_buf())
}

/// Unzips `zip` with `extract` into a folder beside `bundle`, checks it holds
/// one complete `.app` that passes `check` (the code signature on the Mac),
/// and swaps it in.
pub fn install_zip(
    app_name: &str,
    zip: &Path,
    bundle: &Path,
    extract: impl FnOnce(&Path, &Path) -> Result<(), String>,
    check: impl FnOnce(&Path) -> Result<(), String>,
) -> Result<(), String> {
    let parent = bundle
        .parent()
        .ok_or_else(|| format!("{app_name}.app has no folder"))?;
    let stage = parent.join(format!(
        ".{}-update-{}",
        app_name.to_ascii_lowercase(),
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&stage);
    fs::create_dir_all(&stage).map_err(|e| format!("{}: {e}", stage.display()))?;
    let result = (|| {
        extract(zip, &stage)?;
        let apps: Vec<PathBuf> = fs::read_dir(&stage)
            .map_err(|e| e.to_string())?
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.extension().is_some_and(|x| x == "app"))
            .collect();
        let [new] = apps.as_slice() else {
            return Err(format!("the zip holds {} apps, not one", apps.len()));
        };
        if !new.join("Contents/Info.plist").is_file() || !new.join("Contents/MacOS").is_dir() {
            return Err(format!("the zip's {app_name}.app is incomplete"));
        }
        check(new)?;
        swap(app_name, bundle, new)
    })();
    let _ = fs::remove_dir_all(&stage);
    result
}

/// Puts `new` where `current` is; on failure the old bundle goes back.
pub fn swap(app_name: &str, current: &Path, new: &Path) -> Result<(), String> {
    if !super::is_plain_file_name(app_name) {
        return Err("invalid app name".into());
    }
    let parent = current.parent().ok_or("no parent folder")?;
    let old = parent.join(format!(".{app_name}-old-{}.app", std::process::id()));
    let _ = fs::remove_dir_all(&old);
    fs::rename(current, &old).map_err(|e| format!("{}: {e}", current.display()))?;
    if let Err(e) = fs::rename(new, current) {
        let _ = fs::rename(&old, current);
        return Err(format!("{}: {e}", current.display()));
    }
    let _ = fs::remove_dir_all(&old);
    Ok(())
}

/// `ditto -x -k`: the unzip that keeps a bundle's symlinks, modes and
/// signature intact (the feed's zip is made with `ditto -c -k --keepParent`).
#[cfg(target_os = "macos")]
pub fn ditto_extract(zip: &Path, into: &Path) -> Result<(), String> {
    let out = std::process::Command::new("/usr/bin/ditto")
        .arg("-x")
        .arg("-k")
        .arg(zip)
        .arg(into)
        .output()
        .map_err(|e| format!("ditto: {e}"))?;
    if out.status.success() {
        Ok(())
    } else {
        Err(format!(
            "ditto: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn restores_the_previous_bundle_if_replacement_fails() {
        let dir = tempfile::tempdir().unwrap();
        let app = dir.path().join("Study.app");
        fs::create_dir(&app).unwrap();
        fs::write(app.join("version"), "old").unwrap();

        assert!(swap("Study", &app, &dir.path().join("missing.app")).is_err());
        assert_eq!(fs::read_to_string(app.join("version")).unwrap(), "old");
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1);
    }

    #[test]
    fn checks_the_signature_before_replacing_and_cleans_the_stage() {
        let dir = tempfile::tempdir().unwrap();
        let app = dir.path().join("Study.app");
        fs::create_dir(&app).unwrap();

        let extract = |_: &Path, stage: &Path| {
            let contents = stage.join("Study.app/Contents");
            fs::create_dir_all(contents.join("MacOS")).unwrap();
            fs::write(contents.join("Info.plist"), "").unwrap();
            Ok(())
        };
        let zip = dir.path().join("release.zip");
        let failed = install_zip("Study", &zip, &app, extract, |_| Err("signature".into()));
        assert_eq!(failed, Err("signature".into()));
        assert!(app.is_dir());
        assert!(!app.join("Contents").exists());
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1);
    }
}
