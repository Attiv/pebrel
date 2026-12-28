//! 事件循环的流处理、输入排队与窗口几何回归测试。

use super::*;

use crate::event::VoidListener;
use crate::term::Config;
use crate::term::test::TermSize;

#[test]
fn shell_return_restores_application_input_modes_at_every_chunk_boundary() {
    use crate::term::TermMode;
    let enabled = b"\x1b]133;A\x07\x1b]133;C\x07\x1b[>31u\x1b[?1000h\x1b[?1006h\x1b[?1004h";
    for ending in [b"\x1b]133;D;1\x07".as_slice(), b"\x1b]133;A\x07"] {
        for split in 0..=ending.len() {
            let mut term = Term::new(
                Config { kitty_keyboard: true, ..Config::default() },
                &TermSize::new(20, 2),
                VoidListener,
            );
            let mut stream = StreamProcessor::default();
            stream.feed(&mut term, &VoidListener, enabled);
            assert!(
                term.mode()
                    .contains(TermMode::REPORT_ALL_KEYS_AS_ESC | TermMode::MOUSE_REPORT_CLICK)
            );
            stream.feed(&mut term, &VoidListener, &ending[..split]);
            stream.feed(&mut term, &VoidListener, &ending[split..]);
            assert!(
                !term.mode().intersects(
                    TermMode::KITTY_KEYBOARD_PROTOCOL
                        | TermMode::MOUSE_MODE
                        | TermMode::SGR_MOUSE
                        | TermMode::FOCUS_IN_OUT
                ),
                "{ending:?}, split {split}"
            );
            stream.feed(&mut term, &VoidListener, b"\x1b[>1u\x1b[<u");
            assert!(!term.mode().intersects(TermMode::KITTY_KEYBOARD_PROTOCOL));
        }
    }
}

