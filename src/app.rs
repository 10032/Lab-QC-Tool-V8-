use crate::models::{AppParams, AnalysisResult, DistType};
use crate::logic::{generate_data, analyze, format_value};
use crate::automation::{spawn_automation_task, keyboard_listener_loop};
use crate::ui;
use eframe::egui;
use std::sync::{Arc, atomic::{AtomicBool, Ordering}};
use std::collections::VecDeque;
use std::thread;
use parking_lot::Mutex;
use rfd::FileDialog;
use chrono::Local;

pub struct QCApp {
    pub input_target: String,
    pub input_cv: String,
    pub input_bias: String,
    pub input_drift: String,
    pub input_decimal_places: String,
    
    pub params: Arc<Mutex<AppParams>>,
    pub result: Option<AnalysisResult>,
    
    pub is_typing: Arc<AtomicBool>,
    pub logs: Arc<Mutex<VecDeque<String>>>, 
    
    pub hotkey_trigger: Arc<AtomicBool>,
    pub show_all_data: bool,
    pub shutdown: Arc<AtomicBool>,
}

const CONFIG_FILE: &str = "qc_config.json";

impl Default for QCApp {
    fn default() -> Self {
        let hotkey_trigger = Arc::new(AtomicBool::new(false));
        let shutdown = Arc::new(AtomicBool::new(false));
        
        // 尝试从本地加载配置
        let params_val = Self::load_config().unwrap_or_default();
        
        let trigger_signal = hotkey_trigger.clone();
        let shutdown_signal = shutdown.clone();
        
        thread::spawn(move || {
            keyboard_listener_loop(trigger_signal, shutdown_signal);
        });

        Self {
            input_target: params_val.target.to_string(),
            input_cv: params_val.cv.to_string(),
            input_bias: params_val.bias.to_string(),
            input_drift: params_val.drift.to_string(),
            input_decimal_places: params_val.decimal_places.to_string(),
            params: Arc::new(Mutex::new(params_val)),
            result: None,
            is_typing: Arc::new(AtomicBool::new(false)),
            logs: Arc::new(Mutex::new({
                let mut dq = VecDeque::new();
                dq.push_back("系统就绪。快捷键: F6".to_string());
                dq
            })),
            hotkey_trigger,
            show_all_data: false,
            shutdown,
        }
    }
}

impl QCApp {
    fn load_config() -> Option<AppParams> {
        if let Ok(data) = std::fs::read_to_string(CONFIG_FILE) {
            serde_json::from_str(&data).ok()
        } else {
            None
        }
    }

    fn save_config(&self) {
        let p = self.params.lock();
        if let Ok(data) = serde_json::to_string_pretty(&*p) {
            let _ = std::fs::write(CONFIG_FILE, data);
        }
    }
    pub fn add_log(&self, msg: String) {
        let mut logs = self.logs.lock();
        let time = Local::now().format("%H:%M:%S");
        logs.push_back(format!("[{}] {}", time, msg));
        if logs.len() > 50 { logs.pop_front(); }
    }

    pub fn run_analysis(&mut self) {
        let params = {
            let mut p = self.params.lock();
            let mut has_error = false;

            if let Ok(v) = self.input_target.parse::<f64>() { 
                if v > 0.0 { p.target = v; } else { 
                    self.add_log("❌ 错误: Target 必须大于 0".to_string());
                    has_error = true;
                }
            } else {
                self.add_log(format!("❌ 错误: 无效的 Target 格式 '{}'", self.input_target));
                has_error = true;
            }

            if let Ok(v) = self.input_cv.parse::<f64>() { 
                if v > 0.0 && v <= 100.0 { p.cv = v; } else { 
                    self.add_log("❌ 错误: CV 应在 0-100% 之间".to_string());
                    has_error = true;
                }
            } else {
                self.add_log(format!("❌ 错误: 无效的 CV 格式 '{}'", self.input_cv));
                has_error = true;
            }

            if let Ok(v) = self.input_bias.parse() { p.bias = v; }
            if let Ok(v) = self.input_drift.parse() { p.drift = v; }

            if let Ok(v) = self.input_decimal_places.parse::<usize>() {
                if v <= 10 { p.decimal_places = v; } else { 
                    p.decimal_places = 10;
                    self.input_decimal_places = "10".to_string();
                }
            }

            if has_error {
                self.add_log("⚠️ 分析已使用上次有效的参数".to_string());
            }
            p.clone()
        };

        let mut gen_params = params.clone();
        if gen_params.dist_type == DistType::LogNormal && (gen_params.target + gen_params.bias) <= 0.0 {
            self.add_log("⚠️ LogNormal 需要正均值，已暂时回退为正态分布".to_string());
            gen_params.dist_type = DistType::Normal;
        }

        let data = generate_data(&gen_params);
        let result = analyze(&data, &gen_params);
        
        self.save_config(); 
        self.result = Some(result);
        self.add_log("数据分析完成".to_string());
    }

