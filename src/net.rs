//! 局域网对战：一条 TCP 连接，一行一条消息，双方各算各的。
//!
//! 设计原则：**确定性**。PvP 里不掷骰子，同样的双方状态 + 同样的出招，
//! 两台机器算出来的血量必须一字不差，所以谁都不用等谁确认。
//!
//! 协议（纯文本，UTF-8，`\n` 分隔）：
//!
//! ```text
//! HELLO DOULUO/1 <名字> <等级>
//! SNAP
//! <存档格式的玩家快照，若干行>
//! SNAPEND
//! ACT <动作码> <参数>
//! CHK <hp> <sp> <stun>
//! BYE
//! ```

use std::io::{self, BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream, UdpSocket};

use crate::model::{Dart, Effect, Player, Skill};
use crate::save;
use crate::ui;

pub const MAGIC: &str = "DOULUO/1";
pub const DEFAULT_PORT: u16 = 7777;

/// 一局对战的出招
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Move {
    /// 普攻
    Attack,
    /// 第 i 个魂技（0 起）
    Skill(usize),
    /// 第 i 种暗器
    Dart(usize),
    /// 回魂丹
    Pill,
    /// 防御（本回合减伤，回一点魂力）
    Guard,
    /// 认输
    Resign,
    /// 被控住，动不了
    Wait,
}

impl Move {
    pub fn code(self) -> String {
        match self {
            Move::Attack => "A 0".to_string(),
            Move::Skill(i) => format!("S {}", i),
            Move::Dart(i) => format!("D {}", i),
            Move::Pill => "P 0".to_string(),
            Move::Guard => "G 0".to_string(),
            Move::Resign => "Q 0".to_string(),
            Move::Wait => "W 0".to_string(),
        }
    }

    pub fn parse(s: &str) -> Option<Move> {
        let mut it = s.split_whitespace();
        let tag = it.next()?;
        let arg: usize = it.next().and_then(|v| v.parse().ok()).unwrap_or(0);
        Some(match tag {
            "A" => Move::Attack,
            "S" => Move::Skill(arg.min(8)),
            "D" => Move::Dart(arg.min(7)),
            "P" => Move::Pill,
            "G" => Move::Guard,
            "Q" => Move::Resign,
            "W" => Move::Wait,
            _ => return None,
        })
    }

    fn label(self) -> String {
        match self {
            Move::Attack => "普攻".into(),
            Move::Skill(i) => format!("魂技#{}", i + 1),
            Move::Dart(i) => format!("暗器#{}", i + 1),
            Move::Pill => "回魂丹".into(),
            Move::Guard => "防御".into(),
            Move::Resign => "认输".into(),
            Move::Wait => "被控".into(),
        }
    }
}

/// 一条连接：写字走裸 stream，读字走 BufReader
pub struct Link {
    out: TcpStream,
    inp: BufReader<TcpStream>,
}

impl Link {
    pub fn host(port: u16) -> io::Result<Link> {
        let listener = TcpListener::bind(("0.0.0.0", port))?;
        ui::say(&format!(
            "  在 {} 上等对手进来……（Ctrl+C 退出）",
            ui::color(&format!(":{}", port), ui::CYAN)
        ));
        match lan_ip() {
            Some(ip) => ui::say(&format!(
                "  让对面执行：{}",
                ui::color(&format!("douluo --join {}:{}", ip, port), ui::YELLOW)
            )),
            None => ui::say("  本机好像没连局域网。用 ipconfig / ifconfig 查一下自己的 IP 再告诉对面。"),
        }
        let (stream, addr) = listener.accept()?;
        ui::say(&format!(
            "  {} 连进来了。",
            ui::color(&addr.to_string(), ui::GREEN)
        ));
        Link::wrap(stream)
    }

    pub fn join(addr: &str) -> io::Result<Link> {
        let addr = if addr.contains(':') {
            addr.to_string()
        } else {
            format!("{}:{}", addr, DEFAULT_PORT)
        };
        ui::say(&format!("  正在连 {} ……", ui::color(&addr, ui::CYAN)));
        let stream = TcpStream::connect(&addr)?;
        ui::say(&format!("  连上了。"));
        Link::wrap(stream)
    }

    fn wrap(stream: TcpStream) -> io::Result<Link> {
        stream.set_nodelay(true).ok();
        let inp = BufReader::new(stream.try_clone()?);
        Ok(Link { out: stream, inp })
    }

