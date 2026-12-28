//! The main event loop which performs I/O on the pseudoterminal.

use std::borrow::Cow;
use std::collections::VecDeque;
use std::fmt::{self, Display, Formatter};
use std::fs::File;
use std::io::{self, ErrorKind, Read, Write};
use std::num::{NonZeroU32, NonZeroUsize};
use std::sync::Arc;
use std::sync::OnceLock;
use std::sync::mpsc::{self, Receiver, Sender, TryRecvError};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use log::error;
use polling::{Event as PollingEvent, Events, PollMode, Poller};

use crate::event::{self, Event, EventListener, WindowSize};
use crate::grid::Dimensions as _;
use crate::index::{Column, Line};
use crate::osc_cwd::OscEvent;
use crate::sync::FairMutex;
use crate::term::{Term, TermMode};
use crate::{thread, tty};
use vte::ansi;

mod writer;

/// ConPTY pipe capacity and the final output drain target on child exit.
pub(crate) const READ_BUFFER_SIZE: usize = 0x10_0000;

/// Max bytes to read from the PTY while the terminal is locked.
const MAX_LOCKED_READ: usize = u16::MAX as usize;

/// Network-delivered synchronized frames can span several transport reads.
/// This is a watchdog for a missing end marker, not a delay for complete frames.
const SYNC_UPDATE_TIMEOUT: Duration = Duration::from_secs(1);

#[derive(Default)]
struct SyncTimeout {
    deadline: Option<Instant>,
}

impl ansi::Timeout for SyncTimeout {
    fn set_timeout(&mut self, _duration: Duration) {
        self.deadline = Some(Instant::now() + SYNC_UPDATE_TIMEOUT);
    }

    fn clear_timeout(&mut self) {
        self.deadline = None;
    }

    fn pending_timeout(&self) -> bool {
        self.deadline.is_some()
    }
}

/// ConPTY 光标对账的静默期：最后一次 resize 提交后等这么久再探针，给
/// conhost 的内部整理（缓冲区塌缩/重锚）和 shell 的 resize 反应留时间。
const ALIGN_DELAY: Duration = Duration::from_millis(120);

/// Resize diagnostics are opt-in because PTY reads are a hot path. The trace
/// records the local grid state at the exact stream boundaries where bytes are
/// parsed or a resize is committed, so it can be aligned with
/// `PEBREL_PTY_RECORD=1` without changing terminal behavior.
fn resize_trace_enabled() -> bool {
    static ENABLED: OnceLock<bool> = OnceLock::new();
    *ENABLED.get_or_init(|| std::env::var_os("PEBREL_RESIZE_TRACE").is_some())
}

fn trace_terminal_state<U: EventListener>(stage: &str, terminal: &Term<U>) {
    if !resize_trace_enabled() {
        return;
    }

    // PowerShell's configured prompt uses U+276F. Recording every visible
    // occurrence exposes stale prompt rows immediately after a reflow.
    let mut prompt_rows = Vec::new();
    for row in 0..terminal.screen_lines() {
        if (0..terminal.columns())
            .any(|column| terminal.grid()[Line(row as i32)][Column(column)].c == '❯')
        {
            prompt_rows.push(row);
        }
    }

    let cursor = terminal.grid().cursor.point;
    eprintln!(
        "[nebula:resize-trace] {stage} grid={}x{} cursor={}:{} wrap={} history={} display_offset={} prompts={prompt_rows:?}",
        terminal.columns(),
        terminal.screen_lines(),
        cursor.line.0,
        cursor.column.0,
        terminal.grid().cursor.input_needs_wrap,
        terminal.history_size(),
        terminal.grid().display_offset(),
    );
}

/// The last PTY commit and, only if newer, a grid-only preview.
#[derive(Copy, Clone, Debug)]
enum PendingResize {
    Commit { size: WindowSize, preview: Option<WindowSize> },
    Preview(WindowSize),
}

/// Resolve a full PTY commit (`None` preview) or a grid-only preview under the
/// terminal lock. The alternate screen crops cells and resets scroll margins;
/// a cancelled drag gets no child redraw. Apply the result with
/// [`Term::resize_with_pty`] so a screen switch can end the preview immediately.
pub fn grid_resize_target<T>(
    terminal: &Term<T>,
    pty_size: WindowSize,
    preview: Option<WindowSize>,
) -> Option<WindowSize> {
    let grid_size = (terminal.columns(), terminal.screen_lines());
    match preview {
        Some(size) if !terminal.mode().contains(crate::term::TermMode::ALT_SCREEN) => Some(size),
        Some(_) if grid_size == (pty_size.columns(), pty_size.screen_lines()) => None,
        _ => Some(pty_size),
    }
}

/// conhost 的一次光标真值读数。
#[derive(Copy, Clone, Debug)]
struct ConhostCursor {
    /// 视口相对行（0 基）。
    row: usize,
    /// conhost 自己的视口高度，用来判断新尺寸有没有落地。
    rows: u16,
}

