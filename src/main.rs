mod recorder;
mod player;
mod types;
mod storage;
mod constant;

use std::env;

fn print_usage() {
    println!("用法:");
    println!("  DTautoTool record <output.json>   # 录制并保存到文件");
    println!("  DTautoTool play <input.json>      # 从文件回放");
}

fn main() -> anyhow::Result<()> {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        print_usage();
        return Ok(());
    }

    match args[1].as_str() {
        "record" => {
            let out = if args.len() >= 3 { &args[2] } else { "record.json" };
            recorder::record_to_file(out)?;
        }
        "play" => {
            if args.len() < 3 {
                eprintln!("请指定要回放的文件");
                print_usage();
                return Ok(());
            }
            player::play_from_file(&args[2])?;
        }
        _ => {
            print_usage();
        }
    }

    Ok(())
}