    pub fn send(&mut self, line: &str) -> io::Result<()> {
        self.out.write_all(line.as_bytes())?;
        self.out.write_all(b"\n")?;
        self.out.flush()
    }

    pub fn recv(&mut self) -> io::Result<String> {
        let mut buf = String::new();
        let n = self.inp.read_line(&mut buf)?;
        if n == 0 {
            return Err(io::Error::new(io::ErrorKind::UnexpectedEof, "对方断开连接"));
        }
        Ok(buf.trim_end_matches(['\r', '\n']).to_string())
    }

    /// 收场：发 BYE，关掉写方向，再给对面 0.4 秒把 BYE 读完，不因为对端先走就报错
    pub fn farewell(&mut self) {
        let _ = self.send("BYE");
        let _ = self.out.shutdown(std::net::Shutdown::Write);
        let _ = self.inp.get_ref().set_read_timeout(Some(std::time::Duration::from_millis(400)));
        let _ = self.recv();
    }

    /// 发送自己的资料：HELLO → SNAP → 存档格式正文 → SNAPEND
    pub fn send_profile(&mut self, p: &Player) -> io::Result<()> {
        self.send(&format!("HELLO {} {} {}", MAGIC, p.name, p.level))?;
        self.send("SNAP")?;
        for line in save::to_text(p).lines() {
            self.send(line)?;
        }
        self.send("SNAPEND")
    }

    /// 接收对方资料：校验握手行，再把 SNAP 段拼回一个 Player
    pub fn recv_profile(&mut self) -> io::Result<Player> {
        let hello = self.recv()?;
        let mut it = hello.split_whitespace();
        if it.next() != Some("HELLO") || it.next() != Some(MAGIC) {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "对方不是同一版本的游戏"));
        }
        let name = it.next().unwrap_or("无名魂师").to_string();
        let level: u32 = it.next().and_then(|v| v.parse().ok()).unwrap_or(1);

        let tag = self.recv()?;
        if tag != "SNAP" {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "对方没有发资料"));
        }
        let mut text = String::new();
        loop {
            let line = self.recv()?;
            if line == "SNAPEND" {
                break;
            }
            text.push_str(&line);
            text.push('\n');
        }
        let mut p = save::from_text(&text)
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "对方资料读不出来"))?;
        p.name = name;
        p.level = p.level.max(level.min(99));
        p.heal_full();
        Ok(p)
    }
}

/// 查本机在局域网里的地址：UDP connect 不发包，只问路由表要一个本地地址
pub fn lan_ip() -> Option<String> {
    let sock = UdpSocket::bind(("0.0.0.0", 0)).ok()?;
    sock.connect(("1.1.1.1", 80)).ok()?;
    let ip = sock.local_addr().ok()?.ip();
    if ip.is_unspecified() {
        return None;
    }
    // 169.254.x.x 是链路本地地址，说明这台机器压根没接局域网，别拿它误导人
    if ip.to_string().starts_with("169.254.") {
        return None;
    }
    Some(ip.to_string())
}

// ------------------------------------------------------------ 回合结算

/// 确定性伤害：不出随机数，双方算出来一定是同一个数
fn hit(atk: i32, def: i32, power: f64, pierce: bool) -> i32 {
    let ar = atk as f64 * power;
    let dr = if pierce { def as f64 * 0.15 } else { def as f64 * 0.60 };
    let raw = (ar - dr).max(ar * 0.12);
    (raw.round() as i32).max(1)
}

struct Side {
    player: Player,
    stun: u8,
    buff_atk: f64,
    buff_turns: u8,
    guard: bool,
}

impl Side {
    fn new(p: Player) -> Self {
        Side { player: p, stun: 0, buff_atk: 1.0, buff_turns: 0, guard: false }
    }
    fn tick(&mut self) {
        if self.buff_turns > 0 {
            self.buff_turns -= 1;
            if self.buff_turns == 0 {
                self.buff_atk = 1.0;
            }
        }
        if self.stun > 0 {
            self.stun -= 1;
        }
    }
    fn atk(&self) -> i32 {
        (self.player.atk() as f64 * self.buff_atk).round() as i32
    }
    /// 受到伤害：防御状态减伤 45%
    fn take(&mut self, dmg: i32, guarding: bool) -> i32 {
        if dmg <= 0 {
            return 0;
        }
        let d = if guarding { (dmg as f64 * 0.55).round() as i32 } else { dmg };
        let d = d.max(1);
        self.player.hp -= d;
        d
    }
}