/// 向 conhost 要光标真值：临时 `AttachConsole` 到 ConPTY 子进程的控制台，
/// 读 `GetConsoleScreenBufferInfo`，换算成视口相对行（0 基）。
///
/// 进程同一时刻只能挂一个控制台，多 pane 并发对账用全局锁串行化；每次
/// 探针都 attach→读→detach，窗口只有微秒级。Nebula 主进程是 GUI 子系统
/// （自身无控制台），detach 后回到无控制台状态，不影响任何组件。失败
/// （子进程已退出、权限等）一律返回 None，对账静默放弃。
#[cfg(windows)]
fn conpty_cursor_probe(pid: u32) -> Option<ConhostCursor> {
    use std::sync::Mutex;

    use windows_sys::Win32::Foundation::{
        CloseHandle, GENERIC_READ, GENERIC_WRITE, INVALID_HANDLE_VALUE,
    };
    use windows_sys::Win32::Storage::FileSystem::{
        CreateFileW, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING,
    };
    use windows_sys::Win32::System::Console::{
        AttachConsole, CONSOLE_SCREEN_BUFFER_INFO, FreeConsole, GetConsoleScreenBufferInfo,
    };

    static ATTACH_LOCK: Mutex<()> = Mutex::new(());
    let _guard = ATTACH_LOCK.lock().ok()?;

    // SAFETY: 纯 Win32 控制台句柄操作；FreeConsole 对无控制台进程是无害
    // no-op，收尾的 FreeConsole 恢复 GUI 进程的无控制台状态。
    unsafe {
        FreeConsole();
        if AttachConsole(pid) == 0 {
            return None;
        }
        let mut conout: Vec<u16> = "CONOUT$\0".encode_utf16().collect();
        let handle = CreateFileW(
            conout.as_mut_ptr(),
            GENERIC_READ | GENERIC_WRITE,
            FILE_SHARE_READ | FILE_SHARE_WRITE,
            std::ptr::null(),
            OPEN_EXISTING,
            0,
            std::ptr::null_mut(),
        );
        if handle == INVALID_HANDLE_VALUE {
            FreeConsole();
            return None;
        }
        let mut info: CONSOLE_SCREEN_BUFFER_INFO = std::mem::zeroed();
        let ok = GetConsoleScreenBufferInfo(handle, &mut info);
        CloseHandle(handle);
        FreeConsole();
        if ok == 0 {
            return None;
        }
        let row = i32::from(info.dwCursorPosition.Y) - i32::from(info.srWindow.Top);
        let rows = i32::from(info.srWindow.Bottom) - i32::from(info.srWindow.Top) + 1;
        Some(ConhostCursor {
            row: usize::try_from(row).ok()?,
            rows: u16::try_from(rows.max(0)).ok()?,
        })
    }
}

#[cfg(not(windows))]
fn conpty_cursor_probe(_pid: u32) -> Option<ConhostCursor> {
    None
}

/// 本地 PTY 与远端传输共用的有状态终端字节流处理器。
/// OSC 提取必须紧贴 VT 解析，避免两类会话产生不同的目录、命令和图片状态。
#[derive(Default)]
pub struct StreamProcessor {
    parser: ansi::Processor<SyncTimeout>,
    cwd_sniffer: crate::osc_cwd::CwdSniffer,
    input_offset: u64,
    adjacent_start_at: Option<u64>,
    adjacent_done_at: Option<u64>,
    zmodem: crate::zmodem::ZmodemSniffer,
    window_size: Option<WindowSize>,
    remote_hook_token: Option<String>,
    // The stream owns unreplayed payloads: disconnecting drops them even if
    // the pane retains its Term. The Term only holds weak replay entries.
    pending_images: VecDeque<Arc<crate::term::PendingImage>>,
    inline_content: crate::inline_content::Registry,
    command_capture: crate::inline_content::CommandCapture,
    gfx: Arc<parking_lot::Mutex<crate::kitty_graphics::KittyGraphics>>,
}

impl StreamProcessor {
    pub fn resize(&mut self, window_size: WindowSize) {
        self.window_size = Some(window_size);
        self.gfx.lock().resize(window_size);
    }

    fn resize_and_answer<U: EventListener>(&mut self, window_size: WindowSize, listener: &U) {
        self.resize(window_size);
        self.gfx.lock().answer_cell_size_queries(Some(window_size), listener);
    }

    pub fn set_remote_hook_token(&mut self, token: String) {
        self.remote_hook_token = Some(token);
    }

    pub fn next_sync_timeout(&self) -> Option<Instant> {
        self.parser.sync_timeout().deadline
    }

    pub fn sync_bytes_count(&self) -> usize {
        self.parser.sync_bytes_count()
    }

    pub fn stop_sync<U: EventListener>(&mut self, terminal: &mut Term<U>) {
        terminal.cancel_redraw_anchor();
        terminal.with_program_status_preserved(|terminal| self.parser.stop_sync(terminal));
        self.release_replayed_images();
        terminal.nebula_flush_kitty(&mut self.gfx.lock(), self.window_size);
    }

    fn release_replayed_images(&mut self) {
        while self.pending_images.front().is_some_and(|image| Arc::weak_count(image) == 0) {
            self.pending_images.pop_front();
        }
    }

    fn advance<U: EventListener>(&mut self, terminal: &mut Term<U>, bytes: &[u8]) {
        // VTE 0.15 在约 2 MiB 时强制提交同步缓冲；提前取消兼容锚点，
        // 但不强制结束/截断输出。分块保证单次大输入也不会绕过检查。
        terminal.with_program_status_preserved(|terminal| {
            for chunk in bytes.chunks(4096) {
                if self.parser.sync_bytes_count() >= 1024 * 1024 {
                    terminal.cancel_redraw_anchor();
                }
                self.parser.advance(terminal, chunk);
                self.command_capture.observe(terminal);
            }
        });
    }

