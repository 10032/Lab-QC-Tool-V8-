use serde::{Deserialize, Serialize};
use std::collections::HashSet;

#[derive(Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum DistType {
    Normal,
    LogNormal,
}

#[derive(Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum SeparatorType {
    None,
    Enter,
    Tab,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct AppParams {
    pub target: f64,
    pub cv: f64,
    pub bias: f64,
    pub drift: f64,
    pub dist_type: DistType,
    pub typing_delay: u64,
    pub enter_delay: u64,
    pub separator: SeparatorType,
    pub rule_1_3s: bool,
    pub rule_2_2s: bool,
    pub rule_r_4s: bool,
    pub rule_10x: bool,
    pub rule_7t: bool,
    pub decimal_places: usize,
}

impl Default for AppParams {
    fn default() -> Self {
        Self {
            target: 100.0,
            cv: 2.0,
            bias: 0.0,
            drift: 0.0,
            dist_type: DistType::Normal,
            typing_delay: 50,
            enter_delay: 100,
            separator: SeparatorType::Enter,
            rule_1_3s: true,
            rule_2_2s: true,
            rule_r_4s: true,
            rule_10x: true,
            rule_7t: true,
            decimal_places: 2,
        }
    }
}

pub struct AnalysisResult {
    pub data: Vec<f64>,
    pub obs_mean: f64,
    pub obs_sd: f64,
    pub obs_cv: f64,
    pub method_sd: f64,
    pub violations: Vec<(String, bool)>,
    pub bad_indices: HashSet<usize>,
    pub timestamp: String,
}
