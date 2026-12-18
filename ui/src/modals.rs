use super::*;

impl RustBindUiApp {
    pub(crate) fn render_phase3_modals(&mut self, ctx: &egui::Context) {
        let lang = self.lang();
        let s = lang.s();
        if self.show_wizard {
            let mut chosen: Option<StarterTemplate> = None;
            let mut dismissed = false;
            egui::Window::new(s.modal_wizard_title)
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
                .order(egui::Order::Foreground)
                .show(ctx, |ui| {
                    ui.label(s.modal_wizard_body);
                    ui.add_space(8.0);
                    ui.horizontal_wrapped(|ui| {
                        if ui.button(s.btn_template_empty).clicked() {
                            chosen = Some(StarterTemplate::Empty);
                        }
                        if ui.button(s.btn_template_coding).clicked() {
                            chosen = Some(StarterTemplate::Coding);
                        }
                        if ui.button(s.btn_template_gaming).clicked() {
                            chosen = Some(StarterTemplate::Gaming);
                        }
                        if ui.button(s.btn_close_diff).clicked() {
                            dismissed = true;
                        }
                    });
                });
            if let Some(template) = chosen {
                self.editor.apply_starter_template(template);
                self.show_wizard = false;
            } else if dismissed {
                self.show_wizard = false;
            }
        }
        if let Some(cfg) = self.recovery_draft.clone() {
            let mut restore = false;
            let mut discard = false;
            egui::Window::new(s.modal_recovery_title)
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
                .order(egui::Order::Foreground)
                .show(ctx, |ui| {
                    ui.label(s.modal_recovery_body);
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        if ui.button(s.btn_restore_draft).clicked() {
                            restore = true;
                        }
                        if ui.button(s.btn_discard_draft).clicked() {
                            discard = true;
                        }
                    });
                });
            if restore {
                self.editor.apply_draft_config(cfg);
                self.recovery_draft = None;
                if let Ok(path) = ConfigManager::default_recovery_draft_path() {
                    ConfigManager::clear_recovery_draft_at(&path);
                }
                self.show_toast(false, s.toast_draft_restored);
            } else if discard {
                self.recovery_draft = None;
                if let Ok(path) = ConfigManager::default_recovery_draft_path() {
                    ConfigManager::clear_recovery_draft_at(&path);
                }
                self.show_toast(false, s.toast_recovery_discarded);
            }
        }
        if self.show_diff_modal {
            let summary = self.editor.draft_diff_summary();
            let can_save = self
                .editor
                .can_save_with_validation(self.cached_validation.is_ok());
            let mut save = false;
            let mut close = false;
            egui::Window::new(s.modal_diff_title)
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
                .order(egui::Order::Foreground)
                .show(ctx, |ui| {
                    ui.label(lang.fmt_diff_summary(
                        summary.added_rules,
                        summary.modified_rules,
                        summary.removed_rules,
                        summary.groups_changed,
                        summary.settings_changed,
                    ));
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        if ui
                            .add_enabled(can_save, egui::Button::new(s.btn_save))
                            .clicked()
                        {
                            save = true;
                        }
                        if ui.button(s.btn_close_diff).clicked() {
                            close = true;
                        }
                    });
                });
            if save && self.editor.save().is_ok() {
                if let Ok(path) = ConfigManager::default_recovery_draft_path() {
                    ConfigManager::clear_recovery_draft_at(&path);
                }
                self.show_diff_modal = false;
                self.request_reload(ctx);
            } else if close {
                self.show_diff_modal = false;
            }
        }
        if self.show_guide {
            let mut close = false;
            egui::Window::new(s.guide_title)
                .collapsible(false)
                .resizable(true)
                .default_width(460.0)
                .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
                .order(egui::Order::Foreground)
                .show(ctx, |ui| {
                    egui::ScrollArea::vertical()
                        .max_height(360.0)
                        .show(ui, |ui| {
                            ui.add(egui::Label::new(s.guide_body).wrap());
                        });
                    ui.add_space(8.0);
                    if ui.button(s.btn_close_diff).clicked() {
                        close = true;
                    }
                });
            if close {
                self.show_guide = false;
            }
        }
    }
}