#[test]
fn resize_services_input_between_full_reads_before_committing_the_new_width() {
    // Only channel notifications wake this controller. The final full read
    // leaves a quiet PTY, so the loop must probe it again without a new event.
    #[derive(Default)]
    struct Burst {
        sender: Option<EventLoopSender>,
        reads: usize,
        writes: Vec<(usize, Vec<u8>)>,
        resized: Option<Sender<(usize, u16)>>,
        backlog: Option<io::Cursor<Vec<u8>>>,
    }
    impl tty::EventedReadWrite for Burst {
        type Reader = Self;
        type Writer = Self;

        unsafe fn register(
            &mut self,
            _: &Arc<Poller>,
            _: PollingEvent,
            _: PollMode,
        ) -> io::Result<()> {
            Ok(())
        }
        fn reregister(&mut self, _: &Arc<Poller>, _: PollingEvent, _: PollMode) -> io::Result<()> {
            Ok(())
        }
        fn deregister(&mut self, _: &Arc<Poller>) -> io::Result<()> {
            Ok(())
        }
        fn reader(&mut self) -> &mut Self {
            self
        }
        fn writer(&mut self) -> &mut Self {
            self
        }
    }
    impl tty::EventedPty for Burst {
        fn next_child_event(&mut self) -> Option<tty::ChildEvent> {
            None
        }
    }
    impl event::OnResize for Burst {
        fn on_resize(&mut self, size: WindowSize) {
            self.resized.as_ref().unwrap().send((self.reads, size.num_cols)).unwrap();
        }
    }
    impl Read for Burst {
        fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            self.reads += 1;
            if let Some(backlog) = self.backlog.as_mut() {
                // First a small chunk, then all remaining bytes at once.
                let len = if self.reads == 1 { 17 } else { buf.len() };
                return backlog.read(&mut buf[..len]);
            }
            let tx = self.sender.as_ref().unwrap();
            if self.reads == 1 {
                tx.send(Msg::Input(Cow::Borrowed(b"a"))).unwrap();
                tx.send(Msg::ResizeGrid(WindowSize { num_cols: 30, ..SIZE })).unwrap();
                tx.send(Msg::Input(Cow::Borrowed(b"b"))).unwrap();
            } else if self.reads >= 3 {
                return Err(ErrorKind::WouldBlock.into());
            }
            buf[..MAX_LOCKED_READ].fill(0);
            if self.reads == 2 {
                buf[..8].copy_from_slice(b"\x1b[1;25HX");
            }
            Ok(MAX_LOCKED_READ)
        }
    }
    impl Write for Burst {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            self.writes.push((self.reads, bytes.to_vec()));
            Ok(bytes.len())
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    const SIZE: WindowSize =
        WindowSize { num_cols: 25, num_lines: 8, cell_width: 9, cell_height: 19 };
    let term = Term::new(Config::default(), &TermSize::new(20, 8), VoidListener);
    let mut controller = EventLoop::new(
        Arc::new(FairMutex::new(term)),
        VoidListener,
        Burst::default(),
        false,
        false,
    )
    .unwrap();
    let sender = controller.channel();
    let (tx, rx) = mpsc::channel();
    controller.pty.sender = Some(sender.clone());
    controller.pty.resized = Some(tx);
    sender.send(Msg::Resize(SIZE)).unwrap();
    let thread = controller.spawn();
    let resized = rx.recv_timeout(Duration::from_secs(5));
    sender.send(Msg::Shutdown).unwrap();
    let (controller, _) = thread.join().unwrap();
    assert_eq!(controller.pty.writes, [(1, vec![b'a']), (1, vec![b'b'])]);
    // The later 30-column preview is local. Only the 25-column commit
    // may reach the PTY, even when input arrives during the drain.
    assert_eq!(resized.unwrap(), (3, SIZE.num_cols));
    assert!(rx.try_recv().is_err());
    // CUP 25 is clamped to column 20 before reflow, not after it.
    assert_eq!(controller.terminal.lock().grid()[Line(0)][Column(19)].c, 'X');

    // Reuse the same transport without the poller. A large caller buffer
    // must not enlarge the lock budget, including when the boundary splits
    // a UTF-8 code point. Verify both the parser and the recording.
    let mut controller = controller;
    let mut bytes = vec![0; MAX_LOCKED_READ - 1];
    bytes[..3].copy_from_slice(b"\x1b[H");
    bytes.extend_from_slice("界!".as_bytes());
    controller.pty.backlog = Some(io::Cursor::new(bytes.clone()));
    controller.pty.reads = 0;
    let mut buf = vec![0; READ_BUFFER_SIZE];
    let mut state = State::default();
    let mut recorded = Vec::new();
    for expected in [MAX_LOCKED_READ, 3, 0] {
        let n = controller.pty_read(&mut state, &mut buf, Some(&mut recorded)).unwrap();
        assert_eq!(n, expected);
    }
    assert_eq!(recorded, bytes);
    let terminal = controller.terminal.lock();
    assert_eq!(terminal.grid()[Line(0)][Column(0)].c, '界');
    assert_eq!(terminal.grid()[Line(0)][Column(2)].c, '!');
}

