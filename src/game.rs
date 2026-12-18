//! 游戏流程：标题页、城镇枢纽、探索、修炼、剧情、交易、图鉴、演示。

use std::path::PathBuf;

use crate::battle::{self, Mode, Outcome};
use crate::model::{
    companion_by_name, Bone, Dart, Item, Player, Slot, Soul, SoulRing, DART_COUNT, ITEM_COUNT,
};
use crate::rng::Rng;
use crate::net;
use crate::save;
use crate::story;
use crate::ui;
use crate::world;

pub struct App {
    pub player: Player,
    pub rng: Rng,
    pub save_path: PathBuf,
    /// 演示/推演时剧情战斗也走自动，不会等人输入
    auto: bool,
}

impl App {
    pub fn new(player: Player, rng: Rng, save_path: PathBuf) -> Self {
        App { player, rng, save_path, auto: false }
    }

    // ---------------------------------------------------------------- 标题页
    /// 标题页的局域网对战入口：开房 / 加入，然后进回合制
    fn lan_duel(&mut self) {
        ui::blank();
        ui::panel(
            "局域网对战",
            &[
                "开房的一方先按 h，另一台机器按 j 并填房主的 IP。".to_string(),
                "两边必须连在同一个局域网；被防火墙拦了就放行端口。".to_string(),
                format!("你的角色：{} Lv.{}", self.player.name, self.player.level),
            ],
        );
        let role = ui::ask("  h 开房 / j 加入 / 回车返回 > ");
        let link = match role.trim().to_ascii_lowercase().as_str() {
            "h" => {
                let port = ui::ask(&format!("  端口（回车默认 {}）> ", net::DEFAULT_PORT));
                let port = port.trim().parse::<u16>().unwrap_or(net::DEFAULT_PORT);
                net::Link::host(port)
            }
            "j" => {
                let addr = ui::ask("  房主地址（例 192.168.1.5 或 192.168.1.5:7777）> ");
                net::Link::join(addr.trim())
            }
            _ => return,
        };
        match link {
            Ok(l) => {
                if let Err(e) = net::duel(self.player.clone(), l, false) {
                    ui::say(&format!("  对战结束：{}", e));
                }
            }
            Err(e) => ui::say(&format!("  没连上：{}", e)),
        }
    }

    pub fn run(&mut self) {
        ui::banner();
        loop {
            ui::blank();
            let has_save = self.save_path.exists();
            ui::say(&ui::color(
                &format!("1 新的开始    2 继续旅程{}    0 离开", if has_save { "" } else { "（无存档）" }),
                ui::CYAN,
            ));
            ui::say(&ui::color("3 武魂图鉴    4 魂兽图鉴    5 人物势力", ui::CYAN));
            ui::say(&ui::color("6 魂导器      7 设定说明    8 局域网对战", ui::CYAN));
            let cmd = ui::ask("> ");
            match cmd.as_str() {
                "1" => {
                    if self.new_game() {
                        self.hub();
                        ui::banner();
                    }
                }
                "2" => {
                    if !has_save {
                        ui::say("  还没有存档。");
                        continue;
                    }
                    match save::load(&self.save_path) {
                        Some(p) => {
                            ui::say(&format!("  载入 {} · {} {}", p.name, p.soul.name(), p.title()));
                            self.player = p;
                            self.hub();
                            ui::banner();
                        }
                        None => ui::say("  存档读不出来，可能被改坏了。"),
                    }
                }
                "3" => self.codex_souls(),
                "4" => self.codex_beasts(),
                "5" => self.codex_lore(),
                "6" => self.codex_tools(),
                "7" => self.codex_rules(),
                "8" => self.lan_duel(),
                "0" | "exit" | "q" => {
                    ui::say(&ui::color("  草还在土里。下次见。", ui::GRAY));
                    break;
                }
                _ => {}
            }
        }
    }

    fn codex_souls(&mut self) {
        for (i, s) in Soul::ALL.iter().enumerate() {
            ui::soul_card(i + 1, *s);
        }
        ui::say(&ui::color("  （武魂决定数值底子与九个魂技，觉醒后不可更改；唐三为蓝银草 + 昊天锤双生。）", ui::GRAY));
    }

    fn codex_beasts(&mut self) {
        let mut lines = Vec::new();
        for (name, year, area) in world::bestiary() {
            lines.push(format!(
                "{:<12} {:>6}年 {}  {}",
                name,
                year,
                ui::color(&format!("{}环", SoulRing { year }.color_name()), ui::YELLOW),
                ui::color(area, ui::GRAY)
            ));
        }
        ui::panel("魂兽图鉴", &lines);
        ui::say(&ui::color("  万年以上魂兽有概率掉落魂骨，部位随机，七处魂骨加一枚外附。", ui::GRAY));
    }

    fn codex_rules(&mut self) {
        let lines = vec![
            "十级一环：每十级可以多容纳一枚魂环，最高九环。".to_string(),
            format!(
                "魂环分色：{}",
                [
                    SoulRing { year: 50 },
                    SoulRing { year: 500 },
                    SoulRing { year: 5_000 },
                    SoulRing { year: 50_000 },
                    SoulRing { year: 500_000 },
                ]
                .iter()
                .map(|r| ui::ring_text(*r))
                .collect::<Vec<_>>()
                .join("  ")
            ),
            "双生武魂：蓝银草与昊天锤各蓄各的魂环，战斗中可随时切换。".to_string(),
            "魂骨：头骨、躯干骨、左右臂骨、左右腿骨、外附魂骨，同部位会替换。".to_string(),
            "唐门绝学：紫极魔瞳（暴击）、玄玉手（攻击）、鬼影迷踪（闪避与速度）、控鹤擒龙（控制）。".to_string(),
            "暗器：佛怒唐莲、孔雀翎、暴雨梨花针、含沙射影、龙须针、阎王帖、菩提血、观音泪，一次一件。".to_string(),
            "武魂融合技：戴沐白与朱竹清同在队中，白虎与幽冥灵猫相合，攻防速齐涨（幽冥白虎）。".to_string(),
            "七怪：戴沐白、奥斯卡、马红俊、小舞、宁荣荣、朱竹清，随章节加入，每场可助战一次。".to_string(),
            "神位：海神九考之后是海神，嘉陵关之后是修罗神。".to_string(),
        ];
        ui::panel("设定", &lines);
    }

