//! 核心设定与数值：武魂、魂技、魂环、魂骨、唐门、魂师、魂兽、伙伴。
//!
//! 对应原作设定：魂师十级一环、魂环按年份分色、魂骨六块加外附、
//! 双生武魂各蓄各的魂环、唐门绝学与暗器、七怪伙伴。

use crate::rng::Rng;

// ---------------------------------------------------------------- 武魂
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Soul {
    BlueSilver,
    Haotian,
    Rabbit,
    Tower,
    WhiteTiger,
    Phoenix,
    NetherCat,
    Sausage,
    BlueDragon,
    Seraph,
    DeathSpider,
    JadeSnake,
    IronBear,
    FireDragon,
}

#[derive(Clone, Copy)]
pub struct StatMul {
    pub hp: f64,
    pub sp: f64,
    pub atk: f64,
    pub def: f64,
    pub spd: f64,
}

impl Soul {
    pub const ALL: [Soul; 14] = [
        Soul::BlueSilver,
        Soul::Haotian,
        Soul::Rabbit,
        Soul::Tower,
        Soul::WhiteTiger,
        Soul::Phoenix,
        Soul::NetherCat,
        Soul::Sausage,
        Soul::BlueDragon,
        Soul::Seraph,
        Soul::DeathSpider,
        Soul::JadeSnake,
        Soul::IronBear,
        Soul::FireDragon,
    ];

    pub fn key(self) -> &'static str {
        match self {
            Soul::BlueSilver => "blue_silver",
            Soul::Haotian => "haotian",
            Soul::Rabbit => "rabbit",
            Soul::Tower => "tower",
            Soul::WhiteTiger => "white_tiger",
            Soul::Phoenix => "phoenix",
            Soul::NetherCat => "nether_cat",
            Soul::Sausage => "sausage",
            Soul::BlueDragon => "blue_dragon",
            Soul::Seraph => "seraph",
            Soul::DeathSpider => "death_spider",
            Soul::JadeSnake => "jade_snake",
            Soul::IronBear => "iron_bear",
            Soul::FireDragon => "fire_dragon",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Soul::BlueSilver => "蓝银草",
            Soul::Haotian => "昊天锤",
            Soul::Rabbit => "柔骨兔",
            Soul::Tower => "七宝琉璃塔",
            Soul::WhiteTiger => "白虎",
            Soul::Phoenix => "邪火凤凰",
            Soul::NetherCat => "幽冥灵猫",
            Soul::Sausage => "香肠",
            Soul::BlueDragon => "蓝电霸王龙",
            Soul::Seraph => "六翼天使",
            Soul::DeathSpider => "死亡蛛皇",
            Soul::JadeSnake => "碧磷蛇皇",
            Soul::IronBear => "大力金刚熊",
            Soul::FireDragon => "火龙",
        }
    }

    /// 原作把武魂分成这几大类，直接影响对战思路
    pub fn category(self) -> &'static str {
        match self {
            Soul::BlueSilver => "植物系",
            Soul::Haotian => "器武魂",
            Soul::NetherCat | Soul::WhiteTiger | Soul::Rabbit | Soul::Phoenix => "兽武魂",
            Soul::Tower => "辅助系",
            Soul::Sausage => "食物系",
            Soul::BlueDragon | Soul::DeathSpider | Soul::JadeSnake | Soul::IronBear | Soul::FireDragon => "兽武魂",
            Soul::Seraph => "神赐武魂",
        }
    }

    pub fn epithet(self) -> &'static str {
        match self {
            Soul::BlueSilver => "控制 · 续航",
            Soul::Haotian => "力量 · 爆发",
            Soul::Rabbit => "敏捷 · 连击",
            Soul::Tower => "辅助 · 治疗",
            Soul::WhiteTiger => "强攻 · 防御",
            Soul::Phoenix => "爆发 · 吸血",
            Soul::NetherCat => "速度 · 多段",
            Soul::Sausage => "食物 · 恢复",
            Soul::BlueDragon => "雷霆 · 强攻",
            Soul::Seraph => "圣光 · 审判",
            Soul::DeathSpider => "毒 · 控制",
            Soul::JadeSnake => "毒 · 消耗",
            Soul::IronBear => "力量 · 铁壁",
            Soul::FireDragon => "火焰 · 爆发",
        }
    }

    pub fn desc(self) -> &'static str {
        match self {
            Soul::BlueSilver => "大陆上最不起眼的武魂之一，却最擅长缠斗消耗；觉醒到极致，是蓝银皇。",
            Soul::Haotian => "上三宗昊天宗的镇宗武魂，一锤落下，山崩地裂。",
            Soul::Rabbit => "柔到极致便是刚，贴身连击，让对手连招式都递不出来。",
            Soul::Tower => "七宝琉璃宗的根本，天下第一辅助武魂，一人可抵一支军队。",
            Soul::WhiteTiger => "星罗皇家血脉里的兽武魂，攻守兼备，正面硬撼。",
            Soul::Phoenix => "变异武魂，邪火焚身也焚己，越战越烈。",
            Soul::NetherCat => "幽冥灵猫，速度与爪牙的结合，出手只见残影。",
            Soul::Sausage => "食物系武魂，看似荒唐，却是战场上最不能缺的那一口。",
            Soul::BlueDragon => "上三宗蓝电霸王龙家族的血脉武魂，雷随龙走，一击破阵。",
            Soul::Seraph => "武魂殿千家的传承武魂，六翼之下，光即是审判。",
            Soul::DeathSpider => "比比东的武魂，蛛丝、毒牙、蛛皇之威，缠上便难脱身。",
            Soul::JadeSnake => "毒斗罗独孤博的碧磷蛇皇，毒雾一起，草木先死。",
            Soul::IronBear => "大力金刚熊，赵无极的武魂，站着不动也像一座山。",
            Soul::FireDragon => "火龙武魂，柳二龙的看家本事，火起时连自己都不留退路。",
        }
    }

    pub fn mul(self) -> StatMul {
        match self {
            Soul::BlueSilver => StatMul { hp: 1.15, sp: 1.25, atk: 0.92, def: 0.98, spd: 1.00 },
            Soul::Haotian => StatMul { hp: 1.05, sp: 0.95, atk: 1.36, def: 1.06, spd: 0.86 },
            Soul::Rabbit => StatMul { hp: 0.92, sp: 1.00, atk: 1.14, def: 0.86, spd: 1.34 },
            Soul::Tower => StatMul { hp: 1.00, sp: 1.42, atk: 0.78, def: 1.00, spd: 1.02 },
            Soul::WhiteTiger => StatMul { hp: 1.18, sp: 0.98, atk: 1.24, def: 1.12, spd: 0.96 },
            Soul::Phoenix => StatMul { hp: 1.02, sp: 1.05, atk: 1.30, def: 0.95, spd: 1.06 },
            Soul::NetherCat => StatMul { hp: 0.94, sp: 1.02, atk: 1.16, def: 0.88, spd: 1.38 },
            Soul::Sausage => StatMul { hp: 1.10, sp: 1.30, atk: 0.82, def: 1.00, spd: 1.00 },
            Soul::BlueDragon => StatMul { hp: 1.12, sp: 1.00, atk: 1.34, def: 1.05, spd: 1.02 },
            Soul::Seraph => StatMul { hp: 1.08, sp: 1.15, atk: 1.22, def: 1.10, spd: 1.05 },
            Soul::DeathSpider => StatMul { hp: 1.10, sp: 1.12, atk: 1.18, def: 0.95, spd: 1.08 },
            Soul::JadeSnake => StatMul { hp: 1.05, sp: 1.14, atk: 1.20, def: 1.00, spd: 1.10 },
            Soul::IronBear => StatMul { hp: 1.32, sp: 0.90, atk: 1.20, def: 1.30, spd: 0.80 },
            Soul::FireDragon => StatMul { hp: 1.10, sp: 1.02, atk: 1.30, def: 1.02, spd: 0.98 },
        }
    }

    pub fn skills(self) -> &'static [Skill; 9] {
        match self {
            Soul::BlueSilver => &BLUE_SILVER,
            Soul::Haotian => &HAOTIAN,
            Soul::Rabbit => &RABBIT,
            Soul::Tower => &TOWER,
            Soul::WhiteTiger => &WHITE_TIGER,
            Soul::Phoenix => &PHOENIX,
            Soul::NetherCat => &NETHER_CAT,
            Soul::Sausage => &SAUSAGE,
            Soul::BlueDragon => &BLUE_DRAGON,
            Soul::Seraph => &SERAPH,
            Soul::DeathSpider => &DEATH_SPIDER,
            Soul::JadeSnake => &JADE_SNAKE,
            Soul::IronBear => &IRON_BEAR,
            Soul::FireDragon => &FIRE_DRAGON,
        }
    }

    pub fn from_key(k: &str) -> Option<Soul> {
        Soul::ALL.into_iter().find(|s| s.key() == k)
    }
}