#[test]
fn ordinary_command_view_preserves_grid_cursor_and_chunk_boundaries() {
    use crate::inline_content::CommandView;
    struct Lens;
    impl EventListener for Lens {
        fn command_view(&self, shell: &str, line: &str) -> Option<CommandView> {
            (shell == "pwsh:1" && line == "cat long.md")
                .then(|| CommandView { mime: "text/markdown".into(), title: line.into() })
        }
    }
    let start = b"\x1b]1337;SetUserVar=pebrel_shell=cHdzaDox\x07\x1b]1337;SetUserVar=pebrel_command=cHdzaDoxCmNhdCBsb25nLm1k\x07\x1b]133;C\x07";
    let output = "# 中文\r\n\r\nThis line is deliberately longer than the terminal grid width.\r\n1234567890123456789012345界suffix\r\n";
    // 同一字节流会同时承载状态报告与原文，合并协议入口后不能重复消费或丢失其一。
    for (previous, working, done) in [
        ("", "", ""),
        (
            "\x1b]7501;state=done:id=previous\x07",
            "\x1b]7501;state=working:id=task\x1b\\",
            "\x1b]7501;state=done:id=task\x07",
        ),
    ] {
        let wire = [
            previous.as_bytes(),
            start.as_slice(),
            working.as_bytes(),
            output.as_bytes(),
            done.as_bytes(),
            b"\x1b]133;D;0\x07\x1b]133;A\x07prompt>",
        ]
        .concat();
        for split in 0..=wire.len() {
            let mut term = Term::new(
                Config { scrolling_history: 0, ..Config::default() },
                &TermSize::new(24, 24),
                Lens,
            );
            let mut plain = Term::new(Config::default(), &TermSize::new(24, 24), VoidListener);
            let mut stream = StreamProcessor::default();
            stream.feed(&mut term, &Lens, &wire[..split]);
            stream.feed(&mut term, &Lens, &wire[split..]);
            StreamProcessor::default().feed(&mut plain, &VoidListener, &wire);
            assert_eq!(term.grid().cursor.point, plain.grid().cursor.point);
            let surface = &term.grid()[crate::index::Line(0)][crate::index::Column(0)]
                .inline_marker()
                .unwrap()
                .surface;
            assert!(surface.has_grid_source());
            // Native text markers require cleanup, not per-cell image lookup.
            assert!(!term.grid().may_have_images());
            let text = &surface.update_since(0).chunks[0].text;
            assert_eq!(text, &output.replace("\r\n", "\n"));
            assert_eq!(
                term.bounds_to_string(
                    crate::index::Point::new(crate::index::Line(0), crate::index::Column(0)),
                    term.grid().cursor.point
                ),
                plain.bounds_to_string(
                    crate::index::Point::new(crate::index::Line(0), crate::index::Column(0)),
                    plain.grid().cursor.point
                )
            );
            let records = term.program_statuses().iter().collect::<Vec<_>>();
            if previous.is_empty() {
                assert!(records.is_empty());
            } else {
                assert_eq!(records.len(), 2);
                assert!(
                    records
                        .iter()
                        .find(|record| record.id == "previous")
                        .unwrap()
                        .result_acknowledged
                );
                let task = records.iter().find(|record| record.id == "task").unwrap();
                assert_eq!(task.state, crate::program_status::State::Done);
                assert!(!task.result_acknowledged);
            }
            let lifetime = Arc::downgrade(surface);
            stream.feed(&mut term, &Lens, &b"\r\n".repeat(24));
            assert!(lifetime.upgrade().is_none());
            stream.feed(&mut term, &Lens, b"\x1bc");
            assert!(lifetime.upgrade().is_none());
            assert!(!term.grid().may_have_images());
        }
    }
}

#[test]
fn shell_return_preserves_the_shells_own_negotiated_protocol() {
    use crate::term::TermMode;
    let mut term = Term::new(
        Config { kitty_keyboard: true, ..Config::default() },
        &TermSize::new(20, 2),
        VoidListener,
    );
    let mut stream = StreamProcessor::default();
    stream.feed(
        &mut term,
        &VoidListener,
        b"\x1b[=1u\x1b[?9001h\x1b[?2004h\x1b]133;A\x07\x1b]133;C\x07",
    );
    let baseline = *term.mode();
    stream.feed(&mut term, &VoidListener, b"\x1b[>31u\x1b[?1000h\x1b[?1006h");
    assert!(term.mode().contains(TermMode::REPORT_ALL_KEYS_AS_ESC | TermMode::MOUSE_REPORT_CLICK));
    stream.feed(&mut term, &VoidListener, b"\x1b]133;D;0\x07");
    assert_eq!(*term.mode(), baseline);
    stream.feed(&mut term, &VoidListener, b"\x1b[<u");
    assert!(!term.mode().intersects(TermMode::KITTY_KEYBOARD_PROTOCOL));
    assert!(term.mode().contains(TermMode::WIN32_INPUT_MODE | TermMode::BRACKETED_PASTE));
}

