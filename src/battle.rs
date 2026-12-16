//! 回合制战斗：速度决定先手，魂力决定你能打几次狠的。
//!
//! 支持：双生武魂切换、魂骨技、唐门暗器、七怪助战（每场一次）。

use crate::model::{
    companion_by_name, Bone, Dart, Effect, Item, Monster, Player, Skill, Soul,
    DART_COUNT, ITEM_COUNT,
};
use crate::rng::Rng;
use crate::ui;

pub enum Outcome {
    Win,
    Lose,
    Fled,
}

pub enum Mode {
    Play,
    Auto,
}

#[derive(Clone, Copy)]
struct Buff {
    atk: f64,
    def: f64,
    turns: u8,
}

impl Buff {
    fn new() -> Self {
        Buff { atk: 1.0, def: 1.0, turns: 0 }
    }
    fn reset(&mut self) {
        self.atk = 1.0;
        self.def = 1.0;
        self.turns = 0;
    }
    fn apply(&mut self, a: f64, d: f64, t: u8) {
        self.atk = self.atk.max(a);
        self.def = self.def.max(d);
        self.turns = self.turns.max(t);
    }
}

enum Act {
    Attack,
    Skill(usize),
    Bone(usize),
    Dart(Dart),
    Item(Item),
    Assist(usize),
    Switch,
    Flee,
}

struct Ctx {
    buff: Buff,
    stun: u8,
    second: bool,
    assist_used: [bool; 6],
}

fn calc(atk: i32, def: i32, power: f64, pierce: bool, crit: f64, rng: &mut Rng) -> (i32, bool) {
    let ar = atk as f64 * power;
    let dr = if pierce { def as f64 * 0.15 } else { def as f64 * 0.60 };
    let raw = (ar - dr).max(ar * 0.12);
    let is_crit = rng.chance(crit);
    let vari = rng.f_range(0.90, 1.12);
    let dmg = (raw * vari * if is_crit { 1.55 } else { 1.0 }).round() as i32;
    (dmg.max(1), is_crit)
}

fn monster_line(m: &Monster) -> String {
    format!(
        "{}  {}年  Lv.{}  {}",
        ui::color(m.name, ui::RED),
        m.year,
        m.level,
        ui::bar(m.hp, m.max_hp, 14, ui::RED)
    )
}