    pub fn spawn_automation(&mut self) {
        if self.is_typing.load(Ordering::Relaxed) { return; }
        self.run_analysis(); 
        let data = match &self.result {
            Some(res) => res.data.clone(),
            None => return,
        };
        
        let params = self.params.lock().clone();
        self.is_typing.store(true, Ordering::Relaxed);
        spawn_automation_task(data, params, self.is_typing.clone(), self.logs.clone());
    }

    pub fn export_csv(&self) {
        if let Some(res) = &self.result {
            let default_name = format!("QC_Data_{}.csv", Local::now().format("%Y%m%d_%H%M"));
            if let Some(path) = FileDialog::new()
                .set_file_name(&default_name)
                .save_file() 
            {
                match csv::Writer::from_path(path) {
                    Ok(mut wtr) => {
                        let decimal_places = self.params.lock().decimal_places;                
                        let _ = wtr.write_record(&["# Generated At", &res.timestamp]);
                        let _ = wtr.write_record(&["Method SD", &format_value(res.method_sd, decimal_places)]);
                        let _ = wtr.write_record(&["Obs Mean", &format_value(res.obs_mean, decimal_places)]);
                        let _ = wtr.write_record(&["# Violations"]);
                        for (name, v) in &res.violations {
                            if *v { let _ = wtr.write_record(&["# FAIL", name]); }
                        }
                        let _ = wtr.write_record(&["Day", "Value", "Status"]);
                        for (i, val) in res.data.iter().enumerate() {
                            let status = if res.bad_indices.contains(&i) { "FAIL" } else { "OK" };
                            let _ = wtr.write_record(&[format!("{}", i + 1), format_value(*val, decimal_places), status.to_string()]);
                        }
                        let _ = wtr.flush();
                        self.add_log("CSV 导出成功".to_string());
                    }
                    Err(e) => self.add_log(format!("❌ CSV 导出失败: {}", e)),
                }
            }
        }
    }
}

impl Drop for QCApp {
    fn drop(&mut self) {
        self.shutdown.store(true, Ordering::Relaxed);
    }
}

impl eframe::App for QCApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if self.hotkey_trigger.load(Ordering::Relaxed) {
            self.hotkey_trigger.store(false, Ordering::Relaxed);
            self.spawn_automation();
        }

        egui::SidePanel::left("settings").show(ctx, |ui_p| {
            ui_p.heading("🔬 Lab QC Tool V8");
            ui_p.separator();
            
            {
                let mut p = self.params.lock();
                ui::render_settings_panel(
                    ui_p, 
                    &mut p, 
                    &mut self.input_target, 
                    &mut self.input_cv, 
                    &mut self.input_bias, 
                    &mut self.input_drift, 
                    &mut self.input_decimal_places
                );
            }

            ui_p.add_space(10.0);
            if ui_p.button("⚡ 生成并分析").clicked() {
                self.run_analysis();
            }

            ui_p.separator();
            
            let is_typing = self.is_typing.load(Ordering::Relaxed);
            let (start, stop) = {
                let mut p = self.params.lock();
                ui::render_automation_panel(ui_p, &mut p, is_typing)
            };
            
            if start { self.spawn_automation(); }
            if stop { self.is_typing.store(false, Ordering::Relaxed); }
        });
        
        egui::TopBottomPanel::bottom("log").min_height(100.0).show(ctx, |ui_l| {
             ui_l.heading("📝 运行日志");
             let logs = self.logs.lock();
             egui::ScrollArea::vertical().stick_to_bottom(true).show(ui_l, |ui| {
                 for log in logs.iter() {
                     let color = if log.contains("❌") {
                         egui::Color32::LIGHT_RED
                     } else if log.contains("⚠️") {
                         egui::Color32::YELLOW
                     } else if log.contains("✅") || log.contains("成功") {
                         egui::Color32::LIGHT_GREEN
                     } else {
                         ui.visuals().text_color()
                     };
                     ui.label(egui::RichText::new(log).color(color));
                 }
             });
        });

        egui::CentralPanel::default().show(ctx, |ui_c| {
            if let Some(res) = &self.result {
                ui::render_plot(ui_c, res, self.params.lock().target);
                ui_c.separator();
                
                let decimal_places = self.params.lock().decimal_places;
                if ui::render_stats_summary(ui_c, res, decimal_places, &mut self.show_all_data) {
                    self.export_csv();
                }
            } else {
                ui_c.centered_and_justified(|ui| ui.label("请先生成数据"));
            }
        });

        if self.is_typing.load(Ordering::Relaxed) {
             ctx.request_repaint_after(std::time::Duration::from_millis(100));
        } else {
             ctx.request_repaint_after(std::time::Duration::from_millis(500));
        }
    }
}