/// 一次出招的结果，用来两边各自复现
struct Outcome {
    /// 对对手造成的伤害
    dmg: i32,
    /// 对自己造成的治疗
    heal: i32,
    /// 给自己上的攻击增益
    buff: Option<(f64, u8)>,
    /// 给对手上的控制回合
    stun: u8,
    /// 消耗的魂力
    sp_cost: u32,
    /// 说明文字
    log: Vec<String>,
}

fn year_scale(year: u32) -> f64 {
    1.0 + (year as f64 / 45_000.0).min(0.9)
}

fn ring_of(p: &Player, idx: usize) -> u32 {
    p.rings.get(idx).map(|r| r.year).unwrap_or(0)
}

fn effect_damage(effect: Effect, atk: i32, def: i32, scale: f64) -> (i32, Option<(f64, u8)>, u8, i32) {
    let mut dmg = 0;
    let mut buff = None;
    let mut stun = 0;
    let mut heal = 0;
    match effect {
        Effect::Damage { power, pierce } => {
            dmg = hit(atk, def, power * scale, pierce);
        }
        Effect::Multi { power, hits } => {
            for _ in 0..hits {
                dmg += hit(atk, def, power * scale, false);
            }
        }
        Effect::Drain { power, steal } => {
            dmg = hit(atk, def, power * scale, false);
            heal = ((dmg as f64) * steal).round() as i32;
        }
        Effect::Heal { ratio } => {
            heal = -1; // 交给调用方按 max_hp 折算
            let _ = ratio;
        }
        Effect::Buff { atk: a, def: _, turns } => {
            buff = Some((a, turns));
        }
        Effect::Stun { power, turns } => {
            dmg = hit(atk, def, power * scale, false);
            stun = turns;
        }
    }
    (dmg, buff, stun, heal)
}

/// 结算一次出招（me 打 foe）。两边都用这份逻辑，参数也一致，所以结果必然一致。
fn resolve(me: &mut Side, foe: &Player, mv: Move) -> Outcome {
    let mut log = Vec::new();
    let def = foe.def();
    let mut out = Outcome { dmg: 0, heal: 0, buff: None, stun: 0, sp_cost: 0, log: Vec::new() };

    match mv {
        Move::Attack => {
            out.dmg = hit(me.atk(), def, 1.10, false);
            log.push(format!("普攻直取，{}", ui::color(&format!("-{}", out.dmg), ui::RED)));
        }
        Move::Guard => {
            me.guard = true;
            let gain = (me.player.max_sp() as f64 * 0.10).round() as i32;
            me.player.sp = (me.player.sp + gain).min(me.player.max_sp());
            log.push(format!(
                "收招立守，魂力 {}",
                ui::color(&format!("+{}", gain), ui::BLUE)
            ));
        }
        Move::Pill => {
            if me.player.pouch[0] > 0 {
                me.player.pouch[0] -= 1;
                let heal = (me.player.max_hp() as f64 * 0.35).round() as i32;
                me.player.hp = (me.player.hp + heal).min(me.player.max_hp());
                log.push(format!(
                    "吞下一枚回魂丹，生命 {}",
                    ui::color(&format!("+{}", heal), ui::GREEN)
                ));
            } else {
                log.push("回魂丹早吃完了，这一手空过。".to_string());
            }
        }
        Move::Dart(i) => {
            let d = Dart::all()[i.min(DART_COUNT - 1)];
            if me.player.dart_count(d) == 0 {
                log.push(format!("{} 已经用完了，这一手空过。", d.name()));
            } else {
                me.player.darts[d.idx()] -= 1;
                let atk = (me.atk() as f64 * me.player.dart_mul()).round() as i32;
                let (dmg, buff, stun, heal) = effect_damage(d.effect(), atk, def, 1.0);
                out.dmg = dmg;
                out.buff = buff;
                out.stun = stun;
                out.heal = if heal < 0 { 0 } else { heal };
                if out.heal > 0 {
                    me.player.hp = (me.player.hp + out.heal).min(me.player.max_hp());
                }
                // 暗器在剧情里是一击定生死的大杀器，真人对战得收着点：
                // 一手最多削掉对手三成血，剩下的算被挡下来的余劲。
                let ceiling = ((foe.max_hp() as f64 * 0.30).round() as i32).max(1);
                if out.dmg > ceiling {
                    out.dmg = ceiling;
                }
                log.push(format!(
                    "「{}」{}",
                    d.name(),
                    ui::color(&format!("-{}", out.dmg), ui::RED)
                ));
            }
        }
        Move::Skill(i) => {
            let soul = me.player.active_soul(false);
            let sk: &'static Skill = &soul.skills()[i.min(8)];
            let year = ring_of(&me.player, i);
            if year == 0 {
                log.push("这一环还没吸魂环，魂技用不出来。".to_string());
            } else if (me.player.sp as u32) < sk.cost {
                log.push("魂力不够，退成普攻。".to_string());
                out.dmg = hit(me.atk(), def, 1.10, false);
            } else {
                me.player.sp -= sk.cost as i32;
                out.sp_cost = sk.cost;
                let scale = year_scale(year);
                let (dmg, buff, stun, heal) = effect_damage(sk.effect, me.atk(), def, scale);
                out.dmg = dmg;
                out.buff = buff;
                out.stun = stun;
                if heal < 0 {
                    if let Effect::Heal { ratio } = sk.effect {
                        let h = (me.player.max_hp() as f64 * ratio).round() as i32;
                        me.player.hp = (me.player.hp + h).min(me.player.max_hp());
                        out.heal = h;
                    }
                } else if heal > 0 {
                    me.player.hp = (me.player.hp + heal).min(me.player.max_hp());
                    out.heal = heal;
                }
                let mut line = format!("魂技「{}」", sk.name);
                if out.dmg > 0 {
                    line.push_str(&format!("，造成 {}", ui::color(&format!("-{}", out.dmg), ui::RED)));
                }
                if out.heal > 0 {
                    line.push_str(&format!("，回复 {}", ui::color(&format!("+{}", out.heal), ui::GREEN)));
                }
                if out.stun > 0 {
                    line.push_str("，对方被缠住");
                }
                log.push(line);
            }
        }
        Move::Resign => log.push("抬手认输。".to_string()),
        Move::Wait => log.push("被控住了，动不了。".to_string()),
    }

    if let Some((a, t)) = out.buff {
        me.buff_atk = me.buff_atk.max(a);
        me.buff_turns = me.buff_turns.max(t);
        log.push(format!("攻击 ×{:.2}，{} 回合", a, t));
    }
    out.log = log;
    out
}