    fn new_game(&mut self) -> bool {
        ui::blank();
        ui::say(&ui::color("  一 以唐三的身份开始（蓝银草 + 昊天锤，唐门传承）", ui::CYAN));
        ui::say(&ui::color("  二 自选武魂，从零觉醒", ui::CYAN));
        let cmd = ui::ask("  选 1 或 2（0 返回）> ");
        if cmd == "0" || cmd == "exit" {
            return false;
        }

        let player = if cmd == "1" {
            Player::tangsan()
        } else {
            let raw = ui::ask("  你的名字 > ");
            let name = if raw.trim().is_empty() || raw == "exit" { "唐银".to_string() } else { raw.trim().to_string() };
            ui::blank();
            ui::say(&ui::color("  觉醒殿的执事把六块魂骨按进阵眼，抬头看你。", ui::GRAY));
            for (i, s) in Soul::ALL.iter().enumerate() {
                ui::soul_card(i + 1, *s);
            }
            let soul = loop {
                let cmd = ui::ask(&format!("  选择武魂 1-{}（0 返回标题）> ", Soul::ALL.len()));
                if cmd == "0" || cmd == "exit" {
                    return false;
                }
                if let Ok(n) = cmd.parse::<usize>() {
                    if n >= 1 && n <= Soul::ALL.len() {
                        break Soul::ALL[n - 1];
                    }
                }
                ui::say(&format!("  1 到 {}。", Soul::ALL.len()));
            };
            Player::new(&name, soul)
        };

        self.player = player;
        ui::blank();
        let mut lines = vec![
            format!("{}", ui::color(&self.player.name, "\x1b[1;97m")),
            format!(
                "武魂 {}{}",
                ui::color(self.player.soul.name(), ui::MAGENTA),
                match self.player.second {
                    Some(s) => format!("  +  {}（双生）", ui::color(s.name(), ui::MAGENTA)),
                    None => String::new(),
                }
            ),
            format!("魂力等级 1  ·  魂士  ·  魂环位 0/0"),
            format!("唐门绝学 {}  ·  暗器 阎王帖×{} 孔雀翎×{}", if self.player.tangmen { "在身" } else { "未习" }, self.player.darts[0], self.player.darts[1]),
        ];
        lines.push("十级一环，从十级起才能容纳第一个魂环。".to_string());
        ui::panel("魂师档案", &lines);

        self.play_chapter(1);
        self.player.chapter = 2;
        true
    }

    // ---------------------------------------------------------------- 主线枢纽
    fn hub(&mut self) {
        loop {
            ui::blank();
            let area = world::find_area(self.player.area);
            ui::heading(area.name);
            ui::say(&format!("  {}", ui::color(area.desc, ui::GRAY)));
            let lines = ui::status_lines(&self.player);
            ui::panel("魂师", &lines);
            ui::say(&ui::color(
                "  1 探索猎魂  2 修炼  3 剧情  4 魂技  5 魂骨  6 商店  7 移动  8 存档  9 图鉴  0 退出",
                ui::CYAN,
            ));
            let cmd = ui::ask("> ");
            match cmd.as_str() {
                "1" => self.explore(),
                "2" => self.train(),
                "3" => self.advance_story(),
                "4" => self.show_skills(),
                "5" => self.bone_menu(),
                "6" => self.shop(),
                "7" => self.travel(),
                "8" => self.save_game(),
                "9" => self.codex_hub(),
                "0" | "exit" | "q" => {
                    if self.exit_game() {
                        return;
                    }
                }
                _ => {}
            }
        }
    }

    fn codex_hub(&mut self) {
        ui::say(&ui::color("  1 武魂  2 魂兽  3 人物势力  4 魂导器  5 设定  0 返回", ui::CYAN));
        match ui::ask("> ").as_str() {
            "1" => self.codex_souls(),
            "2" => self.codex_beasts(),
            "3" => self.codex_lore(),
            "4" => self.codex_tools(),
            "5" => self.codex_rules(),
            _ => {}
        }
    }

    fn codex_tools(&mut self) {
        let mut lines = Vec::new();
        for t in crate::model::TOOLS.iter() {
            let owned = if self.player.tools.iter().any(|n| *n == t.name) { "已戴" } else { "未戴" };
            lines.push(format!(
                "{}  {}  {} 魂币（{}）",
                ui::color(t.name, ui::YELLOW),
                t.kind,
                t.price,
                owned
            ));
            lines.push(format!("    {} 攻{} 防{} 生命{} 魂力{} 速度{}", t.desc, t.atk, t.def, t.hp, t.sp, t.spd));
        }
        lines.push(String::new());
        lines.push(format!(
            "唐门长老淬毒：当前 {} 级，暗器威力 ×{:.2}（三级封顶）",
            self.player.dart_tier,
            self.player.dart_mul()
        ));
        ui::panel("魂导器与暗器工艺", &lines);
    }

    fn codex_lore(&mut self) {
        for kind in ["人物", "势力", "地点", "设定"] {
            let mut lines = Vec::new();
            for (name, desc) in world::lore_of(kind) {
                let pad = 16usize.saturating_sub(ui::width(name));
                lines.push(format!(
                    "{}{}{}",
                    ui::color(name, ui::YELLOW),
                    " ".repeat(pad),
                    desc
                ));
            }
            if !lines.is_empty() {
                ui::panel(kind, &lines);
            }
        }
    }

    fn exit_game(&mut self) -> bool {
        let cmd = ui::ask("  退出前存档？(y/n) > ");
        if cmd == "y" || cmd == "Y" {
            self.save_game();
        }
        true
    }

