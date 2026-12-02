use std::collections::HashMap;
use std::io::Read;
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Sky {
	First,
	Second,
}

pub struct Profile {
	pub game: Sky,
	pub size: usize,
	pub chars: usize,
	pub char_size: usize,
	pub char_count: usize,
	pub items: usize,
	pub item_max_id: usize,
	pub bp: usize,
	pub victories: usize,
	pub enemies: usize,
	pub quests: usize,
	pub quest_bp: &'static [(u16, u8)],
	pub difficulty: usize,
	pub difficulties: &'static [&'static str],
	pub ranks: &'static [(&'static str, u32, [usize; 2])],
	pub items_tsv: &'static str,
	pub names: &'static [&'static str],
	pub records: &'static [(usize, u32)],
	pub lineup: usize,
	pub rec_crafts: usize,
	pub rec_quartz: usize,
	pub quartz_slots: usize,
	pub rec_equip: usize,
	pub rec_looks: usize,
}

pub const LINEUP_MAX: usize = 32;
pub const LINEUP_ACTIVE: usize = 4;

pub fn who(tid: u32) -> &'static str {
	match tid {
		0 => "Estelle",
		1 => "Joshua",
		2 => "Scherazard",
		3 => "Olivier",
		4 => "Kloe",
		5 => "Agate",
		6 => "Tita",
		7 => "Zin",
		100 => "Kurt",
		101 => "Anelace",
		102 => "Carna",
		103 => "Grant",
		104 => "Don",
		105 => "Kyle",
		106 => "Josette",
		107 => "Julia",
		108 => "Richard",
		109 => "Cassius",
		112 => "Mueller",
		117 => "Loewe",
		119 => "Kevin",
		_ => "",
	}
}

pub fn weapon_class(tid: u32) -> Option<u32> {
	Some(match tid {
		0..=7 => tid,
		101 => 8,
		100 => 9,
		106 => 3,
		119 => 10,
		107 => 4,
		112 => 5,
		_ => return None,
	})
}

pub fn own_class_owner(class: u32) -> Option<u32> {
	match class {
		11 => Some(106),
		12 => Some(107),
		13 => Some(112),
		_ => None,
	}
}

pub fn class_of_icon(icon: u32) -> Option<u32> {
	match icon {
		21..=41 => Some(icon - 21),
		168..=188 => Some(icon - 168),
		_ => None,
	}
}

fn dlc_bit(g: &Profile, id: u32) -> (usize, u8) {
	(g.mira() - 0xA0 + id as usize / 8, 1 << (id % 8))
}

pub fn dlc_opened(g: &Profile, d: &[u8], id: u32) -> bool {
	let (o, m) = dlc_bit(g, id);
	id < 1024 && d.get(o).is_some_and(|b| b & m != 0)
}

pub fn set_dlc_opened(g: &Profile, d: &mut [u8], id: u32, opened: bool) {
	if id >= 1024 {
		return;
	}
	let (o, m) = dlc_bit(g, id);
	if let Some(b) = d.get_mut(o) {
		if opened { *b |= m } else { *b &= !m }
	}
}

pub fn set_dlc(g: &Profile, d: &mut [u8], id: u32, items: &[(usize, u32)], on: bool) {
	set_dlc_opened(g, d, id, on);
	for &(it, n) in items {
		if it > g.item_max_id || g.items + it * 4 + 4 > d.len() {
			continue;
		}
		let v = if on { item_count(g, d, it).max(n) } else { 0 };
		set_item_count(g, d, it, v);
	}
}

pub fn record_of(g: &Profile, tid: u32) -> Option<usize> {
	g.records.iter().find(|r| r.1 == tid).map(|r| r.0)
}

pub fn rec_at(g: &Profile, rec: usize) -> usize {
	g.chars + rec * g.char_size
}

pub fn fill_unjoined(g: &Profile, d: &mut [u8], rec: usize) {
	let dst = rec_at(g, rec);
	if dst + 13 * 4 > d.len() {
		return;
	}
	for k in 2..13 {
		set_u32(d, dst + k * 4, 200);
	}
}

