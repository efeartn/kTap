//! Always-on-top compact floating Mini-HUD viewport pill for kTap.

use egui::{Color32, Context, RichText, Rounding, Stroke, ViewportBuilder, ViewportId};

use crate::engine::executor::{ExecutionTelemetry, ExecutorState};
use crate::ui::theme::{
    styled_button, ACCENT_DANGER, ACCENT_PRIMARY, ACCENT_SUCCESS, ACCENT_WARNING, BG_CARD,
    BG_PANEL, BORDER_CONTROL, BORDER_SUBTLE, BTN_DANGER_BORDER, BTN_DANGER_SUBTLE,
    BTN_DANGER_SUBTLE_TEXT, BTN_NEUTRAL, CTA_SUCCESS, CTA_TEXT, TEXT_PRIMARY, TEXT_SECONDARY,
};

pub enum MiniHudAction {
    None,
    ToggleExecution,
    PanicStop,
    Expand,
}

#[allow(clippy::too_many_arguments)]
pub fn show_mini_hud(
    ctx: &Context,
    telem: &ExecutionTelemetry,
    is_running: bool,
    is_recording: bool,
    dry_run: bool,
    countdown_rem_s: Option<f32>,
    start_hk: &str,
    panic_hk: &str,
) -> MiniHudAction {
    let mut result = MiniHudAction::None;

    let extra_chars = (start_hk.len() + panic_hk.len()).saturating_sub(6);
    let dry_extra = if dry_run { 28.0 } else { 0.0 };
    let hud_w = (440.0 + extra_chars as f32 * 7.5 + dry_extra).clamp(440.0, 580.0);
    let vp_id = ViewportId::from_hash_of("ktap_mini_hud");
    let builder = ViewportBuilder::default()
        .with_title("kTap HUD")
        .with_inner_size([hud_w, 70.0])
        .with_resizable(false)
        .with_always_on_top();

    ctx.show_viewport_immediate(vp_id, builder, |hud_ctx, _class| {
        if hud_ctx.input(|i| i.viewport().close_requested()) {
            result = MiniHudAction::Expand;
        } else {
            result = draw_mini_hud_contents(
                hud_ctx,
                telem,
                is_running,
                is_recording,
                dry_run,
                countdown_rem_s,
                start_hk,
                panic_hk,
            );
        }
    });

    result
}

#[allow(clippy::too_many_arguments)]
pub fn draw_mini_hud_contents(
    hud_ctx: &Context,
    telem: &ExecutionTelemetry,
    is_running: bool,
    is_recording: bool,
    dry_run: bool,
    countdown_rem_s: Option<f32>,
    start_hk: &str,
    panic_hk: &str,
) -> MiniHudAction {
    let mut result = MiniHudAction::None;

    let (state_text, state_color, is_active) = if telem.state == ExecutorState::PausedTarget {
        ("\u{2022} WAITING".to_string(), ACCENT_WARNING, true)
    } else if is_running {
        ("\u{2022} RUNNING".to_string(), ACCENT_PRIMARY, true)
    } else if is_recording {
        ("\u{2022} RECORDING".to_string(), ACCENT_WARNING, false)
    } else if let Some(rem) = countdown_rem_s {
        (format!("{rem:.1}s"), ACCENT_WARNING, true)
    } else {
        match telem.state {
            ExecutorState::PanicAborted => ("\u{2022} ABORTED".to_string(), ACCENT_DANGER, false),
            ExecutorState::Error => ("\u{2022} ERROR".to_string(), ACCENT_DANGER, false),
            _ => ("\u{2022} READY".to_string(), ACCENT_SUCCESS, false),
        }
    };
    let sub_text = if dry_run {
        format!("{} cycles \u{00B7} DRY", telem.cycles_completed)
    } else {
        format!("{} cycles", telem.cycles_completed)
    };

    let card_border = if is_running
        || telem.state == ExecutorState::PausedTarget
        || is_recording
        || countdown_rem_s.is_some()
        || matches!(
            telem.state,
            ExecutorState::PanicAborted | ExecutorState::Error
        ) {
        Color32::from_rgba_unmultiplied(state_color.r(), state_color.g(), state_color.b(), 140)
    } else {
        BORDER_SUBTLE
    };

    egui::CentralPanel::default()
        .frame(
            egui::Frame::none()
                .fill(BG_PANEL)
                .inner_margin(egui::Margin::same(6.0)),
        )
        .show(hud_ctx, |ui| {
            egui::Frame::none()
                .fill(BG_CARD)
                .stroke(Stroke::new(1.0_f32, card_border))
                .rounding(Rounding::same(10.0))
                .inner_margin(egui::Margin::symmetric(10.0, 6.0))
                .show(ui, |ui| {
                    ui.horizontal_centered(|ui| {
                        let (stripe_rect, _) =
                            ui.allocate_exact_size(egui::vec2(3.0, 32.0), egui::Sense::hover());
                        ui.painter()
                            .rect_filled(stripe_rect, Rounding::same(2.0), state_color);
                        ui.vertical(|ui| {
                            ui.label(
                                RichText::new(state_text)
                                    .size(12.0)
                                    .strong()
                                    .color(state_color),
                            );
                            ui.label(
                                RichText::new(sub_text)
                                    .monospace()
                                    .size(11.0)
                                    .color(TEXT_SECONDARY),
                            );
                        });

                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if styled_button(
                                ui,
                                "Expand",
                                BTN_NEUTRAL,
                                TEXT_PRIMARY,
                                BORDER_CONTROL,
                            )
                            .clicked()
                            {
                                result = MiniHudAction::Expand;
                            }

                            let panic_txt = format!("Panic ({panic_hk})");
                            if styled_button(
                                ui,
                                &panic_txt,
                                BTN_DANGER_SUBTLE,
                                BTN_DANGER_SUBTLE_TEXT,
                                BTN_DANGER_BORDER,
                            )
                            .clicked()
                            {
                                result = MiniHudAction::PanicStop;
                            }

                            let (run_txt, run_fill, run_fg) = if is_active {
                                (
                                    format!("\u{25A0} Stop ({start_hk})"),
                                    ACCENT_DANGER,
                                    Color32::WHITE,
                                )
                            } else {
                                (
                                    format!("\u{25B6} Start ({start_hk})"),
                                    CTA_SUCCESS,
                                    CTA_TEXT,
                                )
                            };
                            if styled_button(ui, &run_txt, run_fill, run_fg, run_fill).clicked() {
                                result = MiniHudAction::ToggleExecution;
                            }
                        });
                    });
                });
        });

    result
}