    // ---------------------------------------------------------------- 探索
    fn explore(&mut self) {
        let area = world::find_area(self.player.area);
        if world::is_safe(area) {
            ui::say(&ui::color("  这里没有魂兽，只有炊烟。往猎魂森林去吧。", ui::GRAY));
            return;
        }

        let roll = self.rng.f01();
        if roll < 0.72 {
            let mut m = world::spawn(area, &mut self.rng);
            let mut elite = false;
            if self.rng.chance(0.08) {
                elite = true;
                m.year = ((m.year as f64) * 1.6) as u32;
                m.hp = (m.hp as f64 * 1.45) as i32;
                m.max_hp = m.hp;
                m.atk = (m.atk as f64 * 1.2) as i32;
                m.exp = (m.exp as f64 * 1.4) as u32;
            }
            ui::say(&format!(
                "  林子里有动静。{}{}",
                if elite { ui::color("一头异常强壮的", ui::YELLOW) } else { String::new() },
                m.name
            ));
            match battle::run(&mut self.player, &mut m, &mut self.rng, Mode::Play) {
                Outcome::Win => self.after_win(&m, elite),
                Outcome::Lose => self.faint(),
                Outcome::Fled => ui::say(&ui::color("  你退出了这片林子，气息还没平。", ui::GRAY)),
            }
        } else if roll < 0.86 {
            let coins = 8 + self.player.level * 2 + self.rng.range(0, 20) as u32;
            self.player.coins += coins;
            ui::say(&format!("  你在倒下的魂兽尸体旁捡到 {} 枚魂币。", ui::color(&coins.to_string(), ui::YELLOW)));
        } else if roll < 0.96 {
            let gain = 10 + self.player.level * 3 + self.rng.range(0, 12) as u32;
            let ups = self.player.gain_exp(gain);
            ui::say(&format!(
                "  你在一处魂力浓郁的石缝里打坐，修为 +{}{}",
                gain,
                if ups > 0 { format!("，{}", ui::color(&format!("等级提升 {}", ups), ui::YELLOW)) } else { String::new() }
            ));
        } else {
            self.player.add_item(Item::SoulPill, 1);
            ui::say(&format!("  你摘到一株结着红果的药草，炼成了 1 枚{}。", Item::SoulPill.name()));
        }
    }

    fn after_win(&mut self, m: &crate::model::Monster, elite: bool) {
        if elite {
            let extra = 6 + self.player.level * 2;
            self.player.coins += extra;
            ui::say(&format!("  精英魂兽的皮肉换了不少魂币 +{}。", extra));
        }

        if let Some(bone) = world::bone_drop(m, &mut self.rng) {
            ui::blank();
            ui::panel(
                "魂骨",
                &[
                    format!("{} 掉落了一枚 {}", m.name, ui::color(&bone.name(), bone.ansi())),
                    format!("{} · 属性 攻{} 防{} 命{} 速{}", bone.quality(), bone.stats().0, bone.stats().1, bone.stats().2, bone.stats().3),
                    ui::color("同部位只留一块，换上新的会替掉旧的。", ui::GRAY),
                ],
            );
            let cmd = ui::ask("  吸收这枚魂骨？(y/n) > ");
            if cmd != "n" && cmd != "N" && cmd != "exit" {
                let old = self.player.equip_bone(bone);
                ui::say(&format!(
                    "  {}",
                    ui::color(&format!("{} 已嵌入体内。{}", bone.name(), match old { Some(o) => format!("（替下 {}）", o.name()), None => String::new() }), ui::GREEN)
                ));
            }
        }

        let cap = self.player.ring_capacity();
        let used = self.player.rings.len().min(cap);
        let dual = self.player.second.is_some();
        if used >= cap && (!dual || self.player.rings2.len() >= cap) {
            ui::say(&format!(
                "  {} 你已有 {}/{} 枚魂环，再想容纳新的，先提升魂力等级。",
                ui::color("魂环位已满。", ui::GRAY),
                used,
                cap
            ));
            return;
        }

        let second = if dual { self.choose_soul_for_ring() } else { false };
        let target = self.player.active_soul(second);
        let n = self.player.rings_of(second);
        if n >= cap {
            ui::say(&format!(
                "  {} {} 的魂环位已满（{}/{}）。",
                ui::color("换一个武魂吧。", ui::GRAY),
                target.name(),
                n,
                cap
            ));
            return;
        }

        ui::panel(
            "魂环",
            &[
                format!("这头魂兽留下了 {} 年的魂环。", m.year),
                format!(
                    "{} · 魂环位 {}/{} · 预计成功率 {:.0}%",
                    ui::color(target.name(), ui::MAGENTA),
                    n,
                    cap,
                    self.player.absorb_chance(m.year) * 100.0
                ),
                ui::color(&format!("{} 吸收建议：{}", SoulRing { year: m.year }.quality(), world::year_advice(m.year)), ui::GRAY),
            ],
        );
        let cmd = ui::ask("  吸收它？(y/n) > ");
        if cmd == "n" || cmd == "N" || cmd == "exit" {
            ui::say(&ui::color("  你放走了这枚魂环。它散在风里。", ui::GRAY));
            return;
        }
        let year = m.year;
        let (ok, msg) = self.player.absorb_ring(year, second, &mut self.rng);
        if ok {
            ui::say(&format!("  {}", ui::color(&msg, ui::GREEN)));
        } else {
            ui::say(&format!("  {}", ui::color(&msg, ui::RED)));
            if self.player.hp <= 1 {
                self.faint();
            }
        }
    }

    fn choose_soul_for_ring(&mut self) -> bool {
        loop {
            ui::say(&format!(
                "  1 {}（魂环 {}/{}）    2 {}（魂环 {}/{}）",
                ui::color(self.player.soul.name(), ui::MAGENTA),
                self.player.rings.len(),
                self.player.ring_capacity(),
                ui::color(self.player.second.map(|s| s.name()).unwrap_or("-"), ui::MAGENTA),
                self.player.rings2.len(),
                self.player.ring_capacity()
            ));
            match ui::ask("  给哪个武魂吸收？> ").as_str() {
                "1" => return false,
                "2" => return true,
                _ => ui::say("  1 或 2。"),
            }
        }
    }

    fn faint(&mut self) {
        self.player.hp = 1;
        self.player.sp = 0;
        let lost = self.player.coins / 2;
        self.player.coins -= lost;
        self.player.area = "village";
        ui::say(&format!(
            "  {}",
            ui::color(&format!("你在圣魂村的床上醒来。魂币丢了 {} 枚。", lost), ui::RED)
        ));
    }

    // ---------------------------------------------------------------- 修炼
    fn train(&mut self) {
        let base = 8 + self.player.level * 2;
        let mut gain = base + self.rng.range(0, 6) as u32;
        let insight = self.rng.chance(0.08);
        if insight {
            gain *= 2;
        }
        let old_cap = self.player.ring_capacity();
        let ups = self.player.gain_exp(gain);
        self.player.hp = (self.player.hp + self.player.max_hp() / 12).min(self.player.max_hp());
        self.player.sp = (self.player.sp + self.player.max_sp() / 12).min(self.player.max_sp());

        ui::say(&format!(
            "  你静坐一炷香，魂力沿经脉走了一圈，修为 +{}{}",
            gain,
            if insight { ui::color("（顿悟，双倍）", ui::YELLOW) } else { String::new() }
        ));
        if ups > 0 {
            ui::say(&format!(
                "  {}  Lv.{} {}，魂环位 {}",
                ui::color("魂力突破！", ui::YELLOW),
                self.player.level,
                self.player.title(),
                self.player.ring_capacity()
            ));
            if self.player.ring_capacity() > old_cap {
                ui::say(&format!(
                    "  {}",
                    ui::color("新开了一枚魂环位，去猎魂森林找一头年份合适的魂兽。", ui::CYAN)
                ));
            }
        }
        ui::say(&format!("  修为 {}/{}", self.player.exp, self.player.exp_needed()));
    }