pub fn lineup(g: &Profile, d: &[u8]) -> Vec<u32> {
	(0..LINEUP_MAX).map(|i| u16::from_le_bytes([d[g.lineup + i * 2], d[g.lineup + i * 2 + 1]])).take_while(|&v| v != 0xFFFF).map(u32::from).collect()
}

pub fn set_lineup(g: &Profile, d: &mut [u8], ids: &[u32]) {
	for i in 0..LINEUP_MAX {
		let v = ids.get(i).map_or(0xFFFF, |&x| x as u16);
		d[g.lineup + i * 2..g.lineup + i * 2 + 2].copy_from_slice(&v.to_le_bytes());
	}
}

pub fn crafts(g: &Profile, d: &[u8], rec: usize) -> Vec<u32> {
	let o = rec_at(g, rec) + g.rec_crafts;
	(0..16).map(|i| u16::from_le_bytes([d[o + i * 2], d[o + i * 2 + 1]]) as u32).filter(|&c| c != 0 && c != 0xFFFF).collect()
}

pub static SKY1: Profile = Profile {
	game: Sky::First,
	size: 0x1F4008,
	chars: 0x10258C,
	char_size: 664,
	char_count: 24,
	items: 0x11671C,
	item_max_id: 4471,
	bp: 0x41054,
	victories: 0x412E4,
	enemies: 0x41168,
	quests: 0x1ED620,
	quest_bp: &[
		(151, 1), (152, 3), (153, 1), (154, 4), (155, 4), (156, 6), (157, 0), (158, 5), (159, 0), (160, 10), (161, 0), (162, 0), (163, 2), (164, 5), (165, 0), (166, 5),
		(167, 10), (168, 0), (169, 5), (170, 6), (171, 0), (172, 10), (173, 0), (174, 10), (175, 0), (176, 0), (177, 0), (178, 0), (179, 0), (180, 10), (181, 0), (182, 10),
		(183, 0), (184, 12), (1, 2), (2, 3), (3, 3), (4, 3), (5, 2), (6, 2), (70, 2), (10, 2), (11, 4), (14, 3), (13, 4), (15, 4), (12, 4), (71, 4),
		(20, 3), (21, 5), (23, 4), (22, 2), (27, 3), (24, 4), (25, 3), (26, 5), (28, 3), (29, 7), (30, 3), (37, 3), (38, 4), (39, 4), (31, 4), (32, 4),
		(33, 3), (34, 4), (35, 5), (36, 2), (72, 4), (73, 5), (74, 5), (75, 6), (50, 3), (51, 4), (52, 4), (53, 5), (54, 4), (55, 5), (56, 4), (57, 5),
		(58, 4), (59, 4), (60, 5), (61, 6), (62, 8), (63, 8), (40, 3),
	],
	difficulty: 0x41034,
	difficulties: &["Very Easy", "Easy", "Normal", "Hard", "Nightmare"],
	ranks: &[
		("Junior Bracer - Rank 9", 0, [0, 0]),
		("Junior Bracer - Rank 8", 30, [3720, 0]),
		("Junior Bracer - Rank 7", 60, [4030, 0]),
		("Junior Bracer - Rank 6", 100, [3840, 0]),
		("Junior Bracer - Rank 5", 150, [1814, 0]),
		("Junior Bracer - Rank 4", 200, [3950, 0]),
		("Junior Bracer - Rank 3", 250, [4340, 0]),
		("Junior Bracer - Rank 2", 300, [1819, 0]),
		("Junior Bracer - Rank 1", 350, [1816, 0]),
	],
	items_tsv: "sky1_items.tsv",
	names: &["Estelle", "Joshua", "Scherazard", "Olivier", "Kloe", "Tita", "Agate", "Zin"],
	records: &[(0, 0), (1, 1), (2, 2), (3, 3), (4, 4), (5, 6), (6, 5), (7, 7), (22, 101), (23, 100)],
	lineup: 0x41454,
	rec_crafts: 360,
	rec_quartz: 552,
	quartz_slots: 6,
	rec_equip: 600,
	rec_looks: 620,
};