pub fn run(p: &mut Player, m: &mut Monster, rng: &mut Rng, mode: Mode) -> Outcome {
    let mut ctx = Ctx { buff: Buff::new(), stun: 0, second: false, assist_used: [false; 6] };
    let auto = matches!(mode, Mode::Auto);

    ui::blank();
    ui::panel(
        "遭遇",
        &[
            monster_line(m),
            format!(
                "残留魂力 {} 年 · 吸收建议 {}",
                m.year,
                crate::world::year_advice(m.year)
            ),
        ],
    );
    ui::say(&format!(
        "  {}   武魂 {}（{}{}）",
        ui::bar_plain(p),
        ui::color(p.soul_name(false), ui::MAGENTA),
        if p.second.is_some() {
            format!("可切换：{}", p.soul_name(true))
        } else {
            String::from("单武魂")
        },
        ""
    ));

    loop {
        let order = if p.spd() + rng.range(0, 5) as i32 >= m.spd + rng.range(0, 5) as i32 {
            [0u8, 1u8]
        } else {
            [1u8, 0u8]
        };

        for who in order {
            if p.hp <= 0 || m.hp <= 0 {
                break;
            }
            if who == 0 {
                ui::say(&format!(
                    "{}   {}  【{}】",
                    ui::bar_plain(p),
                    monster_line(m),
                    ui::color(p.soul_name(ctx.second), ui::MAGENTA)
                ));
                let act = if auto { auto_act(p, &ctx) } else { prompt_action(p, m, &ctx) };
                match act {
                    Act::Attack => attack(p, m, &ctx, rng),
                    Act::Skill(i) => {
                        let soul = active_soul(p, ctx.second);
                        let sk: &'static Skill = &soul.skills()[i];
                        let year = active_ring(p, ctx.second, i);
                        use_effect(
                            p, m, sk.name, sk.cost, sk.effect, year_scale(year), &mut ctx, rng, "魂技",
                        );
                    }
                    Act::Bone(idx) => {
                        if idx < p.bones.len() {
                            let bone: Bone = p.bones[idx];
                            let sk = bone.slot.bone_skill();
                            let scale = year_scale(bone.year);
                            let label = format!("{}魂骨", bone.color_name());
                            use_effect(
                                p, m, sk.name, bone.slot.cost(), sk.effect, scale, &mut ctx, rng, &label,
                            );
                        }
                    }
                    Act::Dart(d) => use_dart(p, m, d, &ctx, rng),
                    Act::Item(it) => {
                        if p.use_item(it) {
                            ui::say(&format!("  你服下{}，{}", it.name(), it.desc()));
                        } else {
                            ui::say(&format!("  {}不够，或者根本用不上。", it.name()));
                        }
                    }
                    Act::Assist(idx) => use_assist(p, m, idx, &mut ctx, rng),
                    Act::Switch => {
                        ctx.second = !ctx.second;
                        ui::say(&format!(
                            "  武魂切换：{}，魂环 {} 枚",
                            ui::color(p.soul_name(ctx.second), ui::MAGENTA),
                            p.rings_of(ctx.second)
                        ));
                    }
                    Act::Flee => {
                        let chance = (0.45 + (p.spd() - m.spd) as f64 / 100.0).clamp(0.10, 0.90);
                        if rng.chance(chance) {
                            ui::say("  你压住气息，退出了这片战场。");
                            return Outcome::Fled;
                        }
                        ui::say(&format!("  你转身的瞬间，{} 已经贴了上来。", m.name));
                    }
                }
            } else {
                monster_turn(p, m, &mut ctx, rng);
            }
        }

        if ctx.buff.turns > 0 {
            ctx.buff.turns -= 1;
            if ctx.buff.turns == 0 {
                ui::say(&ui::color("  增益消退。", ui::GRAY));
                ctx.buff.reset();
            }
        }

        if m.hp <= 0 {
            m.hp = 0;
            ui::say(&format!("\n  {} 倒下了。", ui::color(m.name, ui::YELLOW)));
            p.coins += m.coins;
            let ups = p.gain_exp(m.exp);
            ui::say(&format!(
                "  修为 +{}  魂币 +{}{}",
                m.exp,
                m.coins,
                if ups > 0 {
                    format!("\n  {}", ui::color(&format!("魂力等级提升 {} 级！", ups), ui::YELLOW))
                } else {
                    String::new()
                }
            ));
            ui::bar_plain(p);
            return Outcome::Win;
        }
        if p.hp <= 0 {
            p.hp = 0;
            ui::say(&format!("\n  {}", ui::color("你的魂力断了。视野一点点黑下去。", ui::RED)));
            return Outcome::Lose;
        }
    }
}

fn year_scale(year: u32) -> f64 {
    1.0 + (year as f64 / 45_000.0).min(0.9)
}

fn active_soul(p: &Player, second: bool) -> Soul {
    if second { p.second.unwrap_or(p.soul) } else { p.soul }
}

fn active_ring(p: &Player, second: bool, idx: usize) -> u32 {
    let list = if second { &p.rings2 } else { &p.rings };
    list.get(idx).map(|r| r.year).unwrap_or(0)
}

fn attack(p: &mut Player, m: &mut Monster, ctx: &Ctx, rng: &mut Rng) {
    let atk = (p.atk() as f64 * ctx.buff.atk).round() as i32;
    let (dmg, crit) = calc(atk, m.def, 1.0, false, p.crit(), rng);
    m.hp -= dmg;
    if crit {
        ui::say(&format!(
            "  你一击正中要害，{} {}",
            ui::color("暴击", ui::YELLOW),
            ui::color(&format!("-{}", dmg), ui::RED)
        ));
    } else {
        ui::say(&format!("  你挥招直取，{}", ui::color(&format!("-{}", dmg), ui::RED)));
    }
}