#[test]
fn shell_return_keeps_live_tui_modes_and_cleans_both_keyboard_stacks() {
    use crate::term::TermMode;
    let mut term = Term::new(
        Config { kitty_keyboard: true, ..Config::default() },
        &TermSize::new(20, 2),
        VoidListener,
    );
    let mut stream = StreamProcessor::default();
    stream.feed(
        &mut term,
        &VoidListener,
        b"\x1b]133;A\x07\x1b]133;C\x07\x1b[>31u\x1b[?1049h\x1b[>31u\x1b[?1000h\x1b[?1006h",
    );
    let live = *term.mode();
    // Embedded shells/prompts in an alternate-screen TUI are not a return
    // to our primary-screen shell. Neither silence nor a resize ends it.
    stream.feed(&mut term, &VoidListener, b"\x1b]133;A\x07\x1b]133;C\x07\x1b]133;D;0\x07");
    stream.feed(&mut term, &VoidListener, b"");
    term.resize(TermSize::new(24, 3));
    assert_eq!(*term.mode(), live);
    stream.feed(&mut term, &VoidListener, b"\x1b[?1049l\x1b]133;D;1\x07");
    assert!(!term.mode().intersects(TermMode::KITTY_KEYBOARD_PROTOCOL | TermMode::MOUSE_MODE));
    stream.feed(&mut term, &VoidListener, b"\x1b[?1049h");
    assert!(
        !term.mode().intersects(TermMode::KITTY_KEYBOARD_PROTOCOL),
        "inactive stack must not resurrect leaked flags"
    );
}

#[test]
fn shell_return_recovery_stays_in_wire_order_and_refreshes_each_command_baseline() {
    use crate::term::TermMode;
    let bytes = b"\x1b]133;A\x07\x1b]133;C\x07\x1b[>31u\x1b[?1000h\x1b]133;D;1\x07\x1b[=1u\x1b]133;A\x07\x1b]133;C\x07\x1b[>31u\x1b[?1006h\x1b]133;D;0\x07\x1b[>2u";
    for split in 0..=bytes.len() {
        let mut term = Term::new(
            Config { kitty_keyboard: true, ..Config::default() },
            &TermSize::new(20, 2),
            VoidListener,
        );
        let mut stream = StreamProcessor::default();
        stream.feed(&mut term, &VoidListener, &bytes[..split]);
        stream.feed(&mut term, &VoidListener, &bytes[split..]);
        assert!(term.mode().contains(TermMode::REPORT_EVENT_TYPES));
        stream.feed(&mut term, &VoidListener, b"\x1b[<u");
        assert_eq!(
            *term.mode() & TermMode::KITTY_KEYBOARD_PROTOCOL,
            TermMode::DISAMBIGUATE_ESC_CODES
        );
        assert!(!term.mode().intersects(TermMode::MOUSE_MODE | TermMode::SGR_MOUSE));
    }
}

#[test]

fn disabling_automatic_command_views_preserves_ansi_and_skips_capture() {
    use crate::index::{Column, Line};
    use crate::inline_content::CommandView;
    use crate::vte::ansi::{Color, NamedColor};
    use std::cell::Cell;

    struct Lens(Cell<bool>, Cell<usize>);
    impl EventListener for Lens {
        fn automatic_command_views_enabled(&self) -> bool {
            self.0.get()
        }
        fn command_view(&self, _: &str, _: &str) -> Option<CommandView> {
            self.1.set(self.1.get() + 1);
            Some(CommandView { mime: "text/x-git-output".into(), title: "git status".into() })
        }
    }

    for (start_enabled, end_enabled) in [(false, false), (false, true), (true, false)] {
        let host = Lens(Cell::new(start_enabled), Cell::new(0));
        let mut term = Term::new(
            Config::default(),
            &TermSize::new(80, 24),
            Lens(Cell::new(true), Cell::new(0)),
        );
        let mut stream = StreamProcessor::default();
        stream.feed(
            &mut term,
            &host,
            b"\x1b]1337;SetUserVar=pebrel_shell=cHdzaDox\x07\x1b]1337;SetUserVar=pebrel_command=cHdzaDoxCmdpdCBzdGF0dXM=\x07\x1b]133;C\x07\x1b[32mstaged\x1b[0m\r\n\x1b[31mchanged\x1b[0m\r\n",
        );
        host.0.set(end_enabled);
        stream.feed(&mut term, &host, b"\x1b]133;D;0\x07prompt>");

        assert_eq!(host.1.get(), usize::from(start_enabled));
        for (line, text, color) in
            [(Line(0), "staged", NamedColor::Green), (Line(1), "changed", NamedColor::Red)]
        {
            assert_eq!(
                term.line_to_string(line, Column(0)..term.last_column(), false).trim(),
                text
            );
            let first = &term.grid()[line][Column(0)];
            assert_eq!(first.fg, Color::Named(color));
            assert!(first.inline_marker().is_none());
        }
    }
}

