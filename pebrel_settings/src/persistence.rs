//! Settings file line-level reads and rewrites; typed defaults remain with RawSettings.

use crate::settings_path;

/// 把若干键值写回 `nebula_settings.txt`：已有键**原地替换**（保留行序、
/// 未知键与原样格式），缺失键追加到尾部。全量读-改-写；与旧壳的全量覆盖
/// 写并存时后写者胜——与旧壳多窗口的既有语义一致。
pub fn persist_keys(updates: &[(&str, String)]) -> std::io::Result<()> {
    update_settings_file(&settings_path(), |text| apply_updates(text, updates))
}

fn update_settings_file(
    path: &std::path::Path,
    update: impl FnOnce(&str) -> String,
) -> std::io::Result<()> {
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(error) => return Err(error),
    };
    let updated = update(&text);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(path, updated)
}

/// `nebula_settings.txt` 里的 `keybind=combo:Action` 行（行序即优先级，
/// 后写者胜）。两壳共读这一份；`RawSettings` 的哈希视图按 key 去重，表达
/// 不了多行 keybind，必须走行级解析。
pub fn keybind_pairs() -> Vec<(String, String)> {
    std::fs::read_to_string(settings_path())
        .map(|text| keybind_pairs_from_text(&text))
        .unwrap_or_default()
}

/// [`keybind_pairs`] 的纯文本解析，单测锁定。
pub fn keybind_pairs_from_text(text: &str) -> Vec<(String, String)> {
    let mut pairs = Vec::new();
    for line in text.lines() {
        let Some((key, value)) = line.split_once('=') else { continue };
        if !key.trim().eq_ignore_ascii_case("keybind") {
            continue;
        }
        let Some((combo, action)) = value.split_once(':') else { continue };
        let (combo, action) = (combo.trim(), action.trim());
        if combo.is_empty() || action.is_empty() {
            continue;
        }
        pairs.push((combo.to_owned(), action.to_owned()));
    }
    pairs
}

/// 整表替换全部 `keybind=` 行（删除旧行、按给定顺序追加到尾部），其余行
/// 原样保留（注释、未知键、行序）。键位编辑器的提交路径——逐行增删的
/// 语义由调用方（keymap.rs）先算好整表再落盘。
pub fn persist_keybinds(pairs: &[(String, String)]) -> std::io::Result<()> {
    persist_keybinds_at(&settings_path(), pairs)
}

fn persist_keybinds_at(path: &std::path::Path, pairs: &[(String, String)]) -> std::io::Result<()> {
    update_settings_file(path, |text| apply_keybinds(text, pairs))
}

/// [`persist_keybinds`] 的纯文本变换，单测锁定。
pub fn apply_keybinds(text: &str, pairs: &[(String, String)]) -> String {
    let mut out = String::with_capacity(text.len() + 64);
    for line in text.lines() {
        let is_keybind =
            line.split_once('=').is_some_and(|(key, _)| key.trim().eq_ignore_ascii_case("keybind"));
        if !is_keybind {
            out.push_str(line);
            out.push('\n');
        }
    }
    for (combo, action) in pairs {
        out.push_str("keybind=");
        out.push_str(combo);
        out.push(':');
        out.push_str(action);
        out.push('\n');
    }
    out
}