    // ---------------------------------------------------------------- 剧情
    fn advance_story(&mut self) {
        let id = self.player.chapter;
        if id > story::CHAPTERS.len() as u8 {
            ui::say(&ui::color("  主线已经走完。剩下的路，你自己定。", ui::GRAY));
            return;
        }
        let ch = match story::chapter(id) {
            Some(c) => c,
            None => return,
        };
        if self.player.level < ch.gate {
            ui::say(&format!(
                "  下一章「{}」需要魂力等级 {}，你现在是 {}。",
                ch.title,
                ui::color(&ch.gate.to_string(), ui::YELLOW),
                self.player.level
            ));
            return;
        }
        if !world::bosses(ch.id).is_empty() {
            ui::say(&ui::color("  这一章有硬仗，先把状态补满。", ui::GRAY));
        }
        let cleared = self.play_chapter(ch.id);
        if cleared {
            self.apply_rewards(ch);
            self.player.chapter = ch.id + 1;
            if ch.id == story::CHAPTERS.len() as u8 {
                ui::blank();
                ui::heading("结局");
                for l in story::ending() {
                    if l.is_empty() {
                        ui::blank();
                    } else {
                        ui::narrate(&format!("  {}", l));
                    }
                }
            }
        } else {
            ui::say(&ui::color("  这一章没走完。养好伤，再来。", ui::GRAY));
        }
    }

    fn apply_rewards(&mut self, ch: &story::Chapter) {
        for name in ch.recruit {
            if !self.player.has_companion(name) {
                self.player.party.push(name);
                if let Some(c) = companion_by_name(name) {
                    ui::say(&format!(
                        "  {}",
                        ui::color(&format!("{}（{}·{}）加入队伍。", c.name, c.soul, c.title), ui::CYAN)
                    ));
                }
            }
        }
        if !ch.gift.is_empty() {
            ui::say(&format!("  {} {}", ui::color("获得：", ui::YELLOW), ch.gift));
        }
        match ch.id {
            1 => {
                self.player.darts[Dart::Yama.idx()] += 2;
                self.player.darts[Dart::Peacock.idx()] += 1;
            }
            5 => {
                let bone = Bone { slot: Slot::External, source: "人面魔蛛", year: 3_600 };
                if self.player.bone_of(Slot::External).is_none() {
                    self.player.equip_bone(bone);
                    ui::say(&format!("  {}", ui::color("外附魂骨·八蛛矛已附在背上。", ui::GREEN)));
                }
            }
            6 => {
                use crate::model::{BUFF_TEMPER, Dart};
                self.player.buffs |= BUFF_TEMPER;
                self.player.pouch[0] += 3;
                self.player.darts[Dart::Buddha.idx()] += 1;
                self.player.heal_full();
                ui::say(&format!("  {}", ui::color("冰火两仪眼淬体：生命与魂力上限永久提升。", ui::GREEN)));
            }
            8 => {
                self.player.coins += 800;
            }
            9 => {
                use crate::model::BUFF_NINE;
                self.player.buffs |= BUFF_NINE;
                self.player.heal_full();
                ui::say(&format!("  {}", ui::color("宁荣荣的九宝琉璃塔觉醒，全队辅助加成提升。", ui::GREEN)));
            }
            10 => {
                use crate::model::BUFF_HAOTIAN;
                self.player.buffs |= BUFF_HAOTIAN;
                self.player.heal_full();
                ui::say(&format!("  {}", ui::color("昊天宗认祖归宗：昊天锤威能提升。", ui::GREEN)));
            }
            11 => {
                // 小舞献祭：直接把一枚十万年魂环按进副武魂，不掷吸收成功率
                let second = self.player.second.is_some();
                let cap = self.player.ring_capacity();
                if self.player.rings_of(second) < cap {
                    let ring = SoulRing { year: 100_000 };
                    if second {
                        self.player.rings2.push(ring);
                    } else {
                        self.player.rings.push(ring);
                    }
                    self.player.evolved = false;
                    ui::say(&format!(
                        "  {}",
                        ui::color("十万年魂环入体：柔骨兔的意志还在里面，血量与魂力上限暴涨。", ui::YELLOW)
                    ));
                } else {
                    ui::say(&format!("  {}", ui::color("魂环位已满，那枚十万年魂环只能暂存。", ui::GRAY)));
                }
                self.player.heal_full();
            }
            12 => {
                self.player.coins += 1_200;
                if !self.player.has_companion("戴沐白") {
                    self.player.party.push("戴沐白");
                }
            }
            13 => {
                if !self.player.evolved {
                    self.player.evolved = true;
                    ui::say(&format!("  {}", ui::color("蓝银草觉醒为蓝银皇，全属性提升。", ui::YELLOW)));
                }
                self.player.god = Some("海神");
            }
            14 => {
                self.player.god = Some("修罗神");
            }
            15 => {
                self.player.god = Some("海神·修罗神");
            }
            _ => {}
        }
    }