/// 魂技效果。
#[derive(Clone, Copy)]
pub enum Effect {
    Damage { power: f64, pierce: bool },
    Multi { power: f64, hits: u8 },
    Drain { power: f64, steal: f64 },
    Heal { ratio: f64 },
    Buff { atk: f64, def: f64, turns: u8 },
    Stun { power: f64, turns: u8 },
}

impl Effect {
    pub fn tag(self) -> &'static str {
        match self {
            Effect::Damage { .. } => "伤害",
            Effect::Multi { .. } => "连击",
            Effect::Drain { .. } => "吸取",
            Effect::Heal { .. } => "治疗",
            Effect::Buff { .. } => "增益",
            Effect::Stun { .. } => "控制",
        }
    }
}

pub struct Skill {
    pub name: &'static str,
    pub cost: u32,
    pub desc: &'static str,
    pub effect: Effect,
}

macro_rules! skill {
    ($name:expr, $cost:expr, $desc:expr, $effect:expr) => {
        Skill { name: $name, cost: $cost, desc: $desc, effect: $effect }
    };
}

pub const BLUE_SILVER: [Skill; 9] = [
    skill!("蓝银缠绕", 6, "草叶如蛇缠上对手，令其身形一滞", Effect::Stun { power: 0.9, turns: 1 }),
    skill!("寄生", 8, "草籽钻入血脉，吞噬对方的生机", Effect::Drain { power: 0.8, steal: 0.5 }),
    skill!("蓝银囚笼", 14, "四壁合拢，将对手锁死在方寸之间", Effect::Stun { power: 1.1, turns: 2 }),
    skill!("千丝万缕", 16, "千条草丝同时穿刺", Effect::Multi { power: 0.45, hits: 4 }),
    skill!("蓝银霸王枪", 20, "草化长枪，一点寒芒直贯心口", Effect::Damage { power: 1.9, pierce: false }),
    skill!("生命之种", 18, "以魂力催生草木，反哺受损的躯体", Effect::Heal { ratio: 0.28 }),
    skill!("蓝银真身", 24, "武魂本体现形，攻守兼备", Effect::Buff { atk: 1.5, def: 1.4, turns: 3 }),
    skill!("蓝银领域", 28, "方圆十丈，所有生机都听命于你", Effect::Drain { power: 1.3, steal: 0.35 }),
    skill!("蓝银圣魂", 34, "以皇者之名唤醒万千草木", Effect::Heal { ratio: 0.55 }),
];

pub const HAOTIAN: [Skill; 9] = [
    skill!("锤震", 6, "一锤砸下，震得对手气血翻涌", Effect::Damage { power: 1.2, pierce: false }),
    skill!("乱披风锤法", 12, "锤影如乱披风，一锤快过一锤", Effect::Multi { power: 0.5, hits: 4 }),
    skill!("昊天护体", 12, "锤身护住周身，只守不攻也是杀招", Effect::Buff { atk: 1.1, def: 1.9, turns: 3 }),
    skill!("大地崩裂", 18, "锤落之处，地皮整片掀起", Effect::Damage { power: 1.8, pierce: false }),
    skill!("昊天真身", 26, "武魂附体，锤即是人", Effect::Buff { atk: 1.9, def: 1.5, turns: 3 }),
    skill!("震天撼地", 28, "无视护甲的一击，专破铁甲", Effect::Damage { power: 2.3, pierce: true }),
    skill!("锤定乾坤", 22, "锤势一收，天地为之一顿", Effect::Stun { power: 1.5, turns: 2 }),
    skill!("昊天九式", 32, "九式一气呵成，一锤重过一锤", Effect::Multi { power: 0.75, hits: 6 }),
    skill!("昊天·锤落", 40, "封号斗罗的一锤，只落一次", Effect::Damage { power: 3.4, pierce: true }),
];

pub const RABBIT: [Skill; 9] = [
    skill!("魅惑", 5, "眼波流转，对手的招式慢了半拍", Effect::Stun { power: 0.7, turns: 1 }),
    skill!("柔技", 8, "贴身进招，快得只剩残影", Effect::Multi { power: 0.55, hits: 2 }),
    skill!("兔跃", 10, "借力腾挪，身法骤然一变", Effect::Buff { atk: 1.2, def: 1.2, turns: 2 }),
    skill!("腰弓", 14, "腰身如弓，一记蹬踏踹出十丈", Effect::Damage { power: 1.6, pierce: false }),
    skill!("柔骨锁", 18, "四肢缠上，越挣扎锁得越紧", Effect::Stun { power: 1.2, turns: 2 }),
    skill!("爆杀八段摔", 26, "八段连摔，落地时人已没了声息", Effect::Multi { power: 0.42, hits: 8 }),
    skill!("柔骨真身", 24, "武魂本体现形，筋骨柔韧如藤", Effect::Buff { atk: 1.7, def: 1.5, turns: 3 }),
    skill!("魅影步", 20, "踏影而行，来去都不留痕迹", Effect::Buff { atk: 1.3, def: 1.3, turns: 4 }),
    skill!("相思断肠红", 36, "一记穿心，血红如花，伤敌亦伤己", Effect::Drain { power: 2.0, steal: 0.6 }),
];

pub const TOWER: [Skill; 9] = [
    skill!("力之增幅", 8, "塔光落下，力量随之暴涨", Effect::Buff { atk: 1.4, def: 1.0, turns: 3 }),
    skill!("速之增幅", 8, "身法轻盈，出手快了一线", Effect::Buff { atk: 1.15, def: 1.15, turns: 3 }),
    skill!("魂之增幅", 10, "塔光补益魂力，伤势缓慢愈合", Effect::Heal { ratio: 0.3 }),
    skill!("御之增幅", 12, "一层光壁覆体，硬接重击", Effect::Buff { atk: 1.0, def: 1.9, turns: 3 }),
    skill!("四宝闪耀", 18, "四道宝光同时落下", Effect::Heal { ratio: 0.42 }),
    skill!("五宝增幅", 22, "五宝齐鸣，魂力如潮水涌入四肢", Effect::Buff { atk: 1.5, def: 1.5, turns: 3 }),
    skill!("六宝增幅", 26, "六宝同辉，魂兽也要退避三分", Effect::Buff { atk: 1.8, def: 1.7, turns: 3 }),
    skill!("七宝真身", 30, "七层宝塔全开，光柱直冲云霄", Effect::Heal { ratio: 0.65 }),
    skill!("琉璃圣光", 34, "圣光灼穿血肉，也补回自己的伤", Effect::Drain { power: 1.6, steal: 0.5 }),
];

