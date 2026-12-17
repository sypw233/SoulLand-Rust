//! 终端表现层：配色、面板、进度条、打字机叙事、输入。

use std::io::{self, Write};
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::sleep;
use std::time::Duration;

use crate::model::{Player, Soul, SoulRing};

pub const RESET: &str = "\x1b[0m";
pub const RED: &str = "\x1b[31m";
pub const GREEN: &str = "\x1b[32m";
pub const YELLOW: &str = "\x1b[33m";
pub const BLUE: &str = "\x1b[34m";
pub const MAGENTA: &str = "\x1b[35m";
pub const CYAN: &str = "\x1b[36m";
pub const GRAY: &str = "\x1b[90m";

static ANSI: AtomicBool = AtomicBool::new(true);
static TYPEWRITER: AtomicBool = AtomicBool::new(false);
static QUIET: AtomicBool = AtomicBool::new(false);

/// 推演模式：静音所有表现层输出，只保留结果
pub fn enable_quiet(on: bool) {
    QUIET.store(on, Ordering::Relaxed);
}

pub fn force(s: &str) {
    println!("{}", s);
}

pub fn enable_typewriter(on: bool) {
    TYPEWRITER.store(on, Ordering::Relaxed);
}

/// 关掉 ANSI 后所有配色自动退化为纯文本，方便在不支持转义的终端里跑
pub fn enable_ansi(on: bool) {
    ANSI.store(on, Ordering::Relaxed);
}

pub fn color(s: &str, c: &str) -> String {
    if ANSI.load(Ordering::Relaxed) {
        format!("{}{}{}", c, s, RESET)
    } else {
        s.to_string()
    }
}

pub fn strip_ansi(s: &str) -> String {
    let mut out = String::new();
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\x1b' {
            if chars.peek() == Some(&'[') {
                chars.next();
                for c2 in chars.by_ref() {
                    if c2.is_ascii_alphabetic() {
                        break;
                    }
                }
            }
        } else {
            out.push(c);
        }
    }
    out
}

fn char_width(c: char) -> usize {
    let cp = c as u32;
    let wide = matches!(cp,
        0x1100..=0x115F | 0x2E80..=0xA4CF | 0xAC00..=0xD7A3 |
        0xF900..=0xFAFF | 0xFE10..=0xFE19 | 0xFE30..=0xFE6F |
        0xFF00..=0xFF60 | 0xFFE0..=0xFFE6 | 0x1F300..=0x1FAFF);
    if wide { 2 } else { 1 }
}

pub fn width(s: &str) -> usize {
    strip_ansi(s).chars().map(char_width).sum()
}

pub fn say(s: &str) {
    if QUIET.load(Ordering::Relaxed) {
        return;
    }
    println!("{}", s);
}

pub fn blank() {
    if QUIET.load(Ordering::Relaxed) {
        return;
    }
    println!();
}

/// 叙事文本：开启打字机时逐字输出，否则整段打印
pub fn narrate(s: &str) {
    if QUIET.load(Ordering::Relaxed) {
        return;
    }
    if TYPEWRITER.load(Ordering::Relaxed) {
        let mut out = io::stdout();
        for c in s.chars() {
            print!("{}", c);
            out.flush().ok();
            let d = if "，。！？；：".contains(c) { 90 } else { 18 };
            sleep(Duration::from_millis(d));
        }
        println!();
    } else {
        println!("{}", s);
    }
}

pub fn heading(s: &str) {
    if QUIET.load(Ordering::Relaxed) {
        return;
    }
    println!();
    println!("{}", color(&format!("◆ {}", s), CYAN));
    println!("{}", color(&"─".repeat(width(&format!("◆ {}", s))), GRAY));
}

pub fn banner() {
    let lines = vec![
        color("斗 罗 大 陆 · 魂 师 之 路", "\x1b[1;93m"),
        color("SOUL MASTER PATH  ·  a terminal RPG written in Rust", GRAY),
    ];
    panel("魂师之路", &lines);
    println!("{}", color("  十级一环，一环一技。从圣魂村走到封号斗罗。", GRAY));
}

pub fn panel(title: &str, lines: &[String]) {
    if QUIET.load(Ordering::Relaxed) {
        return;
    }
    let w = lines.iter().map(|l| width(l)).max().unwrap_or(0).max(width(title));
    let fill = w.saturating_sub(width(title)) + 1;
    println!("{}", color(&format!("╭─{}{}╮", title, "─".repeat(fill)), GRAY));
    for l in lines {
        let pad = w.saturating_sub(width(l));
        println!("{} {}{} {}", color("│", GRAY), l, " ".repeat(pad), color("│", GRAY));
    }
    println!("{}", color(&format!("╰{}╯", "─".repeat(w + 2)), GRAY));
}

pub fn bar(cur: i32, max: i32, len: usize, c: &str) -> String {
    let max = max.max(1);
    let ratio = (cur as f64 / max as f64).clamp(0.0, 1.0);
    let filled = (ratio * len as f64).round() as usize;
    let body = format!("{}{}", color(&"█".repeat(filled), c), color(&"░".repeat(len - filled), GRAY));
    format!("[{}] {}/{}", body, cur.max(0), max)
}

pub fn hp_color(cur: i32, max: i32) -> &'static str {
    let r = cur as f64 / max.max(1) as f64;
    if r > 0.6 { GREEN } else if r > 0.3 { YELLOW } else { RED }
}

pub fn ring_text(r: SoulRing) -> String {
    color(&format!("{}环·{}", r.color_name(), r.quality()), r.ansi())
}