    /// Returns the input byte count passed to VTE, including ordered image
    /// markers. Synchronization-buffer accounting uses this count; transport
    /// byte counts remain unchanged.
    pub fn feed<U: EventListener>(
        &mut self,
        terminal: &mut Term<U>,
        event_proxy: &U,
        bytes: &[u8],
    ) -> usize {
        if !bytes.is_empty() {
            terminal.nebula_note_output();
        }
        let chunk_start = self.input_offset;
        self.input_offset += bytes.len() as u64;
        let osc_events = self.cwd_sniffer.feed(bytes);
        let zmodem = self.zmodem.feed(bytes);
        let mut advanced = 0;
        let mut parser_input_bytes = bytes.len();
        for (offset, event) in osc_events {
            // Titles and shell identity/cwd reports must retain wire order:
            // coalescing a remote cwd past a parent prompt would attribute that
            // directory to the parent shell's completion history.
            self.advance(terminal, &bytes[advanced..offset]);
            advanced = offset;
            match event {
                OscEvent::InlineContent(packet) => {
                    self.command_capture.cancel();
                    // 原生内容是显式布局边界；先提交同步缓冲，才可在真实光标处占位。
                    if self.next_sync_timeout().is_some() {
                        self.stop_sync(terminal);
                    }
                    if terminal.mode().intersects(
                        crate::term::TermMode::ALT_SCREEN | crate::term::TermMode::MOUSE_MODE,
                    ) {
                        continue;
                    }
                    let row = match &packet {
                        crate::inline_content::Packet::Place { row, .. } => *row,
                        _ => 0,
                    };
                    if matches!(
                        &packet,
                        crate::inline_content::Packet::Begin { .. }
                            | crate::inline_content::Packet::Place { .. }
                    ) && terminal.grid().cursor.point.column.0 != 0
                    {
                        continue;
                    }
                    if let Some(surface) = self.inline_content.apply(packet) {
                        // 换行由发送端写出，ConPTY 与前端必须共同看到占位，不能只推进本地网格。
                        let grid = terminal.inline_content_grid_mut();
                        let point = grid.cursor.point;
                        if point.column.0 == 0 {
                            grid[point.line].reset(&crate::term::cell::Cell::default());
                            grid[point]
                                .set_inline_marker(crate::inline_content::Marker { surface, row });
                        }
                    }
                },
                OscEvent::Cwd(cwd) => event_proxy.send_event(Event::CwdReport(cwd)),
                OscEvent::CommandStart => {
                    let end = chunk_start + offset as u64;
                    self.adjacent_done_at = (self.adjacent_start_at.take() == Some(end))
                        .then_some(end + b"\x1b]133;D;0\x07".len() as u64);
                    terminal.acknowledge_program_status_results();
                    self.command_capture.start(terminal, self.parser.sync_bytes_count() == 0);
                    terminal.reading_shell_marker(b'C', None, self.parser.sync_bytes_count() == 0);
                    terminal.note_prompt_input(true);
                    terminal.nebula_start_command();
                    event_proxy.send_event(Event::CommandStart);
                },
                OscEvent::CommandDone { exit_code } => {
                    self.command_capture.finish(
                        terminal,
                        &mut self.inline_content,
                        exit_code,
                        event_proxy,
                    );
                    self.inline_content.finish_pending();
                    terminal.reading_shell_marker(
                        b'D',
                        exit_code,
                        self.parser.sync_bytes_count() == 0,
                    );
                    // Recovers the negotiated input modes at the shell boundary,
                    // which also ends the prompt.
                    terminal.nebula_finish_command();
                    // The minimum-length B, C, D;0 suffix has no intervening input or output.
                    // Absolute PTY offsets keep the evidence intact across read boundaries.
                    let empty_prompt_zone = self.adjacent_done_at.take()
                        == Some(chunk_start + offset as u64)
                        && exit_code == Some(0);
                    event_proxy.send_event(Event::CommandDone { exit_code, empty_prompt_zone })
                },
                OscEvent::UserVar { name, value } => {
                    self.command_capture.report(&name, &value, event_proxy);
                    event_proxy.send_event(Event::UserVar { name, value })
                },
                OscEvent::Notify(text) => event_proxy.send_event(Event::Notify(text)),
                OscEvent::Progress { state, value } => {
                    if !terminal.program_statuses().seen() {
                        event_proxy.send_event(Event::Progress { state, value });
                    }
                },
                OscEvent::ProgramStatus(report) => terminal.report_program_status(report),
                OscEvent::ProgramStatusReset => {
                    terminal.reset_program_status();
                    if let Some((marker, command)) =
                        terminal.nebula_queue_kitty_reset(Arc::downgrade(&self.gfx))
                    {
                        self.pending_images.push_back(command);
                        self.advance(terminal, marker.as_bytes());
                        parser_input_bytes += marker.len();
                    }
                },
                OscEvent::RemoteHook { token, envelope } => {
                    if self.remote_hook_token.as_deref() == Some(token.as_str()) {
                        event_proxy.send_event(Event::AiHookEnvelope(envelope));
                    }
                },
                OscEvent::PromptMark => {
                    self.command_capture.cancel();
                    terminal.end_program_status_activity();
                    terminal.reading_shell_marker(b'A', None, self.parser.sync_bytes_count() == 0);
                    terminal.nebula_add_prompt_mark();
                },
                OscEvent::PromptInput => {
                    self.adjacent_start_at =
                        Some(chunk_start + offset as u64 + b"\x1b]133;C\x07".len() as u64);
                    terminal.reading_shell_marker(b'B', None, self.parser.sync_bytes_count() == 0);
                    terminal.nebula_mark_prompt_input();
                },
                OscEvent::KittyGraphic { control, payload } => {
                    if self.gfx.lock().try_query(terminal, &control, &payload) {
                        continue;
                    }
                    if let Some((marker, command)) =
                        terminal.nebula_queue_kitty(Arc::downgrade(&self.gfx), control, payload)
                    {
                        self.pending_images.push_back(command);
                        self.advance(terminal, marker.as_bytes());
                        parser_input_bytes += marker.len();
                    }
                },
                OscEvent::GraphicsReply(reply) => event_proxy.send_event(Event::PtyWrite(reply)),
                OscEvent::SixelImage(image) => {
                    let (width, height) = image.dimensions();
                    let viewport = self.window_size.unwrap_or(WindowSize {
                        num_cols: terminal.columns() as u16,
                        num_lines: terminal.screen_lines() as u16,
                        cell_width: 9,
                        cell_height: 20,
                    });
                    if let Some((marker, image)) = terminal.nebula_queue_inline_image(
                        crate::inline_image::ImageData::Sixel(Arc::new(image)),
                        width,
                        height,
                        Default::default(),
                        viewport,
                    ) {
                        self.pending_images.push_back(image);
                        self.advance(terminal, marker.as_bytes());
                        parser_input_bytes += marker.len();
                    }
                },
                OscEvent::CellSizeQuery => self.gfx.lock().request_cell_size(),
                OscEvent::InlineImage { data, width, height, options } => {
                    let viewport = self.window_size.unwrap_or(WindowSize {
                        num_cols: terminal.columns() as u16,
                        num_lines: terminal.screen_lines() as u16,
                        cell_width: 9,
                        cell_height: 20,
                    });
                    if let Some((marker, image)) = terminal.nebula_queue_inline_image(
                        Arc::new(data).into(),
                        width,
                        height,
                        options,
                        viewport,
                    ) {
                        self.pending_images.push_back(image);
                        self.advance(terminal, marker.as_bytes());
                        parser_input_bytes += marker.len();
                    }
                },
            }
        }
        self.advance(terminal, &bytes[advanced..]);
        if let Some(offer) = zmodem {
            // Without a ZMODEM implementation the remote rz/sz would hold the
            // TTY in raw mode indefinitely; cancel it so the shell returns.
            log::info!("cancelling unsupported ZMODEM {offer:?} session");
            event_proxy.send_event(Event::PtyWrite(crate::zmodem::ABORT_SEQUENCE.to_owned()));
            event_proxy.send_event(Event::ZmodemCancelled(offer));
        }
        self.release_replayed_images();
        // Publish placements only once their cells are in the grid, and at most
        // once per image: a chunked transfer must not queue 700 decodes.
        let mut gfx = self.gfx.lock();
        gfx.flush(event_proxy, self.window_size);
        gfx.answer_cell_size_queries(self.window_size, event_proxy);
        parser_input_bytes
    }
}