#[test]
fn ordinary_command_view_leaves_failed_or_interactive_output_plain() {
    struct Lens;
    impl EventListener for Lens {
        fn command_view(&self, _: &str, _: &str) -> Option<crate::inline_content::CommandView> {
            Some(crate::inline_content::CommandView {
                mime: "text/markdown".into(),
                title: "cat".into(),
            })
        }
    }
    let start = b"\x1b]1337;SetUserVar=pebrel_shell=cHdzaDox\x07\x1b]1337;SetUserVar=pebrel_command=cHdzaDoxCmNhdCBsb25nLm1k\x07\x1b]133;C\x07";
    for suffix in [
        b"error\r\n\x1b]133;D;1\x07".as_slice(),
        b"\x1b[?1049hfull screen\x1b[?1049l\r\n\x1b]133;D;0\x07",
        b"partial\x1b]133;D;0\x07",
    ] {
        let mut term = Term::new(Config::default(), &TermSize::new(80, 24), Lens);
        StreamProcessor::default().feed(&mut term, &Lens, &[start.as_slice(), suffix].concat());
        assert!((term.topmost_line().0..=term.bottommost_line().0).all(|row| {
            term.grid()[crate::index::Line(row)][crate::index::Column(0)].inline_marker().is_none()
        }));
    }
}

#[test]
fn native_content_grows_in_wire_order_and_rejects_non_column_zero() {
    use crate::index::{Column, Line, Point};
    use crate::inline_content::Packet;
    let mut terminal = Term::new(Config::default(), &TermSize::new(80, 24), VoidListener);
    let mut stream = StreamProcessor::default();
    let begin =
        Packet::Begin { wire_id: 7, rows: 8, mime: "text/plain".into(), title: "compact".into() };
    stream.feed(&mut terminal, &VoidListener, begin.encode().as_bytes());
    let surface =
        terminal.grid()[Point::new(Line(0), Column(0))].inline_marker().unwrap().surface.clone();
    assert_eq!(surface.rows(), 1);
    stream.feed(&mut terminal, &VoidListener, b"\r\nx");
    stream.feed(
        &mut terminal,
        &VoidListener,
        Packet::Place { wire_id: 7, row: 1 }.encode().as_bytes(),
    );
    assert_eq!(surface.rows(), 1);
    stream.feed(&mut terminal, &VoidListener, b"\r");
    for row in 1..4 {
        let wire = format!(
            "{}\r\n{}",
            Packet::Place { wire_id: 7, row }.encode(),
            Packet::Append { wire_id: 7, text: "part".into() }.encode()
        );
        for byte in wire.as_bytes() {
            stream.feed(&mut terminal, &VoidListener, &[*byte]);
        }
        assert_eq!(surface.rows(), row + 1);
    }
    stream.feed(
        &mut terminal,
        &VoidListener,
        Packet::End { wire_id: 7, code: 0 }.encode().as_bytes(),
    );
    stream.feed(&mut terminal, &VoidListener, b"after");
    for row in 0..4 {
        assert_eq!(
            terminal.grid()[Point::new(Line(row), Column(0))].inline_marker().unwrap().row,
            row as u16
        );
    }
    assert_eq!(terminal.grid()[Point::new(Line(4), Column(0))].c, 'a');
}

