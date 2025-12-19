use crate::models::{AppParams, SeparatorType};
use crate::logic::format_value;
use enigo::{Enigo, Settings, Key, Direction, Keyboard};
use std::sync::{Arc, atomic::{AtomicBool, Ordering}};
use std::thread;
use std::time::Duration;
use std::collections::VecDeque;
use parking_lot::Mutex;
use chrono::Local;

#[cfg(target_os = "windows")]
use winapi::um::winuser::GetAsyncKeyState;

const VKEY_F6: i32 = 0x75;

pub fn spawn_automation_task(
    data: Vec<f64>,
    params: AppParams,
    is_typing: Arc<AtomicBool>,
    logs: Arc<Mutex<VecDeque<String>>>,
) {
    thread::spawn(move || {
        let mut enigo = match Enigo::new(&Settings::default()) {
            Ok(e) => e,
            Err(_) => {
                add_log_thread(&logs, "[ERROR] 无法初始化键盘控制".to_string());
                is_typing.store(false, Ordering::Relaxed);
                return;
            }
        };

        add_log_thread(&logs, format!("⚠️ 开始自动录入 (延迟: {}ms)", params.typing_delay));

        for val in data {
            if !is_typing.load(Ordering::Relaxed) {
                add_log_thread(&logs, "用户中止录入".to_string());
                break;
            }

            let text = format_value(val, params.decimal_places);
            if let Err(e) = enigo.text(&text) {
                add_log_thread(&logs, format!("⚠️ 输入失败: {:?}", e));
                break;
            }

            thread::sleep(Duration::from_millis(params.typing_delay));
            if !is_typing.load(Ordering::Relaxed) { break; }

            match params.separator {
                SeparatorType::Enter => {
                    let _ = enigo.key(Key::Return, Direction::Click);
                }
                SeparatorType::Tab => {
                    let _ = enigo.key(Key::Tab, Direction::Click);
                }
                SeparatorType::None => {}
            }

            thread::sleep(Duration::from_millis(params.enter_delay));
        }

        is_typing.store(false, Ordering::Relaxed);
        add_log_thread(&logs, "录入任务结束".to_string());
    });
}

pub fn keyboard_listener_loop(trigger_signal: Arc<AtomicBool>, shutdown: Arc<AtomicBool>) {
    #[cfg(target_os = "windows")]
    {
        use std::time::Instant;
        let mut last_trigger = Instant::now();

        while !shutdown.load(Ordering::Relaxed) {
            let f6_pressed = unsafe { GetAsyncKeyState(VKEY_F6) < 0 };
            if f6_pressed {
                if last_trigger.elapsed() > Duration::from_millis(300) {
                    trigger_signal.store(true, Ordering::Relaxed);
                    last_trigger = Instant::now();
                }
            }
            thread::sleep(Duration::from_millis(50));
        }
    }

    #[cfg(not(target_os = "windows"))]
    {
        while !shutdown.load(Ordering::Relaxed) {
            thread::sleep(Duration::from_millis(100));
        }
    }
}

fn add_log_thread(logs: &Arc<Mutex<VecDeque<String>>>, msg: String) {
    let mut l = logs.lock();
    let time = Local::now().format("%H:%M:%S");
    l.push_back(format!("[{}] {}", time, msg));
    if l.len() > 50 { l.pop_front(); }
}
