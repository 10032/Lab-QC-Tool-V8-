use crate::models::{AppParams, AnalysisResult, DistType};
use rand::prelude::*;
use rand_distr::{LogNormal, Normal};
use std::collections::HashSet;
use chrono::Local;

pub fn generate_data(params: &AppParams) -> Vec<f64> {
    let mut rng = rand::rng();
    let mut data = Vec::with_capacity(31);
    let cv_ratio = params.cv / 100.0;
    let method_sd = params.target * cv_ratio;
    let mut current_mean = params.target + params.bias;

    let sigma_log = (1.0 + cv_ratio.powi(2)).ln().sqrt();

    for _ in 0..31 {
        let val = match params.dist_type {
            DistType::Normal => {
                match Normal::new(current_mean, method_sd) {
                    Ok(dist) => dist.sample(&mut rng),
                    Err(_) => current_mean,
                }
            }
            DistType::LogNormal => {
                if current_mean > 0.0 {
                    let mu_log = current_mean.ln() - 0.5 * sigma_log.powi(2);
                    match LogNormal::new(mu_log, sigma_log) {
                        Ok(dist) => dist.sample(&mut rng),
                        Err(_) => current_mean,
                    }
                } else {
                    let fallback_mean = current_mean.abs().max(1.0);
                    match Normal::new(fallback_mean, method_sd) {
                        Ok(dist) => dist.sample(&mut rng),
                        Err(_) => fallback_mean,
                    }
                }
            }
        };
        data.push(val);
        current_mean += params.drift;
    }
    data
}

pub fn analyze(data: &[f64], params: &AppParams) -> AnalysisResult {
    let method_sd = params.target * (params.cv / 100.0);
    let target = params.target;
    let mut violations = Vec::new();
    let mut bad_indices = HashSet::new();

    let process_mean = if !data.is_empty() {
        data.iter().sum::<f64>() / data.len() as f64
    } else {
        0.0
    };

    let mut mark_bad = |indices: &[usize]| {
        bad_indices.extend(indices.iter().copied());
    };

    // --- Rule: 1-3s (单点超 3SD) ---
    if params.rule_1_3s {
        let limit = 3.0 * method_sd;
        let mut v = false;
        for (i, &x) in data.iter().enumerate() {
            if (x - target).abs() > limit {
                v = true;
                mark_bad(&[i]);
            }
        }
        violations.push(("1-3s".to_string(), v));
    }

    // --- Rule: 2-2s (连续2点超 2SD 同侧) ---
    if params.rule_2_2s {
        let limit = 2.0 * method_sd;
        let mut v = false;
        for i in 0..data.len().saturating_sub(1) {
            let w = &data[i..=i+1];
            let all_high = w.iter().all(|&x| x > target + limit);
            let all_low = w.iter().all(|&x| x < target - limit);
            if all_high || all_low {
                v = true;
                mark_bad(&[i, i+1]);
            }
        }
        violations.push(("2-2s".to_string(), v));
    }

    // --- Rule: R-4s (连续2点差值 ≥ 4SD) ---
    if params.rule_r_4s {
        let limit = 4.0 * method_sd;
        let mut v = false;
        for i in 0..data.len().saturating_sub(1) {
            if (data[i] - data[i + 1]).abs() >= limit {
                v = true;
                mark_bad(&[i, i+1]);
            }
        }
        violations.push(("R-4s".to_string(), v));
    }

    // --- Rule: 10x (连续10点在过程均值同侧) ---
    if params.rule_10x {
        let mut v = false;
        for i in 0..data.len().saturating_sub(9) {
            let w = &data[i..i+10];
            let all_high = w.iter().all(|&x| x > process_mean);
            let all_low = w.iter().all(|&x| x < process_mean);
            if all_high || all_low {
                v = true;
                mark_bad(&(i..i+10).collect::<Vec<_>>());
            }
        }
        violations.push(("10x".to_string(), v));
    }

    // --- Rule: 7-t (连续7点呈升序或降序) ---
    if params.rule_7t {
        let mut v = false;
        if data.len() >= 7 {
            let diffs: Vec<f64> = data.windows(2).map(|w| w[1] - w[0]).collect();
            for i in 0..diffs.len().saturating_sub(5) {
                let w = &diffs[i..i+6];
                if w.iter().all(|&d| d > 1e-9) || w.iter().all(|&d| d < -1e-9) {
                    v = true;
                    mark_bad(&(i..i+7).collect::<Vec<_>>());
                }
            }
        }
        violations.push(("7-t".to_string(), v));
    }

    // 统计计算
    let n = data.len() as f64;
    let mean = if n > 0.0 { data.iter().sum::<f64>() / n } else { 0.0 };
    let var = if n > 1.0 {
        data.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / (n - 1.0)
    } else { 0.0 };
    let sd = var.sqrt();
    let cv = if mean != 0.0 { (sd / mean) * 100.0 } else { 0.0 };

    AnalysisResult {
        data: data.to_vec(),
        obs_mean: mean,
        obs_sd: sd,
        obs_cv: cv,
        method_sd,
        violations,
        bad_indices,
        timestamp: Local::now().format("%Y-%m-%d %H:%M:%S").to_string(),
    }
}

pub fn format_value(value: f64, decimal_places: usize) -> String {
    format!("{:.1$}", value, decimal_places.min(10))
}