pub static SKY2: Profile = Profile {
	game: Sky::Second,
	size: 0x20BD50,
	chars: 0x114594,
	char_size: 672,
	char_count: 28,
	items: 0x128A44,
	item_max_id: 4498,
	bp: 0x51054,
	victories: 0x512E4,
	enemies: 0x51194,
	quests: 0x1FF948,
	quest_bp: &[
		(151, 0), (152, 2), (153, 3), (154, 0), (155, 0), (156, 7), (157, 0), (158, 0), (159, 3), (160, 0), (161, 0), (162, 8), (163, 2), (164, 0), (165, 3), (166, 3),
		(167, 0), (168, 4), (169, 3), (170, 4), (171, 3), (172, 6), (173, 9), (174, 6), (175, 10), (176, 0), (177, 0), (178, 9), (179, 0), (180, 12), (181, 12), (182, 15),
		(183, 0), (184, 0), (185, 0), (186, 0), (1, 2), (2, 2), (3, 2), (4, 3), (5, 2), (10, 5), (11, 4), (20, 4), (21, 3), (22, 3), (23, 3), (24, 4),
		(30, 5), (35, 4), (36, 4), (40, 4), (41, 3), (42, 4), (50, 4), (51, 4), (52, 5), (106, 0), (107, 0), (108, 0), (60, 5), (61, 4), (62, 4), (70, 4),
		(71, 6), (72, 6), (80, 9), (81, 9), (82, 9), (83, 5), (90, 3), (91, 3), (92, 3), (93, 3), (94, 3), (95, 3), (96, 3), (97, 3), (98, 4), (99, 4),
		(100, 4), (101, 4), (102, 4), (103, 4), (105, 4), (104, 4), (109, 5), (110, 5), (111, 5), (112, 5), (113, 5), (114, 5), (120, 5), (115, 5), (116, 5), (117, 5),
		(121, 5), (118, 5), (119, 5),
	],
	difficulty: 0x51034,
	difficulties: &["Very Easy", "Easy", "Normal", "Advanced", "Hard", "Nightmare"],
	ranks: &[
		("Rank G", 0, [0, 0]),
		("Rank G+", 15, [1502, 0]),
		("Rank F", 30, [3830, 0]),
		("Rank F+", 50, [3750, 0]),
		("Rank E", 80, [1514, 0]),
		("Rank E+", 120, [3950, 0]),
		("Rank D", 160, [1526, 0]),
		("Rank D+", 200, [4021, 0]),
		("Rank C", 240, [486, 16]),
		("Rank C+", 280, [1633, 0]),
		("Rank B", 320, [1629, 0]),
		("Rank B+", 360, [1153, 0]),
		("Rank A", 450, [1054, 0]),
	],
	items_tsv: "sky2_items.tsv",
	names: &["Estelle", "Joshua", "Scherazard", "Olivier", "Kloe", "Tita", "Agate", "Zin"],
	records: &[(0, 0), (1, 1), (2, 2), (3, 3), (4, 4), (5, 6), (6, 5), (7, 7), (22, 101), (23, 100), (24, 106), (25, 119), (26, 107), (27, 112)],
	lineup: 0x51454,
	rec_crafts: 360,
	rec_quartz: 552,
	quartz_slots: 7,
	rec_equip: 608,
	rec_looks: 628,
};

impl Profile {
	pub fn sepith(&self) -> usize {
		self.size - 0x730
	}
	pub fn mira(&self) -> usize {
		self.sepith() + 0x20
	}
	pub fn medals(&self) -> Option<usize> {
		(self.game == Sky::Second).then(|| self.sepith() + 0x24)
	}
	pub fn playtime(&self) -> usize {
		self.sepith() + 0x28
	}
}

pub fn profile(g: Sky) -> &'static Profile {
	match g {
		Sky::First => &SKY1,
		Sky::Second => &SKY2,
	}
}

pub struct Notes {
	pub log: usize,
	pub ach: usize,
	pub counters: usize,
}

pub const FIRST_TYPE: u32 = 50;
pub const MONS_TYPE: u32 = 51;

