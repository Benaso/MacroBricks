use crate::constant::INITPOSITIONVAL;
use crate::storage::save_records;
use crate::types::{Action, MouseEventRecord};
use rdev::{listen, Event, EventType};
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc, Mutex,
};
use std::thread;
use std::time::{Duration, Instant};

pub fn record_to_file(output: &str) -> anyhow::Result<()> {
    let running = Arc::new(AtomicBool::new(true));
    let running_clone = running.clone();

    println!("Start Recording, press Ctrl+C to stop...");

    // 捕获 Ctrl+C 信号
    {
        let running = running.clone();
        ctrlc::set_handler(move || {
            running.store(false, Ordering::SeqCst);
        })?;
    }

    let start = Instant::now();
    let records = Arc::new(Mutex::new(Vec::<MouseEventRecord>::new()));
    let last_pos = Arc::new(Mutex::new((INITPOSITIONVAL, INITPOSITIONVAL)));
    let output = output.to_string();

    // 启动监听线程
    {
        let rec_clone = records.clone();
        let pos_clone = last_pos.clone();
        let running_clone = running_clone.clone();

        thread::spawn(move || {
            let callback = move |event: Event| {
                if !running_clone.load(Ordering::SeqCst) {
                    // 停止监听时直接返回
                    return;
                }

                let elapsed = start.elapsed().as_millis();
                let mut recs = rec_clone.lock().unwrap();

                match event.event_type {
                    EventType::MouseMove { x, y } => {
                        let mut pos = pos_clone.lock().unwrap();
                        *pos = (x as i32, y as i32);
                        recs.push(MouseEventRecord {
                            timestamp_ms: elapsed,
                            action: Action::MouseMove { x: x as i32, y: y as i32 },
                        });
                    }
                    EventType::ButtonPress(btn) => {
                        let (x, y) = *pos_clone.lock().unwrap();
                        recs.push(MouseEventRecord {
                            timestamp_ms: elapsed,
                            action: Action::MouseDown {
                                button: format!("{:?}", btn),
                                x,
                                y,
                            },
                        });
                    }
                    EventType::ButtonRelease(btn) => {
                        let (x, y) = *pos_clone.lock().unwrap();
                        recs.push(MouseEventRecord {
                            timestamp_ms: elapsed,
                            action: Action::MouseUp {
                                button: format!("{:?}", btn),
                                x,
                                y,
                            },
                        });
                    }
                    EventType::Wheel { delta_x, delta_y } => {
                        let (x, y) = *pos_clone.lock().unwrap();
                        recs.push(MouseEventRecord {
                            timestamp_ms: elapsed,
                            action: Action::Wheel {
                                delta_x: delta_x as i32,
                                delta_y: delta_y as i32,
                                x,
                                y,
                            },
                        });
                    }
                    EventType::KeyPress(key) => {
                        recs.push(MouseEventRecord {
                            timestamp_ms: elapsed,
                            action: Action::KeyText {
                                text: format!("{:?}", key),
                            },
                        });
                    }
                    _ => {}
                };
            };

            if let Err(err) = listen(callback) {
                eprintln!("listening failed: {:?}", err);
            }
        });
    }

    // 主线程轮询退出信号
    while running.load(Ordering::SeqCst) {
        thread::sleep(Duration::from_millis(200));
    }

    // 保存记录
    let recs = records.lock().unwrap();
    if !recs.is_empty() {
        if let Err(e) = save_records(output.as_str(), &recs) {
            eprintln!("Save Failed: {:?}.", e);
        } else {
            println!("{} events have been saved to {}.", recs.len(), output);
        }
    } else {
        println!("No events captured; file not saved.");
    }

    Ok(())
}
