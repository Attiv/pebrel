//! 原生答案阅读器打开入口。

use super::*;

impl TerminalView {
    fn open_answer(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.clear_output_hover(cx);
        self.reading.cancel_query();
        self.reading.cancel_copy();
        self.reading.panel = None;
        let Some(snapshot) = self.answers.latest.clone() else { return };
        let reader = cx
            .new(|cx| crate::gpui_shell::terminal::answer_reader::AnswerReader::new(snapshot, cx));
        if self.agent_activity.status() == crate::ai_agents::AgentStatus::Blocked {
            reader.update(cx, |reader, cx| reader.needs_attention(cx));
        }
        cx.subscribe_in(
            &reader,
            window,
            |view, _, _: &crate::gpui_shell::terminal::answer_reader::ReaderEvent, window, cx| {
                view.answer_reader = None;
                window.focus(&view.focus_handle, cx);
                cx.notify();
            },
        )
        .detach();
        let focus = reader.read(cx).focus_handle.clone();
        window.focus(&focus, cx);
        self.answer_reader = Some(reader);
        cx.notify();
    }
}