pub const WHITE_TIGER: [Skill; 9] = [
    skill!("白虎护身障", 10, "虎毛倒竖，一层护障贴住全身", Effect::Buff { atk: 1.1, def: 1.8, turns: 3 }),
    skill!("白虎烈光波", 14, "张口吐出一道光波，正面砸过去", Effect::Damage { power: 1.7, pierce: false }),
    skill!("白虎金刚变", 20, "筋肉暴涨，攻守同时上一个台阶", Effect::Buff { atk: 1.6, def: 1.4, turns: 3 }),
    skill!("白虎流星雨", 22, "爪影如流星坠地，一片接一片", Effect::Multi { power: 0.5, hits: 5 }),
    skill!("白虎破灭杀", 26, "一爪撕裂护甲，专破硬壳", Effect::Damage { power: 2.2, pierce: true }),
    skill!("白虎天罡吼", 24, "一声虎啸，震得对手神魂失守", Effect::Stun { power: 1.4, turns: 2 }),
    skill!("白虎魔神变", 30, "魔化之后，痛觉与恐惧一起消失", Effect::Buff { atk: 1.9, def: 1.7, turns: 3 }),
    skill!("白虎真身", 32, "武魂本体现形，六道爪影同时落下", Effect::Multi { power: 0.7, hits: 6 }),
    skill!("虎啸山河", 40, "一爪之下，山河变色", Effect::Damage { power: 3.2, pierce: true }),
];

pub const PHOENIX: [Skill; 9] = [
    skill!("凤凰火线", 8, "一道赤线贯穿，火焰顺着伤口烧进去", Effect::Damage { power: 1.4, pierce: false }),
    skill!("浴火凤凰", 12, "火焰包住自己，伤在烧里慢慢合拢", Effect::Heal { ratio: 0.28 }),
    skill!("凤翼天翔", 16, "双翼展开，整个人拔高一层", Effect::Buff { atk: 1.5, def: 1.2, turns: 3 }),
    skill!("凤凰流星雨", 22, "火羽如雨，避得开一片避不开一片", Effect::Multi { power: 0.5, hits: 5 }),
    skill!("邪火焚身", 24, "邪火焚敌也焚己，换来的是一身血勇", Effect::Drain { power: 1.3, steal: 0.4 }),
    skill!("凤鸣九天", 22, "一声凤鸣，震得对手元神发颤", Effect::Stun { power: 1.3, turns: 2 }),
    skill!("凤凰真身", 28, "武魂本体现形，火焰凝成羽甲", Effect::Buff { atk: 1.9, def: 1.6, turns: 3 }),
    skill!("九首火凤凰", 34, "九首同鸣，九道火线同时落下", Effect::Multi { power: 0.65, hits: 9 }),
    skill!("凤凰涅槃", 38, "焚尽旧躯，从灰里长回一副新的", Effect::Heal { ratio: 0.6 }),
];

pub const NETHER_CAT: [Skill; 9] = [
    skill!("幽冥突刺", 6, "从影子里刺出一爪", Effect::Damage { power: 1.2, pierce: false }),
    skill!("猫爪", 10, "三爪连抓，快得看不清", Effect::Multi { power: 0.5, hits: 3 }),
    skill!("幽冥影分身", 14, "影子里再走出一个自己", Effect::Buff { atk: 1.3, def: 1.2, turns: 3 }),
    skill!("幽冥百爪", 20, "百爪齐下，血线织成一张网", Effect::Multi { power: 0.42, hits: 6 }),
    skill!("幽冥斩", 22, "一爪落下，连影子一起斩断", Effect::Damage { power: 2.0, pierce: false }),
    skill!("冥影", 20, "对手的影子里伸出锁链", Effect::Stun { power: 1.2, turns: 2 }),
    skill!("幽冥真身", 26, "武魂本体现形，四肢化作利爪", Effect::Buff { atk: 1.8, def: 1.4, turns: 3 }),
    skill!("千爪裂空", 32, "千爪同时划过，空气都在响", Effect::Multi { power: 0.4, hits: 12 }),
    skill!("幽冥绝杀", 36, "一爪穿心，血液逆流回自己身上", Effect::Drain { power: 2.2, steal: 0.4 }),
];

pub const SAUSAGE: [Skill; 9] = [
    skill!("恢复大香肠", 8, "咬一口，伤口就开始收口", Effect::Heal { ratio: 0.32 }),
    skill!("解毒小腊肠", 6, "毒性退得快，人也清醒得快", Effect::Heal { ratio: 0.2 }),
    skill!("亢奋粉红肠", 12, "热血上头，力量和痛感一起翻倍", Effect::Buff { atk: 1.4, def: 1.1, turns: 3 }),
    skill!("超级恢复大香肠", 16, "一整根下去，半条命也补得回来", Effect::Heal { ratio: 0.45 }),
    skill!("超越极限墨绿肠", 24, "把魂力硬生生顶到极限之外", Effect::Buff { atk: 1.7, def: 1.5, turns: 3 }),
    skill!("钻石香肠", 20, "硬得像钻石，连魂兽的牙都崩", Effect::Buff { atk: 1.3, def: 2.0, turns: 3 }),
    skill!("水晶香肠", 26, "魂力如水，一层层灌进四肢", Effect::Heal { ratio: 0.55 }),
    skill!("神圣香肠", 30, "圣光裹住血肉，伤口直接长回去", Effect::Heal { ratio: 0.62 }),
    skill!("创世香肠", 36, "传说里能救活半死之人的那一根", Effect::Heal { ratio: 0.75 }),
];

pub const BLUE_DRAGON: [Skill; 9] = [
    skill!("龙爪", 6, "爪锋破空，带起一道雷痕", Effect::Damage { power: 1.3, pierce: false }),
    skill!("蓝电龙息", 12, "一口雷息喷出，表皮先焦", Effect::Damage { power: 1.9, pierce: true }),
    skill!("龙威", 10, "龙威压下去，对手的招式慢了半拍", Effect::Stun { power: 1.0, turns: 1 }),
    skill!("雷霆龙爪", 16, "雷与爪合在一处，连护甲一起撕", Effect::Damage { power: 2.2, pierce: true }),
    skill!("蓝电狂雷", 20, "周身雷光同时炸开", Effect::Multi { power: 0.55, hits: 5 }),
    skill!("真龙护体", 18, "龙鳞浮出体表，雷光绕着不散", Effect::Buff { atk: 1.3, def: 1.8, turns: 3 }),
    skill!("霸王龙真身", 30, "武魂本体现形，雷从脊背一直劈到地上", Effect::Buff { atk: 1.9, def: 1.5, turns: 3 }),
    skill!("万雷天降", 34, "天上一片雷海压下来", Effect::Multi { power: 0.7, hits: 8 }),
    skill!("龙皇咆哮", 40, "一声龙啸，连雷都跟着一起落", Effect::Damage { power: 3.3, pierce: true }),
];

pub const SERAPH: [Skill; 9] = [
    skill!("天使之翼", 8, "羽翼展开，光先落在自己身上", Effect::Buff { atk: 1.25, def: 1.3, turns: 2 }),
    skill!("圣光羽斩", 12, "一根羽毛落下，切开一道口子", Effect::Damage { power: 1.7, pierce: false }),
    skill!("净化之光", 12, "圣光洗过伤口，也洗过自己的血", Effect::Heal { ratio: 0.3 }),
    skill!("六翼展开", 18, "六翼全开，光是靠得越近越烫", Effect::Buff { atk: 1.5, def: 1.4, turns: 3 }),
    skill!("天使圣剑", 22, "光凝成剑，一剑之下不留活口", Effect::Damage { power: 2.4, pierce: true }),
    skill!("神恩庇护", 20, "神恩落下来，伤在光里合拢", Effect::Heal { ratio: 0.45 }),
    skill!("天使真身", 30, "神装覆体，人形褪去只剩光", Effect::Buff { atk: 1.9, def: 1.8, turns: 3 }),
    skill!("审判之光", 34, "一束光从天顶直贯下来", Effect::Damage { power: 3.1, pierce: true }),
    skill!("神之领域", 38, "方圆之内，光即是规矩", Effect::Drain { power: 1.7, steal: 0.55 }),
];

