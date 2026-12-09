use std::process::Command;

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;

#[cfg(target_os = "windows")]
const CREATE_NO_WINDOW: u32 = 0x08000000;

/// Creates a Command that does not flash a console window on Windows.
#[allow(unused_mut)]
pub fn hidden_cmd(program: &str) -> Command {
    let mut cmd = Command::new(program);
    #[cfg(target_os = "windows")]
    {
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    cmd
}

/// Creates a Command sanitized for spawning external host binaries (terminals,
/// shells, AI CLIs, browsers, launched apps) even when EasyTask runs from a
/// Linux AppImage whose LD_LIBRARY_PATH / GTK / QT env vars would otherwise
/// break host dynamically linked programs.
pub fn clean_host_cmd(program: &str) -> Command {
    let mut cmd = hidden_cmd(program);

    #[cfg(unix)]
    {
        for var in [
            "APPIMAGE",
            "APPDIR",
            "ARGV0",
            "OWD",
            "LD_LIBRARY_PATH",
            "LD_PRELOAD",
            "GTK_PATH",
            "GTK_EXE_PREFIX",
            "GTK_DATA_PREFIX",
            "GTK_IM_MODULE_FILE",
            "GDK_PIXBUF_MODULE_FILE",
            "GDK_PIXBUF_MODULEDIR",
            "GIO_MODULE_DIR",
            "GSETTINGS_SCHEMA_DIR",
            "QT_PLUGIN_PATH",
            "QML2_IMPORT_PATH",
            "PYTHONHOME",
            "PYTHONPATH",
            "PERLLIB",
            "PERL5LIB",
            "GST_PLUGIN_PATH",
            "GST_PLUGIN_SYSTEM_PATH",
        ] {
            cmd.env_remove(var);
        }

        // Rebuild a clean PATH without AppImage temporary mount paths and with user CLI dirs
        let mut clean_paths: Vec<String> = Vec::new();
        if let Ok(home) = std::env::var("HOME") {
            for rel in [".local/bin", ".npm-global/bin", ".cargo/bin", "bin"] {
                let p = format!("{}/{}", home, rel);
                if std::path::Path::new(&p).is_dir() && !clean_paths.contains(&p) {
                    clean_paths.push(p);
                }
            }
        }
        if let Ok(existing) = std::env::var("PATH") {
            for seg in existing.split(':') {
                let t = seg.trim();
                if t.is_empty() || t.contains("/tmp/.mount_") {
                    continue;
                }
                if !clean_paths.iter().any(|p| p == t) {
                    clean_paths.push(t.to_string());
                }
            }
        }
        for sys_dir in ["/usr/local/bin", "/usr/bin", "/bin"] {
            if !clean_paths.iter().any(|p| p == sys_dir) {
                clean_paths.push(sys_dir.to_string());
            }
        }
        cmd.env("PATH", clean_paths.join(":"));

        // Strip AppImage mount paths from XDG_DATA_DIRS so GTK/Qt host apps don't crash
        if let Ok(xdg_data) = std::env::var("XDG_DATA_DIRS") {
            let filtered: Vec<&str> = xdg_data
                .split(':')
                .filter(|s| !s.is_empty() && !s.contains("/tmp/.mount_"))
                .collect();
            if !filtered.is_empty() {
                cmd.env("XDG_DATA_DIRS", filtered.join(":"));
            } else {
                cmd.env_remove("XDG_DATA_DIRS");
            }
        }
    }

    cmd
}

#[cfg(target_os = "windows")]
pub fn run_powershell(script: &str) -> Option<String> {
    let out = hidden_cmd("powershell")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-ExecutionPolicy",
            "Bypass",
            "-Command",
            script,
        ])
        .output()
        .ok()?;
    if out.status.success() {
        Some(String::from_utf8_lossy(&out.stdout).to_string())
    } else {
        None
    }
}