    fn play_chapter(&mut self, id: u8) -> bool {
        let ch = match story::chapter(id) {
            Some(c) => c,
            None => return false,
        };
        ui::blank();
        ui::heading(&format!("第 {} 章 · {}", ch.id, ch.title));
        for l in ch.lines {
            ui::narrate(&format!("  {}", l));
        }
        self.player.coins += ch.coins;
        let ups = self.player.gain_exp(ch.exp);
        ui::blank();
        ui::say(&format!(
            "  章节奖励：魂币 +{}  修为 +{}{}",
            ch.coins,
            ch.exp,
            if ups > 0 { format!("  等级 +{}", ups) } else { String::new() }
        ));

        let mut loses = 0;
        for (idx, mut boss) in world::bosses(ch.id).into_iter().enumerate() {
            ui::blank();
            ui::say(&format!(
                "  {}",
                ui::color(&format!("{}{} 挡在面前。", if idx > 0 { "第二战：" } else { "" }, boss.name), ui::RED)
            ));
            let mode = if self.auto { Mode::Auto } else { Mode::Play };
            match battle::run(&mut self.player, &mut boss, &mut self.rng, mode) {
                Outcome::Win => {
                    ui::say(&format!("  {}", ui::color(&format!("{} 倒下去了。", boss.name), ui::YELLOW)));
                    if ch.id == 11 {
                        // 九考之间只有一点喘息，不给满血
                        let heal = self.player.max_hp() * 3 / 10;
                        self.player.hp = (self.player.hp + heal).min(self.player.max_hp());
                        let sp = self.player.max_sp() / 3;
                        self.player.sp = (self.player.sp + sp).min(self.player.max_sp());
                        ui::say(&format!("  {}", ui::color("海神的光补上一点魂力，往下走。", ui::CYAN)));
                    }
                }
                Outcome::Lose => {
                    loses += 1;
                    break;
                }
                Outcome::Fled => return false,
            }
        }
        if loses > 0 {
            self.player.hp = 1;
            self.player.sp = 0;
            self.player.area = "shrek";
            ui::say(&format!("  {}", ui::color("你被抬回史莱克学院，这一章得重走。", ui::RED)));
            return false;
        }
        true
    }

    fn show_skills(&mut self) {
        self.skill_panel(false);
        if self.player.second.is_some() {
            self.skill_panel(true);
        }
    }

    fn skill_panel(&mut self, second: bool) {
        let soul = self.player.active_soul(second);
        let n = self.player.rings_of(second).min(9);
        let mut lines = Vec::new();
        for (i, sk) in soul.skills().iter().enumerate() {
            let unlocked = i < n;
            let list = if second { &self.player.rings2 } else { &self.player.rings };
            let ring = list.get(i).map(|r| ui::ring_text(*r));
            lines.push(format!(
                "{}. {:<6} [{}] 耗 {}  {}{}",
                i + 1,
                if unlocked { ui::color(sk.name, ui::YELLOW).to_string() } else { ui::color(sk.name, ui::GRAY).to_string() },
                sk.effect.tag(),
                sk.cost,
                sk.desc,
                match ring {
                    Some(r) => format!("  {}", r),
                    None => ui::color("  （未解锁）", ui::GRAY).to_string(),
                }
            ));
        }
        ui::panel(&format!("{}{} 魂技", if second { "副武魂 " } else { "" }, soul.name()), &lines);
        let max_year = if second {
            self.player.rings2.iter().map(|r| r.year).max().unwrap_or(0)
        } else {
            self.player.rings.iter().map(|r| r.year).max().unwrap_or(0)
        };
        ui::say(&format!(
            "  魂技强度随魂环年份提升，当前最高 ×{:.2}；魂环 {}/{}。",
            1.0 + (max_year as f64 / 45_000.0).min(0.9),
            n,
            self.player.ring_capacity()
        ));
    }

    // ---------------------------------------------------------------- 魂骨
    fn bone_menu(&mut self) {
        let lines = {
            let mut v = Vec::new();
            for slot in Slot::ALL {
                match self.player.bone_of(slot) {
                    Some(b) => {
                        let (a, d, h, sp) = b.stats();
                        let mut stats = Vec::new();
                        if a > 0 {
                            stats.push(format!("攻{}", a));
                        }
                        if d > 0 {
                            stats.push(format!("防{}", d));
                        }
                        if h > 0 {
                            stats.push(format!("命{}", h));
                        }
                        if sp > 0 {
                            stats.push(format!("速{}", sp));
                        }
                        v.push(format!(
                            "{} {}  {}  「{}」",
                            ui::color(slot.short(), ui::GRAY),
                            ui::color(&b.name(), b.ansi()),
                            ui::color(&stats.join(" "), ui::CYAN),
                            slot.bone_skill().name
                        ))
                    }
                    None => v.push(format!(
                        "{} {}",
                        ui::color(slot.short(), ui::GRAY),
                        ui::color("空", ui::GRAY)
                    )),
                }
            }
            v.push(String::new());
            v.push(format!(
                "攻击 {}  防御 {}  生命 {}  速度 {}  暴击 {:.0}%",
                self.player.atk(),
                self.player.def(),
                self.player.max_hp(),
                self.player.spd(),
                self.player.crit() * 100.0
            ));
            v
        };
        ui::panel("魂骨", &lines);
        ui::say(&ui::color("  魂骨从万年以上魂兽身上来，同部位只留一块。", ui::GRAY));
    }