/// Messages that may be sent to the `EventLoop`.
#[derive(Debug)]
pub enum Msg {
    /// Data that should be written to the PTY.
    Input(Cow<'static, [u8]>),

    /// Indicates that the `EventLoop` should shut down, as Nebula is shutting down.
    Shutdown,

    /// Instruction to resize the PTY.
    Resize(WindowSize),

    /// Preview a new primary grid geometry without telling the child.
    /// The alternate screen keeps the PTY's coordinates until a full resize.
    ///
    /// Keep local grid reflow separate from notifying the child. The legacy shell
    /// has always done this (`window_context/split.rs`: grids every drag tick,
    /// PTYs on settle). The
    /// two halves have opposite cost profiles: a client-side reflow is cheap and
    /// reversible, while every `ResizePseudoConsole` makes conhost rewrap its
    /// own buffer, and those rewraps accumulate cursor-row drift that nothing
    /// can undo. So the grid follows the pointer frame by frame — the viewport
    /// on screen is always a real reflow of the real geometry — and only the
    /// child is debounced.
    ///
    /// Goes through the same channel as `Resize` on purpose: the resize branch
    /// drains everything readable against the old geometry first, so absolute
    /// CUP sequences produced at the old width are never parsed into the new
    /// grid. A UI thread reaching into `Term::resize` directly would skip that.
    ResizeGrid(WindowSize),

    /// Report the cell size in pixels without touching the console.
    ///
    /// A pane whose first layout already matches the grid it spawned with never
    /// sends `Resize`, so the stream would never learn its cell size — and
    /// `CSI 16 t` (`\x1b[6;height;widtht`) would go unanswered. Clients that ask
    /// for it, yazi's older protocol driver among them, then fall back to scaling a
    /// preview against the whole pane and stretching it. This message carries
    /// only the metrics: no `ResizePseudoConsole`, no reflow, no debounce.
    CellMetrics(WindowSize),
}

/// The main event loop.
///
/// Handles all the PTY I/O and runs the PTY parser which updates terminal
/// state.
pub struct EventLoop<T: tty::EventedPty, U: EventListener> {
    poll: Arc<Poller>,
    pty: T,
    rx: PeekableReceiver<LocalMessage>,
    tx: Sender<LocalMessage>,
    terminal: Arc<FairMutex<Term<U>>>,
    event_proxy: U,
    drain_on_exit: bool,
    ref_test: bool,
    remote_hook_token: Option<String>,
}

impl<T, U> EventLoop<T, U>
where
    T: tty::EventedPty + event::OnResize + Send + 'static,
    U: EventListener + Send + 'static,
{
    /// Create a new event loop.
    pub fn new(
        terminal: Arc<FairMutex<Term<U>>>,
        event_proxy: U,
        pty: T,
        drain_on_exit: bool,
        ref_test: bool,
    ) -> io::Result<EventLoop<T, U>> {
        let (tx, rx) = mpsc::channel();
        let poll = Poller::new()?.into();
        if pty.bringup_da1_primed() {
            terminal.lock().suppress_primed_da1();
        }
        Ok(EventLoop {
            poll,
            pty,
            tx,
            rx: PeekableReceiver::new(rx),
            terminal,
            event_proxy,
            drain_on_exit,
            ref_test,
            remote_hook_token: None,
        })
    }

    pub fn channel(&self) -> EventLoopSender {
        EventLoopSender { sender: Destination::Pty(self.tx.clone()), poller: self.poll.clone() }
    }

    /// Bind in-band hook delivery to this PTY before its reader starts.
    pub fn set_remote_hook_token(&mut self, token: String) {
        self.remote_hook_token = Some(token);
    }

    /// Drain the channel.
    ///
    /// Returns `Err(())` on shutdown. Coalesce sizes until the old geometry drains.
    fn drain_recv_channel(&mut self, state: &mut State) -> Result<(), ()> {
        // A drag can queue several sizes during one ResizePseudoConsole.
        // Only coalesce messages with the same destination: a new commit
        // supersedes all earlier previews, but not the other way around.
        let resize = &mut state.pending_resize;
        while let Some(LocalMessage { msg, mouse }) = self.rx.recv() {
            match msg {
                Msg::Input(input) => state.write_list.push_back((input, mouse)),
                Msg::Resize(size) => {
                    *resize = Some(PendingResize::Commit { size, preview: None });
                },
                Msg::ResizeGrid(size) => match resize {
                    Some(PendingResize::Commit { preview, .. }) => *preview = Some(size),
                    _ => *resize = Some(PendingResize::Preview(size)),
                },
                Msg::CellMetrics(window_size) => {
                    // Metrics only: the console keeps its geometry, but the
                    // stream can now answer cell-size queries — including ones
                    // that arrived before the first layout.
                    // A later commit must not restore stale cell metrics.
                    if let Some(PendingResize::Commit { size, .. }) = resize {
                        size.cell_width = window_size.cell_width;
                        size.cell_height = window_size.cell_height;
                    }
                    state.stream.resize_and_answer(window_size, &self.event_proxy);
                },
                Msg::Shutdown => return Err(()),
            }
        }

        Ok(())
    }

    /// 向 conhost 要光标真值并把本地网格滚到同一坐标系。
    ///
    /// `expect_rows` 非 None 时只采信视口高度已经等于该值的读数：
    /// `ResizePseudoConsole` 之后 conhost 若还停在旧几何，它报的行号属于上一
    /// 个坐标系，照它对账会把网格滚到更错的位置。宁可放弃这一次——死线上的
    /// 兜底探针会再来一遍。
    fn realign_to_conpty(&mut self, stage: &str, expect_rows: Option<u16>) {
        let Some(probe) = self.pty.child_pid().and_then(conpty_cursor_probe) else {
            return;
        };
        if resize_trace_enabled() {
            eprintln!(
                "[nebula:resize-trace] {stage} conhost row={} rows={} expect_rows={expect_rows:?}",
                probe.row, probe.rows,
            );
        }
        if expect_rows.is_some_and(|rows| rows != probe.rows) {
            return;
        }
        let mut terminal = self.terminal.lock();
        trace_terminal_state(&format!("before-{stage}"), &terminal);
        terminal.conpty_realign(probe.row);
        trace_terminal_state(&format!("after-{stage}"), &terminal);
        drop(terminal);
        self.event_proxy.send_event(Event::Wakeup);
    }

    #[inline]
    fn pty_read<X>(
        &mut self,
        state: &mut State,
        buf: &mut [u8],
        mut writer: Option<&mut X>,
    ) -> io::Result<usize>
    where
        X: Write,
    {
        let mut unprocessed = 0;
        let mut processed = 0;
        let mut parser_input_bytes = 0;
        let mut read_error = None;

        // Reserve the next terminal lock for PTY reading.
        let _terminal_lease = Some(self.terminal.lease());
        let mut terminal = None;

        loop {
            // Apply the remaining grid budget before reading. A single drain of
            // the Windows pipe can otherwise hand us its entire 1 MiB backlog.
            let limit = buf.len().min(MAX_LOCKED_READ - processed);
            let before = unprocessed;
            match self.pty.reader().read(&mut buf[unprocessed..limit]) {
                // This is received on Windows/macOS when no more data is readable from the PTY.
                Ok(0) if unprocessed == 0 => break,
                Ok(got) => {
                    // Startup profiling: the process-wide first PTY output ≈
                    // the console host finished its bring-up handshake and
                    // the shell started talking. The first chunks are dumped
                    // escaped so a silent boot can be aligned with the host's
                    // handshake byte for byte.
                    {
                        use std::sync::atomic::{AtomicUsize, Ordering};
                        static CHUNKS: AtomicUsize = AtomicUsize::new(0);
                        let index = CHUNKS.fetch_add(1, Ordering::Relaxed);
                        if index == 0 {
                            crate::pty_trace("first conout bytes");
                        }
                        if index < 12 {
                            let shown = &buf[unprocessed..unprocessed + got.min(200)];
                            crate::pty_trace(&format!(
                                "conout chunk {index} ({got} bytes): {}",
                                shown.escape_ascii()
                            ));
                        }
                    }
                    unprocessed += got;
                },
                Err(err) => match err.kind() {
                    ErrorKind::Interrupted | ErrorKind::WouldBlock => {
                        // Go back to mio if we're caught up on parsing and the PTY would block.
                        if unprocessed == 0 {
                            break;
                        }
                    },
                    // A hangup can follow valid bytes while the grid is busy.
                    // Commit the prefix and its wakeup before reporting the error.
                    _ if unprocessed == 0 => {
                        read_error = Some(err);
                        break;
                    },
                    _ => read_error = Some(err),
                },
            }

            // A grid lease already reserves our turn. If no more bytes are
            // available, park on the grid rather than spinning on an empty PTY
            // until the renderer releases it. A caller may pass a small buffer.
            let drained = before == unprocessed;
            let terminal = match &mut terminal {
                Some(terminal) => terminal,
                None => terminal.insert(match self.terminal.try_lock_unfair() {
                    None if drained || unprocessed == limit => self.terminal.lock_unfair(),
                    None => continue,
                    Some(terminal) => terminal,
                }),
            };

            // Write a copy of the bytes to the ref test file.
            if let Some(writer) = &mut writer {
                writer.write_all(&buf[..unprocessed]).unwrap();
            }

            parser_input_bytes +=
                state.stream.feed(&mut **terminal, &self.event_proxy, &buf[..unprocessed]);
            trace_terminal_state("after-pty-read", &terminal);

            processed += unprocessed;
            unprocessed = 0;

            // Assure we're not blocking the terminal too long unnecessarily.
            if read_error.is_some() || processed >= MAX_LOCKED_READ {
                break;
            }
        }

        // Compare parser input with its buffered tail, including injected
        // markers on both sides. Wire bytes alone can hide a committed prefix.
        if state.stream.sync_bytes_count() < parser_input_bytes && processed > 0 {
            self.event_proxy.send_event(Event::Wakeup);
        }

        if let Some(error) = read_error {
            return Err(error);
        }

        // Boot profiling: a readable wake that carried no bytes is the
        // signature of a lost or spurious wakeup; report only the first few.
        if processed == 0 {
            use std::sync::atomic::{AtomicUsize, Ordering};
            static EMPTY_READS: AtomicUsize = AtomicUsize::new(0);
            if EMPTY_READS.fetch_add(1, Ordering::Relaxed) < 8 {
                crate::pty_trace("pty_read: readable wake with no bytes");
            }
        }

        Ok(processed)
    }

    pub fn spawn(self) -> JoinHandle<(Self, State)> {
        self.try_spawn().expect("thread spawn works")
    }

    /// Preserve the existing spawn API for callers which cannot propagate I/O
    /// errors, but let the application fail an individual pane under pressure.
    pub fn try_spawn(mut self) -> io::Result<JoinHandle<(Self, State)>> {
        thread::try_spawn_named("PTY reader", move || {
            let mut state = State::default();
            if let Some(token) = self.remote_hook_token.take() {
                state.stream.set_remote_hook_token(token);
            }
            let mut buf = [0u8; MAX_LOCKED_READ];

            let poll_opts = PollMode::Level;
            let mut interest = PollingEvent::readable(0);

            // Register TTY through EventedRW interface.
            if let Err(err) = unsafe { self.pty.register(&self.poll, interest, poll_opts) } {
                self.report_failure(format!("PTY registration failed: {err}"));
                let _ = self.pty.deregister(&self.poll);
                return (self, state);
            }

            let mut events = Events::with_capacity(NonZeroUsize::new(1024).unwrap());

            let mut pipe = if self.ref_test {
                Some(File::create("./nebula.recording").expect("create nebula recording"))
            } else {
                None
            };

            // Reason the transport died without a child exit, reported after
            // the loop: without it the app never learns the session is gone
            // and the tab turns into a zombie (unresponsive input, no notice).
            let mut failure: Option<String> = None;

            let mut last_input_offset = state.stream.input_offset;
            let mut pty_size = None;
            'event_loop: loop {
                let sync_deadline = state.stream.next_sync_timeout();
                let deadline = match (sync_deadline, state.align_at) {
                    (Some(sync), Some(align)) => Some(sync.min(align)),
                    (sync, align) => sync.or(align),
                };
                let timeout = if let Some(at) = deadline {
                    let now = Instant::now();
                    // A read can yield at MAX_LOCKED_READ just before the end
                    // marker. Give ready bytes another nonblocking poll, but
                    // don't let unrelated events starve a silent stream's timer.
                    let made_progress = state.stream.input_offset != last_input_offset;
                    last_input_offset = state.stream.input_offset;
                    if !made_progress && sync_deadline.is_some_and(|sync| now >= sync) {
                        state.stream.stop_sync(&mut *self.terminal.lock());
                        self.event_proxy.send_event(Event::Wakeup);
                        continue;
                    }
                    Some(at.saturating_duration_since(now))
                } else {
                    None
                };

                // A full batch may be the last output before the child goes quiet.
                // Poll without blocking until the pending resize sees a short read.
                let timeout =
                    if state.pending_resize.is_some() { Some(Duration::ZERO) } else { timeout };
                events.clear();
                if let Err(err) = self.poll.wait(&mut events, timeout) {
                    match err.kind() {
                        ErrorKind::Interrupted => continue,
                        _ => {
                            error!("Event loop polling error: {err}");
                            failure = Some(format!("event loop polling error: {err}"));
                            break 'event_loop;
                        },
                    }
                }

                // ConPTY 光标对账到点：向 conhost 要真值并把本地网格滚到同
                // 一坐标系（机理见 `Term::conpty_realign`）。这是兜底的一次
                // ——resize 边界上已经同步对过一次账，这里只补 conhost 事后
                // 才塌缩的情况，所以不校验视口高度。
                if state.align_at.is_some_and(|at| Instant::now() >= at) {
                    state.align_at = None;
                    self.realign_to_conpty("align", None);
                }

                if state.pending_resize.is_none() && events.is_empty() && self.rx.peek().is_none() {
                    continue;
                }
                if self.drain_recv_channel(&mut state).is_err() {
                    break;
                }

                let child_ready =
                    events.iter().any(|event| event.key == tty::PTY_CHILD_EVENT_TOKEN);
                let mut resume_mouse = false;
                if state.needs_write() && !child_ready {
                    match self.write_ready_prefix(&mut state, &events, interest.writable) {
                        Ok(deferred) => resume_mouse = deferred,
                        Err(err) => {
                            error!("Error writing to PTY in event loop: {err}");
                            failure = Some(format!("PTY write failed: {err}"));
                            break 'event_loop;
                        },
                    }
                }

                // Keep old-width CUP output on the old grid. Between full batches
                // service input, shutdown and superseding sizes. A queued child
                // exit needs the original final drain because there is no next poll.
                let mut read_serviced = state.pending_resize.is_some();
                let resize = if read_serviced {
                    loop {
                        match self.pty_read(&mut state, &mut buf, pipe.as_mut()) {
                            Ok(processed) if processed < MAX_LOCKED_READ => {
                                break state.pending_resize.take();
                            },
                            Ok(_) if child_ready => continue,
                            Ok(_) => break None,
                            // The slave can close between a PTY commit and
                            // its queued preview. Wait for the normal exit
                            // event, just like the ordinary readable path.
                            #[cfg(target_os = "linux")]
                            Err(err) if err.raw_os_error() == Some(libc::EIO) => {
                                state.pending_resize = None;
                                resume_mouse = false;
                                break None;
                            },
                            Err(err) => {
                                error!("PTY read before resize failed: {err}");
                                failure = Some(format!("PTY read before resize failed: {err}"));
                                break 'event_loop;
                            },
                        }
                    }
                } else {
                    None
                };

                if let Some(resize) = resize {
                    let (window_size, notify_pty) = match resize {
                        PendingResize::Preview(size) => (size, false),
                        PendingResize::Commit { size, preview } => {
                            // Drain output from the PTY commit before applying
                            // the newer grid preview on the next turn.
                            state.pending_resize = preview.map(PendingResize::Preview);
                            (size, true)
                        },
                    };
                    // Match ConPTY's order: reflow the client model
                    // first, then ask ConPTY to resize. ResizePseudoConsole is
                    // synchronous; repaint bytes it produces are consumed by
                    // the normal readable-event path below against this grid.
                    {
                        let mut terminal = self.terminal.lock();
                        // Until the first commit, the pre-preview grid is the
                        // spawn geometry. CellMetrics never commits a PTY size.
                        if notify_pty {
                            pty_size = Some(window_size);
                        }
                        let committed = *pty_size.get_or_insert_with(|| WindowSize {
                            num_cols: terminal.columns() as u16,
                            num_lines: terminal.screen_lines() as u16,
                            ..window_size
                        });
                        let preview = (!notify_pty).then_some(window_size);
                        if let Some(size) = grid_resize_target(&terminal, committed, preview) {
                            trace_terminal_state("before-resize", &terminal);
                            terminal.resize_with_pty(size, committed);
                            trace_terminal_state(
                                if notify_pty { "after-resize" } else { "after-resize-grid" },
                                &terminal,
                            );
                        }
                    }
                    // Grid-only: the child keeps the geometry it is producing
                    // output for, so conhost's buffer is untouched and there is
                    // nothing to reconcile against — skip both the
                    // ResizePseudoConsole and the align probe. Keep the viewport
                    // wakeup even when the alternate grid stays unchanged.
                    if !notify_pty {
                        self.event_proxy.send_event(Event::Wakeup);
                    } else {
                        self.pty.on_resize(window_size);
                        // A child waiting for its cell size may never write another byte.
                        state.stream.resize_and_answer(window_size, &self.event_proxy);
                        // 对账的唯一可信时点就是这里：`ResizePseudoConsole` 是同步
                        // 的，返回时 conhost 已按新宽度 rewrap 完毕，而本地网格还是
                        // 纯 reflow 的结果——两侧都没有被重绘字节动过，行号差就是
                        // 两种折行语义的真实差值。等到下面 pty_read 把 PSReadLine
                        // 的绝对 CUP 解析进来，光标已经被搬到 conhost 的坐标上，
                        // 差值归零，判据就永久丢失了（字节取证：分屏后 after-resize
                        // 是 cursor=15/prompts=[15]，120ms 后的 before-align 已经变成
                        // cursor=19/prompts=[15]——错位既成事实却测不出来）。
                        self.realign_to_conpty("align-sync", Some(window_size.num_lines));
                        // conhost 事后才做的塌缩/重锚探不到，留一次死线兜底；新
                        // resize 顺延死线，风暴天然合并成一次探针。
                        state.align_at = Some(Instant::now() + ALIGN_DELAY);
                        self.event_proxy.send_event(Event::Wakeup);
                    }
                }

                for event in events.iter() {
                    match event.key {
                        tty::PTY_CHILD_EVENT_TOKEN => {
                            if let Some(tty::ChildEvent::Exited(status)) =
                                self.pty.next_child_event()
                            {
                                if let Some(status) = status {
                                    self.event_proxy.send_event(Event::ChildExit(status));
                                }
                                if self.drain_on_exit {
                                    // No next poll will service a full final batch. Allow one
                                    // buffer of output, not an unbounded descendant stream.
                                    let mut remaining = READ_BUFFER_SIZE;
                                    while remaining > 0 {
                                        match self.pty_read(&mut state, &mut buf, pipe.as_mut()) {
                                            Ok(n) if n >= MAX_LOCKED_READ => {
                                                remaining = remaining.saturating_sub(n);
                                            },
                                            _ => break,
                                        }
                                    }
                                }
                                self.terminal.lock().exit();
                                self.event_proxy.send_event(Event::Wakeup);
                                break 'event_loop;
                            }
                        },

                        tty::PTY_READ_WRITE_TOKEN => {
                            if event.is_interrupt() {
                                // Don't try to do I/O on a dead PTY.
                                continue;
                            }

                            // Level-triggered duplicates are not separate read budgets.
                            if event.readable && (!read_serviced || child_ready) {
                                read_serviced = true;
                                if let Err(err) = self.pty_read(&mut state, &mut buf, pipe.as_mut())
                                {
                                    // On Linux, a `read` on the master side of a PTY can fail
                                    // with `EIO` if the client side hangs up.  In that case,
                                    // just loop back round for the inevitable `Exited` event.
                                    // This sucks, but checking the process is either racy or
                                    // blocking.
                                    #[cfg(target_os = "linux")]
                                    if err.raw_os_error() == Some(libc::EIO) {
                                        resume_mouse = false;
                                        continue;
                                    }

                                    error!("Error reading from PTY in event loop: {err}");
                                    failure = Some(format!("PTY read failed: {err}"));
                                    break 'event_loop;
                                }
                            }
                        },
                        _ => (),
                    }
                }

                // One output turn is enough: a continuous redraw must not
                // starve clicks or the keys queued behind them.
                if resume_mouse && let Err(err) = self.pty_write(&mut state) {
                    error!("Error writing to PTY in event loop: {err}");
                    failure = Some(format!("PTY write failed: {err}"));
                    break 'event_loop;
                }

                // Register write interest if necessary.
                let needs_write = state.needs_write();
                if needs_write != interest.writable {
                    interest.writable = needs_write;

                    // Re-register with new interest.
                    if let Err(err) = self.pty.reregister(&self.poll, interest, poll_opts) {
                        failure = Some(format!("PTY interest update failed: {err}"));
                        break 'event_loop;
                    }
                }
            }

            // Announce a transport death exactly like a child exit so the
            // app's existing teardown runs (`exit()` triggers `Event::Exit`).
            // The child-exit and shutdown paths leave `failure` unset.
            if let Some(reason) = failure {
                self.report_failure(reason);
            }

            // The evented instances are not dropped here so deregister them explicitly.
            let _ = self.pty.deregister(&self.poll);

            (self, state)
        })
    }