#[allow(clippy::too_many_arguments)]
fn use_effect(
    p: &mut Player,
    m: &mut Monster,
    name: &str,
    cost: u32,
    effect: Effect,
    scale: f64,
    ctx: &mut Ctx,
    rng: &mut Rng,
    label: &str,
) {
    if p.sp < cost as i32 {
        ui::say(&format!("  {} 魂力不足，{}起不来。", name, label));
        return;
    }
    p.sp -= cost as i32;
    let atk = (p.atk() as f64 * ctx.buff.atk * scale).round() as i32;
    ui::say(&format!(
        "  {}「{}」",
        ui::color(label, ui::MAGENTA),
        ui::color(name, "\x1b[1;95m")
    ));

    match effect {
        Effect::Damage { power, pierce } => {
            let (dmg, crit) = calc(atk, m.def, power, pierce, p.crit(), rng);
            m.hp -= dmg;
            ui::say(&format!(
                "  {}{}",
                if pierce { "无视护甲，" } else { "" },
                ui::color(&format!("命中，-{}", dmg), ui::RED)
            ));
            if crit {
                ui::say(&format!("  {}", ui::color("要害被贯穿！", ui::YELLOW)));
            }
        }
        Effect::Multi { power, hits } => {
            let mut total = 0;
            let mut crits = 0;
            for _ in 0..hits {
                let (d, c) = calc(atk, m.def, power, false, p.crit(), rng);
                total += d;
                if c {
                    crits += 1;
                }
                m.hp -= d;
            }
            ui::say(&format!("  {} 段连击，共 {}", hits, ui::color(&format!("-{}", total), ui::RED)));
            if crits > 0 {
                ui::say(&format!("  其中 {} 段命中要害。", crits));
            }
        }
        Effect::Drain { power, steal } => {
            let (dmg, _) = calc(atk, m.def, power, false, p.crit(), rng);
            m.hp -= dmg;
            let heal = (dmg as f64 * steal).round() as i32;
            p.hp = (p.hp + heal).min(p.max_hp());
            ui::say(&format!(
                "  造成 {}，自身回复 {}",
                ui::color(&format!("-{}", dmg), ui::RED),
                ui::color(&format!("+{}", heal), ui::GREEN)
            ));
        }
        Effect::Heal { ratio } => {
            let heal = (p.max_hp() as f64 * ratio * scale).round() as i32;
            p.hp = (p.hp + heal).min(p.max_hp());
            ui::say(&format!("  魂力化草木，回复 {}", ui::color(&format!("+{}", heal), ui::GREEN)));
        }
        Effect::Buff { atk: a, def: d, turns } => {
            ctx.buff.apply(a, d, turns);
            ui::say(&format!(
                "  武魂附体，攻击 ×{:.2} 防御 ×{:.2}，持续 {} 回合",
                ctx.buff.atk, ctx.buff.def, ctx.buff.turns
            ));
        }
        Effect::Stun { power, turns } => {
            let (dmg, _) = calc(atk, m.def, power, false, p.crit(), rng);
            m.hp -= dmg;
            ui::say(&format!("  造成 {}", ui::color(&format!("-{}", dmg), ui::RED)));
            if rng.chance((0.55 + p.control_bonus()).min(0.85)) {
                ctx.stun = ctx.stun.max(turns);
                ui::say(&format!(
                    "  {}",
                    ui::color(&format!("{} 被缠住了，{} 回合无法出手。", m.name, turns), ui::CYAN)
                ));
            } else {
                ui::say(&format!("  {} 挣开了束缚。", m.name));
            }
        }
    }
}