    // ---------------------------------------------------------------- 商店
    fn shop(&mut self) {
        let area = world::find_area(self.player.area);
        if !world::is_safe(area) {
            ui::say(&ui::color("  这里没有铺子。回圣魂村、诺丁城、天斗城或史莱克学院。", ui::GRAY));
            return;
        }
        let dart_base = ITEM_COUNT + 1;
        let tool_base = dart_base + DART_COUNT;
        let poison_no = tool_base + crate::model::TOOLS.len();
        loop {
            let mut lines = vec![format!("魂币 {}", ui::color(&self.player.coins.to_string(), ui::YELLOW))];
            for it in Item::all() {
                lines.push(format!(
                    "{}. {:<9} {} 魂币  — {}  （持有 {}）",
                    it.idx() + 1,
                    it.name(),
                    it.price(),
                    it.desc(),
                    self.player.item_count(it)
                ));
            }
            for d in Dart::all() {
                lines.push(format!(
                    "{}. {:<9} {} 魂币  — {}  （持有 {}）",
                    d.idx() + dart_base,
                    d.name(),
                    d.price(),
                    d.desc(),
                    self.player.dart_count(d)
                ));
            }
            for (i, t) in crate::model::TOOLS.iter().enumerate() {
                let owned = if self.player.tools.iter().any(|n| *n == t.name) { "已戴" } else { "未戴" };
                lines.push(format!(
                    "{}. {:<12} {} 魂币  — {}（{}） {}",
                    i + tool_base,
                    t.name,
                    t.price,
                    t.desc,
                    t.kind,
                    owned
                ));
            }
            lines.push(format!(
                "{}. {:<12} 300 魂币  — 下一级 {}（当前 {} 级）",
                poison_no,
                "唐门长老·淬毒",
                self.player.dart_mul(),
                self.player.dart_tier
            ));
            ui::panel("杂货铺", &lines);
            let cmd = ui::ask(&format!(
                "  买哪个？1-{}，{} 淬毒，0 离开 > ",
                poison_no - 1,
                poison_no
            ));
            let n = match cmd.parse::<usize>() {
                Ok(n) if n >= 1 && n <= poison_no => n,
                _ => return,
            };
            if n == poison_no {
                self.tangmen_poison();
                continue;
            }
            if n >= tool_base {
                let t = crate::model::TOOLS[n - tool_base];
                if self.player.tools.iter().any(|x| *x == t.name) {
                    ui::say(&ui::color("  这件已经戴在身上了。", ui::GRAY));
                } else if self.player.tools.len() >= crate::model::TOOL_SLOTS {
                    ui::say(&ui::color("  身上只戴得下两件魂导器，先卸一件再来。", ui::YELLOW));
                    let drop = ui::ask("  卸哪一件？输入编号 1/2，0 算了 > ");
                    if let Ok(k) = drop.parse::<usize>() {
                        if k >= 1 && k <= self.player.tools.len() {
                            let old = self.player.tools.remove(k - 1);
                            ui::say(&format!("  卸下 {}。", old));
                        }
                    }
                } else if self.player.coins >= t.price {
                    self.player.coins -= t.price;
                    self.player.tools.push(t.name);
                    let (a, d, h, sp, sd) = self.player.tool_bonus();
                    ui::say(&format!(
                        "  戴上「{}」（{}·{}）。当前魂导器加成：攻{} 防{} 生命{} 魂力{} 速度{}",
                        t.name, t.kind, t.desc, a, d, h, sp, sd
                    ));
                } else {
                    ui::say(&ui::color("  魂币不够。", ui::RED));
                }
                continue;
            }
            if n >= dart_base {
                let d = Dart::all()[n - dart_base];
                let price = d.price();
                if self.player.coins >= price {
                    self.player.coins -= price;
                    self.player.darts[d.idx()] += 1;
                    ui::say(&format!("  买下 1 枚{}。", d.name()));
                } else {
                    ui::say(&ui::color("  魂币不够。", ui::RED));
                }
                continue;
            }
            let item = Item::all()[n - 1];
            let price = item.price();
            if self.player.coins >= price {
                self.player.coins -= price;
                self.player.add_item(item, 1);
                ui::say(&format!("  买下 1 件{}。", item.name()));
                if item == Item::PowerElixir {
                    let ups = self.player.gain_exp(40 + self.player.level * 8);
                    if ups > 0 {
                        ui::say(&format!("  {}", ui::color(&format!("魂力提升 {} 级。", ups), ui::YELLOW)));
                    }
                }
            } else {
                ui::say(&ui::color("  魂币不够。", ui::RED));
            }
        }
    }

    /// 唐门长老给暗器淬毒：三级封顶，每级把暗器威力提一档
    fn tangmen_poison(&mut self) {
        if self.player.dart_tier >= 3 {
            ui::say(&ui::color("  长老说：再淬就化了，收着吧。", ui::GRAY));
            return;
        }
        let price = 300u32;
        if self.player.coins < price {
            ui::say(&ui::color("  魂币不够。", ui::RED));
            return;
        }
        self.player.coins -= price;
        self.player.dart_tier += 1;
        self.player.tangmen = true;
        ui::say(&format!(
            "  {} 唐门长老接过暗器，淬了一遍毒：暗器威力 ×{:.2}",
            ui::color("淬毒完成", ui::GREEN),
            self.player.dart_mul()
        ));
    }

    // ---------------------------------------------------------------- 移动
    fn travel(&mut self) {
        let mut lines = Vec::new();
        for (i, a) in world::AREAS.iter().enumerate() {
            let here = if a.key == self.player.area { " ← 在此" } else { "" };
            lines.push(format!(
                "{}. {:<12} 推荐 Lv.{:<3} {}{}",
                i + 1,
                a.name,
                a.recommend,
                if world::is_safe(a) { ui::color("安全", ui::GREEN) } else { ui::color("魂兽出没", ui::RED) },
                here
            ));
        }
        ui::panel("脚下的大陆", &lines);
        let cmd = ui::ask("  去哪？输入编号，0 返回 > ");
        let idx = match cmd.parse::<usize>() {
            Ok(n) if n >= 1 && n <= world::AREAS.len() => n - 1,
            _ => return,
        };
        let target = &world::AREAS[idx];
        if target.key == self.player.area {
            return;
        }
        if self.player.level + 4 < target.recommend {
            ui::say(&format!(
                "  {}",
                ui::color(&format!("{} 推荐等级 {}，你进去可能出不来。", target.name, target.recommend), ui::YELLOW)
            ));
            let sure = ui::ask("  还是要去？(y/n) > ");
            if sure != "y" && sure != "Y" {
                return;
            }
        }
        self.player.area = target.key;
        ui::say(&format!("  你走到了{}。", target.name));
    }

    // ---------------------------------------------------------------- 存档
    fn save_game(&mut self) {
        match save::save(&self.player, &self.save_path) {
            Ok(_) => ui::say(&format!(
                "  已存档：{}（{} Lv.{}）",
                self.save_path.display(),
                self.player.name,
                self.player.level
            )),
            Err(e) => ui::say(&format!("  {}", ui::color(&format!("存档失败：{}", e), ui::RED))),
        }
    }

