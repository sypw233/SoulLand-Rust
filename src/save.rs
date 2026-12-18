//! 存档：纯文本键值格式，方便玩家直接改、也方便你 diff。
//!
//! version=3 起记录永久加成位（冰火两仪眼淬体、九宝琉璃塔）；v2 旧档按章节推断补上。<br>
//! version=2 起支持双生武魂、魂骨、暗器、伙伴与神位；v1 旧档仍可读，
//! 缺的字段按默认值补。

use std::fs;
use std::path::Path;

use crate::model::{
    companion_by_name, Bone, Player, Slot, Soul, SoulRing, DART_COUNT, ITEM_COUNT,
};
use crate::world::find_area;

pub const VERSION: u32 = 4;

const GODS: [&str; 3] = ["海神", "修罗神", "海神·修罗神"];

/// 把存档里的字符串还原成 &'static str：魂兽名来自图鉴，查不到就当遗骨
fn static_monster(s: &str) -> &'static str {
    for (name, _, _) in crate::world::bestiary() {
        if name == s {
            return name;
        }
    }
    "遗骨"
}

/// 把玩家序列化成存档格式的文本（联机时直接当快照发给对面）
pub fn to_text(p: &Player) -> String {
    let mut s = String::new();
    s.push_str("# 斗罗·魂师之路 存档，删掉这行也能读\n");
    s.push_str(&format!("version={}\n", VERSION));
    s.push_str(&format!("name={}\n", p.name));
    s.push_str(&format!("soul={}\n", p.soul.key()));
    if let Some(second) = p.second {
        s.push_str(&format!("second={}\n", second.key()));
    }
    s.push_str(&format!("level={}\n", p.level));
    s.push_str(&format!("exp={}\n", p.exp));
    s.push_str(&format!("hp={}\n", p.hp));
    s.push_str(&format!("sp={}\n", p.sp));
    s.push_str(&format!("coins={}\n", p.coins));
    s.push_str(&format!("chapter={}\n", p.chapter));
    s.push_str(&format!("area={}\n", p.area));
    s.push_str(&format!("evolved={}\n", p.evolved as u8));
    s.push_str(&format!("tangmen={}\n", p.tangmen as u8));
    s.push_str(&format!("buffs={}\n", p.buffs));
    s.push_str(&format!("dart_tier={}\n", p.dart_tier));
    for t in &p.tools {
        s.push_str(&format!("tool={}\n", t));
    }
    if let Some(g) = p.god {
        s.push_str(&format!("god={}\n", g));
    }
    s.push_str(&format!(
        "pouch={}\n",
        p.pouch.iter().map(|n| n.to_string()).collect::<Vec<_>>().join(",")
    ));
    s.push_str(&format!(
        "darts={}\n",
        p.darts.iter().map(|n| n.to_string()).collect::<Vec<_>>().join(",")
    ));
    for r in &p.rings {
        s.push_str(&format!("ring={}\n", r.year));
    }
    for r in &p.rings2 {
        s.push_str(&format!("ring2={}\n", r.year));
    }
    for b in &p.bones {
        s.push_str(&format!("bone={}|{}|{}\n", b.slot.key(), b.source, b.year));
    }
    for name in &p.party {
        s.push_str(&format!("party={}\n", name));
    }
    s
}

pub fn save(p: &Player, path: &Path) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        if !dir.as_os_str().is_empty() {
            fs::create_dir_all(dir)?;
        }
    }
    fs::write(path, to_text(p))
}

pub fn load(path: &Path) -> Option<Player> {
    let text = fs::read_to_string(path).ok()?;
    from_text(&text)
}