pub fn notes(g: &Profile) -> Notes {
	match g.game {
		Sky::First => Notes { log: 0x1F2628, ach: 0x1F3658, counters: 0x410D4 },
		Sky::Second => Notes { log: 0x209950, ach: 0x20B3A0, counters: 0x510D4 },
	}
}

pub struct Mon {
	pub id: usize,
	pub group: u32,
	pub group_name: String,
	pub name: String,
	pub level: u32,
	pub notes: String,
	pub elems: Vec<(String, i32)>,
	pub stats: Vec<(String, i32)>,
	pub drops: Vec<(usize, u32)>,
	pub sepith: Vec<u32>,
	pub acc_eva: Option<(i32, i32)>,
	pub shown: bool,
	pub logs: bool,
}

fn pairs<T: std::str::FromStr>(s: Option<&&str>) -> Vec<(String, T)> {
	s.map_or(Vec::new(), |s| s.split(',').filter_map(|x| x.rsplit_once(':')).filter_map(|(a, b)| Some((a.to_string(), b.parse().ok()?))).collect())
}

pub fn mons(tsv: &str) -> Vec<Mon> {
	tsv.lines()
		.filter(|l| !l.starts_with('#') && !l.trim().is_empty())
		.filter_map(|l| {
			let f: Vec<&str> = l.split('\t').collect();
			if f.get(6) == Some(&"1") {
				return None;
			}
			Some(Mon { shown: f.get(6) != Some(&"3"), logs: !matches!(f.get(6), Some(&"2") | Some(&"3")), id: f.first()?.parse().ok()?, group: f.get(1)?.parse().ok()?, group_name: f.get(2)?.trim().to_string(), name: f.get(3)?.to_string(), level: f.get(4)?.parse().unwrap_or(0), notes: f.get(7).unwrap_or(&"").to_string(), elems: pairs(f.get(8)), stats: pairs(f.get(9)), drops: pairs::<u32>(f.get(10)).into_iter().filter_map(|(a, b)| Some((a.parse().ok()?, b))).collect(), sepith: f.get(11).map_or(Vec::new(), |s| s.split(',').filter_map(|x| x.parse().ok()).collect()), acc_eva: f.get(12).and_then(|s| s.split_once(',')).and_then(|(a, e)| Some((a.parse().ok()?, e.parse().ok()?))) })
		})
		.collect()
}

pub struct Enemy {
	pub cell: Option<u32>,
	pub boss: bool,
	pub unit: String,
	hp: (f32, f32),
	stun: u32,
	p: [(f32, f32); 6],
	pub sepith: Vec<u32>,
}

pub fn enemies(tsv: &str) -> HashMap<usize, Enemy> {
	let pair = |s: &str| s.split_once(':').and_then(|(a, b)| Some((a.parse().ok()?, b.parse().ok()?)));
	tsv.lines()
		.filter(|l| !l.starts_with('#'))
		.filter_map(|l| {
			let f: Vec<&str> = l.split('\t').collect();
			if f.len() < 13 {
				return None;
			}
			let mut p = [(0.0, 0.0); 6];
			for (k, x) in p.iter_mut().enumerate() {
				*x = pair(f[6 + k])?;
			}
			Some((f[0].parse().ok()?, Enemy { cell: f[1].parse().ok(), boss: f[2] == "1", unit: f[3].to_string(), hp: pair(f[4])?, stun: f[5].parse().ok()?, p, sepith: f[12].split(',').filter_map(|x| x.parse().ok()).collect() }))
		})
		.collect()
}

#[derive(Default)]
pub struct Battle {
	turn: HashMap<u32, [u32; 2]>,
	adj: HashMap<(Option<u32>, u32), [u32; 4]>,
	own: HashMap<(String, u32), [u32; 2]>,
	level: HashMap<String, Vec<(usize, u32)>>,
}

pub fn battle(tsv: &str) -> Battle {
	let mut b = Battle::default();
	for l in tsv.lines() {
		let f: Vec<&str> = l.split('\t').collect();
		let n = |k: usize| f.get(k).and_then(|x| x.parse::<u32>().ok()).unwrap_or(0);
		match f[0] {
			"T" => {
				b.turn.insert(n(1), [n(2), n(3)]);
			}
			"A" => {
				b.adj.insert((f[1].parse().ok(), n(2)), [n(3), n(4), n(5), n(6)]);
			}
			"E" => {
				b.own.insert((f[1].to_string(), n(2)), [n(3), n(4)]);
			}
			"L" => b.level.entry(f[1].to_string()).or_default().push((n(2) as usize, n(3))),
			_ => {}
		}
	}
	b
}