    // ---------------------------------------------------------------- 自动演示
    pub fn demo(&mut self) {
        self.auto = true;
        ui::banner();
        ui::say(&ui::color("  自动演示：固定随机种子，走一遍觉醒 → 修炼 → 猎魂 → 双魂环 → 魂骨 → 伙伴 → 存档。", ui::GRAY));

        ui::blank();
        ui::heading("觉醒殿");
        for (i, s) in Soul::ALL.iter().enumerate() {
            ui::soul_card(i + 1, *s);
        }
        ui::say(&ui::color("  演示选择：唐三（蓝银草 + 昊天锤，双生武魂）。", ui::YELLOW));

        self.player = Player::tangsan();
        self.play_chapter(1);
        self.apply_rewards(story::chapter(1).unwrap());
        self.player.chapter = 2;

        ui::blank();
        ui::heading("修炼到十级");
        let mut guard = 0;
        while self.player.level < 10 && guard < 400 {
            let gain = 8 + self.player.level * 2;
            self.player.gain_exp(gain);
            guard += 1;
        }
        self.player.heal_full();
        ui::say(&format!(
            "  修炼 {} 次后：Lv.{} {}，魂环位 {}/{}",
            guard,
            self.player.level,
            self.player.title(),
            self.player.rings.len(),
            self.player.ring_capacity()
        ));

        ui::blank();
        ui::heading("猎魂森林·外围");
        self.player.area = "hunt_outer";
        let mut ring_rounds = 0;
        let mut second_done = false;
        for round in 1..=5 {
            let mut m = world::spawn(world::find_area("hunt_outer"), &mut self.rng);
            ui::say(&format!(
                "  {}第 {} 场：{}  {} 年  Lv.{}",
                ui::color("▸", ui::GRAY),
                round,
                m.name,
                m.year,
                m.level
            ));
            let mode = Mode::Auto;
            match battle::run(&mut self.player, &mut m, &mut self.rng, mode) {
                Outcome::Win => {
                    if let Some(bone) = world::bone_drop(&m, &mut self.rng) {
                        self.player.equip_bone(bone);
                        ui::say(&format!(
                            "  {}",
                            ui::color(&format!("拾得魂骨 {}", bone.name()), ui::GREEN)
                        ));
                    }
                    let second = second_done;
                    let cap = self.player.ring_capacity();
                    if self.player.rings_of(second) < cap {
                        let mut absorbed = false;
                        for try_no in 1..=3 {
                            let (ok, msg) = self.player.absorb_ring(m.year, second, &mut self.rng);
                            if ok {
                                absorbed = true;
                                ui::say(&format!(
                                    "  {}",
                                    ui::color(&format!("吸收 {} 年魂环（第 {} 次尝试）：{}", m.year, try_no, msg), ui::GREEN)
                                ));
                                break;
                            }
                            ui::say(&format!("  {}", ui::color(&msg, ui::RED)));
                        }
                        if !absorbed {
                            ui::say(&format!("  {}", ui::color("这枚魂环压制不住，只能放弃。", ui::GRAY)));
                        }
                        if second {
                            second_done = true;
                        } else {
                            ring_rounds += 1;
                        }
                    } else if !second_done {
                        second_done = true;
                        ui::say(&format!(
                            "  {}",
                            ui::color("主武魂魂环位已满，转给昊天锤。", ui::GRAY)
                        ));
                    }
                }
                Outcome::Lose => {
                    self.player.hp = 1;
                    ui::say(&format!("  {}", ui::color("演示中止战斗：角色倒下，自动回村恢复。", ui::RED)));
                    self.player.heal_full();
                }
                Outcome::Fled => {}
            }
            self.player.heal_full();
            if ring_rounds >= 1 && second_done && self.player.bones.len() >= 1 {
                break;
            }
        }

        ui::blank();
        ui::heading("当前魂师状态");
        let lines = ui::status_lines(&self.player);
        ui::panel("魂师", &lines);

        ui::blank();
        ui::heading("魂骨与魂技");
        self.bone_menu();
        self.show_skills();

        ui::blank();
        ui::heading("推进第二章：诺丁学院 · 七舍");
        if self.player.level >= 10 {
            self.player.heal_full();
            self.player.area = "shrek";
            let cleared = self.play_chapter(2);
            if cleared {
                self.apply_rewards(story::chapter(2).unwrap());
                self.player.chapter = 3;
            }
            self.player.heal_full();
            ui::blank();
            let lines = ui::status_lines(&self.player);
            ui::panel("魂师", &lines);
        } else {
            ui::say(&ui::color("  等级不够，跳过。", ui::GRAY));
        }

        ui::blank();
        ui::heading("存档与读档");
        match save::save(&self.player, &self.save_path) {
            Ok(_) => {
                ui::say(&format!("  写入 {}", self.save_path.display()));
                match save::load(&self.save_path) {
                    Some(p) => ui::say(&format!(
                        "  读回校验：{} · {} + {} {} · 魂环 {} + {} 枚 · 魂骨 {} 块 · 伙伴 {} 人 · 魂币 {}",
                        p.name,
                        p.soul.name(),
                        p.second.map(|s| s.name()).unwrap_or("-"),
                        p.title(),
                        p.rings.len(),
                        p.rings2.len(),
                        p.bones.len(),
                        p.party.len(),
                        p.coins
                    )),
                    None => ui::say(&ui::color("  读档失败。", ui::RED)),
                }
            }
            Err(e) => ui::say(&format!("  {}", ui::color(&format!("存档失败：{}", e), ui::RED))),
        }

        ui::blank();
        ui::say(&ui::color("  演示结束。去掉 --demo 即可进入可玩模式，输入 douluo.exe 启动。", ui::GRAY));
        ui::say(&ui::color("  支持 --seed N 复现随机、--typewriter 打字机叙事、--save 路径 指定存档。", ui::GRAY));
        self.auto = false;
    }

    // ---------------------------------------------------------------- 数值推演
    /// 用自动战斗跑若干场，检查某个等级在某张图上的胜率。
    pub fn sim(&mut self, level: u32, area_key: &str) {
        let start = level.clamp(1, 99);
        self.player = Player::tangsan();
        self.player.level = start;
        let slots = (start / 10) as usize;
        self.player.rings = (0..slots).map(|i| SoulRing { year: start * 100 * (i as u32 + 1) / 2 }).collect();
        self.player.rings2 = (0..slots.min(3)).map(|i| SoulRing { year: start * 90 + 800 * i as u32 }).collect();
        self.player.heal_full();

        let area = world::find_area(area_key);
        let mut win = 0;
        let mut lose = 0;
        let mut fled = 0;
        let mut hp_left = 0.0;

        ui::enable_quiet(true);
        for _ in 0..12 {
            let mut m = world::spawn(area, &mut self.rng);
            match battle::run(&mut self.player, &mut m, &mut self.rng, Mode::Auto) {
                Outcome::Win => {
                    win += 1;
                    hp_left += self.player.hp as f64 / self.player.max_hp().max(1) as f64;
                }
                Outcome::Lose => lose += 1,
                Outcome::Fled => fled += 1,
            }
            self.player.heal_full();
        }
        ui::enable_quiet(false);

        let total = win + lose + fled;
        ui::force(&format!(
            "Lv.{:<3} → {:<3}  {:<14} 胜 {} 负 {} 逃 {}  胜率 {:.0}%  平均战后血量 {:.0}%",
            start,
            self.player.level,
            area.name,
            win,
            lose,
            fled,
            win as f64 / total.max(1) as f64 * 100.0,
            hp_left / win.max(1) as f64 * 100.0
        ));
    }