const DART_COUNT: usize = crate::model::DART_COUNT;

fn foe_line(label: &str, p: &Player) -> String {
    format!(
        "{} {}  {}",
        ui::color(label, ui::MAGENTA),
        ui::bar_plain(p),
        ui::color(
            &format!("武魂 {}", p.soul_name(false)),
            ui::CYAN
        )
    )
}

/// 交互选招
fn prompt_move(me: &Player, foe: &Player) -> Move {
    ui::blank();
    ui::panel("对战", &[foe_line("对手", foe), foe_line("自己", me)]);
    let mut hint = String::from("  A 普攻");
    if !me.rings.is_empty() {
        hint.push_str(&format!(" · S1~S{} 魂技", me.rings.len().min(9)));
    }
    if me.darts.iter().any(|n| *n > 0) {
        hint.push_str(" · D1~D8 暗器");
    }
    if me.pouch[0] > 0 {
        hint.push_str(&format!(" · P 回魂丹({})", me.pouch[0]));
    }
    hint.push_str(" · G 防御 · Q 认输");
    ui::say(&hint);

    loop {
        let ans = ui::ask("  出招 > ");
        let a = ans.trim();
        if a.is_empty() {
            continue;
        }
        let up = a.to_ascii_uppercase();
        if up == "A" {
            return Move::Attack;
        }
        if up == "G" {
            return Move::Guard;
        }
        if up == "P" {
            return Move::Pill;
        }
        if up == "Q" {
            return Move::Resign;
        }
        if let Some(rest) = up.strip_prefix('S') {
            if let Ok(n) = rest.parse::<usize>() {
                if n >= 1 && n <= me.rings.len().min(9) {
                    return Move::Skill(n - 1);
                }
            }
            ui::say("  没有这一环。");
            continue;
        }
        if let Some(rest) = up.strip_prefix('D') {
            if let Ok(n) = rest.parse::<usize>() {
                if n >= 1 && n <= DART_COUNT && me.darts[n - 1] > 0 {
                    return Move::Dart(n - 1);
                }
            }
            ui::say("  这一手暗器没有存货。");
            continue;
        }
        ui::say("  看不懂，重来。");
    }
}