pub fn story_flag(d: &[u8], f: usize) -> bool {
	d.get(0xC + f / 8).is_some_and(|b| b >> (f % 8) & 1 == 1)
}

pub fn level_add(b: &Battle, unit: &str, d: &[u8]) -> u32 {
	b.level.get(unit).and_then(|v| v.iter().find(|x| story_flag(d, x.0))).map_or(0, |x| x.1)
}

#[derive(Debug, PartialEq)]
pub struct EnemyNums {
	pub hp: u32,
	pub stun: u32,
	pub exp: u32,
	pub str: u32,
	pub def: u32,
	pub ats: u32,
	pub adf: u32,
	pub spd: u32,
}

pub fn enemy_nums(b: &Battle, e: &Enemy, diff: u32, level: u32) -> Option<EnemyNums> {
	let x = |p: (f32, f32)| (p.1 * level as f32) as u64 + p.0 as u64;
	let t = b.own.get(&(e.unit.clone(), diff)).or_else(|| b.turn.get(&diff))?;
	let key = b.adj.keys().any(|k| k.0 == Some(diff)).then_some(diff);
	let (lo, hi) = b.adj.keys().filter(|k| k.0 == key).fold((u32::MAX, 0), |(a, z), k| (a.min(k.1), z.max(k.1)));
	let a = b.adj.get(&(key, level.max(lo).min(hi)))?;
	let pct = |v: u64, p: u32| v * p as u64 / 100;
	let hp = pct(pct(x(e.hp), t[0]), a[0]);
	let [st, df, at, ad, sp, ex] = e.p;
	Some(EnemyNums { hp: hp as u32, stun: (hp as f32 * (e.stun as f32 / 100.0)) as u32, exp: x(ex) as u32, str: pct(x(st), a[1]) as u32, def: x(df) as u32, ats: pct(x(at), a[2]) as u32, adf: x(ad) as u32, spd: pct(pct(x(sp), t[1]), a[3]).min(999) as u32 })
}

pub struct Ach {
	pub id: usize,
	pub cat: u32,
	pub cat_name: String,
	pub kind: u32,
	pub goal: u32,
	pub name: String,
	pub desc: String,
	pub rewards: Vec<(usize, u32)>,
}

pub fn achs(tsv: &str) -> Vec<Ach> {
	tsv.lines()
		.filter(|l| !l.starts_with('#') && !l.trim().is_empty())
		.filter_map(|l| {
			let f: Vec<&str> = l.split('\t').collect();
			Some(Ach { id: f.first()?.parse().ok()?, cat: f.get(1)?.parse().ok()?, cat_name: f.get(2)?.to_string(), kind: f.get(3)?.parse().ok()?, goal: f.get(4)?.parse().ok()?, name: f.get(5)?.to_string(), desc: f.get(6).unwrap_or(&"").to_string(), rewards: [7, 9].iter().filter_map(|&k| Some((f.get(k)?.parse().ok()?, f.get(k + 1)?.parse().ok()?))).filter(|r: &(usize, u32)| r.0 > 0 && r.1 > 0).collect() })
		})
		.collect()
}

pub fn mon_logged(g: &Profile, d: &[u8], id: usize) -> bool {
	let o = notes(g).log + id * 4;
	d[o] != 0 || d[o + 1] != 0
}

pub fn ng_plus_levels(g: &Profile) -> u32 {
	match g.game {
		Sky::First => 50,
		Sky::Second => 75,
	}
}

pub fn ng_plus_guess(g: &Profile, d: &[u8], list: &[Mon]) -> bool {
	let slack = if g.game == Sky::Second { 5 } else { 0 };
	list.iter().any(|m| mon_logged(g, d, m.id) && mon_level(g, d, m.id) as u32 >= m.level + ng_plus_levels(g) - slack)
}

