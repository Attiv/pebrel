//! Login-shell PATH discovery for background Agent queries; never changes the parent environment.

#[cfg(unix)]
use std::path::Path;
use std::path::PathBuf;

pub(crate) fn executable_directories() -> Vec<PathBuf> {
    #[cfg(unix)]
    if let Ok(shell) = pebrel_terminal::tty::default_shell_program() {
        let home = super::dirs::home_dir();
        return shell_executable_directories(Path::new(&shell), home.as_deref());
    }
    Vec::new()
}

#[cfg(unix)]
fn shell_executable_directories(shell: &Path, home: Option<&Path>) -> Vec<PathBuf> {
    if !shell.is_absolute() {
        return Vec::new();
    }
    let mut command = std::process::Command::new(shell);
    // Read the exported PATH through a POSIX child without assuming the login shell's syntax.
    command.args([
        "-l",
        "-i",
        "-c",
        r#"/bin/sh -c 'printf "\000PEBREL_AGENT_PATH\000%s\000" "$PATH"'"#,
    ]);
    if let Some(home) = home {
        command.current_dir(home);
    }
    match crate::platform::process_output::read_cancellable(
        command,
        std::time::Duration::from_secs(2),
        64 * 1024,
        &|| false,
    ) {
        Ok(output) => parse_shell_path(&output),
        Err(error) => {
            log::debug!("Agent CLI shell PATH probe failed: {error}");
            Vec::new()
        },
    }
}