fn use_dart(p: &mut Player, m: &mut Monster, d: Dart, ctx: &Ctx, rng: &mut Rng) {
    if p.dart_count(d) == 0 {
        ui::say(&format!("  {} 已经用完了。", d.name()));
        return;
    }
    p.darts[d.idx()] -= 1;
    ui::say(&format!(
        "  {}「{}」{}",
        ui::color("唐门暗器", ui::YELLOW),
        ui::color(d.name(), "\x1b[1;93m"),
        if p.dart_tier > 0 { format!("（淬毒 {} 级）", p.dart_tier) } else { String::new() }
    ));
    let atk = (p.atk() as f64 * ctx.buff.atk * p.dart_mul()).round() as i32;
    match d.effect() {
        Effect::Damage { power, pierce } => {
            let (dmg, _) = calc(atk, m.def, power, pierce, p.crit(), rng);
            m.hp -= dmg;
            ui::say(&format!("  {}，{}", d.desc(), ui::color(&format!("-{}", dmg), ui::RED)));
        }
        Effect::Multi { power, hits } => {
            let mut total = 0;
            for _ in 0..hits {
                let (dmg, _) = calc(atk, m.def, power, false, p.crit(), rng);
                total += dmg;
                m.hp -= dmg;
            }
            ui::say(&format!("  {} 支同时命中，共 {}", hits, ui::color(&format!("-{}", total), ui::RED)));
        }
        _ => {}
    }
}

fn use_assist(p: &mut Player, m: &mut Monster, idx: usize, ctx: &mut Ctx, rng: &mut Rng) {
    let Some(name) = p.party.get(idx).copied() else { return };
    let Some(c) = companion_by_name(name) else { return };
    if ctx.assist_used[idx] {
        ui::say(&format!("  {} 这一场已经出手过了。", c.name));
        return;
    }
    ctx.assist_used[idx] = true;
    ui::say(&format!(
        "  {}（{}）助战：「{}」",
        ui::color(c.name, ui::CYAN),
        c.soul,
        c.assist.name
    ));
    let atk = (p.atk() as f64 * ctx.buff.atk).round() as i32;
    match c.assist.effect {
        Effect::Buff { atk: a, def: d, turns } => {
            ctx.buff.apply(a, d, turns);
            ui::say(&format!(
                "  攻击 ×{:.2} 防御 ×{:.2}，持续 {} 回合",
                ctx.buff.atk, ctx.buff.def, ctx.buff.turns
            ));
        }
        Effect::Heal { ratio } => {
            let heal = (p.max_hp() as f64 * ratio).round() as i32;
            p.hp = (p.hp + heal).min(p.max_hp());
            ui::say(&format!("  回复 {}", ui::color(&format!("+{}", heal), ui::GREEN)));
        }
        Effect::Damage { power, pierce } => {
            let (dmg, _) = calc(atk * 2, m.def, power, pierce, p.crit(), rng);
            m.hp -= dmg;
            ui::say(&format!("  替你先打出一记，{}", ui::color(&format!("-{}", dmg), ui::RED)));
        }
        Effect::Stun { power, turns } => {
            let (dmg, _) = calc(atk, m.def, power, false, p.crit(), rng);
            m.hp -= dmg;
            ctx.stun = ctx.stun.max(turns);
            ui::say(&format!(
                "  造成 {}，{} 被锁住 {} 回合",
                ui::color(&format!("-{}", dmg), ui::RED),
                m.name,
                ctx.stun
            ));
        }
        Effect::Multi { power, hits } => {
            let mut total = 0;
            for _ in 0..hits {
                let (dmg, _) = calc(atk * 2, m.def, power, false, p.crit(), rng);
                total += dmg;
                m.hp -= dmg;
            }
            ui::say(&format!("  {} 段，共 {}", hits, ui::color(&format!("-{}", total), ui::RED)));
        }
        Effect::Drain { power, steal } => {
            let (dmg, _) = calc(atk * 2, m.def, power, false, p.crit(), rng);
            m.hp -= dmg;
            let heal = (dmg as f64 * steal) as i32;
            p.hp = (p.hp + heal).min(p.max_hp());
            ui::say(&format!("  造成 {}，回复 {}", ui::color(&format!("-{}", dmg), ui::RED), heal));
        }
    }
}