#[test]
fn native_content_survives_split_frames_and_reflow_without_cell_growth() {
    use crate::index::{Column, Line, Point};
    use crate::inline_content::{Packet, Status};
    let packets = [
        Packet::Begin {
            wire_id: 55, rows: 8, mime: "text/markdown".into(), title: "结果".into()
        },
        Packet::Append { wire_id: 55, text: "# 中文\nhello".into() },
        Packet::End { wire_id: 55, code: 0 },
    ];
    let mut wire = packets[0].encode();
    for row in 1..8 {
        wire.push_str("\r\n");
        wire.push_str(&Packet::Place { wire_id: 55, row }.encode());
    }
    wire.push_str("\r\n");
    wire.extend(packets[1..].iter().map(Packet::encode));
    for (stride, synchronized) in [(1, false), (2, true), (7, true), (wire.len(), false)] {
        let mut terminal = Term::new(Config::default(), &TermSize::new(80, 24), VoidListener);
        let mut stream = StreamProcessor::default();
        if synchronized {
            stream.feed(&mut terminal, &VoidListener, b"\x1b[?2026h");
        }
        stream.feed(&mut terminal, &VoidListener, b"long prefix before content\r\n");
        for chunk in wire.as_bytes().chunks(stride) {
            stream.feed(&mut terminal, &VoidListener, chunk);
        }
        if synchronized {
            stream.feed(&mut terminal, &VoidListener, b"\x1b[?2026l");
        }
        stream.feed(&mut terminal, &VoidListener, b"after");
        let marker =
            terminal.grid()[Point::new(Line(1), Column(0))].inline_marker().unwrap().clone();
        assert_eq!(marker.surface.update_since(0).chunks[0].text, "# 中文\nhello");
        assert_eq!(marker.surface.update_since(0).status, Status::Finished(0));
        for width in [10, 120, 2, 80] {
            terminal.resize(TermSize::new(width, 24));
            let markers: Vec<_> = (terminal.topmost_line().0..=terminal.bottommost_line().0)
                .filter_map(|line| {
                    terminal.grid()[Point::new(Line(line), Column(0))].inline_marker()
                })
                .collect();
            assert_eq!(markers.len(), 8, "width {width}");
            assert!(markers.iter().all(|m| m.surface.id == marker.surface.id));
        }
        stream.feed(&mut terminal, &VoidListener, b"\x1bc");
        assert!((terminal.topmost_line().0..=terminal.bottommost_line().0).all(|line| {
            terminal.grid()[Point::new(Line(line), Column(0))].inline_marker().is_none()
        }));
    }
}

#[test]
fn animation_snapshots_cannot_observe_a_partial_synchronized_update() {
    use crate::render::{RenderSnapshot, SnapshotConfig};
    let mut term = Term::new(Config::default(), &TermSize::new(20, 2), VoidListener);
    let mut stream = StreamProcessor::default();
    let cfg = SnapshotConfig { rows: 2, cols: 20 };
    stream.feed(&mut term, &VoidListener, b"old");
    let before = RenderSnapshot::capture(&term, &cfg);
    for bytes in [b"\x1b[?20".as_slice(), b"26h\r", b"new", b"\x1b[10G", b"\x1b[?2026"] {
        stream.feed(&mut term, &VoidListener, bytes);
        // Animation frames read the grid even without a Wakeup.
        let frame = RenderSnapshot::capture(&term, &cfg);
        assert_eq!(frame.cursor.as_ref().unwrap().col, before.cursor.as_ref().unwrap().col);
        assert_eq!(term.grid()[Line(0)][Column(0)].c, 'o');
    }
    stream.feed(&mut term, &VoidListener, b"l");
    assert_eq!(RenderSnapshot::capture(&term, &cfg).cursor.unwrap().col, 9);
    assert_eq!(term.grid()[Line(0)][Column(0)].c, 'n');
    stream.feed(&mut term, &VoidListener, b"\x1b[?2026h\rtimeout");
    assert_eq!(term.grid()[Line(0)][Column(0)].c, 'n');
    stream.stop_sync(&mut term);
    assert_eq!(term.grid()[Line(0)][Column(0)].c, 't');
}