    fn report_failure(&self, reason: String) {
        error!("{reason}");
        self.event_proxy.send_event(Event::PtyFailure(reason));
        self.terminal.lock().exit();
        self.event_proxy.send_event(Event::Wakeup);
    }
}

/// Helper type which tracks how much of a buffer has been written.
struct Writing {
    source: Cow<'static, [u8]>,
    mouse: Option<MouseBatch>,
    written: usize,
}

#[derive(Clone, Copy)]
struct MouseBatch {
    generation: u64,
    report_len: NonZeroU32,
    required: TermMode,
}

impl MouseBatch {
    fn allowed(&self, (generation, mode): (u64, TermMode)) -> bool {
        generation == self.generation && mode.intersects(self.required)
    }
}

pub struct Notifier(pub EventLoopSender);

impl event::Notify for Notifier {
    fn notify<B>(&self, bytes: B)
    where
        B: Into<Cow<'static, [u8]>>,
    {
        let bytes = bytes.into();
        // Terminal hangs if we send 0 bytes through.
        if bytes.is_empty() {
            return;
        }

        let _ = self.0.send(Msg::Input(bytes));
    }
}

impl event::OnResize for Notifier {
    fn on_resize(&mut self, window_size: WindowSize) {
        let _ = self.0.send(Msg::Resize(window_size));
    }
}

