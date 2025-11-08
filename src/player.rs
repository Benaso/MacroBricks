use crate::storage::load_records;
use crate::types::{Action};
use enigo::*;
use std::time::{Duration, Instant};
use crate::constant::INITINTVAL;

// Read the event sequence and use enigo to simulate playback, 
// replaying at specified time intervals.
pub fn play_from_file(path: &str) -> anyhow::Result<()> {
    let records = load_records(path)?;
    if records.is_empty() {
        println!("there are no event records in the file.");
        return Ok(())
    }

    println!("Loading {} events, playback will begin in 3 seconds...", records.len());
    std::thread::sleep(Duration::from_secs(3));

    let mut enigo = Enigo::new();

    let mut last_ts = records[0].timestamp_ms;
    let start = Instant::now();

    for rec in records {
        let wait_ms = if rec.timestamp_ms >= last_ts {
            rec.timestamp_ms - last_ts
        } else {
            INITINTVAL.try_into().unwrap()
        };
        std::thread::sleep(Duration::from_millis(wait_ms as u64));
        // run
        match rec.action {
            Action::MouseMove {x,  y } => {
                enigo.mouse_move_to(x, y);
            }
            Action::MouseDown { button, x:_, y:_ } => {
                match button.as_str() {
                    "Left" => enigo.mouse_down(MouseButton::Left),
                    "Right" => enigo.mouse_down(MouseButton::Right),
                    "Middle" => enigo.mouse_down(MouseButton::Middle),
                    _ => {}
                }
            }
            Action::MouseUp { button, x:_, y:_ } => {
                match button.as_str() {
                    "Left" => enigo.mouse_up(MouseButton::Left),
                    "Right" => enigo.mouse_up(MouseButton::Right),
                    "Middle" => enigo.mouse_up(MouseButton::Middle),
                    _ => {}
                }
            }
            Action::Wheel { delta_x: dx, delta_y: dy, x: _, y: _ } => {
                if dy != INITINTVAL {
                    enigo.mouse_scroll_y(dy);
                }
                if dx != INITINTVAL {
                    enigo.mouse_scroll_x(dx);
                }
            }
            Action::KeyText { text } => {
                if let Some(ch) = extract_char_from_key_debug(&text) {
                    let s = ch.to_string();
                    enigo.key_sequence(&s)
                } else {

                }
            }
        }

        last_ts = rec.timestamp_ms
    }

    println!("Playback complete, duration: {:?}", start.elapsed());
    Ok(())
}

fn extract_char_from_key_debug(s: &str) -> Option<char> {
    // rdev 的 Key Debug 例如 "Key::KeyA" 或 "Key::Layout('a')" 不同平台表现不同
    // 我们尽量解析 `Layout('x')` 或 `KeyA` 类形式
    if let Some(pos) = s.find("Layout(") {
        // like "Layout('a')"
        let part = &s[pos..];
        for ch in part.chars() {
            if ch.is_ascii_alphabetic() {
                return Some(ch);
            }
        }
    }
    // fallback: find last ASCII letter in string
    s.chars().rev().find(|c| c.is_ascii_alphanumeric()).map(|c| c)
}