fn prompt_action(p: &Player, m: &Monster, ctx: &Ctx) -> Act {
    loop {
        ui::say(&ui::color(
            "  1 攻击   2 魂技   3 魂骨技   4 暗器/道具",
            ui::CYAN,
        ));
        ui::say(&ui::color(
            &format!(
                "  5 助战{}   6 换武魂{}   7 逃跑",
                if p.party.is_empty() { "（无）" } else { "" },
                if p.second.is_some() { "" } else { "（无）" }
            ),
            ui::CYAN,
        ));
        let cmd = ui::ask("> ");
        match cmd.as_str() {
            "1" | "a" => return Act::Attack,
            "2" | "s" => {
                if let Some(i) = pick_skill(p, ctx) {
                    return Act::Skill(i);
                }
            }
            "3" | "b" => {
                if let Some(i) = pick_bone(p) {
                    return Act::Bone(i);
                }
            }
            "4" | "d" => {
                if let Some(a) = pick_consumable(p) {
                    return a;
                }
            }
            "5" | "h" => {
                if let Some(i) = pick_assist(p, ctx) {
                    return Act::Assist(i);
                }
            }
            "6" | "w" => {
                if p.second.is_some() {
                    return Act::Switch;
                }
                ui::say(&ui::color("  你没有第二个武魂。", ui::GRAY));
            }
            "7" | "f" => return Act::Flee,
            "exit" | "q" => return Act::Flee,
            _ => ui::say(&format!("  {} 还在你面前。", m.name)),
        }
    }
}

fn pick_skill(p: &Player, ctx: &Ctx) -> Option<usize> {
    let soul = active_soul(p, ctx.second);
    let n = p.rings_of(ctx.second).min(9);
    if n == 0 {
        ui::say(&ui::color(&format!("  {} 还没有吸收魂环。", soul.name()), ui::GRAY));
        return None;
    }
    let mut lines = Vec::new();
    for i in 0..n {
        let sk = &soul.skills()[i];
        let year = active_ring(p, ctx.second, i);
        let usable = p.sp >= sk.cost as i32;
        lines.push(format!(
            "{}. {} [{}] 耗 {} · {}年  — {}",
            i + 1,
            ui::color(sk.name, if usable { ui::YELLOW } else { ui::GRAY }),
            sk.effect.tag(),
            sk.cost,
            year,
            sk.desc
        ));
    }
    ui::panel(&format!("{} 魂技", soul.name()), &lines);
    let cmd = ui::ask("  魂技编号，0 返回 > ");
    if cmd == "0" || cmd == "exit" {
        return None;
    }
    cmd.parse::<usize>().ok().filter(|i| *i >= 1 && *i <= n).map(|i| i - 1)
}

fn pick_bone(p: &Player) -> Option<usize> {
    if p.bones.is_empty() {
        ui::say(&ui::color("  你还没有魂骨。万年以上魂兽才可能掉落。", ui::GRAY));
        return None;
    }
    let mut lines = Vec::new();
    for (i, b) in p.bones.iter().enumerate() {
        let sk = b.slot.bone_skill();
        lines.push(format!(
            "{}. {} [{}] 耗 {}  — {}",
            i + 1,
            b.name(),
            sk.effect.tag(),
            b.slot.cost(),
            sk.desc
        ));
    }
    ui::panel("魂骨技", &lines);
    let cmd = ui::ask("  魂骨编号，0 返回 > ");
    if cmd == "0" || cmd == "exit" {
        return None;
    }
    cmd.parse::<usize>().ok().filter(|i| *i >= 1 && *i <= p.bones.len()).map(|i| i - 1)
}

fn pick_consumable(p: &Player) -> Option<Act> {
    let mut lines = Vec::new();
    for d in Dart::all() {
        lines.push(format!(
            "{}. {:<9} ×{}  — {}",
            d.idx() + 1,
            ui::color(d.name(), ui::YELLOW),
            p.dart_count(d),
            d.desc()
        ));
    }
    for it in Item::all() {
        lines.push(format!(
            "{}. {:<9} ×{}  — {}",
            it.idx() + DART_COUNT + 1,
            it.name(),
            p.item_count(it),
            it.desc()
        ));
    }
    ui::panel("暗器与丹药", &lines);
    let cmd = ui::ask("  编号，0 返回 > ");
    let n = match cmd.parse::<usize>() {
        Ok(n) if n >= 1 => n,
        _ => return None,
    };
    if n <= DART_COUNT {
        Some(Act::Dart(Dart::all()[n - 1]))
    } else if n <= DART_COUNT + ITEM_COUNT {
        Some(Act::Item(Item::all()[n - DART_COUNT - 1]))
    } else {
        None
    }
}