/// [`persist_keys`] 的纯文本变换，单测锁定行为。
pub fn apply_updates(text: &str, updates: &[(&str, String)]) -> String {
    let mut written = vec![false; updates.len()];
    let mut out = String::with_capacity(text.len() + 64);

    for line in text.lines() {
        let hit = line.split_once('=').and_then(|(key, _)| {
            let key = key.trim();
            updates.iter().rposition(|(name, _)| name.eq_ignore_ascii_case(key))
        });
        if let Some(index) = hit {
            // Some shell readers take the first entry, RawSettings takes the last.
            // Keep a single value at the original position for each updated scalar.
            if written[index] {
                continue;
            }
            written[index] = true;
            let (key, value) = &updates[index];
            out.push_str(key);
            out.push('=');
            out.push_str(value);
        } else {
            out.push_str(line);
        }
        out.push('\n');
    }

    // 追加缺失键，保持调用方给出的次序。
    for (index, (key, value)) in updates.iter().enumerate() {
        if written[index] || updates[index + 1..].iter().any(|(k, _)| k.eq_ignore_ascii_case(key)) {
            continue;
        }
        out.push_str(key);
        out.push('=');
        out.push_str(value);
        out.push('\n');
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scalar_lookup_keeps_ascii_case_folding_and_boolean_aliases() {
        for (values, expected) in [
            (["1", "TrUe", "yES", "ON"], Some(true)),
            (["0", "FALSE", "No", "oFF"], Some(false)),
            (["", "2", "enabled", "on!"], None),
        ] {
            for value in values {
                let raw = crate::RawSettings::from_values([("MixedCase".into(), value.into())]);
                assert_eq!(raw.bool_on("mixedcase"), expected);
                assert_eq!(raw.bool_on("MIXEDCASE"), expected);
                assert_eq!(raw.value("MixedCase"), (!value.is_empty()).then_some(value));
            }
        }
    }

    #[test]
    fn saving_scalars_cannot_leave_a_later_override_in_effect() {
        let text = "tab_sleep_minutes=0\nkeybind=ctrl+x:Copy\n# keep\n TAB_SLEEP_MINUTES = 0\n\
                    command_history_persist=1\nkeybind=ctrl+y:Paste\nCOMMAND_HISTORY_PERSIST=on\n\
                    custom=first\nCUSTOM=second\n";
        let updates = [("tab_sleep_minutes", "15".into()), ("command_history_persist", "0".into())];
        let saved = apply_updates(text, &updates);
        assert_eq!(
            saved,
            "tab_sleep_minutes=15\nkeybind=ctrl+x:Copy\n# keep\n\
             command_history_persist=0\nkeybind=ctrl+y:Paste\ncustom=first\nCUSTOM=second\n"
        );
        let loaded = crate::RuntimeSettings::from_raw(&crate::RawSettings::from_text(&saved));
        assert_eq!(loaded.tab_sleep, crate::TabSleep::FifteenMinutes);
        assert!(!loaded.command_history_persist);
        assert_eq!(apply_updates(&saved, &updates), saved);
    }

    #[test]
    fn last_requested_value_wins_for_both_existing_and_missing_keys() {
        let updates = [("RESUME_AI", "1".into()), ("tray", "0".into()), ("resume_ai", "0".into())];
        assert_eq!(apply_updates("resume_ai=1\n", &updates), "resume_ai=0\ntray=0\n");
        assert_eq!(apply_updates("", &updates), "tray=0\nresume_ai=0\n");
    }

    #[test]
    fn apply_updates_replaces_in_place_and_appends_missing() {
        let text = "language=system\ntheme=Nebula\nshell=powershell\n";
        let updated =
            apply_updates(text, &[("theme", "SilverLight".into()), ("cursor_blink", "1".into())]);
        assert_eq!(
            updated,
            "language=system\ntheme=SilverLight\nshell=powershell\ncursor_blink=1\n"
        );
    }

    #[test]
    fn keybind_save_creates_missing_files_but_never_replaces_unreadable_preferences() {
        use std::fs;
        use std::time::{SystemTime, UNIX_EPOCH};

        let stamp = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        let root = std::env::temp_dir().join(format!("pebrel-keys-{}-{stamp}", std::process::id()));
        let path = root.join("pebrel_settings.txt");
        let pairs = [("ctrl+x".to_owned(), "Copy".to_owned())];
        persist_keybinds_at(&path, &pairs).unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), "keybind=ctrl+x:Copy\n");

        let invalid = b"other=keep\n\xff\xfe\n";
        fs::write(&path, invalid).unwrap();
        let error = persist_keybinds_at(&path, &pairs).unwrap_err();
        assert_eq!(error.kind(), std::io::ErrorKind::InvalidData);
        assert_eq!(fs::read(&path).unwrap(), invalid);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn keybind_pairs_parse_and_rewrite() {
        let text = "theme=Nebula\nkeybind=ctrl+x:Copy\n# comment\nkeybind=alt+f1:SplitRight\n";
        assert_eq!(
            keybind_pairs_from_text(text),
            vec![
                ("ctrl+x".to_owned(), "Copy".to_owned()),
                ("alt+f1".to_owned(), "SplitRight".to_owned()),
            ]
        );
        let rewritten = apply_keybinds(text, &[("ctrl+y".to_owned(), "Paste".to_owned())]);
        assert_eq!(rewritten, "theme=Nebula\n# comment\nkeybind=ctrl+y:Paste\n");
    }

    #[test]
    fn apply_updates_preserves_unknown_lines_and_matches_case_insensitively() {
        let text = "# comment survives\nTHEME=CoalDark\nkeybind=ctrl+x=Copy\n";
        let updated = apply_updates(text, &[("theme", "MossDark".into())]);
        // 键名按调用方写法输出，注释与奇形行原样保留。
        assert_eq!(updated, "# comment survives\ntheme=MossDark\nkeybind=ctrl+x=Copy\n");
    }

    #[test]
    fn apply_updates_on_empty_file_appends_all() {
        let updated =
            apply_updates("", &[("theme", "Nebula".into()), ("font_size", "12.5".into())]);
        assert_eq!(updated, "theme=Nebula\nfont_size=12.5\n");
    }
}