pub fn mon_level(g: &Profile, d: &[u8], id: usize) -> u16 {
	let o = notes(g).log + id * 4 + 2;
	u16::from_le_bytes([d[o], d[o + 1]])
}

pub fn set_mon_logged(g: &Profile, d: &mut [u8], m: &Mon, on: bool, ng_plus: bool) {
	if !m.logs {
		return;
	}
	let o = notes(g).log + m.id * 4;
	if on {
		let want = m.level + if ng_plus { ng_plus_levels(g) } else { 0 };
		let lv = u16::from_le_bytes([d[o + 2], d[o + 3]]).max(want.min(u16::MAX as u32) as u16);
		d[o..o + 2].copy_from_slice(&1u16.to_le_bytes());
		d[o + 2..o + 4].copy_from_slice(&lv.to_le_bytes());
	} else {
		d[o..o + 4].fill(0);
	}
}

pub fn ach_counter(g: &Profile, d: &[u8], kind: u32) -> Option<u32> {
	(kind >= FIRST_TYPE && kind - FIRST_TYPE < 64).then(|| var(d, notes(g).counters + (kind - FIRST_TYPE) as usize * 4))
}

pub fn set_ach_counter(g: &Profile, d: &mut [u8], kind: u32, v: u32) {
	if kind >= FIRST_TYPE && kind - FIRST_TYPE < 64 {
		let o = notes(g).counters + (kind - FIRST_TYPE) as usize * 4;
		if v == 0 && u32_at(d, o) == 0 {
			return;
		}
		set_var(d, o, v);
	}
}

pub fn ach_state(g: &Profile, d: &[u8], id: usize) -> u8 {
	d[notes(g).ach + id]
}

pub fn set_ach_state(g: &Profile, d: &mut [u8], id: usize, v: u8) {
	d[notes(g).ach + id] = v;
}

pub fn mons_logged_count(g: &Profile, d: &[u8], list: &[Mon]) -> u32 {
	list.iter().filter(|m| m.logs && mon_logged(g, d, m.id)).count() as u32
}

pub fn sync_mons_achs(g: &Profile, d: &mut [u8], list: &[Mon], achs: &[Ach], before: u32) {
	let c = mons_logged_count(g, d, list);
	set_ach_counter(g, d, MONS_TYPE, c);
	for a in achs.iter().filter(|a| a.kind == MONS_TYPE) {
		if c >= a.goal && ach_state(g, d, a.id) == 0 {
			set_ach_state(g, d, a.id, 1);
		} else if c < a.goal && before >= a.goal {
			set_ach_state(g, d, a.id, 0);
		}
	}
}

pub fn u32_at(d: &[u8], o: usize) -> u32 {
	u32::from_le_bytes(d[o..o + 4].try_into().unwrap())
}
pub fn set_u32(d: &mut [u8], o: usize, v: u32) {
	d[o..o + 4].copy_from_slice(&v.to_le_bytes());
}

fn u16_at(d: &[u8], o: usize) -> u16 {
	u16::from_le_bytes([d[o], d[o + 1]])
}

pub fn var(d: &[u8], o: usize) -> u32 {
	u32_at(d, o) & 0x3FFF_FFFF
}
pub fn set_var(d: &mut [u8], o: usize, v: u32) {
	set_u32(d, o, 0x4000_0000 | (v & 0x3FFF_FFFF));
}

pub fn item_count(g: &Profile, d: &[u8], id: usize) -> u32 {
	let o = g.items + id * 4;
	u16::from_le_bytes([d[o], d[o + 1]]) as u32
}
fn quest_done(g: &Profile, d: &[u8], id: usize) -> bool {
	d[g.quests + id * 80 + 10] & 4 != 0
}

fn quest_bonus_at(g: &Profile, id: usize) -> usize {
	g.quests + id * 80 + 0x4C
}

pub fn any_quest_done(g: &Profile, d: &[u8]) -> bool {
	g.quest_bp.iter().any(|q| quest_done(g, d, q.0 as usize))
}