impl Notifier {
    /// Only application mouse reports are bound to a negotiated generation.
    /// Literal text, key sequences and protocol replies never use this path.
    /// Repeat a single report `count` times with one transport wakeup.
    pub fn notify_mouse_report(&self, report: Vec<u8>, generation: u64, count: usize) {
        self.send_mouse(report, generation, count, TermMode::MOUSE_MODE);
    }

    /// Switching motion levels preserves held buttons but can revoke hover
    /// or drag. Recheck the specific capability when the PTY becomes writable.
    pub fn notify_mouse_motion(&self, report: Vec<u8>, generation: u64, drag: bool) {
        let mut required = TermMode::MOUSE_MOTION;
        if drag {
            required |= TermMode::MOUSE_DRAG;
        }
        self.send_mouse(report, generation, 1, required);
    }

    fn send_mouse(&self, report: Vec<u8>, generation: u64, count: usize, required: TermMode) {
        let Some(report_len) = u32::try_from(report.len()).ok().and_then(NonZeroU32::new) else {
            return;
        };
        let bytes = match count {
            0 => return,
            1 => report,
            _ => report.repeat(count),
        };
        let mouse = MouseBatch { generation, report_len, required };
        let _ = self.0.enqueue(Msg::Input(bytes.into()), Some(mouse));
    }

