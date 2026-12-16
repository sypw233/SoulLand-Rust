//! 斗罗大陆 · 魂师之路 —— Rust 终端文字 RPG
//!
//! cargo run --release                   交互游玩
//! cargo run --release -- --demo         自动演示
//! cargo run --release -- --seed 7       固定随机种子
//! cargo run --release -- --typewriter   打字机叙事

mod battle;
mod game;
mod model;
mod rng;
mod save;
mod story;
mod ui;
mod world;

use std::path::PathBuf;

use game::App;
use model::Player;
use rng::Rng;

struct Args {
    demo: bool,
    sim: Option<u32>,
    boss: Option<u8>,
    show: bool,
    runall: bool,
    area: Option<String>,
    seed: Option<u64>,
    save: PathBuf,
    typewriter: bool,
}

fn parse_args() -> Args {
    let mut a = Args {
        demo: false,
        sim: None,
        boss: None,
        show: false,
        runall: false,
        area: None,
        seed: None,
        save: PathBuf::from("douluo_save.txt"),
        typewriter: false,
    };
    let argv: Vec<String> = std::env::args().skip(1).collect();
    let mut i = 0;
    while i < argv.len() {
        match argv[i].as_str() {
            "--demo" | "-d" => a.demo = true,
            "--show" => a.show = true,
            "--runall" => a.runall = true,
            "--typewriter" | "-t" => a.typewriter = true,
            "--sim" => {
                if i + 1 < argv.len() {
                    a.sim = argv[i + 1].parse().ok();
                    i += 1;
                }
            }
            "--boss" => {
                if i + 1 < argv.len() {
                    a.boss = argv[i + 1].parse().ok();
                    i += 1;
                }
            }
            "--area" => {
                if i + 1 < argv.len() {
                    a.area = Some(argv[i + 1].clone());
                    i += 1;
                }
            }
            "--seed" | "-s" => {
                if i + 1 < argv.len() {
                    a.seed = argv[i + 1].parse().ok();
                    i += 1;
                }
            }
            "--save" => {
                if i + 1 < argv.len() {
                    a.save = PathBuf::from(&argv[i + 1]);
                    i += 1;
                }
            }
            "--help" | "-h" => {
                println!("斗罗 · 魂师之路");
                println!("  --demo, -d        自动演示");
                println!("  --seed, -s <N>    固定随机种子");
                println!("  --save <PATH>     存档路径（默认 douluo_save.txt）");
                println!("  --typewriter, -t  打字机叙事");
                println!("  --sim <LV>        推演该等级的战斗胜率（开发用）");
                println!("  --area <KEY>      推演地图：hunt_outer/star_forest/hunt_deep/sea/jialing");
                println!("  --boss <CH>       推演第 N 章 BOSS 战（开发用）");
                println!("  --show            展示满配状态页（截图用）");
                std::process::exit(0);
            }
            _ => {}
        }
        i += 1;
    }
    a
}

/// Windows 控制台默认是本地代码页、且不开 VT 转义，中文和边框会全乱。
/// 这里直接把输出/输入代码页改成 UTF-8，并打开虚拟终端处理。
#[cfg(windows)]
fn init_console() {
    use std::ffi::c_void;

    #[link(name = "kernel32")]
    extern "system" {
        fn GetStdHandle(which: i32) -> *mut c_void;
        fn GetConsoleMode(handle: *mut c_void, mode: *mut u32) -> i32;
        fn SetConsoleMode(handle: *mut c_void, mode: u32) -> i32;
        fn SetConsoleOutputCP(cp: u32) -> i32;
        fn SetConsoleCP(cp: u32) -> i32;
        fn SetConsoleTitleW(title: *const u16) -> i32;
    }

    const STD_OUTPUT_HANDLE: i32 = -11;
    const ENABLE_VIRTUAL_TERMINAL_PROCESSING: u32 = 0x0004;

    unsafe {
        SetConsoleOutputCP(65001);
        SetConsoleCP(65001);
        let h = GetStdHandle(STD_OUTPUT_HANDLE);
        let mut mode = 0u32;
        if GetConsoleMode(h, &mut mode) != 0 {
            SetConsoleMode(h, mode | ENABLE_VIRTUAL_TERMINAL_PROCESSING);
        }
        let title: Vec<u16> = "斗罗大陆 · 魂师之路".encode_utf16().chain(std::iter::once(0)).collect();
        SetConsoleTitleW(title.as_ptr());
    }
}

#[cfg(not(windows))]
fn init_console() {}

fn main() {
    init_console();
    let args = parse_args();
    ui::enable_typewriter(args.typewriter);

    let rng = match args.seed {
        Some(s) => Rng::new(s),
        None => Rng::from_clock(),
    };
    let player = Player::tangsan();
    let mut app = App::new(player, rng, args.save);

    if args.runall {
        app.run_all();
    } else if args.show {
        app.showcase();
    } else if let Some(ch) = args.boss {
        app.sim_boss(ch);
    } else if let Some(level) = args.sim {
        let area = args.area.clone().unwrap_or_else(|| {
            match level {
                0..=20 => "hunt_outer",
                21..=45 => "star_forest",
                46..=68 => "hunt_deep",
                69..=84 => "sea",
                _ => "jialing",
            }
            .to_string()
        });
        app.sim(level, &area);
    } else if args.demo {
        app.demo();
    } else {
        app.run();
    }
}