pub fn total_bp(g: &Profile, d: &[u8]) -> u32 {
	g.quest_bp.iter().filter(|q| quest_done(g, d, q.0 as usize)).map(|q| q.1 as u32 + u16_at(d, quest_bonus_at(g, q.0 as usize)) as u32).sum()
}

pub fn set_total_bp(g: &Profile, d: &mut [u8], want: u32) -> u32 {
	if !any_quest_done(g, d) {
		return total_bp(g, d);
	}
	let mut delta = want as i64 - total_bp(g, d) as i64;
	for q in g.quest_bp {
		if delta == 0 {
			break;
		}
		if quest_done(g, d, q.0 as usize) {
			let o = quest_bonus_at(g, q.0 as usize);
			let b = u16_at(d, o) as i64;
			let nb = (b + delta).clamp(0, u16::MAX as i64);
			delta -= nb - b;
			d[o..o + 2].copy_from_slice(&(nb as u16).to_le_bytes());
		}
	}
	let got = total_bp(g, d);
	set_var(d, g.bp, got);
	got
}

pub fn requests_done(g: &Profile, d: &[u8]) -> usize {
	(0..256).map(|i| g.quests + i * 80 + 10).filter(|&o| u16::from_le_bytes([d[o], d[o + 1]]) & 0x104 == 0x104).count()
}

pub fn set_item_count(g: &Profile, d: &mut [u8], id: usize, n: u32) {
	let o = g.items + id * 4;
	d[o..o + 2].copy_from_slice(&(n.min(u16::MAX as u32) as u16).to_le_bytes());
	if n > 0 {
		d[o + 2] |= 1;
	}
}

pub fn save_file(g: Sky, slot: &Path) -> PathBuf {
	slot.join(match g {
		Sky::First => "user.dat",
		Sky::Second => "savedata",
	})
}

pub fn table(name: &str) -> &'static str {
	use std::collections::HashMap;
	use std::sync::{Mutex, OnceLock};
	if let Some(t) = crate::pack::text(&format!("tables/{name}")) {
		return t;
	}
	static DEV: OnceLock<Mutex<HashMap<String, &'static str>>> = OnceLock::new();
	let mut m = DEV.get_or_init(Default::default).lock().unwrap();
	m.entry(name.to_string()).or_insert_with(|| {
		let p = Path::new(env!("CARGO_MANIFEST_DIR")).join("src").join("liberl_save").join(name);
		Box::leak(std::fs::read_to_string(p).unwrap_or_default().into_boxed_str())
	})
}

pub fn key(g: Sky) -> &'static str {
	match g {
		Sky::First => "sky1",
		Sky::Second => "sky2",
	}
}

pub struct Loaded {
	pub data: Vec<u8>,
	pub rest: Vec<Vec<u8>>,
}

fn unzstd(z: &[u8]) -> Result<Vec<u8>, String> {
	let mut d = Vec::new();
	let mut r = ruzstd::decoding::StreamingDecoder::new(z).map_err(|e| e.to_string())?;
	r.read_to_end(&mut d).map_err(|e| e.to_string())?;
	Ok(d)
}

fn parts(raw: &[u8]) -> Result<Vec<Vec<u8>>, String> {
	let u64at = |o: usize| raw.get(o..o + 8).map(|b| u64::from_le_bytes(b.try_into().unwrap()) as usize).ok_or("the container is truncated");
	let head = u64at(0)?;
	if head < 8 || (head + 8) % 16 != 0 || head > raw.len() {
		return Err("not a Trails in the Sky 2nd Chapter save".into());
	}
	let n = (head + 8) / 16;
	let mut out = Vec::with_capacity(n);
	for k in 0..n {
		let off = u64at(k * 16)?;
		let end = if k + 1 < n { off + u64at(k * 16 + 8)? } else { raw.len() };
		out.push(raw.get(off..end).ok_or("part of the container is past the end of the file")?.to_vec());
	}
	Ok(out)
}

fn container(parts: &[Vec<u8>]) -> Vec<u8> {
	let n = parts.len();
	let head = n * 16 - 8;
	let mut out = Vec::new();
	let mut pos = head;
	for (k, p) in parts.iter().enumerate() {
		out.extend_from_slice(&(pos as u64).to_le_bytes());
		if k + 1 < n {
			out.extend_from_slice(&(p.len() as u64).to_le_bytes());
		}
		pos += p.len();
	}
	for p in parts {
		out.extend_from_slice(p);
	}
	out
}