    /// Preview `window_size` on the primary grid without resizing the child.
    /// See [`Msg::ResizeGrid`] for why the two halves are split.
    pub fn on_resize_grid(&mut self, window_size: WindowSize) {
        let _ = self.0.send(Msg::ResizeGrid(window_size));
    }

    /// Tell the stream its cell size without resizing anything. See
    /// [`Msg::CellMetrics`].
    pub fn on_cell_metrics(&mut self, window_size: WindowSize) {
        let _ = self.0.send(Msg::CellMetrics(window_size));
    }
}

#[derive(Debug)]
pub enum EventLoopSendError {
    /// Error polling the event loop.
    Io(io::Error),

    /// Error sending a message to the event loop.
    Send(mpsc::SendError<Msg>),
}

impl Display for EventLoopSendError {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            EventLoopSendError::Io(err) => err.fmt(f),
            EventLoopSendError::Send(err) => err.fmt(f),
        }
    }
}

impl std::error::Error for EventLoopSendError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            EventLoopSendError::Io(err) => err.source(),
            EventLoopSendError::Send(err) => err.source(),
        }
    }
}

struct LocalMessage {
    msg: Msg,
    mouse: Option<MouseBatch>,
}

#[derive(Clone)]
enum Destination {
    Pty(Sender<LocalMessage>),
    Standalone(Sender<Msg>),
}