pub fn status_lines(p: &Player) -> Vec<String> {
    let mut v = Vec::new();
    let dual = if let Some(s2) = p.second {
        format!("  {}  {}", color("|", GRAY), color(s2.name(), MAGENTA))
    } else {
        String::new()
    };
    v.push(format!(
        "{}  {}{}  {} {}",
        color(&p.name, "\x1b[1;97m"),
        color(p.soul.name(), MAGENTA),
        dual,
        color(p.title(), CYAN),
        color(&format!("Lv.{}", p.level), "\x1b[1;93m")
    ));
    let mut marks = String::new();
    if p.buffs & crate::model::BUFF_TEMPER != 0 {
        marks.push_str(&color(" 淬体", GREEN));
    }
    if p.buffs & crate::model::BUFF_NINE != 0 {
        marks.push_str(&color(" 九宝", GREEN));
    }
    v.push(format!(
        "{}{}  {}  {}",
        color(p.soul.category(), GRAY),
        marks,
        if p.evolved { color("已觉醒", "\x1b[1;95m") } else { color("未觉醒", GRAY) },
        if p.god.is_some() {
            color(&format!("神位：{}", p.god.unwrap_or("")), "\x1b[1;93m")
        } else {
            color("神位：无", GRAY)
        }
    ));
    v.push(String::new());
    v.push(format!(
        "生命 {}",
        bar(p.hp, p.max_hp(), 18, hp_color(p.hp, p.max_hp()))
    ));
    v.push(format!("魂力 {}", bar(p.sp, p.max_sp(), 18, BLUE)));
    v.push(format!(
        "修为 {}/{}  ·  攻击 {}  防御 {}  速度 {}  暴击 {:.0}%",
        p.exp,
        p.exp_needed(),
        p.atk(),
        p.def(),
        p.spd(),
        p.crit() * 100.0
    ));
    v.push(format!("魂环 {}", ring_strip(p, false)));
    if p.second.is_some() {
        v.push(format!("{}魂环 {}", color("副", GRAY), ring_strip(p, true)));
    }
    v.push(bone_summary(p));
    let (_, _, _, _, _) = p.tool_bonus();
    v.push(format!(
        "魂导器 {}/{} {}   暗器保底 ×{:.2}",
        p.tools.len(),
        crate::model::TOOL_SLOTS,
        if p.tools.is_empty() {
            color("空手", GRAY)
        } else {
            color(&p.tools.join("·"), CYAN)
        },
        p.dart_mul()
    ));
    if let Some(f) = p.fusion() {
        v.push(format!("{} {}", color("武魂融合技", "\x1b[1;95m"), color(f, CYAN)));
    }
    let dart_total: u32 = p.darts.iter().sum();
    v.push(format!(
        "暗器 {} 支 · {} 类   伙伴 {}",
        dart_total,
        p.darts.iter().filter(|n| **n > 0).count(),
        if p.party.is_empty() {
            color("独自上路", GRAY)
        } else if p.party.len() <= 4 {
            color(&p.party.join("·"), CYAN)
        } else {
            color(
                &format!("{} 等{}人", p.party[..3].join("·"), p.party.len()),
                CYAN,
            )
        }
    ));
    v.push(format!(
        "魂币 {}  ·  {}  ·  第 {} 章",
        color(&p.coins.to_string(), YELLOW),
        p.area_name(),
        p.chapter
    ));
    v
}

fn ring_strip(p: &Player, second: bool) -> String {
    let list = if second { &p.rings2 } else { &p.rings };
    if list.is_empty() {
        return color("尚无", GRAY);
    }
    let chars: String = list
        .iter()
        .map(|r| color(r.color_name(), r.ansi()))
        .collect::<Vec<_>>()
        .join("");
    let top = list.iter().map(|r| r.year).max().unwrap_or(0);
    format!(
        "{}  {}/{}  最高{}",
        chars,
        list.len(),
        p.ring_capacity(),
        color(SoulRing { year: top }.quality(), GRAY)
    )
}

fn bone_summary(p: &Player) -> String {
    let empty: Vec<&str> = crate::model::Slot::ALL
        .into_iter()
        .filter(|s| p.bone_of(*s).is_none())
        .map(|s| s.short())
        .collect();
    if empty.is_empty() {
        format!("魂骨 {}/7  {}", p.bones.len(), color("七块齐全", "\x1b[1;93m"))
    } else {
        format!("魂骨 {}/7  空 {}", p.bones.len(), color(&empty.join("/"), GRAY))
    }
}

pub fn soul_card(idx: usize, s: Soul) {
    let m = s.mul();
    let skills = s.skills();
    let first: Vec<&str> = skills.iter().take(3).map(|k| k.name).collect();
    let lines = vec![
        format!("{} {}", color(s.name(), MAGENTA), color(s.epithet(), CYAN)),
        s.desc().to_string(),
        format!(
            "生命×{:.2}  魂力×{:.2}  攻击×{:.2}  防御×{:.2}  速度×{:.2}",
            m.hp, m.sp, m.atk, m.def, m.spd
        ),
        format!("前三个魂技：{}", color(&first.join(" / "), YELLOW)),
    ];
    panel(&format!("{}. {}", idx, s.name()), &lines);
}

pub fn bar_plain(p: &Player) -> String {
    format!(
        "{} {} | {} {}",
        color(&p.name, "\x1b[1;97m"),
        color(&format!("Lv.{} {}", p.level, p.title()), CYAN),
        bar(p.hp, p.max_hp(), 12, hp_color(p.hp, p.max_hp())),
        bar(p.sp, p.max_sp(), 12, BLUE)
    )
}

pub fn ask(prompt: &str) -> String {
    print!("{}", prompt);
    io::stdout().flush().ok();
    let mut buf = String::new();
    match io::stdin().read_line(&mut buf) {
        Ok(0) => "exit".to_string(),
        Ok(_) => buf.trim().to_string(),
        Err(_) => "exit".to_string(),
    }
}