#[test]
fn synchronized_output_has_a_network_tolerant_deadline_and_bounded_buffer() {
    let mut term = Term::new(Config::default(), &TermSize::new(20, 2), VoidListener);
    let mut stream = StreamProcessor::default();
    let started = Instant::now();
    stream.feed(&mut term, &VoidListener, b"old\x1b[?2026h");
    let deadline = stream.next_sync_timeout().unwrap();
    assert!(deadline >= started + Duration::from_secs(1));
    assert!(deadline <= Instant::now() + Duration::from_secs(1));
    stream.feed(&mut term, &VoidListener, b"\rnew");
    assert_eq!(stream.next_sync_timeout(), Some(deadline));
    assert_eq!(term.grid()[Line(0)][Column(0)].c, 'o');
    stream.feed(&mut term, &VoidListener, b"\x1b[?2026l");
    assert!(stream.next_sync_timeout().is_none());
    assert_eq!(term.grid()[Line(0)][Column(0)].c, 'n');

    stream.feed(&mut term, &VoidListener, b"\x1b[?2026h");
    // The existing parser cap still forces progress when a producer never
    // ends a large update. A longer watchdog must not remove that cap.
    stream.feed(&mut term, &VoidListener, &vec![b'x'; 2 * 1024 * 1024]);
    assert!(stream.next_sync_timeout().is_none());
    assert_eq!(stream.sync_bytes_count(), 0);
    assert_eq!(term.grid()[Line(0)][Column(0)].c, 'x');
}

#[test]
fn authenticated_hook_frames_survive_every_chunk_boundary_and_reject_other_panes() {
    #[derive(Clone, Default)]
    struct Listener(std::sync::Arc<std::sync::Mutex<Vec<Vec<u8>>>>);
    impl EventListener for Listener {
        fn send_event(&self, event: Event) {
            if let Event::AiHookEnvelope(envelope) = event {
                self.0.lock().unwrap().push(envelope);
            }
        }
    }
    // Base64 for a small envelope; authentication is checked before delivery.
    let frame = b"\x1b]777;nebula-hook;0123456789abcdef0123456789abcdef;bmVidWxhLWhvb2svMSBzb3VyY2U9Y29kZXgKe30=\x07";
    for token in
        [None, Some("ffffffffffffffffffffffffffffffff"), Some("0123456789abcdef0123456789abcdef")]
    {
        for split in 0..=frame.len() {
            let listener = Listener::default();
            let mut terminal =
                Term::new(Config::default(), &TermSize::new(80, 24), listener.clone());
            let mut stream = StreamProcessor::default();
            if let Some(token) = token {
                stream.set_remote_hook_token(token.into());
            }
            stream.feed(&mut terminal, &listener, &frame[..split]);
            stream.feed(&mut terminal, &listener, &frame[split..]);
            let events = listener.0.lock().unwrap();
            if token == Some("0123456789abcdef0123456789abcdef") {
                assert_eq!(events.as_slice(), [b"nebula-hook/1 source=codex\n{}".to_vec()]);
            } else {
                assert!(events.is_empty());
            }
        }
    }
}

#[test]
fn empty_prompt_zone_requires_adjacent_markers_across_reads() {
    #[derive(Clone, Default)]
    struct Listener(Arc<std::sync::Mutex<Vec<bool>>>);
    impl EventListener for Listener {
        fn send_event(&self, event: Event) {
            if let Event::CommandDone { empty_prompt_zone, .. } = event {
                self.0.lock().unwrap().push(empty_prompt_zone);
            }
        }
    }
    let bytes = b"\x1b]133;B\x07\x1b]133;C\x07\x1b]133;D;0\x07\x1b]133;D;0\x07\x1b]133;B\x07x\x1b]133;C\x07\x1b]133;D;0\x07\x1b]133;B\x07\x1b]133;C\x07x\x1b]133;D;0\x07";
    for split in 0..=bytes.len() {
        let listener = Listener::default();
        let mut term = Term::new(Config::default(), &TermSize::new(40, 8), listener.clone());
        let mut stream = StreamProcessor::default();
        stream.feed(&mut term, &listener, &bytes[..split]);
        stream.feed(&mut term, &listener, &bytes[split..]);
        assert_eq!(*listener.0.lock().unwrap(), [true, false, false, false], "split {split}");
    }
}