#[cfg(unix)]
fn parse_shell_path(output: &[u8]) -> Vec<PathBuf> {
    use std::os::unix::ffi::OsStrExt as _;
    const MARKER: &[u8] = b"\0PEBREL_AGENT_PATH\0";
    let Some(start) = output.windows(MARKER.len()).rposition(|bytes| bytes == MARKER) else {
        return Vec::new();
    };
    let path = &output[start + MARKER.len()..];
    let Some(end) = path.iter().position(|&byte| byte == 0) else { return Vec::new() };
    let mut directories = Vec::new();
    for directory in std::env::split_paths(std::ffi::OsStr::from_bytes(&path[..end])) {
        if directory.is_absolute() && !directories.contains(&directory) {
            directories.push(directory);
        }
    }
    directories
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use crate::ai_agents::AgentKind;
    use crate::ai_hook::integrations;

    fn executable(directory: &Path, name: &str) -> PathBuf {
        use std::os::unix::fs::PermissionsExt as _;
        std::fs::create_dir_all(directory).unwrap();
        let path = directory.join(name);
        std::fs::write(&path, b"fixture").unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
        path
    }

    #[test]
    fn gui_discovery_finds_npm_and_shell_executables_without_changing_parent_path() {
        const PROBE: &str = "PEBREL_AGENT_DISCOVERY_TEST";
        if std::env::var_os(PROBE).is_some() {
            let home = crate::platform::dirs::home_dir().unwrap();
            let inherited = std::env::var_os("PATH");
            assert_eq!(
                integrations::executable(AgentKind::Claude),
                Some(home.join(".npm-global/bin/claude"))
            );
            let codex = home.join("custom prefix/bin/codex");
            let shell = std::env::var_os("SHELL").unwrap();
            let dirs = shell_executable_directories(Path::new(&shell), Some(&home));
            assert!(dirs.contains(&home.join("custom prefix/bin")));
            assert_ne!(
                integrations::executable(AgentKind::Codex),
                Some(home.join(".local/bin/codex"))
            );
            let broken = home.join(".npm-global/bin/codex");
            crate::platform::local_paths::symlink_file_for_test(&home.join("missing"), &broken)
                .unwrap();
            assert_ne!(
                integrations::executable(AgentKind::Codex).as_deref(),
                Some(broken.as_path())
            );
            std::fs::remove_file(broken).unwrap();
            std::fs::write(home.join("probe count"), b"").unwrap();
            let installed = integrations::installed_agents();
            assert!(installed.contains(&AgentKind::Claude));
            assert!(installed.contains(&AgentKind::Codex));
            assert!(std::fs::read(home.join("probe count")).unwrap().len() <= 1);
            std::fs::remove_file(codex).unwrap();
            assert!(!home.join("custom prefix/bin/codex").exists());
            assert_eq!(std::env::var_os("PATH"), inherited);
            return;
        }

        let dir = tempfile::tempdir().unwrap();
        let home = dir.path().join("home with spaces");
        executable(&home.join(".npm-global/bin"), "claude");
        executable(&home.join("custom prefix/bin"), "codex");
        let invalid = executable(&home.join(".local/bin"), "codex");
        std::fs::set_permissions(invalid, std::os::unix::fs::PermissionsExt::from_mode(0o644))
            .unwrap();
        let shell = executable(&home.join("shell"), "zsh");
        std::fs::write(
            &shell,
            "#!/bin/sh\nprintf x >> \"$HOME/probe count\"\nprintf 'startup banner\\n\\000PEBREL_AGENT_PATH\\000%s\\000shutdown banner\\n' \"$HOME/custom prefix/bin:relative:$HOME/custom prefix/bin\"\n",
        )
        .unwrap();
        std::fs::write(
            home.join(".zshrc"),
            "printf x >> \"$HOME/probe count\"\nprintf 'startup banner\\n'\nexport PATH=\"$HOME/custom prefix/bin:relative:$HOME/custom prefix/bin:$PATH\"\n",
        )
        .unwrap();
        #[cfg(target_os = "macos")]
        let shells = [shell, PathBuf::from("/bin/zsh")];
        #[cfg(not(target_os = "macos"))]
        let shells = [shell];
        for shell in shells {
            executable(&home.join("custom prefix/bin"), "codex");
            std::fs::write(home.join("probe count"), b"").unwrap();
            let output = std::process::Command::new(std::env::current_exe().unwrap())
                .args([
                    "--exact",
                    "platform::agent_path::tests::gui_discovery_finds_npm_and_shell_executables_without_changing_parent_path",
                    "--nocapture",
                ])
                .env(PROBE, "1")
                .env("HOME", &home)
                .env("ZDOTDIR", &home)
                .env("SHELL", &shell)
                .env("PATH", home.join("empty path"))
                .env_remove("APPDATA")
                .env_remove("LOCALAPPDATA")
                .output()
                .unwrap();
            assert!(
                output.status.success(),
                "{shell:?}: {}\n{}",
                String::from_utf8_lossy(&output.stdout),
                String::from_utf8_lossy(&output.stderr)
            );
        }
    }

    #[test]
    fn shell_path_ignores_banners_relative_directories_and_duplicate_paths() {
        assert_eq!(
            parse_shell_path(
                b"banner\n\0PEBREL_AGENT_PATH\0/one:/two with spaces:relative::/one\0exit\n"
            ),
            vec![PathBuf::from("/one"), PathBuf::from("/two with spaces")]
        );
        assert!(parse_shell_path(b"/not-a-path-record").is_empty());
        assert!(parse_shell_path(b"\0PEBREL_AGENT_PATH\0/unterminated").is_empty());
        use std::os::unix::ffi::OsStrExt as _;
        assert_eq!(
            parse_shell_path(b"\0PEBREL_AGENT_PATH\0/non-utf8-\xff\0"),
            vec![PathBuf::from(std::ffi::OsStr::from_bytes(b"/non-utf8-\xff"))]
        );
    }

    #[test]
    fn shell_probe_failure_and_timeout_return_no_extra_paths() {
        let dir = tempfile::tempdir().unwrap();
        let shell = executable(dir.path(), "shell");
        std::fs::write(&shell, "#!/bin/sh\nexit 7\n").unwrap();
        assert!(shell_executable_directories(&shell, Some(dir.path())).is_empty());
        std::fs::write(
            &shell,
            "#!/bin/sh\ni=0\nwhile [ \"$i\" -lt 4000 ]; do printf '12345678901234567890123456789012'; i=$((i + 1)); done\nprintf '\\000PEBREL_AGENT_PATH\\000/bin\\000'\n",
        )
        .unwrap();
        assert!(shell_executable_directories(&shell, Some(dir.path())).is_empty());
        std::fs::write(&shell, "#!/bin/sh\nexec /bin/sleep 20\n").unwrap();
        let started = std::time::Instant::now();
        assert!(shell_executable_directories(&shell, Some(dir.path())).is_empty());
        assert!(started.elapsed() < std::time::Duration::from_secs(15));
    }
}
