//! 斗罗大陆 · 魂师之路 —— Rust 终端文字 RPG
//!
//! cargo run --release                   交互游玩
//! cargo run --release -- --demo         自动演示
//! cargo run --release -- --seed 7       固定随机种子
//! cargo run --release -- --typewriter   打字机叙事

mod battle;
mod game;
mod model;
mod net;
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
    host: Option<u16>,
    join: Option<String>,
    pvp_auto: bool,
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
        host: None,
        join: None,
        pvp_auto: false,
    };
    let argv: Vec<String> = std::env::args().skip(1).collect();
    let mut i = 0;
    while i < argv.len() {
        match argv[i].as_str() {
            "--demo" | "-d" => a.demo = true,
            "--show" => a.show = true,
            "--runall" => a.runall = true,
            "--typewriter" | "-t" => a.typewriter = true,
            "--host" => {
                // --host 或 --host 7777
                let mut port = net::DEFAULT_PORT;
                if i + 1 < argv.len() {
                    if let Ok(v) = argv[i + 1].parse::<u16>() {
                        port = v;
                        i += 1;
                    }
                }
                a.host = Some(port);
            }
            "--join" => {
                if i + 1 < argv.len() {
                    a.join = Some(argv[i + 1].clone());
                    i += 1;
                }
            }
            "--pvp-auto" => a.pvp_auto = true,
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
                println!("  --host [端口]     开一间局域网对战房（默认 {}）", net::DEFAULT_PORT);
                println!("  --join <IP[:端口]> 加入局域网对战");
                println!("  --pvp-auto        对战时自动出招（演示 / 联机压测用）");
                std::process::exit(0);
            }
            _ => {}
        }
        i += 1;
    }
    a
}

/// 初始化终端：Windows 上切到 UTF-8 代码页，并按终端能力决定是否输出 ANSI 配色。
/// 全程只用标准库，不碰任何 Win32 指针。
#[cfg(windows)]
fn init_console() {
    use std::io::IsTerminal;
    use std::process::{Command, Stdio};

    // chcp.com 与当前程序共用同一个控制台，跑完代码页就切到 65001，中文才不乱码
    let _ = Command::new("chcp.com")
        .arg("65001")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();

    // 只有在明确支持 ANSI 转义的终端里才上色：Windows Terminal / VS Code / ConEmu
    let tty = std::io::stdout().is_terminal();
    let env_ansi = std::env::var_os("WT_SESSION").is_some()
        || std::env::var("TERM_PROGRAM")
            .map(|v| {
                let l = v.to_ascii_lowercase();
                l.contains("vscode") || l.contains("terminal") || l.contains("wezterm")
            })
            .unwrap_or(false)
        || std::env::var("ConEmuANSI")
            .map(|v| v.eq_ignore_ascii_case("on"))
            .unwrap_or(false)
        || std::env::var("TERM")
            .map(|v| v.contains("xterm") || v.contains("ansi") || v.contains("256color"))
            .unwrap_or(false);
    let ansi = if tty { env_ansi } else { true };
    ui::enable_ansi(ansi);
    if tty && ansi {
        // OSC 标题序列：支持的终端会把窗口标题改成游戏名
        print!("\x1b]0;斗罗大陆 · 魂师之路\x07");
        let _ = std::io::Write::flush(&mut std::io::stdout());
    }
}

#[cfg(not(windows))]
fn init_console() {
    // Unix 侧默认上色；TERM=dumb 或显式 NO_COLOR 时退化成纯文本
    let plain = std::env::var("TERM").map(|v| v == "dumb").unwrap_or(false)
        || std::env::var_os("NO_COLOR").is_some();
    ui::enable_ansi(!plain);
}

fn main() {
    init_console();
    let args = parse_args();
    ui::enable_typewriter(args.typewriter);

    let rng = match args.seed {
        Some(s) => Rng::new(s),
        None => Rng::from_clock(),
    };
    let player = Player::tangsan();
    let mut app = App::new(player, rng, args.save.clone());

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
    } else if let Some(port) = args.host {
        pvp(&args, PvpRole::Host(port));
    } else if let Some(addr) = args.join.clone() {
        pvp(&args, PvpRole::Join(addr));
    } else {
        app.run();
    }
}

enum PvpRole {
    Host(u16),
    Join(String),
}

/// 局域网对战入口：带上自己的存档（没有就用初始唐三），连上以后进回合循环
fn pvp(args: &Args, role: PvpRole) {
    let mut me = crate::save::load(&args.save).unwrap_or_else(Player::tangsan);
    me.heal_full();
    ui::blank();
    ui::panel(
        "局域网对战",
        &[
            format!("你是 {} Lv.{}", me.name, me.level),
            format!(
                "生命 {} · 攻击 {} · 防御 {}",
                me.max_hp(),
                me.atk(),
                me.def()
            ),
            "两台机器连上同一个 WiFi / 交换机，一条 TCP 就能开打。".to_string(),
        ],
    );

    let link = match role {
        PvpRole::Host(port) => net::Link::host(port),
        PvpRole::Join(addr) => net::Link::join(&addr),
    };
    match link {
        Ok(link) => {
            if let Err(e) = net::duel(me, link, args.pvp_auto) {
                ui::say(&format!("  对战中断：{}", e));
            }
        }
        Err(e) => {
            ui::say(&format!("  连不上：{}", e));
            ui::say("  房主先开 --host，另一方再 --join <IP>；端口不通就查一下防火墙。");
        }
    }
}