pub const DEATH_SPIDER: [Skill; 9] = [
    skill!("蛛丝缠绕", 7, "一根丝先粘住手腕", Effect::Stun { power: 0.9, turns: 1 }),
    skill!("死亡毒雾", 12, "毒雾贴着地面爬过去", Effect::Drain { power: 0.9, steal: 0.4 }),
    skill!("蛛皇之牙", 14, "毒牙咬进去就不再松开", Effect::Damage { power: 1.9, pierce: true }),
    skill!("千蛛万毒", 20, "万缕毒丝同时收紧", Effect::Multi { power: 0.45, hits: 6 }),
    skill!("蛛网囚笼", 22, "一张网罩下来，越动越紧", Effect::Stun { power: 1.3, turns: 2 }),
    skill!("毒皇真身", 28, "蛛皇本体现形，八足撑满整片场地", Effect::Buff { atk: 1.8, def: 1.5, turns: 3 }),
    skill!("万蛛噬心", 32, "毒丝钻进血脉，一路吃到心口", Effect::Drain { power: 1.8, steal: 0.6 }),
    skill!("死亡领域", 34, "领域之内，所有伤口都不收口", Effect::Drain { power: 1.5, steal: 0.45 }),
    skill!("蛛皇降临", 40, "蛛皇压下来的时候，天是灰的", Effect::Damage { power: 3.4, pierce: true }),
];

pub const JADE_SNAKE: [Skill; 9] = [
    skill!("蛇瞳凝视", 6, "被这双眼睛看住，手脚先僵", Effect::Stun { power: 0.8, turns: 1 }),
    skill!("碧磷毒雾", 10, "碧色的雾一散开，草木先枯", Effect::Drain { power: 0.85, steal: 0.35 }),
    skill!("蛇影缠身", 14, "蛇身绕上三圈，骨头都在响", Effect::Damage { power: 1.8, pierce: false }),
    skill!("万蛇出洞", 22, "成千条小蛇从雾里钻出来", Effect::Multi { power: 0.42, hits: 7 }),
    skill!("毒皇之怒", 24, "毒皇动怒，雾里带火", Effect::Damage { power: 2.3, pierce: true }),
    skill!("碧磷真身", 28, "蛇皇本体现形，鳞片泛着磷光", Effect::Buff { atk: 1.7, def: 1.6, turns: 3 }),
    skill!("蛇化龙", 30, "百年修行一夕化龙", Effect::Damage { power: 2.8, pierce: true }),
    skill!("毒海滔天", 34, "毒雾涨成一片海", Effect::Drain { power: 1.6, steal: 0.5 }),
    skill!("碧磷蛇皇", 40, "蛇皇降临，连封号斗罗也要退", Effect::Damage { power: 3.2, pierce: true }),
];

pub const IRON_BEAR: [Skill; 9] = [
    skill!("熊掌", 6, "一巴掌下去，地面陷了半掌", Effect::Damage { power: 1.4, pierce: false }),
    skill!("金刚护体", 10, "皮毛硬成一层铁", Effect::Buff { atk: 1.05, def: 2.0, turns: 3 }),
    skill!("咆哮", 12, "一声吼，对手的耳朵先嗡", Effect::Stun { power: 1.1, turns: 1 }),
    skill!("大地践踏", 18, "一脚踏下去，地皮整片翻开", Effect::Damage { power: 2.0, pierce: false }),
    skill!("铁臂横扫", 22, "横扫一记，连人带甲一起推出去", Effect::Multi { power: 0.6, hits: 4 }),
    skill!("金刚真身", 28, "武魂本体现形，站起来像一座小山", Effect::Buff { atk: 1.8, def: 1.9, turns: 3 }),
    skill!("山崩", 32, "一拳把山打出裂缝", Effect::Damage { power: 2.9, pierce: true }),
    skill!("铁熊冲撞", 30, "整个人撞上去，中途不停", Effect::Damage { power: 2.6, pierce: false }),
    skill!("不动如山", 40, "站着不动，硬接一切", Effect::Buff { atk: 1.4, def: 2.4, turns: 4 }),
];

pub const FIRE_DRAGON: [Skill; 9] = [
    skill!("龙息", 8, "一口火先烧过来", Effect::Damage { power: 1.5, pierce: false }),
    skill!("火龙爪", 12, "爪上带着火，抓开就是一道焦痕", Effect::Damage { power: 1.8, pierce: true }),
    skill!("烈焰护体", 12, "火贴着皮肤烧，伤在烧里合拢", Effect::Heal { ratio: 0.26 }),
    skill!("火海", 18, "整片地都烧起来", Effect::Multi { power: 0.5, hits: 5 }),
    skill!("龙焰焚天", 24, "火柱冲上去，把天也点着", Effect::Damage { power: 2.5, pierce: true }),
    skill!("火龙真身", 28, "武魂本体现形，双翼带着火星", Effect::Buff { atk: 1.9, def: 1.4, turns: 3 }),
    skill!("焚尽八荒", 32, "方圆之内不留一寸草木", Effect::Multi { power: 0.7, hits: 7 }),
    skill!("熔岩之怒", 34, "地底的岩浆被召上来", Effect::Drain { power: 1.7, steal: 0.45 }),
    skill!("赤龙降世", 40, "赤龙落地，一切都在烧", Effect::Damage { power: 3.3, pierce: true }),
];

// ---------------------------------------------------------------- 魂环
#[derive(Clone, Copy)]
pub struct SoulRing {
    pub year: u32,
}

impl SoulRing {
    pub fn quality(self) -> &'static str {
        match self.year {
            0..=99 => "十年",
            100..=999 => "百年",
            1_000..=9_999 => "千年",
            10_000..=99_999 => "万年",
            _ => "十万年",
        }
    }

    pub fn color_name(self) -> &'static str {
        match self.year {
            0..=99 => "白",
            100..=999 => "黄",
            1_000..=9_999 => "紫",
            10_000..=99_999 => "黑",
            _ => "红",
        }
    }

    pub fn ansi(self) -> &'static str {
        match self.year {
            0..=99 => "\x1b[97m",
            100..=999 => "\x1b[93m",
            1_000..=9_999 => "\x1b[95m",
            10_000..=99_999 => "\x1b[90m",
            _ => "\x1b[91m",
        }
    }

    pub fn bonus(self) -> (i32, i32, i32) {
        let base = ((self.year as f64 / 100.0).powf(0.7)).round() as i32;
        (base, (base as f64 * 0.5).round() as i32, (base as f64 * 2.5).round() as i32)
    }

    pub fn sp_bonus(self) -> i32 {
        (self.year as i64 / 250) as i32
    }

    pub fn pressure(self, level: u32) -> f64 {
        self.year as f64 / (level as f64 * level as f64 * 20.0 + 1.0)
    }
}

// ---------------------------------------------------------------- 魂骨
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Slot {
    Skull,
    Torso,
    LeftArm,
    RightArm,
    LeftLeg,
    RightLeg,
    External,
}

impl Slot {
    pub const ALL: [Slot; 7] = [
        Slot::Skull,
        Slot::Torso,
        Slot::LeftArm,
        Slot::RightArm,
        Slot::LeftLeg,
        Slot::RightLeg,
        Slot::External,
    ];

    pub fn key(self) -> &'static str {
        match self {
            Slot::Skull => "skull",
            Slot::Torso => "torso",
            Slot::LeftArm => "left_arm",
            Slot::RightArm => "right_arm",
            Slot::LeftLeg => "left_leg",
            Slot::RightLeg => "right_leg",
            Slot::External => "external",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Slot::Skull => "头骨",
            Slot::Torso => "躯干骨",
            Slot::LeftArm => "左臂骨",
            Slot::RightArm => "右臂骨",
            Slot::LeftLeg => "左腿骨",
            Slot::RightLeg => "右腿骨",
            Slot::External => "外附魂骨",
        }
    }

    pub fn short(self) -> &'static str {
        match self {
            Slot::Skull => "头",
            Slot::Torso => "躯干",
            Slot::LeftArm => "左臂",
            Slot::RightArm => "右臂",
            Slot::LeftLeg => "左腿",
            Slot::RightLeg => "右腿",
            Slot::External => "外附",
        }
    }

    pub fn from_key(k: &str) -> Option<Slot> {
        Slot::ALL.into_iter().find(|s| s.key() == k)
    }

    pub fn bone_skill(self) -> Skill {
        match self {
            Slot::Skull => skill!("精神冲击", 0, "颅骨里的精神力化作一击", Effect::Stun { power: 1.3, turns: 2 }),
            Slot::Torso => skill!("金身护体", 0, "躯干骨撑起一层骨甲", Effect::Buff { atk: 1.05, def: 2.0, turns: 3 }),
            Slot::LeftArm => skill!("左臂骨击", 0, "骨臂暴涨，砸穿防线", Effect::Damage { power: 1.8, pierce: false }),
            Slot::RightArm => skill!("右臂骨击", 0, "右臂骨全力一轰", Effect::Damage { power: 2.1, pierce: true }),
            Slot::LeftLeg => skill!("疾风步", 0, "腿骨发力，身形快出一截", Effect::Buff { atk: 1.25, def: 1.2, turns: 3 }),
            Slot::RightLeg => skill!("踏浪", 0, "一脚踏地，反震之力直冲对手", Effect::Damage { power: 1.6, pierce: false }),
            Slot::External => skill!("八蛛矛", 0, "外附骨刺一齐刺出，顺带吸回血气", Effect::Drain { power: 1.5, steal: 0.35 }),
        }
    }

    pub fn cost(self) -> u32 {
        match self {
            Slot::Skull => 14,
            Slot::Torso => 12,
            Slot::LeftArm | Slot::RightArm => 16,
            Slot::LeftLeg | Slot::RightLeg => 12,
            Slot::External => 20,
        }
    }
}