fn auto_move(me: &Player) -> Move {
    let soul = me.active_soul(false);
    for i in 0..me.rings.len().min(9) {
        let sk = &soul.skills()[i];
        if (me.sp.max(0) as u32) >= sk.cost {
            return Move::Skill(i);
        }
    }
    Move::Attack
}

/// 一局对战：连上之后双方各跑一份，互相交换出招
pub fn duel(mut me: Player, mut link: Link, auto: bool) -> io::Result<()> {
    me.heal_full();
    link.send_profile(&me)?;
    let foe = link.recv_profile()?;

    ui::blank();
    ui::panel(
        "局域网对战",
        &[
            format!(
                "{}  对  {}",
                ui::color(&format!("{} Lv.{}", me.name, me.level), ui::GREEN),
                ui::color(&format!("{} Lv.{}", foe.name, foe.level), ui::RED)
            ),
            format!(
                "生命 {} / {}   攻击 {} / {}   防御 {} / {}",
                me.max_hp(),
                foe.max_hp(),
                me.atk(),
                foe.atk(),
                me.def(),
                foe.def()
            ),
            "PvP 不掷骰子：同样的出招，两台机器算出来的血量一模一样。".to_string(),
        ],
    );

    let mut mine = Side::new(me);
    let mut theirs = Side::new(foe);
    let mut round = 1u32;

    loop {
        ui::say(&format!(
            "  {}",
            ui::color(&format!("第 {} 回合", round), "\x1b[1;93m")
        ));

        let mv = if mine.stun > 0 {
            Move::Wait
        } else if auto {
            auto_move(&mine.player)
        } else {
            prompt_move(&mine.player, &theirs.player)
        };
        let foe_mv: Move = {
            link.send(&format!("ACT {}", mv.code()))?;
            let line = link.recv()?;
            let rest = line.strip_prefix("ACT ").unwrap_or("");
            match Move::parse(rest) {
                Some(m) => m,
                None => {
                    ui::say("  对面发来一条看不懂的出招，这局散了。");
                    link.farewell();
                    return Ok(());
                }
            }
        };

        if mv == Move::Resign {
            ui::say("  你认输了。");
            link.farewell();
            return Ok(());
        }
        if foe_mv == Move::Resign {
            ui::say(&format!("  {} 认输了。", ui::color(&theirs.player.name, ui::GREEN)));
            link.farewell();
            return Ok(());
        }

        // 本回合双方的行动都按「回合开始时的状态」结算，谁先谁后不影响结果
        let my_guard = matches!(mv, Move::Guard);
        let foe_guard = matches!(foe_mv, Move::Guard);
        let mine_out = resolve(&mut mine, &theirs.player, mv);
        let theirs_out = resolve(&mut theirs, &mine.player, foe_mv);

        let dealt = theirs.take(mine_out.dmg, foe_guard);
        let taken = mine.take(theirs_out.dmg, my_guard);
        // 控制回合也当场记在对方身上，两边算法一致，所以不需要额外通信
        theirs.stun = theirs.stun.max(mine_out.stun);
        mine.stun = mine.stun.max(theirs_out.stun);

        for l in &mine_out.log {
            ui::say(&format!("  你：{}", l));
        }
        for l in &theirs_out.log {
            ui::say(&format!(
                "  {}（{}）：{}",
                ui::color(&theirs.player.name, ui::RED),
                foe_mv.label(),
                l
            ));
        }
        if dealt != mine_out.dmg || taken != theirs_out.dmg {
            let blocked = (mine_out.dmg - dealt).max(0);
            let my_blocked = (theirs_out.dmg - taken).max(0);
            ui::say(&format!(
                "  {} {}，你 {}",
                ui::color(&theirs.player.name, ui::RED),
                ui::color(&format!("掉 {} 血", dealt), ui::RED),
                ui::color(&format!("掉 {} 血", taken), ui::RED)
            ));
            if blocked > 0 || my_blocked > 0 {
                let mut parts = Vec::new();
                if blocked > 0 {
                    parts.push(format!("对面守势挡下 {}", blocked));
                }
                if my_blocked > 0 {
                    parts.push(format!("你的守势挡下 {}", my_blocked));
                }
                ui::say(&format!("  {}", parts.join("，")));
            }
        }

        ui::say(&format!(
            "  {}",
            foe_line("对手", &theirs.player)
        ));
        ui::say(&format!(
            "  {}",
            foe_line("自己", &mine.player)
        ));

        mine.tick();
        theirs.tick();

        // 对一下数：谁算歪了当场纠正，避免两边各说各话
        link.send(&format!(
            "CHK {} {} {}",
            mine.player.hp, mine.player.sp, mine.stun
        ))?;
        let chk = link.recv()?;
        if let Some(rest) = chk.strip_prefix("CHK ") {
            let mut it = rest.split_whitespace();
            let fhp: i32 = it.next().and_then(|v| v.parse().ok()).unwrap_or(0);
            let fsp: i32 = it.next().and_then(|v| v.parse().ok()).unwrap_or(0);
            let fst: u8 = it.next().and_then(|v| v.parse().ok()).unwrap_or(0);
            let sane = (0..=theirs.player.max_hp()).contains(&fhp) && fsp >= 0;
            if sane && (fhp != theirs.player.hp || fsp != theirs.player.sp) {
                theirs.player.hp = fhp;
                theirs.player.sp = fsp;
                theirs.stun = fst;
            }
        }

        if mine.player.hp <= 0 && theirs.player.hp <= 0 {
            ui::say("  同归于尽，平局。");
            link.farewell();
            return Ok(());
        }
        if theirs.player.hp <= 0 {
            ui::blank();
            ui::panel(
                "战果",
                &[
                    format!(
                        "{} 倒下了，你赢了第 {} 回合。",
                        ui::color(&theirs.player.name, ui::RED),
                        round
                    ),
                    format!(
                        "剩余生命 {} / {}",
                        mine.player.hp.max(0),
                        mine.player.max_hp()
                    ),
                ],
            );
            link.farewell();
            return Ok(());
        }
        if mine.player.hp <= 0 {
            ui::blank();
            ui::panel(
                "战果",
                &[
                    format!("你倒下了，{} 赢在第 {} 回合。", theirs.player.name, round),
                    format!("对面还剩 {} / {}", theirs.player.hp, theirs.player.max_hp()),
                ],
            );
            link.farewell();
            return Ok(());
        }
        round += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::SoulRing;

    #[test]
    fn move_code_round_trip() {
        for mv in [
            Move::Attack,
            Move::Skill(3),
            Move::Dart(7),
            Move::Pill,
            Move::Guard,
            Move::Resign,
            Move::Wait,
        ] {
            let code = mv.code();
            assert_eq!(Move::parse(&code), Some(mv), "{}", code);
        }
        assert_eq!(Move::parse("Z 1"), None);
    }

    #[test]
    fn damage_is_deterministic() {
        let a = hit(500, 120, 1.6, false);
        let b = hit(500, 120, 1.6, false);
        assert_eq!(a, b);
        assert!(a > 0);
        assert!(hit(10, 9999, 1.0, false) >= 1, "伤害保底");
        assert!(hit(500, 120, 1.6, true) > hit(500, 120, 1.6, false), "破甲要更疼");
    }

    #[test]
    fn profile_survives_the_wire() {
        let mut p = Player::tangsan();
        p.level = 40;
        p.rings.push(SoulRing { year: 2_000 });
        p.rings2.push(SoulRing { year: 8_000 });
        p.party.push("戴沐白");
        p.pouch[0] = 3;
        p.darts[1] = 2;
        let text = save::to_text(&p);
        let q = save::from_text(&text).expect("读回");
        assert_eq!(q.level, 40);
        assert_eq!(q.rings.len(), 1);
        assert_eq!(q.rings2.len(), 1);
        assert_eq!(q.party.len(), 1);
        assert_eq!(q.pouch[0], 3);
        assert_eq!(q.darts[1], 2);
        assert_eq!(q.max_hp(), p.max_hp());
    }

    #[test]
    fn resolve_mirrors_on_both_sides() {
        let a = Player::tangsan();
        let b = Player::tangsan();
        let mut sa = Side::new(a);
        let mut sb = Side::new(b);
        let oa = resolve(&mut sa, &sb.player, Move::Attack);
        let ob = resolve(&mut sb, &sa.player, Move::Attack);
        assert_eq!(oa.dmg, ob.dmg, "同属性对打，伤害必须对称");
        assert!(oa.dmg > 0);
    }
}
