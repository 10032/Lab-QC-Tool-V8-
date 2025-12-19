#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod models;
mod logic;
mod automation;
mod ui;
mod app;
mod utils;

use app::QCApp;
use utils::load_chinese_fonts;

fn main() -> eframe::Result<()> {
    eframe::run_native(
        "Lab QC Tool V8",
        eframe::NativeOptions {
            viewport: eframe::egui::ViewportBuilder::default().with_inner_size([950.0, 750.0]),
            ..Default::default()
        },
        Box::new(|cc| {
            load_chinese_fonts(&cc.egui_ctx);
            Ok(Box::new(QCApp::default()))
        }),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use models::{AppParams, DistType};
    use logic::{generate_data, analyze};

    #[test]
    fn test_generate_data_normal() {
        let mut p = AppParams::default();
        p.dist_type = DistType::Normal;
        p.target = 100.0;
        p.cv = 2.0;
        let data = generate_data(&p);
        assert_eq!(data.len(), 31);
        assert!(data.iter().all(|v| v.is_finite()));
    }

    #[test]
    fn test_generate_data_lognormal_positive_mean() {
        let mut p = AppParams::default();
        p.dist_type = DistType::LogNormal;
        p.target = 100.0;
        p.bias = 0.0;
        let data = generate_data(&p);
        assert_eq!(data.len(), 31);
        assert!(data.iter().all(|v| v.is_finite() && *v > 0.0));
    }

    #[test]
    fn test_analyze_rules_1_3s() {
        let mut p = AppParams::default();
        p.rule_1_3s = true;
        p.target = 100.0;
        p.cv = 1.0;
        let method_sd = p.target * (p.cv / 100.0);
        let mut data = vec![100.0; 31];
        data[0] = 100.0 + 4.0 * method_sd;
        let res = analyze(&data, &p);
        let one_3s = res.violations.iter().find(|(name, _)| name == "1-3s");
        assert!(one_3s.is_some() && one_3s.unwrap().1);
        assert!(res.bad_indices.contains(&0));
    }
}