fn pick_assist(p: &Player, ctx: &Ctx) -> Option<usize> {
    if p.party.is_empty() {
        ui::say(&ui::color("  还没有伙伴同行。", ui::GRAY));
        return None;
    }
    let mut lines = Vec::new();
    for (i, name) in p.party.iter().enumerate() {
        if let Some(c) = companion_by_name(name) {
            lines.push(format!(
                "{}. {}（{}）{}{}",
                i + 1,
                ui::color(c.name, ui::CYAN),
                c.soul,
                c.assist.name,
                if ctx.assist_used[i] { "  （已出手）" } else { "" }
            ));
        }
    }
    ui::panel("助战", &lines);
    let cmd = ui::ask("  编号，0 返回 > ");
    if cmd == "0" || cmd == "exit" {
        return None;
    }
    cmd.parse::<usize>().ok().filter(|i| *i >= 1 && *i <= p.party.len()).map(|i| i - 1)
}

fn auto_act(p: &Player, ctx: &Ctx) -> Act {
    let soul = active_soul(p, ctx.second);
    let n = p.rings_of(ctx.second).min(9);
    let low = (p.hp as f64 / p.max_hp() as f64) < 0.35;

    if low {
        for i in 0..n {
            if let Effect::Heal { .. } = soul.skills()[i].effect {
                if p.sp >= soul.skills()[i].cost as i32 {
                    return Act::Skill(i);
                }
            }
        }
        if p.item_count(Item::SoulPill) > 0 {
            return Act::Item(Item::SoulPill);
        }
    }

    let mut best: Option<(usize, f64)> = None;
    for i in 0..n {
        let sk = &soul.skills()[i];
        if p.sp < sk.cost as i32 {
            continue;
        }
        let score = match sk.effect {
            Effect::Damage { power, .. } => power,
            Effect::Multi { power, hits } => power * hits as f64 * 0.92,
            Effect::Drain { power, .. } => power * 1.05,
            Effect::Stun { power, .. } => power * 0.9 + 0.40,
            _ => 0.0,
        };
        if score > 0.0 && best.map_or(true, |(_, b)| score > b) {
            best = Some((i, score));
        }
    }
    if p.sp as f64 / p.max_sp() as f64 > 0.18 {
        if let Some((i, _)) = best {
            return Act::Skill(i);
        }
    }
    Act::Attack
}

fn monster_turn(p: &mut Player, m: &Monster, ctx: &mut Ctx, rng: &mut Rng) {
    if ctx.stun > 0 {
        ctx.stun -= 1;
        ui::say(&format!("  {} 还在挣扎，没能出手。", m.name));
        return;
    }
    if rng.chance(p.evade()) {
        ui::say(&format!("  {}", ui::color(&format!("你身形一晃，{} 扑了个空。", m.name), ui::CYAN)));
        return;
    }
    let heavy = rng.chance(0.35);
    let power = if heavy { 1.55 } else { 1.0 };
    let ar = m.atk as f64 * power;
    let dr = p.def() as f64 * ctx.buff.def * 0.55;
    let raw = (ar - dr).max(ar * 0.15);
    let dmg = (raw * rng.f_range(0.90, 1.15)).round() as i32;
    p.hp -= dmg;
    if heavy {
        ui::say(&format!("  {} 扑上来，{}", m.name, ui::color(&format!("-{}", dmg), ui::RED)));
    } else {
        ui::say(&format!("  {} 撕咬，{}", m.name, ui::color(&format!("-{}", dmg), ui::RED)));
    }
}