pub fn read(g: &Profile, slot: &Path) -> Result<Loaded, String> {
	let path = save_file(g.game, slot);
	let raw = std::fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))?;
	let (z, rest) = match g.game {
		Sky::First => (raw.clone(), Vec::new()),
		Sky::Second => {
			let mut p = parts(&raw)?;
			let z = p.remove(0);
			(z, p)
		}
	};
	if z.len() < 8 || z[..4] != [0x28, 0xB5, 0x2F, 0xFD] {
		return Err(format!("{}: not zstd-compressed — not a save of this game", path.display()));
	}
	let data = unzstd(&z).map_err(|e| format!("{}: {e}", path.display()))?;
	if data.len() != g.size {
		return Err(format!("{}: data size {:#x}, this game expects {:#x} — a save of another game or version", path.display(), data.len(), g.size));
	}
	if u32_at(&data, 8) != super::save::checksum(&data) {
		return Err(format!("{}: checksum mismatch — the save is damaged", path.display()));
	}
	Ok(Loaded { data, rest })
}

pub fn write(g: &Profile, slot: &Path, l: &mut Loaded) -> Result<(), String> {
	let c = super::save::checksum(&l.data);
	set_u32(&mut l.data, 8, c);
	let z = super::save::pack(&l.data);
	let bytes = match g.game {
		Sky::First => z,
		Sky::Second => {
			let mut all = vec![z];
			all.extend(l.rest.iter().cloned());
			container(&all)
		}
	};
	let path = save_file(g.game, slot);
	let tmp = path.with_extension("tmp");
	std::fs::write(&tmp, &bytes).map_err(|e| format!("{}: {e}", tmp.display()))?;
	let check = (|| -> Result<bool, String> {
		let raw = std::fs::read(&tmp).map_err(|e| e.to_string())?;
		let z = match g.game {
			Sky::First => raw,
			Sky::Second => parts(&raw)?.remove(0),
		};
		Ok(unzstd(&z)? == l.data)
	})();
	if !matches!(check, Ok(true)) {
		let _ = std::fs::remove_file(&tmp);
		return Err(format!("write check failed: {}", check.err().unwrap_or_else(|| "the file does not unpack to the same data".into())));
	}
	std::fs::rename(&tmp, &path).map_err(|e| format!("{}: {e}", path.display()))
}

pub fn slot_info(g: Sky, slot: &Path) -> Option<(String, String, String)> {
	match g {
		Sky::First => {
			let s = std::fs::read_to_string(slot.join("detail.json")).ok()?;
			let v: serde_json::Value = serde_json::from_str(s.trim_start_matches('\u{feff}')).ok()?;
			let title = v["title"].as_str().unwrap_or("").to_string();
			let sub = v["subtitle"].as_str().unwrap_or("").to_string();
			let det = v["detail"].as_str().unwrap_or("");
			let time = det.rsplit(|c: char| !(c.is_ascii_digit() || c == ':')).find(|x| x.matches(':').count() == 2).unwrap_or("").to_string();
			Some((title, sub, time))
		}
		Sky::Second => {
			let raw = std::fs::read(slot.join("savedata")).ok()?;
			let p = parts(&raw).ok()?;
			let d = p.last()?;
			let mut s = Vec::new();
			let mut i = 0;
			while i < d.len() && s.len() < 4 {
				let n = d[i] as usize;
				let t = d.get(i + 1..i + 1 + n)?;
				s.push(String::from_utf8_lossy(t).to_string());
				i += 1 + n;
			}
			let det = s.get(3).cloned().unwrap_or_default();
			let time = det.rsplit(|c: char| !(c.is_ascii_digit() || c == ':')).find(|x| x.matches(':').count() == 2).unwrap_or("").to_string();
			Some((s.get(1).cloned().unwrap_or_default(), s.get(2).cloned().unwrap_or_default(), time))
		}
	}
}