    /// 章节 BOSS 推演：按该章门槛等级、满魂环、满血跑，检查能不能过。
    pub fn sim_boss(&mut self, chapter: u8) {
        let ch = match story::chapter(chapter) {
            Some(c) => c,
            None => return,
        };
        let gate = ch.gate.max(1);
        let mut won = 0;
        let mut tried = 0;
        let mut hp_left = 0.0;
        ui::enable_quiet(true);
        for _ in 0..8 {
            self.player = Player::tangsan();
            self.player.level = gate;
            let slots = (gate / 10) as usize;
            self.player.rings = (0..slots)
                .map(|i| SoulRing { year: gate * 100 * (i as u32 + 1) / 2 })
                .collect();
            self.player.rings2 = (0..slots.min(3))
                .map(|i| SoulRing { year: gate * 90 + 800 * i as u32 })
                .collect();
            self.player.heal_full();
            let mut alive = true;
            for name in ch.recruit.iter().take(2) {
                self.player.party.push(name);
            }
            for mut b in world::bosses(chapter) {
                tried += 1;
                if !alive {
                    break;
                }
                match battle::run(&mut self.player, &mut b, &mut self.rng, Mode::Auto) {
                    Outcome::Win => {
                        won += 1;
                        hp_left += self.player.hp as f64 / self.player.max_hp().max(1) as f64;
                        if chapter == 11 {
                            let heal = self.player.max_hp() * 3 / 10;
                            self.player.hp = (self.player.hp + heal).min(self.player.max_hp());
                        }
                    }
                    _ => alive = false,
                }
            }
        }
        ui::enable_quiet(false);
        ui::force(&format!(
            "第 {} 章「{}」Lv.{} 门槛：单场胜率 {}/{:.0}%  平均战后血量 {:.0}%",
            ch.id,
            ch.title,
            gate,
            won,
            tried.max(1),
            hp_left / won.max(1) as f64 * 100.0
        ));
    }

    /// 展示满配状态：封号斗罗、双武魂九环、七块魂骨、七怪齐、双神位。
    /// 只用来截图和验收界面，不参与正常流程。
    /// 开发用：一口气把十一章跑完，确认章节串联、奖励与结局都不炸
    pub fn run_all(&mut self) {
        ui::enable_quiet(true);
        self.player = Player::tangsan();
        self.auto = true;
        let total = story::CHAPTERS.len() as u8;
        for id in 1..=total {
            let gate = story::chapter(id).map(|c| c.gate).unwrap_or(1).max(1);
            self.player.level = self.player.level.max(gate);
            // 每章按门槛等级补足魂环，模拟正常推进后的状态
            let slots = (gate / 10) as usize;
            self.player.rings = (0..slots)
                .map(|i| SoulRing { year: gate * 100 * (i as u32 + 1) / 2 })
                .collect();
            self.player.rings2 = (0..slots.min(4))
                .map(|i| SoulRing { year: gate * 90 + 900 * i as u32 })
                .collect();
            self.player.heal_full();
            self.player.chapter = id;
            let ok = self.play_chapter(id);
            if let Some(ch) = story::chapter(id) {
                if ok {
                    self.apply_rewards(ch);
                }
            }
            println!(
                "第{}章 {:<22} Lv.{:<3} 魂环 {} 伙伴 {} 魂币 {} 神位 {}  {}",
                id,
                story::chapter(id).map(|c| c.title).unwrap_or(""),
                self.player.level,
                self.player.rings.len() + self.player.rings2.len(),
                self.player.party.len(),
                self.player.coins,
                self.player.god.unwrap_or("无"),
                if ok { "通过" } else { "失败" }
            );
        }
        for l in story::ending() {
            println!("  {}", l);
        }
    }

    pub fn showcase(&mut self) {
        use crate::model::Bone;
        self.player = Player::tangsan();
        let p = &mut self.player;
        p.name = "唐三".to_string();
        p.level = 96;
        p.god = Some("海神·修罗神");
        p.evolved = true;
        p.area = "jialing";
        p.party = vec!["戴沐白", "奥斯卡", "马红俊", "小舞", "宁荣荣", "朱竹清", "玉小刚", "独孤博"];
        p.rings = vec![
            SoulRing { year: 420 },
            SoulRing { year: 860 },
            SoulRing { year: 2_400 },
            SoulRing { year: 7_200 },
            SoulRing { year: 18_000 },
            SoulRing { year: 36_000 },
            SoulRing { year: 62_000 },
            SoulRing { year: 100_000 },
            SoulRing { year: 100_000 },
        ];
        p.rings2 = vec![
            SoulRing { year: 1_200 },
            SoulRing { year: 4_600 },
            SoulRing { year: 9_400 },
            SoulRing { year: 22_000 },
            SoulRing { year: 31_000 },
            SoulRing { year: 48_000 },
            SoulRing { year: 66_000 },
            SoulRing { year: 88_000 },
            SoulRing { year: 100_000 },
        ];
        p.bones = vec![
            Bone { slot: Slot::Skull, source: "三眼金猊", year: 52_000 },
            Bone { slot: Slot::Torso, source: "泰坦巨猿", year: 45_000 },
            Bone { slot: Slot::LeftArm, source: "暗金恐爪熊", year: 7_800 },
            Bone { slot: Slot::RightArm, source: "天青牛蟒", year: 90_000 },
            Bone { slot: Slot::LeftLeg, source: "幽冥狼", year: 420 },
            Bone { slot: Slot::RightLeg, source: "凤尾鸡冠蛇", year: 5_000 },
            Bone { slot: Slot::External, source: "人面魔蛛", year: 3_600 },
        ];
        p.darts = [5, 4, 2, 3, 2, 2, 1, 1];
        p.pouch = [6, 4, 3];
        p.tools = vec!["机甲·龙纹", "千机匣"];
        p.dart_tier = 3;
        p.coins = 12_480;
        p.chapter = 16;
        p.buffs = crate::model::BUFF_TEMPER
            | crate::model::BUFF_NINE
            | crate::model::BUFF_HAOTIAN;
        p.heal_full();
        p.hp = p.max_hp() * 8 / 10;
        p.sp = p.max_sp() * 7 / 10;

        ui::banner();
        ui::blank();
        ui::heading("封号斗罗 · 双武魂满环");
        let lines = ui::status_lines(&self.player);
        ui::panel("魂师", &lines);
        self.bone_menu();
        ui::blank();
        ui::heading("魂导器与暗器工艺");
        self.codex_tools();
        ui::blank();
        self.skill_panel(false);
        self.skill_panel(true);
        ui::blank();
        ui::heading("魂兽图鉴");
        self.codex_beasts();
        ui::blank();
        ui::heading("人物与势力");
        self.codex_lore();
    }
}