#[derive(Clone, Copy)]
pub struct Bone {
    pub slot: Slot,
    pub source: &'static str,
    pub year: u32,
}

impl Bone {
    pub fn quality(self) -> &'static str {
        SoulRing { year: self.year }.quality()
    }

    pub fn color_name(self) -> &'static str {
        SoulRing { year: self.year }.color_name()
    }

    pub fn ansi(self) -> &'static str {
        SoulRing { year: self.year }.ansi()
    }

    pub fn name(self) -> String {
        format!("{}·{}", self.source, self.slot.name())
    }

    /// (攻击, 防御, 生命, 速度)
    pub fn stats(self) -> (i32, i32, i32, i32) {
        let base = ((self.year as f64 / 100.0).powf(0.7)) as i32;
        match self.slot {
            Slot::Skull => (0, 0, base * 2 / 5, 0),
            Slot::Torso => (0, base / 2, base * 4, 0),
            Slot::LeftArm | Slot::RightArm => (base * 6 / 5, 0, 0, 0),
            Slot::LeftLeg | Slot::RightLeg => (base * 2 / 5, 0, 0, base / 2),
            Slot::External => (base * 3 / 2, 0, base, 0),
        }
    }

    pub fn crit(self) -> f64 {
        match self.slot {
            Slot::Skull => 0.04,
            _ => 0.0,
        }
    }
}

// ---------------------------------------------------------------- 唐门暗器
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Dart {
    Yama,
    Peacock,
    Buddha,
    RainNeedle,
    SandShot,
    DragonWhisker,
    Bodhi,
    Guanyin,
}

pub const DART_COUNT: usize = 8;

impl Dart {
    pub fn all() -> [Dart; DART_COUNT] {
        [
            Dart::Yama,
            Dart::Peacock,
            Dart::Buddha,
            Dart::RainNeedle,
            Dart::SandShot,
            Dart::DragonWhisker,
            Dart::Bodhi,
            Dart::Guanyin,
        ]
    }

    pub fn idx(self) -> usize {
        match self {
            Dart::Yama => 0,
            Dart::Peacock => 1,
            Dart::Buddha => 2,
            Dart::RainNeedle => 3,
            Dart::SandShot => 4,
            Dart::DragonWhisker => 5,
            Dart::Bodhi => 6,
            Dart::Guanyin => 7,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Dart::Yama => "阎王帖",
            Dart::Peacock => "孔雀翎",
            Dart::Buddha => "佛怒唐莲",
            Dart::RainNeedle => "暴雨梨花针",
            Dart::SandShot => "含沙射影",
            Dart::DragonWhisker => "龙须针",
            Dart::Bodhi => "菩提血",
            Dart::Guanyin => "观音泪",
        }
    }

    pub fn desc(self) -> &'static str {
        match self {
            Dart::Yama => "唐门暗器里最阴的一手，中者如阎王索命",
            Dart::Peacock => "机括一开，翎羽如雨，无孔不入",
            Dart::Buddha => "唐莲一现，佛亦有怒，方圆尽毁",
            Dart::RainNeedle => "一根机簧打出三十六针，落点连成一片",
            Dart::SandShot => "藏在袖口的细沙与针，抬手即出，无从躲",
            Dart::DragonWhisker => "细如游丝，扎进关节便顺着筋骨走",
            Dart::Bodhi => "血滴成珠，出则见血，收则不回",
            Dart::Guanyin => "唐门暗器之巅，一泪落下，天地同悲",
        }
    }

    pub fn effect(self) -> Effect {
        match self {
            Dart::Yama => Effect::Damage { power: 3.0, pierce: true },
            Dart::Peacock => Effect::Multi { power: 0.9, hits: 8 },
            Dart::Buddha => Effect::Damage { power: 5.0, pierce: true },
            Dart::RainNeedle => Effect::Multi { power: 0.55, hits: 12 },
            Dart::SandShot => Effect::Damage { power: 2.2, pierce: true },
            Dart::DragonWhisker => Effect::Multi { power: 0.75, hits: 5 },
            Dart::Bodhi => Effect::Damage { power: 2.8, pierce: true },
            Dart::Guanyin => Effect::Damage { power: 4.4, pierce: true },
        }
    }

    pub fn price(self) -> u32 {
        match self {
            Dart::Yama => 120,
            Dart::Peacock => 100,
            Dart::Buddha => 260,
            Dart::RainNeedle => 180,
            Dart::SandShot => 150,
            Dart::DragonWhisker => 130,
            Dart::Bodhi => 220,
            Dart::Guanyin => 320,
        }
    }
}

// ---------------------------------------------------------------- 道具
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Item {
    SoulPill,
    FocusPowder,
    PowerElixir,
}

pub const ITEM_COUNT: usize = 3;

impl Item {
    pub fn all() -> [Item; ITEM_COUNT] {
        [Item::SoulPill, Item::FocusPowder, Item::PowerElixir]
    }
    pub fn idx(self) -> usize {
        match self {
            Item::SoulPill => 0,
            Item::FocusPowder => 1,
            Item::PowerElixir => 2,
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Item::SoulPill => "回魂丹",
            Item::FocusPowder => "凝神散",
            Item::PowerElixir => "魂力丹",
        }
    }
    pub fn price(self) -> u32 {
        match self {
            Item::SoulPill => 30,
            Item::FocusPowder => 25,
            Item::PowerElixir => 60,
        }
    }
    pub fn desc(self) -> &'static str {
        match self {
            Item::SoulPill => "恢复四成生命",
            Item::FocusPowder => "恢复四成魂力",
            Item::PowerElixir => "直接增长魂力修为",
        }
    }
}

// ---------------------------------------------------------------- 伙伴（七怪）
#[derive(Clone, Copy)]
#[allow(dead_code)] // Def / Hp 留给后续伙伴扩展
pub enum Passive {
    Atk(f64),
    Def(f64),
    Spd(f64),
    Hp(f64),
    Sp(f64),
    Crit(f64),
    All(f64),
}

pub struct Companion {
    pub name: &'static str,
    pub soul: &'static str,
    pub title: &'static str,
    pub passive: Passive,
    pub assist: Skill,
}

