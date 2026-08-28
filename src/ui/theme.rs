pub fn install(ctx: &egui::Context) {
    let mut visuals = egui::Visuals::dark();
    visuals.panel_fill = egui::Color32::from_rgb(15, 17, 19);
    visuals.window_fill = egui::Color32::from_rgb(19, 22, 25);
    visuals.extreme_bg_color = egui::Color32::from_rgb(9, 11, 13);
    visuals.faint_bg_color = egui::Color32::from_rgb(25, 29, 32);
    visuals.widgets.noninteractive.bg_stroke =
        egui::Stroke::new(1.0, egui::Color32::from_rgb(65, 72, 76));
    visuals.widgets.inactive.corner_radius = egui::CornerRadius::same(2);
    visuals.widgets.hovered.corner_radius = egui::CornerRadius::same(2);
    visuals.widgets.active.corner_radius = egui::CornerRadius::same(2);
    visuals.window_corner_radius = egui::CornerRadius::same(2);
    ctx.set_visuals(visuals);

    let mut style = (*ctx.style_of(egui::Theme::Dark)).clone();
    style.spacing.item_spacing = egui::vec2(10.0, 8.0);
    style.spacing.button_padding = egui::vec2(12.0, 7.0);
    ctx.set_style_of(egui::Theme::Dark, style);
}
