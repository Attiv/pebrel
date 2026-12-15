//! 终端铃声（BEL）的处理与视觉/听觉反馈。

use super::*;

impl TerminalView {
    pub(super) fn on_bell(&mut self, cx: &mut Context<Self>) {
        // Typed hooks own this agent's result and attention notifications.
        // BEL carries neither success nor error metadata and must not add a
        // second completion card or sound to each failed retry.
        if self.agent_activity.hook_seen() {
            return;
        }
        if !self.play_bell_cue(cx) {
            return;
        }
        cx.emit(TerminalViewEvent::Notification(crate::notify::Notification::Bell {
            program: self.running_program.clone(),
        }));
        cx.emit(TerminalViewEvent::Bell);
        cx.notify();
    }

    /// Flash and/or beep according to the bell mode; false when the mode is `none`.
    pub(crate) fn play_bell_cue(&mut self, cx: &mut Context<Self>) -> bool {
        let mode = pebrel_settings::RuntimeSettings::load().bell;
        if mode == pebrel_settings::BellModeName::None {
            return false;
        }
        let audible_ok = if mode.audible() { Self::ring_audible() } else { false };
        if mode.visual() || (mode.audible() && !audible_ok) {
            self.flash_bell(cx);
        }
        true
    }

    #[cfg(test)]
    pub(crate) fn bell_flash_generation(&self) -> u64 {
        self.bell_flash_epoch
    }

    fn ring_audible() -> bool {
        crate::platform::beep()
    }

    fn flash_bell(&mut self, cx: &mut Context<Self>) {
        self.bell_flash = true;
        self.bell_flash_epoch = self.bell_flash_epoch.wrapping_add(1);
        let epoch = self.bell_flash_epoch;
        cx.notify();
        let executor = cx.background_executor().clone();
        cx.spawn(async move |this, cx| {
            executor.timer(std::time::Duration::from_millis(150)).await;
            let _ = this.update(cx, |view, cx| {
                if view.bell_flash_epoch == epoch {
                    view.bell_flash = false;
                    cx.notify();
                }
            });
        })
        .detach();
    }
}