#[test]
fn shell_identity_cwd_and_title_keep_wire_order_across_chunk_boundaries() {
    #[derive(Clone, Default)]
    struct Listener(std::sync::Arc<std::sync::Mutex<Vec<String>>>);
    impl EventListener for Listener {
        fn send_event(&self, event: Event) {
            let label = match event {
                Event::UserVar { value, .. } => format!("shell:{value}"),
                Event::CwdReport(cwd) => format!("cwd:{cwd}"),
                Event::Title(title) => format!("title:{title}"),
                _ => return,
            };
            self.0.lock().unwrap().push(label);
        }
    }
    let bytes = b"\x1b]1337;SetUserVar=pebrel_shell=cmVtb3Rl\x07\x1b]7;file://box/remote\x07\x1b]2;remote\x07\x1b]1337;SetUserVar=pebrel_shell=bG9jYWw=\x07\x1b]7;file://localhost/local\x07";
    for split in 0..=bytes.len() {
        let listener = Listener::default();
        let size = TermSize::new(80, 24);
        let mut terminal = Term::new(Config::default(), &size, listener.clone());
        let mut stream = StreamProcessor::default();
        stream.feed(&mut terminal, &listener, &bytes[..split]);
        stream.feed(&mut terminal, &listener, &bytes[split..]);
        assert_eq!(
            *listener.0.lock().unwrap(),
            ["shell:remote", "cwd:/remote", "title:remote", "shell:local", "cwd:/local"],
            "split at {split}"
        );
    }
}

#[test]
fn semantic_input_boundary_survives_chunking_and_scrolling() {
    use crate::index::{Column, Line, Point};

    let bytes = b"\x1b]133;A\x07[first]\r\n>\x1b]133;B\x07pause";
    for split in 0..=bytes.len() {
        let mut terminal = Term::new(Config::default(), &TermSize::new(20, 2), VoidListener);
        let mut stream = StreamProcessor::default();
        stream.feed(&mut terminal, &VoidListener, &bytes[..split]);
        stream.feed(&mut terminal, &VoidListener, &bytes[split..]);
        assert_eq!(terminal.nebula_prompt_input_point(), Some(Point::new(Line(1), Column(1))));
        stream.feed(&mut terminal, &VoidListener, b"\r\n");
        assert_eq!(terminal.nebula_prompt_input_point(), Some(Point::new(Line(0), Column(1))));
        stream.feed(&mut terminal, &VoidListener, b"\x1b]133;C\x07");
        assert_eq!(terminal.nebula_prompt_input_point(), None);
    }
}

#[test]
fn input_boundaries_require_a_prompt_and_do_not_survive_reflow_or_reset() {
    let mut terminal = Term::new(Config::default(), &TermSize::new(20, 2), VoidListener);
    let mut stream = StreamProcessor::default();
    stream.feed(&mut terminal, &VoidListener, b"\x1b]133;B\x07");
    assert_eq!(terminal.nebula_prompt_input_point(), None);
    for ending in [b"\x1bc".as_slice(), b"\x1b]133;D;0\x07", b"\x1b]133;A\x07"] {
        stream.feed(&mut terminal, &VoidListener, b"\x1b]133;A\x07\x1b]133;B\x07");
        assert!(terminal.nebula_prompt_input_point().is_some());
        stream.feed(&mut terminal, &VoidListener, ending);
        assert_eq!(terminal.nebula_prompt_input_point(), None);
    }
    stream.feed(&mut terminal, &VoidListener, b"\x1b]133;A\x07\x1b]133;B\x07");
    terminal.resize(TermSize::new(10, 2));
    assert_eq!(terminal.nebula_prompt_input_point(), None);
}

#[test]
fn shell_semantic_events_track_the_active_prompt() {
    let size = TermSize::new(80, 24);
    let mut terminal = Term::new(Config::default(), &size, VoidListener);
    let listener = VoidListener;
    let mut stream = StreamProcessor::default();

    stream.feed(&mut terminal, &listener, b"\x1b]133;A\x07custom prompt :: ");
    assert!(terminal.nebula_prompt_active());

    stream.feed(&mut terminal, &listener, b"\x1b]133;C\x07");
    assert!(!terminal.nebula_prompt_active());

    stream.feed(&mut terminal, &listener, b"\x1b]133;A\x07next prompt :: ");
    assert!(terminal.nebula_prompt_active());

    stream.feed(&mut terminal, &listener, b"\x1b]133;D;0\x07");
    assert!(!terminal.nebula_prompt_active());
}
