use crate::models::{AppParams, AnalysisResult, DistType, SeparatorType};
use crate::logic::format_value;
use eframe::egui;
use egui_plot::{Legend, Line, MarkerShape, Plot, Points, HLine};

pub fn render_settings_panel(ui: &mut egui::Ui, p: &mut AppParams, input_target: &mut String, input_cv: &mut String, input_bias: &mut String, input_drift: &mut String, input_decimal_places: &mut String) {
    egui::CollapsingHeader::new("📊 参数设置").default_open(true).show(ui, |ui| {
        egui::Grid::new("param_grid").show(ui, |ui| {
            ui.label("Target:"); ui.text_edit_singleline(input_target); ui.end_row();
            ui.label("CV (%):"); ui.text_edit_singleline(input_cv); ui.end_row();
            ui.label("Bias:"); ui.text_edit_singleline(input_bias); ui.end_row();
            ui.label("Drift:"); ui.text_edit_singleline(input_drift); ui.end_row();
            ui.label("小数位数:"); ui.text_edit_singleline(input_decimal_places); ui.end_row();
            ui.label("分布:"); 
            ui.horizontal(|ui| {
                ui.radio_value(&mut p.dist_type, DistType::Normal, "正态");
                ui.radio_value(&mut p.dist_type, DistType::LogNormal, "对数");
            });
            ui.end_row();
        });
    });

    ui.add_space(5.0);
    egui::CollapsingHeader::new("📏 规则配置").default_open(false).show(ui, |ui| {
        ui.checkbox(&mut p.rule_1_3s, "1-3s (单点 > 3SD)");
        ui.checkbox(&mut p.rule_2_2s, "2-2s (连续2点)");
        ui.checkbox(&mut p.rule_r_4s, "R-4s (连续2点差值≥4SD)");
        ui.checkbox(&mut p.rule_10x, "10x (偏离均值)");
        ui.checkbox(&mut p.rule_7t, "7-t (连续趋势)");
    });
}

pub fn render_automation_panel(ui: &mut egui::Ui, p: &mut AppParams, is_typing: bool) -> (bool, bool) {
    let mut start_clicked = false;
    let mut stop_clicked = false;

    egui::CollapsingHeader::new("⌨️ 自动化").default_open(true).show(ui, |ui| {
        ui.label(egui::RichText::new("🔑 快捷键: F6").strong().color(egui::Color32::LIGHT_BLUE));
        ui.label("按下 F6 键自动启动数据录入");

        ui.separator();

        ui.horizontal(|ui| {
            ui.label("输入间隔(ms):");
            ui.add(egui::DragValue::new(&mut p.typing_delay).range(10..=1000));
        });
        ui.horizontal(|ui| {
            ui.label("分隔符:");
            ui.radio_value(&mut p.separator, SeparatorType::None, "无");
            ui.radio_value(&mut p.separator, SeparatorType::Enter, "回车");
            ui.radio_value(&mut p.separator, SeparatorType::Tab, "Tab");
        });
        ui.horizontal(|ui| {
            ui.label("分隔符延迟(ms):");
            ui.add(egui::DragValue::new(&mut p.enter_delay).range(50..=2000));
        });

        if is_typing {
            if ui.button(egui::RichText::new("⏹ 停止录入").color(egui::Color32::WHITE).background_color(egui::Color32::RED)).clicked() {
                stop_clicked = true;
            }
        } else {
            if ui.button("▶ 启动录入").clicked() {
                start_clicked = true;
            }
        }
    });
    (start_clicked, stop_clicked)
}

pub fn render_plot(ui: &mut egui::Ui, res: &AnalysisResult, target: f64) {
    let height = ui.available_height() * 0.6;
    Plot::new("lj_plot")
        .height(height)
        .legend(Legend::default())
        .show(ui, |plot_ui| {
            let method_sd = res.method_sd;

            let mut normal_pts = Vec::new();
            let mut bad_pts = Vec::new();
            for (i, &v) in res.data.iter().enumerate() {
                let x = i as f64 + 1.0;
                if res.bad_indices.contains(&i) {
                    bad_pts.push([x, v]);
                } else {
                    normal_pts.push([x, v]);
                }
            }

            let all_points: Vec<[f64; 2]> = res.data.iter().enumerate()
                .map(|(i, &v)| [i as f64 + 1.0, v]).collect();
            
            plot_ui.line(Line::new("Trend", all_points));
            plot_ui.points(Points::new("Normal", normal_pts));
            plot_ui.points(
                Points::new("Violation", bad_pts)
                    .shape(MarkerShape::Diamond)
                    .color(egui::Color32::RED)
            );

            plot_ui.hline(HLine::new("Target", target).color(egui::Color32::DARK_GRAY));
            plot_ui.hline(HLine::new("+2SD", target + 2.0*method_sd).color(egui::Color32::from_rgb(100, 100, 255)));
            plot_ui.hline(HLine::new("-2SD", target - 2.0*method_sd).color(egui::Color32::from_rgb(100, 100, 255)));
            plot_ui.hline(HLine::new("+3SD", target + 3.0*method_sd).color(egui::Color32::from_rgb(255, 100, 100)));
            plot_ui.hline(HLine::new("-3SD", target - 3.0*method_sd).color(egui::Color32::from_rgb(255, 100, 100)));
        });
}

pub fn render_stats_summary(ui: &mut egui::Ui, res: &AnalysisResult, decimal_places: usize, show_all_data: &mut bool) -> bool {
    let mut export_clicked = false;
    ui.horizontal(|ui| {
        ui.heading("📊 统计摘要");
        if ui.button("💾 导出 CSV").clicked() {
            export_clicked = true;
        }
    });

    ui.columns(3, |cols| {
        cols[0].group(|ui| {
            ui.label(format!("Mean: {}", format_value(res.obs_mean, decimal_places)));
            ui.label(format!("SD: {}", format_value(res.obs_sd, decimal_places)));
            ui.label(format!("CV: {}%", format_value(res.obs_cv, decimal_places)));
        });
        
        cols[1].group(|ui| {
            let mut clean = true;
            for (name, v) in &res.violations {
                if *v {
                    ui.colored_label(egui::Color32::RED, format!("❌ {}", name));
                    clean = false;
                }
            }
            if clean { ui.colored_label(egui::Color32::GREEN, "✅ PASS"); }
        });

        cols[2].group(|ui| {
            ui.horizontal(|ui| {
                ui.label("Data View");
                ui.checkbox(show_all_data, "All");
            });
            let limit = if *show_all_data { 31 } else { 4 };
            for (i, v) in res.data.iter().take(limit).enumerate() {
                let color = if res.bad_indices.contains(&i) { egui::Color32::RED } else { egui::Color32::GRAY };
                ui.colored_label(color, format!("{}: {}", i+1, format_value(*v, decimal_places)));
            }
        });
    });
    export_clicked
}
