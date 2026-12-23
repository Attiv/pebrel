//! A pane owns its sample task. Replacing it cancels delivery across prompt,
//! foreground and settings changes, without polling an idle terminal.
use std::time::Duration;

use gpui::{App, Context, EventEmitter as _, SharedString};

use super::{Settings, TerminalView, TerminalViewEvent};
use crate::ai_hook::{
    AiHookEvent, AiHookKind, AiTurnOutcome,
    output_rate::{Rate, Sample},
};

#[derive(Default)]
pub(super) struct PaneRate {
    owner: Option<(String, String)>,
    value: Option<Rate>,
    task: Option<gpui::Task<()>>,
}

impl TerminalView {
    pub(super) fn observe_output_rate(&mut self, event: &AiHookEvent, cx: &mut Context<Self>) {
        if !event.local_transport
            || self.ssh_destination.is_some()
            || self.exited.is_some()
            || event.pane != Some(self.pane_id)
            || !cx.try_global::<Settings>().is_some_and(|s| s.agent_output_rate)
            || matches!(
                event.kind,
                AiHookKind::SessionStart | AiHookKind::SessionEnd | AiHookKind::PromptSubmit
            )
            || matches!(
                event.turn_outcome,
                AiTurnOutcome::Failed | AiTurnOutcome::Cancelled | AiTurnOutcome::Incomplete
            )
        {
            self.output_rate = PaneRate::default();
            return;
        }
        if !matches!(event.kind, AiHookKind::TurnDone | AiHookKind::ToolComplete) {
            return;
        }
        let Some(identity) = &self.ai_session else { return };
        if event.source != identity.source
            || event.session_id.as_ref().is_some_and(|id| id != &identity.session_id)
        {
            self.output_rate = PaneRate::default();
            return;
        }
        let finished = event.kind == AiHookKind::TurnDone;
        let owner = (identity.source.clone(), identity.session_id.clone());
        if finished || self.output_rate.owner.as_ref() != Some(&owner) {
            self.output_rate = PaneRate::default();
        }
        self.output_rate.owner = Some(owner);
        if event.source == "opencode" {
            self.output_rate.value = event.output_rate;
            return;
        }
        if !matches!(event.source.as_str(), "codex" | "claude") {
            return;
        }
        let codex = event.source == "codex";
        let sample = Sample {
            codex,
            session: identity.session_id.clone(),
            file: event.session_file.clone().or_else(|| {
                self.recovery
                    .target
                    .as_ref()
                    .filter(|t| {
                        t.source == event.source
                            && t.session_id.as_ref() == Some(&identity.session_id)
                    })
                    .and_then(|t| t.session_file.clone())
            }),
            turn: if codex { event.turn_id.clone() } else { event.prompt_id.clone() },
            received: event.received_at_ms,
            finished,
        };
        let executor = cx.background_executor().clone();
        self.output_rate.task = Some(cx.spawn(async move |this, cx| {
            // Coalesce tool bursts, and give Stop/notify time to flush the transcript.
            executor.timer(Duration::from_millis(if finished { 450 } else { 250 })).await;
            let rate = executor.spawn(async move { sample.read() }).await;
            let _ = this.update(cx, |view, cx| {
                if view.output_rate.value != rate {
                    view.output_rate.value = rate;
                    cx.emit(TerminalViewEvent::TitleChanged);
                    cx.notify();
                }
            });
        }));
    }

    pub(crate) fn with_output_rate(
        &self,
        title: SharedString,
        cx: &App,
        compact: bool,
    ) -> SharedString {
        let (Some(rate), Some((source, session)), Some(identity)) =
            (self.output_rate.value, &self.output_rate.owner, &self.ai_session)
        else {
            return title;
        };
        if self.exited.is_some()
            || &identity.source != source
            || &identity.session_id != session
            || !cx.try_global::<Settings>().is_some_and(|s| s.agent_output_rate)
        {
            return title;
        }
        if compact {
            format!("{:.1} tok/s · {title}", rate.per_second()).into()
        } else {
            format!("{title} · {:.1} tok/s · {} tok", rate.per_second(), rate.tokens).into()
        }
    }
}

#[cfg(all(test, feature = "gpui-test-support"))]
#[gpui::test]
fn title_follows_the_current_session_and_switch(cx: &mut gpui::TestAppContext) {
    let (view, window, _) = super::startup_tests::open(cx);
    view.update(window, |view, cx| {
        cx.global_mut::<Settings>().agent_output_rate = true;
        view.ai_session = Some(crate::display::AiSessionIdentity {
            source: "opencode".into(),
            session_id: "s".into(),
        });
        view.output_rate.owner = Some(("opencode".into(), "s".into()));
        view.output_rate.value = Rate::new(100, 2000);
        assert_eq!(view.with_output_rate("work".into(), cx, true), "50.0 tok/s · work");
        assert_eq!(view.with_output_rate("work".into(), cx, false), "work · 50.0 tok/s · 100 tok");
        cx.global_mut::<Settings>().agent_output_rate = false;
        assert_eq!(view.with_output_rate("work".into(), cx, true), "work");
        cx.global_mut::<Settings>().agent_output_rate = true;
        view.ai_session = None;
        assert_eq!(view.with_output_rate("work".into(), cx, true), "work");
    });
}