pub const ROSTER: [Companion; 8] = [
    Companion {
        name: "戴沐白",
        soul: "白虎",
        title: "史莱克七怪之首",
        passive: Passive::Atk(0.12),
        assist: Skill { name: "白虎金刚变", cost: 0, desc: "替你硬撼一击", effect: Effect::Buff { atk: 1.5, def: 1.2, turns: 3 } },
    },
    Companion {
        name: "奥斯卡",
        soul: "香肠",
        title: "食物系魂师",
        passive: Passive::Sp(0.12),
        assist: Skill { name: "恢复大香肠", cost: 0, desc: "递来一根香肠", effect: Effect::Heal { ratio: 0.38 } },
    },
    Companion {
        name: "马红俊",
        soul: "邪火凤凰",
        title: "邪火凤凰",
        passive: Passive::Atk(0.10),
        assist: Skill { name: "凤凰火线", cost: 0, desc: "一道火线替你开路", effect: Effect::Damage { power: 2.2, pierce: false } },
    },
    Companion {
        name: "小舞",
        soul: "柔骨兔",
        title: "十万年魂兽化形",
        passive: Passive::Spd(0.12),
        assist: Skill { name: "柔骨锁", cost: 0, desc: "缠住对手，给你一击的机会", effect: Effect::Stun { power: 1.4, turns: 2 } },
    },
    Companion {
        name: "宁荣荣",
        soul: "七宝琉璃塔",
        title: "七宝琉璃宗少宗主",
        passive: Passive::All(0.08),
        assist: Skill { name: "七宝增幅", cost: 0, desc: "宝塔全开，七道宝光同时落下", effect: Effect::Buff { atk: 1.6, def: 1.6, turns: 3 } },
    },
    Companion {
        name: "朱竹清",
        soul: "幽冥灵猫",
        title: "幽冥灵猫",
        passive: Passive::Crit(0.05),
        assist: Skill { name: "幽冥百爪", cost: 0, desc: "百爪齐下，撕开一道口子", effect: Effect::Multi { power: 0.6, hits: 4 } },
    },
    Companion {
        name: "玉小刚",
        soul: "罗三炮",
        title: "史莱克学院 · 大师",
        passive: Passive::All(0.05),
        assist: Skill { name: "战术指点", cost: 0, desc: "一句话点破对手的破绽", effect: Effect::Buff { atk: 1.3, def: 1.25, turns: 3 } },
    },
    Companion {
        name: "独孤博",
        soul: "碧磷蛇皇",
        title: "封号「毒」· 毒斗罗",
        passive: Passive::Crit(0.06),
        assist: Skill { name: "碧磷蛇毒", cost: 0, desc: "毒雾裹住对手，护甲先烂", effect: Effect::Damage { power: 2.1, pierce: true } },
    }
];

pub fn companion_by_name(name: &str) -> Option<&'static Companion> {
    ROSTER.iter().find(|c| c.name == name)
}

// ---------------------------------------------------------------- 魂兽
#[derive(Clone)]
pub struct Monster {
    pub name: &'static str,
    pub level: u32,
    pub hp: i32,
    pub max_hp: i32,
    pub atk: i32,
    pub def: i32,
    pub spd: i32,
    pub year: u32,
    pub exp: u32,
    pub coins: u32,
    pub bone: bool,
}

// ---------------------------------------------------------------- 魂师
/// 冰火两仪眼淬体：生命与魂力上限
pub const BUFF_TEMPER: u8 = 1;
/// 九宝琉璃塔觉醒：全属性辅助
pub const BUFF_NINE: u8 = 2;
/// 昊天宗归宗：宗门认可，昊天锤威能提升
pub const BUFF_HAOTIAN: u8 = 4;

/// 魂导器：唐三手工做的器物，戴在身上给加成，一局最多两件
#[derive(Clone, Copy)]
pub struct SoulTool {
    pub name: &'static str,
    pub kind: &'static str,
    pub desc: &'static str,
    pub atk: i32,
    pub def: i32,
    pub hp: i32,
    pub sp: i32,
    pub spd: i32,
    pub price: u32,
}

pub const TOOL_SLOTS: usize = 2;

pub const TOOLS: [SoulTool; 6] = [
    SoulTool {
        name: "二十四桥明月夜",
        kind: "空间魂导器",
        desc: "腰囊里自成一片空间，药材与暗器往里一塞就不占地方",
        atk: 0,
        def: 2,
        hp: 40,
        sp: 18,
        spd: 0,
        price: 480,
    },
    SoulTool {
        name: "鸾凤鸣",
        kind: "空间魂导器",
        desc: "另一只腰囊，两只凑成一对，取放极快",
        atk: 3,
        def: 0,
        hp: 20,
        sp: 30,
        spd: 2,
        price: 760,
    },
    SoulTool {
        name: "千机匣",
        kind: "暗器魂导器",
        desc: "机簧连着袖口，暗器出手省一半力气",
        atk: 12,
        def: 0,
        hp: 0,
        sp: 0,
        spd: 4,
        price: 1_200,
    },
    SoulTool {
        name: "机甲·龙纹",
        kind: "魂导机甲",
        desc: "后世魂导科技的产物：外骨骼贴着脊椎长，装上就能硬碰封号斗罗",
        atk: 40,
        def: 34,
        hp: 220,
        sp: 0,
        spd: 12,
        price: 3_000,
    },
    SoulTool {
        name: "机甲·银月",
        kind: "魂导机甲",
        desc: "轻量机甲，靠魂力驱动，速度为先",
        atk: 18,
        def: 12,
        hp: 90,
        sp: 30,
        spd: 34,
        price: 2_400,
    },
    SoulTool {
        name: "玄玉护腕",
        kind: "辅助魂导器",
        desc: "玄玉手配的护腕，硬接时不伤筋骨",
        atk: 0,
        def: 14,
        hp: 30,
        sp: 0,
        spd: 0,
        price: 1_500,
    },
];

pub fn tool_by_name(name: &str) -> Option<SoulTool> {
    TOOLS.iter().copied().find(|t| t.name == name)
}

#[derive(Clone)]
pub struct Player {
    pub name: String,
    pub soul: Soul,
    pub second: Option<Soul>,
    pub level: u32,
    pub exp: u32,
    pub hp: i32,
    pub sp: i32,
    pub coins: u32,
    pub rings: Vec<SoulRing>,
    pub rings2: Vec<SoulRing>,
    pub bones: Vec<Bone>,
    pub darts: [u32; DART_COUNT],
    pub pouch: [u32; ITEM_COUNT],
    pub party: Vec<&'static str>,
    pub chapter: u8,
    pub area: &'static str,
    pub evolved: bool,
    pub tangmen: bool,
    pub god: Option<&'static str>,
    /// 永久事件加成位：1 冰火两仪眼淬体，2 九宝琉璃塔，4 昊天宗归宗
    pub buffs: u8,
    /// 身上的魂导器，最多两件
    pub tools: Vec<&'static str>,
    /// 唐门长老淬毒等级 0~3，决定暗器倍率
    pub dart_tier: u8,
}

impl Player {
    pub fn new(name: &str, soul: Soul) -> Self {
        let mut p = Player {
            name: name.to_string(),
            soul,
            second: None,
            level: 1,
            exp: 0,
            hp: 0,
            sp: 0,
            coins: 20,
            rings: Vec::new(),
            rings2: Vec::new(),
            bones: Vec::new(),
            darts: [0; DART_COUNT],
            pouch: [2, 1, 0],
            party: Vec::new(),
            chapter: 1,
            area: "village",
            evolved: false,
            tangmen: true,
            god: None,
            buffs: 0,
            tools: Vec::new(),
            dart_tier: 0,
        };
        p.hp = p.max_hp();
        p.sp = p.max_sp();
        p
    }

    /// 原著主角模板：双生武魂蓝银草 + 昊天锤，唐门传承
    pub fn tangsan() -> Self {
        let mut p = Player::new("唐三", Soul::BlueSilver);
        p.second = Some(Soul::Haotian);
        p.darts[Dart::Yama.idx()] = 2;
        p.darts[Dart::Peacock.idx()] = 1;
        p
    }

