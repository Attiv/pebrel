//! 输入转发与滚动路由测试：键盘修饰键的本地编辑器归属、Windows 主机令牌作用域，
//! 以及远程滚动在不同屏幕模式下的鼠标与历史复用。

use super::startup_tests::open;
use super::*;
use gpui::TestAppContext;

#[gpui::test]
fn shift_home_and_end_reach_the_local_powershell_editor(cx: &mut TestAppContext) {
    let (view, window, receiver) = open(cx);
    window.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.suggest.suggest_env = crate::display::SuggestEnv::Local;
            view.exec_context = Some(crate::runtime_exec::PaneExecContext::from_pty_options(
                &pebrel_terminal::tty::Options {
                    shell: Some(pebrel_terminal::tty::Shell::new("powershell.exe".into(), vec![])),
                    ..Default::default()
                },
            ));
            for (token, forwarded) in
                [(None, true), (Some("pwsh:42"), true), (Some("bash:43"), false)]
            {
                if let Some(token) = token {
                    view.suggest.completion_shell_report("pebrel_shell", token);
                }
                for chord in ["shift-home", "shift-end"] {
                    let event = KeyDownEvent {
                        keystroke: gpui::Keystroke::parse(chord).unwrap(),
                        is_held: false,
                        prefer_character_input: false,
                    };
                    let expected = keymap::encode(&event.keystroke, &view.term_mode()).unwrap();
                    view.on_key_down(&event, window, cx);
                    let input: Vec<_> = receiver
                        .try_iter()
                        .filter_map(|msg| match msg {
                            Msg::Input(bytes) => Some(bytes.into_owned()),
                            _ => None,
                        })
                        .flatten()
                        .collect();
                    assert_eq!(
                        input,
                        if forwarded { expected } else { vec![] },
                        "{token:?} {chord}"
                    );
                }
            }
        });
    });
}

#[gpui::test]
fn host_administrator_scope_excludes_remote_and_wsl_shells(cx: &mut TestAppContext) {
    let (view, window, _) = open(cx);
    view.update(window, |view, _| {
        let context = |program: &str| {
            crate::runtime_exec::PaneExecContext::from_pty_options(&pebrel_terminal::tty::Options {
                shell: Some(pebrel_terminal::tty::Shell::new(program.into(), vec![])),
                ..Default::default()
            })
        };
        view.suggest.suggest_env = crate::display::SuggestEnv::Local;
        view.exec_context = Some(context("pwsh.exe"));
        assert!(view.inherits_windows_host_token());
        view.suggest.suggest_env = crate::display::SuggestEnv::Shell {
            scope: crate::nebula_history::HistoryScope::Ssh("user@remote".into()),
        };
        assert!(!view.inherits_windows_host_token());
        view.suggest.suggest_env = crate::display::SuggestEnv::Shell {
            scope: crate::nebula_history::HistoryScope::Wsl("Ubuntu".into()),
        };
        assert!(!view.inherits_windows_host_token());
        view.suggest.suggest_env = crate::display::SuggestEnv::Local;
        view.exec_context = Some(context("wsl.exe"));
        assert!(!view.inherits_windows_host_token());
        view.exec_context = Some(context("pwsh.exe"));
        view.ssh_destination = Some("user@remote".into());
        assert!(!view.inherits_windows_host_token());
        view.ssh_destination = None;
        view.exec_context = None;
        assert!(!view.inherits_windows_host_token());
    });
}

#[gpui::test]
fn remote_scroll_reuses_mouse_alternate_screen_and_history_routing(cx: &mut TestAppContext) {
    use pebrel_terminal::vte::ansi::{Processor, StdSyncHandler};
    let (view, window, receiver) = open(cx);
    window.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.suggest.suggest_env = crate::display::SuggestEnv::Local;
            view.line_height = px(20.0);
            view.cell_width = px(10.0);
            let mut parser = Processor::<StdSyncHandler>::default();
            parser.advance(
                &mut *view.session.as_ref().unwrap().term.lock(),
                b"\x1b[?1000h\x1b[?1006h",
            );
            receiver.try_iter().for_each(drop);
            view.runtime_scroll(2, 3, 4, false, window, cx).unwrap();
            let bytes: Vec<u8> = receiver
                .try_iter()
                .filter_map(|m| match m {
                    Msg::Input(bytes) => Some(bytes.into_owned()),
                    _ => None,
                })
                .flatten()
                .collect();
            assert_eq!(bytes, b"\x1b[<64;4;5M\x1b[<64;4;5M");
            parser.advance(
                &mut *view.session.as_ref().unwrap().term.lock(),
                b"\x1b[?1000l\x1b[?1006l\x1b[?1049h\x1b[?1007h",
            );
            view.runtime_scroll(-2, 3, 4, true, window, cx).unwrap();
            let bytes: Vec<u8> = receiver
                .try_iter()
                .filter_map(|m| match m {
                    Msg::Input(bytes) => Some(bytes.into_owned()),
                    _ => None,
                })
                .flatten()
                .collect();
            assert_eq!(bytes, b"\x1b[B\x1b[B");
            parser.advance(&mut *view.session.as_ref().unwrap().term.lock(), b"\x1b[?1049l");
            for _ in 0..40 {
                parser.advance(&mut *view.session.as_ref().unwrap().term.lock(), b"history\r\n");
            }
            // 排队中的手机滚轮遇到应用已退出备用屏，不能移动 PC 历史。
            view.runtime_scroll(3, 3, 4, true, window, cx).unwrap();
            assert_eq!(view.session.as_ref().unwrap().term.lock().grid().display_offset(), 0);
            parser.advance(&mut *view.session.as_ref().unwrap().term.lock(), b"\x1b[?1000h");
            view.runtime_scroll(3, 3, 4, true, window, cx).unwrap();
            assert!(receiver.try_iter().all(|m| !matches!(m, Msg::Input(_))));
            parser.advance(&mut *view.session.as_ref().unwrap().term.lock(), b"\x1b[?1000l");
            view.runtime_scroll(3, 3, 4, false, window, cx).unwrap();
            assert_eq!(view.session.as_ref().unwrap().term.lock().grid().display_offset(), 3);
            assert!(receiver.try_iter().all(|m| !matches!(m, Msg::Input(_))));
            assert!(view.runtime_scroll(1, 400, 0, false, window, cx).is_err());
        });
    });
}