/// 从文本还原玩家：缺字段按默认补，版本比程序新就拒绝
pub fn from_text(text: &str) -> Option<Player> {
    let mut name = String::from("无名魂师");
    let mut soul = Soul::BlueSilver;
    let mut second: Option<Soul> = None;
    let mut level = 1u32;
    let mut exp = 0u32;
    let mut hp = 0i32;
    let mut sp = 0i32;
    let mut coins = 0u32;
    let mut chapter = 1u8;
    let mut area = "village";
    let mut pouch = [0u32; ITEM_COUNT];
    let mut darts = [0u32; DART_COUNT];
    let mut rings: Vec<SoulRing> = Vec::new();
    let mut rings2: Vec<SoulRing> = Vec::new();
    let mut bones: Vec<Bone> = Vec::new();
    let mut party: Vec<&'static str> = Vec::new();
    let mut evolved = false;
    let mut tangmen = true;
    let mut god: Option<&'static str> = None;
    let mut version = 0u32;
    let mut buffs: Option<u8> = None;
    let mut dart_tier = 0u8;
    let mut tools: Vec<&'static str> = Vec::new();

    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((k, v)) = line.split_once('=') else { continue };
        match k {
            "version" => version = v.parse().unwrap_or(0),
            "name" => name = v.to_string(),
            "soul" => soul = Soul::from_key(v).unwrap_or(Soul::BlueSilver),
            "second" => second = Soul::from_key(v),
            "level" => level = v.parse().unwrap_or(1).clamp(1, 99),
            "exp" => exp = v.parse().unwrap_or(0),
            "hp" => hp = v.parse().unwrap_or(0),
            "sp" => sp = v.parse().unwrap_or(0),
            "coins" => coins = v.parse().unwrap_or(0),
            "chapter" => chapter = v.parse().unwrap_or(1).clamp(1, 9),
            "area" => area = find_area(v).key,
            "evolved" => evolved = v.trim() == "1",
            "tangmen" => tangmen = v.trim() != "0",
            "buffs" => buffs = v.parse().ok(),
            "dart_tier" => dart_tier = v.parse().unwrap_or(0).min(3),
            "tool" => {
                if let Some(t) = crate::model::tool_by_name(v) {
                    if tools.len() < crate::model::TOOL_SLOTS && !tools.contains(&t.name) {
                        tools.push(t.name);
                    }
                }
            }
            "god" => god = GODS.into_iter().find(|g| *g == v),
            "pouch" => {
                for (i, part) in v.split(',').take(ITEM_COUNT).enumerate() {
                    pouch[i] = part.trim().parse().unwrap_or(0);
                }
            }
            "darts" => {
                for (i, part) in v.split(',').take(DART_COUNT).enumerate() {
                    darts[i] = part.trim().parse().unwrap_or(0);
                }
            }
            "ring" => {
                if let Ok(y) = v.parse::<u32>() {
                    rings.push(SoulRing { year: y });
                }
            }
            "ring2" => {
                if let Ok(y) = v.parse::<u32>() {
                    rings2.push(SoulRing { year: y });
                }
            }
            "bone" => {
                let mut it = v.split('|');
                let slot = it.next().and_then(Slot::from_key);
                let source = it.next().map(static_monster).unwrap_or("遗骨");
                let year = it.next().and_then(|y| y.parse::<u32>().ok()).unwrap_or(0);
                if let Some(slot) = slot {
                    bones.push(Bone { slot, source, year });
                }
            }
            "party" => {
                if let Some(c) = companion_by_name(v) {
                    if !party.iter().any(|n| *n == c.name) {
                        party.push(c.name);
                    }
                }
            }
            _ => {}
        }
    }

    if version > VERSION {
        return None;
    }
    if name.trim().is_empty() {
        name = "无名魂师".into();
    }
    let mut p = Player::new(&name, soul);
    p.second = second;
    p.level = level;
    p.exp = exp;
    p.coins = coins;
    p.chapter = chapter;
    p.area = area;
    p.pouch = pouch;
    p.darts = darts;
    p.rings = rings;
    p.rings2 = rings2;
    p.bones = bones;
    p.party = party;
    p.evolved = evolved;
    p.tangmen = tangmen;
    p.god = god;
    p.buffs = buffs.unwrap_or_else(|| {
        // v2 旧档没有这个字段，按已过的章节补：第五章淬体、第八章九宝
        let mut b = 0u8;
        if chapter >= 5 {
            b |= crate::model::BUFF_TEMPER;
        }
        if chapter >= 8 {
            b |= crate::model::BUFF_NINE;
        }
        b
    });
    p.dart_tier = dart_tier;
    p.tools = tools;
    p.hp = hp.max(1).min(p.max_hp());
    p.sp = sp.max(0).min(p.max_sp());
    Some(p)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip() {
        let mut p = Player::tangsan();
        p.level = 31;
        p.rings.push(SoulRing { year: 3_000 });
        p.rings.push(SoulRing { year: 12_000 });
        p.rings2.push(SoulRing { year: 5_000 });
        p.pouch[0] = 4;
        p.darts[0] = 3;
        p.equip_bone(Bone { slot: Slot::RightArm, source: "泰坦巨猿", year: 45_000 });
        p.party.push("戴沐白");
        p.chapter = 4;
        p.area = "star_forest";
        p.evolved = true;
        p.god = Some("海神");
        p.buffs = crate::model::BUFF_TEMPER | crate::model::BUFF_NINE | crate::model::BUFF_HAOTIAN;
        p.dart_tier = 2;
        p.tools = vec!["二十四桥明月夜", "千机匣"];

        let path = std::env::temp_dir().join("douluo_round_trip.txt");
        save(&p, &path).expect("写档");
        let q = load(&path).expect("读档");

        assert_eq!(q.name, "唐三");
        assert_eq!(q.soul, Soul::BlueSilver);
        assert_eq!(q.second, Some(Soul::Haotian));
        assert_eq!(q.level, 31);
        assert_eq!(q.rings.len(), 2);
        assert_eq!(q.rings2.len(), 1);
        assert_eq!(q.rings[1].year, 12_000);
        assert_eq!(q.bones.len(), 1);
        assert_eq!(q.bones[0].slot, Slot::RightArm);
        assert_eq!(q.bones[0].source, "泰坦巨猿");
        assert_eq!(q.party, vec!["戴沐白"]);
        assert_eq!(q.pouch[0], 4);
        assert_eq!(q.darts[0], 3);
        assert!(q.evolved);
        assert_eq!(q.god, Some("海神"));
        assert_eq!(
            q.buffs,
            crate::model::BUFF_TEMPER | crate::model::BUFF_NINE | crate::model::BUFF_HAOTIAN
        );
        assert_eq!(q.dart_tier, 2);
        assert_eq!(q.tools.len(), 2);
        assert_eq!(q.tools[0], "二十四桥明月夜");
        assert_eq!(q.area, "star_forest");
        assert_eq!(q.chapter, 4);
        std::fs::remove_file(path).ok();
    }
}