    pub fn title(&self) -> &'static str {
        match self.level {
            0..=9 => "魂士",
            10..=19 => "魂师",
            20..=29 => "大魂师",
            30..=39 => "魂尊",
            40..=49 => "魂宗",
            50..=59 => "魂王",
            60..=69 => "魂帝",
            70..=79 => "魂圣",
            80..=89 => "魂斗罗",
            _ => "封号斗罗",
        }
    }

    fn mul(&self) -> StatMul {
        let m = self.soul.mul();
        if self.evolved {
            StatMul { hp: m.hp * 1.12, sp: m.sp * 1.12, atk: m.atk * 1.15, def: m.def * 1.12, spd: m.spd * 1.08 }
        } else {
            m
        }
    }

    fn passive_mul(&self) -> (f64, f64, f64, f64, f64) {
        let mut a = 1.0;
        let mut d = 1.0;
        let mut s = 1.0;
        let mut h = 1.0;
        let mut sp = 1.0;
        for name in &self.party {
            if let Some(c) = companion_by_name(name) {
                match c.passive {
                    Passive::Atk(v) => a *= 1.0 + v,
                    Passive::Def(v) => d *= 1.0 + v,
                    Passive::Spd(v) => s *= 1.0 + v,
                    Passive::Hp(v) => h *= 1.0 + v,
                    Passive::Sp(v) => sp *= 1.0 + v,
                    Passive::Crit(_) => {}
                    Passive::All(v) => {
                        a *= 1.0 + v;
                        d *= 1.0 + v;
                        s *= 1.0 + v;
                        h *= 1.0 + v;
                        sp *= 1.0 + v;
                    }
                }
            }
        }
        // 武魂融合技·幽冥白虎：白虎与幽冥灵猫同在队中，两武魂相合，攻防速齐涨
        if self.party.iter().any(|n| *n == "戴沐白") && self.party.iter().any(|n| *n == "朱竹清") {
            a *= 1.08;
            d *= 1.05;
            s *= 1.10;
        }
        if self.buffs & BUFF_TEMPER != 0 {
            h *= 1.15;
            sp *= 1.15;
        }
        if self.buffs & BUFF_NINE != 0 {
            a *= 1.06;
            d *= 1.06;
            s *= 1.06;
            h *= 1.05;
            sp *= 1.05;
        }
        if self.buffs & BUFF_HAOTIAN != 0 {
            a *= 1.05;
        }
        (a, d, s, h, sp)
    }

    fn bone_sum<F: Fn(Bone) -> i32>(&self, f: F) -> i32 {
        self.bones.iter().map(|b| f(*b)).sum()
    }

    /// 双生武魂的魂环各自计算，取平均避免双份全吃
    fn ring_sum<F: Fn(SoulRing) -> i32>(&self, f: F) -> i32 {
        let total: i32 = self.rings.iter().chain(self.rings2.iter()).map(|r| f(*r)).sum();
        if self.second.is_some() { total / 2 } else { total }
    }

    /// 魂导器带来的固定加成（攻, 防, 生命, 魂力, 速度）
    pub fn tool_bonus(&self) -> (i32, i32, i32, i32, i32) {
        let mut a = 0;
        let mut d = 0;
        let mut h = 0;
        let mut sp = 0;
        let mut s = 0;
        for name in &self.tools {
            if let Some(t) = tool_by_name(name) {
                a += t.atk;
                d += t.def;
                h += t.hp;
                sp += t.sp;
                s += t.spd;
            }
        }
        (a, d, h, sp, s)
    }

    /// 暗器倍率：唐门长老每淬一次毒，暗器威力提一档
    pub fn dart_mul(&self) -> f64 {
        match self.dart_tier {
            0 => 1.0,
            1 => 1.2,
            2 => 1.45,
            _ => 1.75,
        }
    }

    pub fn max_hp(&self) -> i32 {
        let (_, _, _, h, _) = self.passive_mul();
        let m = self.mul();
        ((((55.0 + self.level as f64 * 13.0) * m.hp)
            + self.ring_sum(|r| r.bonus().2) as f64
            + self.bone_sum(|b| b.stats().2) as f64)
            * h)
            .round() as i32
            + self.tool_bonus().2
    }

    pub fn max_sp(&self) -> i32 {
        let (_, _, _, _, sp) = self.passive_mul();
        let m = self.mul();
        ((((26.0 + self.level as f64 * 3.6) * m.sp) + self.ring_sum(|r| r.sp_bonus()) as f64) * sp)
            .round() as i32
    }

    pub fn atk(&self) -> i32 {
        let (a, _, _, _, _) = self.passive_mul();
        let m = self.mul();
        let base = ((9.0 + self.level as f64 * 2.4) * m.atk)
            + self.ring_sum(|r| r.bonus().0) as f64
            + self.bone_sum(|b| b.stats().0) as f64;
        let dual = if self.second.is_some() { 1.08 } else { 1.0 };
        let tang = if self.tangmen { 1.08 } else { 1.0 }; // 玄玉手
        (base * a * dual * tang).round() as i32 + self.tool_bonus().0
    }

    pub fn def(&self) -> i32 {
        let (_, d, _, _, _) = self.passive_mul();
        let m = self.mul();
        ((((3.0 + self.level as f64 * 1.1) * m.def)
            + self.ring_sum(|r| r.bonus().1) as f64
            + self.bone_sum(|b| b.stats().1) as f64)
            * d)
            .round() as i32
            + self.tool_bonus().1
    }

    pub fn spd(&self) -> i32 {
        let (_, _, s, _, _) = self.passive_mul();
        let m = self.mul();
        let tang = if self.tangmen { 1.06 } else { 1.0 }; // 鬼影迷踪
        ((((10.0 + self.level as f64 * 0.9) * m.spd) + self.bone_sum(|b| b.stats().3) as f64) * s * tang)
            .round() as i32
            + self.tool_bonus().4
    }

    pub fn crit(&self) -> f64 {
        let bone: f64 = self.bones.iter().map(|b| b.crit()).sum();
        let cat: f64 = self
            .party
            .iter()
            .filter_map(|n| companion_by_name(n))
            .map(|c| if let Passive::Crit(v) = c.passive { v } else { 0.0 })
            .sum();
        let tang = if self.tangmen { 0.05 } else { 0.0 }; // 紫极魔瞳
        (0.09 + bone + cat + tang).min(0.55)
    }

    pub fn control_bonus(&self) -> f64 {
        if self.tangmen { 0.08 } else { 0.0 } // 控鹤擒龙
    }

    pub fn evade(&self) -> f64 {
        if self.tangmen { 0.05 } else { 0.0 } // 鬼影迷踪
    }

    pub fn ring_capacity(&self) -> usize {
        ((self.level / 10) as usize).min(9)
    }

    pub fn rings_of(&self, second: bool) -> usize {
        if second { self.rings2.len() } else { self.rings.len() }
    }

    pub fn soul_name(&self, second: bool) -> &'static str {
        if second { self.second.unwrap_or(self.soul).name() } else { self.soul.name() }
    }

    pub fn active_soul(&self, second: bool) -> Soul {
        if second { self.second.unwrap_or(self.soul) } else { self.soul }
    }

    pub fn exp_needed(&self) -> u32 {
        20 + self.level * 8 + self.level * self.level / 2
    }

    pub fn heal_full(&mut self) {
        self.hp = self.max_hp();
        self.sp = self.max_sp();
    }

    pub fn clamp_vitals(&mut self) {
        self.hp = self.hp.clamp(0, self.max_hp());
        self.sp = self.sp.clamp(0, self.max_sp());
    }

    pub fn gain_exp(&mut self, amount: u32) -> u32 {
        let old_hp = self.max_hp();
        let old_sp = self.max_sp();
        self.exp += amount;
        let mut ups = 0;
        while self.level < 99 && self.exp >= self.exp_needed() {
            self.exp -= self.exp_needed();
            self.level += 1;
            ups += 1;
        }
        if self.level >= 99 {
            self.exp = 0;
        }
        self.hp += (self.max_hp() - old_hp).max(0);
        self.sp += (self.max_sp() - old_sp).max(0);
        self.clamp_vitals();
        ups
    }

    pub fn add_item(&mut self, item: Item, n: u32) {
        self.pouch[item.idx()] += n;
    }

    pub fn item_count(&self, item: Item) -> u32 {
        self.pouch[item.idx()]
    }

    pub fn use_item(&mut self, item: Item) -> bool {
        if self.pouch[item.idx()] == 0 {
            return false;
        }
        match item {
            Item::SoulPill => {
                if self.hp >= self.max_hp() {
                    return false;
                }
                self.pouch[0] -= 1;
                self.hp = (self.hp + self.max_hp() * 4 / 10).min(self.max_hp());
            }
            Item::FocusPowder => {
                if self.sp >= self.max_sp() {
                    return false;
                }
                self.pouch[1] -= 1;
                self.sp = (self.sp + self.max_sp() * 4 / 10).min(self.max_sp());
            }
            Item::PowerElixir => {
                self.pouch[2] -= 1;
                self.gain_exp(40 + self.level * 8);
            }
        }
        true
    }

    pub fn dart_count(&self, d: Dart) -> u32 {
        self.darts[d.idx()]
    }

    pub fn absorb_chance(&self, year: u32) -> f64 {
        (0.95 - SoulRing { year }.pressure(self.level)).clamp(0.15, 0.95)
    }

    pub fn absorb_ring(&mut self, year: u32, second: bool, rng: &mut Rng) -> (bool, String) {
        let cap = self.ring_capacity();
        let used = self.rings_of(second);
        let soul = if second { self.second.unwrap_or(self.soul) } else { self.soul };
        if used >= cap {
            return (false, format!("{}的魂环已满：{} 级最多容纳 {} 个", soul.name(), self.level, cap));
        }
        if rng.chance(self.absorb_chance(year)) {
            let ring = SoulRing { year };
            let idx = used;
            if second {
                self.rings2.push(ring);
            } else {
                self.rings.push(ring);
            }
            let sk = &soul.skills()[idx.min(8)];
            let (a, d, h) = ring.bonus();
            (
                true,
                format!(
                    "{}魂环入体。{}第{}魂技「{}」觉醒，攻击 +{} 防御 +{} 生命 +{}",
                    ring.color_name(),
                    soul.name(),
                    idx + 1,
                    sk.name,
                    a,
                    d,
                    h
                ),
            )
        } else {
            let backlash = self.max_hp() / 4;
            self.hp = (self.hp - backlash).max(1);
            (false, format!("魂环反噬！魂力冲撞经脉，损失 {} 点生命", backlash))
        }
    }

    pub fn equip_bone(&mut self, bone: Bone) -> Option<Bone> {
        let old = self
            .bones
            .iter()
            .position(|b| b.slot == bone.slot)
            .map(|i| self.bones.remove(i));
        self.bones.push(bone);
        old
    }

    pub fn bone_of(&self, slot: Slot) -> Option<Bone> {
        self.bones.iter().copied().find(|b| b.slot == slot)
    }

    pub fn area_name(&self) -> &'static str {
        crate::world::find_area(self.area).name
    }

    pub fn has_companion(&self, name: &str) -> bool {
        self.party.iter().any(|n| *n == name)
    }

    /// 当前队伍能用的武魂融合技（原作里七怪之间的合击）
    pub fn fusion(&self) -> Option<&'static str> {
        if self.has_companion("戴沐白") && self.has_companion("朱竹清") {
            Some("幽冥白虎")
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ring_color_follows_year() {
        assert_eq!(SoulRing { year: 80 }.color_name(), "白");
        assert_eq!(SoulRing { year: 500 }.color_name(), "黄");
        assert_eq!(SoulRing { year: 5_000 }.color_name(), "紫");
        assert_eq!(SoulRing { year: 50_000 }.color_name(), "黑");
        assert_eq!(SoulRing { year: 500_000 }.color_name(), "红");
    }

    #[test]
    fn one_ring_every_ten_levels() {
        let mut p = Player::new("测试", Soul::Haotian);
        p.level = 10;
        assert_eq!(p.ring_capacity(), 1);
        p.level = 35;
        assert_eq!(p.ring_capacity(), 3);
        p.level = 95;
        assert_eq!(p.ring_capacity(), 9);
    }

    #[test]
    fn absorb_stops_at_capacity() {
        let mut rng = Rng::new(1);
        let mut p = Player::new("测试", Soul::BlueSilver);
        p.level = 20; // 两个槽
        let (ok, _) = p.absorb_ring(100, false, &mut rng);
        assert!(ok, "低年份魂环不该被拒");
        let (ok, _) = p.absorb_ring(100, false, &mut rng);
        assert!(ok);
        assert_eq!(p.rings.len(), 2);
        let (ok, msg) = p.absorb_ring(100, false, &mut rng);
        assert!(!ok, "超出魂环位必须失败");
        assert!(msg.contains("魂环已满"));
    }

    #[test]
    fn dual_soul_rings_are_halved() {
        let mut a = Player::new("单武魂", Soul::BlueSilver);
        let mut b = Player::tangsan();
        a.rings.push(SoulRing { year: 10_000 });
        b.rings.push(SoulRing { year: 10_000 });
        // 双生武魂的总加成取平均，等于每个武魂各吃一半
        let single = a.ring_sum(|r| r.bonus().0);
        let dual = b.ring_sum(|r| r.bonus().0);
        assert_eq!(dual, single / 2);
        // 副武魂的魂环也能提供加成
        b.rings2.push(SoulRing { year: 10_000 });
        assert!(b.ring_sum(|r| r.bonus().0) > dual);
    }

    #[test]
    fn bone_replaces_same_slot() {
        let mut p = Player::new("测试", Soul::Rabbit);
        p.equip_bone(Bone { slot: Slot::RightArm, source: "铁甲犀", year: 1_500 });
        let old = p.equip_bone(Bone { slot: Slot::RightArm, source: "泰坦巨猿", year: 45_000 });
        assert_eq!(p.bones.len(), 1);
        assert_eq!(old.unwrap().source, "铁甲犀");
        assert!(p.atk() > 0);
    }

    #[test]
    fn tangmen_and_dual_soul_raise_stats() {
        let mut plain = Player::new("甲", Soul::BlueSilver);
        plain.tangmen = false;
        let mut tang = Player::tangsan();
        tang.tangmen = true;
        assert!(tang.crit() > plain.crit());
        assert!(tang.evade() > plain.evade());
        assert!(tang.control_bonus() > plain.control_bonus());
        assert!(tang.atk() > plain.atk(), "双生武魂与唐门加成应抬高攻击");
    }

    #[test]
    fn every_soul_has_nine_skills_and_unique_key() {
        assert_eq!(Soul::ALL.len(), 14);
        for (i, s) in Soul::ALL.iter().enumerate() {
            assert_eq!(s.skills().len(), 9, "{} 魂技不足九条", s.name());
            assert_eq!(Soul::from_key(s.key()), Some(*s));
            for t in Soul::ALL.iter().skip(i + 1) {
                assert_ne!(s.key(), t.key(), "武魂 key 重复：{}", s.key());
            }
        }
    }

    #[test]
    fn new_souls_are_playable() {
        for s in [Soul::BlueDragon, Soul::Seraph, Soul::DeathSpider, Soul::JadeSnake, Soul::IronBear, Soul::FireDragon] {
            let mut p = Player::new("测试", s);
            p.level = 30;
            for i in 0..3 {
                let mut rng = Rng::new(i + 7);
                let (ok, _) = p.absorb_ring(1_500, false, &mut rng);
                assert!(ok, "{} 吸环失败", s.name());
            }
            assert_eq!(p.rings.len(), 3);
            assert!(p.max_hp() > 0 && p.atk() > 0 && p.def() > 0);
        }
    }

    #[test]
    fn ten_dart_family_is_consistent() {
        assert_eq!(DART_COUNT, 8);
        let all = Dart::all();
        for (i, d) in all.iter().enumerate() {
            assert_eq!(d.idx(), i, "暗器编号必须与数组下标一致");
            assert!(!d.name().is_empty() && d.price() > 0);
        }
        let mut p = Player::new("测试", Soul::Haotian);
        for d in all {
            assert_eq!(p.dart_count(d), 0);
        }
        p.darts[Dart::Guanyin.idx()] = 1;
        assert_eq!(p.dart_count(Dart::Guanyin), 1);
    }

    #[test]
    fn nether_tiger_fusion_kicks_in() {
        let mut solo = Player::new("甲", Soul::WhiteTiger);
        let mut duo = Player::new("乙", Soul::WhiteTiger);
        solo.party.push("戴沐白");
        duo.party.push("戴沐白");
        duo.party.push("朱竹清");
        assert!(solo.fusion().is_none());
        assert_eq!(duo.fusion(), Some("幽冥白虎"));
        assert!(duo.atk() > solo.atk());
    }
}
