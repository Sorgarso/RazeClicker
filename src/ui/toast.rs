use std::collections::VecDeque;
use std::sync::atomic::Ordering::Relaxed;
use std::time::{Duration, Instant};

use egui::{
    Align2, Color32, CornerRadius, Id, LayerId, Order, Pos2, Rect, Stroke, StrokeKind, vec2,
};

use crate::i18n::{T, tr};
use crate::model::{key::key_name, settings::Settings};
use crate::ui::fonts::fa_data::{ICON_FA_CIRCLE_CHECK, ICON_FA_CIRCLE_EXCLAMATION};
use crate::ui::fonts::fonts::{icon_font, regular};
use crate::ui::theme::{ACCENT, CARD, CARD_BORDER, TEXT};

const LIFETIME: Duration = Duration::from_millis(3000);
const ANIMATION: f32 = 0.22;

#[derive(Clone)]
pub enum Toast {
    SettingsSaved,
    SettingsSaveFailed,
    SettingsReset,
    BindChanged(T, usize),
}

#[derive(Clone, Default)]
struct Toasts {
    pending: VecDeque<Toast>,
    active: Option<(Toast, Instant)>,
    binds: Option<[usize; 4]>,
    reset: bool,
}

fn id() -> Id {
    Id::new("toast_queue")
}

/// Queue a localized notification. Call from the UI thread and request a repaint.
pub fn push(ctx: &egui::Context, toast: Toast) {
    ctx.data_mut(|data| {
        let mut state: Toasts = data.get_temp(id()).unwrap_or_default();
        if matches!(toast, Toast::SettingsSaved) {
            state
                .pending
                .retain(|item| !matches!(item, Toast::SettingsSaved));
        }
        if state.pending.len() >= 5 {
            state.pending.pop_front();
        }
        state.pending.push_back(toast);
        data.insert_temp(id(), state);
    });
    ctx.request_repaint();
}

pub fn reset(ctx: &egui::Context) {
    ctx.data_mut(|data| {
        let mut state: Toasts = data.get_temp(id()).unwrap_or_default();
        state.reset = true;
        state.pending.push_back(Toast::SettingsReset);
        data.insert_temp(id(), state);
    });
    ctx.request_repaint();
}

pub fn show(ctx: &egui::Context, settings: &Settings) {
    let binds = [
        settings.hotkey.load(Relaxed),
        settings.key_button.load(Relaxed),
        settings.start_hotkey.load(Relaxed),
        settings.play_hotkey.load(Relaxed),
    ];
    let capturing = settings.capturing.load(Relaxed)
        || settings.capturing_key_button.load(Relaxed)
        || settings.capturing_start_hotkey.load(Relaxed)
        || settings.capturing_play_hotkey.load(Relaxed);
    let mut state: Toasts = ctx.data_mut(|d| d.get_temp(id()).unwrap_or_default());
    if !state.reset {
        if let Some(previous) = state.binds {
            let labels = [
                T::Hotkey,
                T::KeyboardKey,
                T::RecordingHotkey,
                T::PlaybackHotkey,
            ];
            for i in 0..binds.len() {
                if binds[i] != previous[i] {
                    state
                        .pending
                        .push_back(Toast::BindChanged(labels[i], binds[i]));
                }
            }
        }
    }
    state.reset = false;
    state.binds = Some(binds);
    if state
        .active
        .as_ref()
        .is_some_and(|(_, started)| started.elapsed() >= LIFETIME)
    {
        state.active = None;
    }
    if state.active.is_none() {
        state.active = state
            .pending
            .pop_front()
            .map(|toast| (toast, Instant::now()));
    }
    if capturing {
        ctx.request_repaint_after(Duration::from_millis(50));
    }
    if let Some((toast, started)) = &state.active {
        let elapsed = started.elapsed().as_secs_f32();
        let remaining = LIFETIME.as_secs_f32() - elapsed;
        let alpha = (elapsed / ANIMATION)
            .min(remaining / ANIMATION)
            .clamp(0.0, 1.0);
        let alpha = alpha * alpha * (3.0 - 2.0 * alpha);
        let text = match toast {
            Toast::SettingsSaved => tr(T::ToastSaved).to_owned(),
            Toast::SettingsSaveFailed => tr(T::ToastSaveFailed).to_owned(),
            Toast::SettingsReset => tr(T::ToastReset).to_owned(),
            Toast::BindChanged(label, key) => format!("{}: {}", tr(*label), key_name(*key)),
        };
        let painter = ctx.layer_painter(LayerId::new(Order::Tooltip, Id::new("toast_layer")));
        let galley = painter.layout_no_wrap(text, regular(14.0), TEXT.gamma_multiply(alpha));
        let width = galley.size().x + 56.0;
        let screen = ctx.content_rect();
        let rect = Rect::from_center_size(
            Pos2::new(
                screen.center().x,
                screen.top() + 31.0 - (1.0 - alpha) * 10.0,
            ),
            vec2(width, 40.0),
        );
        painter.rect(
            rect,
            CornerRadius::same(12),
            CARD.gamma_multiply(alpha),
            Stroke::new(1.0, CARD_BORDER.gamma_multiply(alpha)),
            StrokeKind::Inside,
        );
        let color = if matches!(toast, Toast::SettingsSaveFailed) {
            Color32::from_rgb(232, 90, 110)
        } else {
            ACCENT
        };
        painter.text(
            rect.left_center() + vec2(18.0, 0.0),
            Align2::CENTER_CENTER,
            if matches!(toast, Toast::SettingsSaveFailed) {
                ICON_FA_CIRCLE_EXCLAMATION
            } else {
                ICON_FA_CIRCLE_CHECK
            },
            icon_font(14.0),
            color.gamma_multiply(alpha),
        );
        painter.galley(
            rect.left_center() + vec2(36.0, -galley.size().y / 2.0),
            galley,
            TEXT.gamma_multiply(alpha),
        );
        if elapsed < ANIMATION || remaining < ANIMATION {
            ctx.request_repaint_after(Duration::from_millis(16));
        } else {
            ctx.request_repaint_after(Duration::from_secs_f32(remaining - ANIMATION));
        }
    }
    ctx.data_mut(|d| d.insert_temp(id(), state));
}