#[derive(Clone)]
pub struct EventLoopSender {
    sender: Destination,
    poller: Arc<Poller>,
}

impl EventLoopSender {
    /// 为非 PTY 传输创建消息通道，继续复用应用既有的输入、缩放和关闭协议。
    pub fn standalone() -> io::Result<(Self, Receiver<Msg>)> {
        let (sender, receiver) = mpsc::channel();
        Ok((
            Self { sender: Destination::Standalone(sender), poller: Arc::new(Poller::new()?) },
            receiver,
        ))
    }

    pub fn send(&self, msg: Msg) -> Result<(), EventLoopSendError> {
        self.enqueue(msg, None)
    }

    fn enqueue(&self, msg: Msg, mouse: Option<MouseBatch>) -> Result<(), EventLoopSendError> {
        match &self.sender {
            Destination::Pty(sender) => sender
                .send(LocalMessage { msg, mouse })
                .map_err(|error| EventLoopSendError::Send(mpsc::SendError(error.0.msg)))?,
            Destination::Standalone(sender) => {
                sender.send(msg).map_err(EventLoopSendError::Send)?
            },
        }
        self.poller.notify().map_err(EventLoopSendError::Io)
    }

    /// A sender wired to nothing: the receiving side is dropped on the spot,
    /// so every `send` errors out and is discarded by the caller's `let _ =`.
    /// For panes with no PTY behind them (e.g. document-viewer tabs), whose
    /// input must be swallowed instead of reaching some other pane's shell.
    pub fn sink() -> Self {
        let (sender, _) = mpsc::channel();
        Self {
            sender: Destination::Standalone(sender),
            poller: Arc::new(Poller::new().expect("create sink poller")),
        }
    }
}

/// All of the mutable state needed to run the event loop.
///
/// Contains list of items to write, current write state, etc. Anything that
/// would otherwise be mutated on the `EventLoop` goes here.
#[derive(Default)]
pub struct State {
    write_list: VecDeque<(Cow<'static, [u8]>, Option<MouseBatch>)>,
    writing: Option<Writing>,
    pending_resize: Option<PendingResize>,
    stream: StreamProcessor,
    /// ConPTY 光标对账的死线：resize 提交后 `ALIGN_DELAY` 触发，见
    /// `conpty_cursor_probe`。
    align_at: Option<Instant>,
}

impl State {
    #[inline]
    fn ensure_next(&mut self) {
        if self.writing.is_none() {
            self.goto_next();
        }
    }

    #[inline]
    fn goto_next(&mut self) {
        self.writing = self.write_list.pop_front().map(Writing::new);
    }

    #[inline]
    fn take_current(&mut self) -> Option<Writing> {
        self.writing.take()
    }

    #[inline]
    fn needs_write(&self) -> bool {
        self.writing.is_some() || !self.write_list.is_empty()
    }

    #[inline]
    fn set_current(&mut self, new: Option<Writing>) {
        self.writing = new;
    }
}

impl Writing {
    #[inline]
    fn new((source, mouse): (Cow<'static, [u8]>, Option<MouseBatch>)) -> Writing {
        Writing { source, mouse, written: 0 }
    }

    #[inline]
    fn advance(&mut self, n: usize) {
        self.written += n;
    }

    #[inline]
    fn remaining_bytes(&self) -> &[u8] {
        &self.source[self.written..]
    }

    #[inline]
    fn finished(&self) -> bool {
        self.written >= self.source.len()
    }
}

struct PeekableReceiver<T> {
    rx: Receiver<T>,
    peeked: Option<T>,
}

impl<T> PeekableReceiver<T> {
    fn new(rx: Receiver<T>) -> Self {
        Self { rx, peeked: None }
    }

    fn peek(&mut self) -> Option<&T> {
        if self.peeked.is_none() {
            self.peeked = self.rx.try_recv().ok();
        }

        self.peeked.as_ref()
    }

    fn recv(&mut self) -> Option<T> {
        if self.peeked.is_some() {
            self.peeked.take()
        } else {
            match self.rx.try_recv() {
                Err(TryRecvError::Disconnected) => panic!("event loop channel closed"),
                res => res.ok(),
            }
        }
    }
}

#[cfg(test)]
mod startup_failure_tests;

#[cfg(test)]
mod tests;

#[cfg(all(test, unix))]
#[path = "event_loop/sync_tests.rs"]
mod sync_tests;

#[cfg(test)]
#[path = "event_loop/kitty_tests.rs"]
mod kitty_tests;

#[cfg(test)]
#[path = "event_loop/zmodem_tests.rs"]
mod zmodem_tests;

#[cfg(test)]
#[path = "event_loop/graphics_matrix.rs"]
mod graphics_matrix;
