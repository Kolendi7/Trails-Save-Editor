//! Saves of The Legend of Nayuta: Boundless Trails, a dataNNNN folder: savedata.dat (819,200 bytes, no compression), info.txt, icon0.png. The stat growth and EXP thresholds are from the code of nys.exe.
//!
//! Сохранения The Legend of Nayuta: Boundless Trails — папка dataNNNN: savedata.dat (819 200 байт, без сжатия), info.txt, icon0.png. Рост характеристик и пороги опыта — из кода nys.exe.

use std::io::Read;
use std::path::Path;

pub const SIZE: usize = 819_200;
/// The game's state is there twice: the current one from 0 and a slightly earlier one from `BLOCK` (less time, the previous map, without what was collected on the new one). Edits are written to both (`mirror`).
///
/// Состояние игры лежит дважды: с 0 — текущее, с `BLOCK` — чуть более раннее (меньше время, прежняя карта, без собранного на новой). Изменения пишутся в оба (`mirror`).
pub const BLOCK: usize = 0x6040;

pub const LEVEL: usize = 0x04;
pub const HP_MAX: usize = 0x08;
pub const HP: usize = 0x0C;
pub const STR: usize = 0x10;
pub const DEF: usize = 0x14;
pub const INT: usize = 0x20;
pub const EXP: usize = 0x1FC;
pub const MIRA: usize = 0x394;
/// play time: frames, 30 per second
///
/// время игры — кадры, 30 в секунду
pub const TIME: usize = 0x464;
pub const FPS: u32 = 30;
/// script flags, a u32 each (the names are in the game's inc\flag.h)
///
/// флаги сценария, u32 каждый (имена — inc\flag.h игры)
const FLAGS: usize = 0x46C;
const FLAGS_N: usize = 5000;
/// items: the amount, u16 by number
///
/// предметы: количество u16 по номеру
const ITEMS: usize = 0x528C;
pub const ITEM_N: u32 = 992;
/// wins over enemies: a byte per enemy, the game counts up to 100
///
/// победы над врагами: байт на врага, игра считает до 100
const WINS: usize = 0x5CCC;
pub const WINS_N: usize = 186;
/// "item was shown": 2 bits per item
///
/// «предмет показан»: 2 бита на предмет
const SEEN: usize = 0x5D8C;

pub const MAX_LEVEL: u32 = 99;
pub const MAX_MIRA: u32 = 9_999_999;
const NONE: u32 = 0xFFFF;

pub fn u32_at(d: &[u8], o: usize) -> u32 {
	u32::from_le_bytes(d[o..o + 4].try_into().unwrap())
}
pub fn set_u32(d: &mut [u8], o: usize, v: u32) {
	d[o..o + 4].copy_from_slice(&v.to_le_bytes());
}
fn u16_at(d: &[u8], o: usize) -> u32 {
	u16::from_le_bytes([d[o], d[o + 1]]) as u32
}
fn set_u16(d: &mut [u8], o: usize, v: u32) {
	d[o..o + 2].copy_from_slice(&(v.min(0xFFFF) as u16).to_le_bytes());
}
pub fn f32_at(d: &[u8], o: usize) -> f32 {
	f32::from_bits(u32_at(d, o))
}
fn set_f32(d: &mut [u8], o: usize, v: f32) {
	set_u32(d, o, v.to_bits());
}

pub fn read(path: &Path) -> Result<Vec<u8>, String> {
	let d = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
	if d.len() != SIZE {
		return Err(format!("{}: size {} — not a The Legend of Nayuta save", path.display(), d.len()));
	}
	Ok(d)
}

/// Start of the save (the first copy of the state), for the slot list; the whole file is not read.
///
/// Начало сохранения (первая копия состояния) — для списка слотов, весь файл не читается.
pub fn read_head(path: &Path) -> Option<Vec<u8>> {
	let f = std::fs::File::open(path).ok()?;
	if f.metadata().ok()?.len() != SIZE as u64 {
		return None;
	}
	let mut d = Vec::new();
	f.take(BLOCK as u64).read_to_end(&mut d).ok()?;
	(d.len() == BLOCK).then_some(d)
}

/// The last 8 bytes: the sum of all u32 and -(sum + number of words).
///
/// Последние 8 байт: сумма всех u32 и −(сумма + число слов).
fn sums(d: &[u8]) -> (u32, u32) {
	let n = (d.len() - 8) / 4;
	let s = d[..n * 4].chunks_exact(4).fold(0u32, |a, w| a.wrapping_add(u32::from_le_bytes([w[0], w[1], w[2], w[3]])));
	(s, 0u32.wrapping_sub(s.wrapping_add(n as u32)))
}

pub fn sums_ok(d: &[u8]) -> bool {
	sums(d) == (u32_at(d, d.len() - 8), u32_at(d, d.len() - 4))
}

fn seal(d: &mut [u8]) {
	let (a, b) = sums(d);
	let n = d.len();
	set_u32(d, n - 8, a);
	set_u32(d, n - 4, b);
}

/// What was changed in the first copy of the state goes to the second one too. Only what was edited changes: item counters by u16, wins and "shown" by byte, the rest by u32.
///
/// Изменённое в первой копии состояния — и во вторую. Меняется только то, что правили: счётчики предметов — по u16, победы и «показан» — по байту, остальное — по u32.
pub fn mirror(was: &[u8], d: &mut [u8]) {
	let (items, bytes) = (ITEMS..ITEMS + ITEM_N as usize * 2, WINS..SEEN + ITEM_N as usize / 4);
	let mut o = 0;
	while o < BLOCK {
		let n = if bytes.contains(&o) {
			1
		} else if items.contains(&o) {
			2
		} else {
			4
		};
		if d[o..o + n] != was[o..o + n] {
			d.copy_within(o..o + n, BLOCK + o);
		}
		o += n;
	}
}

/// Recalculate the sums and write (through a temporary file, with a check).
///
/// Пересчитать суммы и записать (через временный файл, с проверкой).
pub fn write(path: &Path, d: &mut [u8]) -> Result<(), String> {
	seal(d);
	let tmp = path.with_extension("tmp");
	std::fs::write(&tmp, &*d).map_err(|e| format!("{}: {e}", tmp.display()))?;
	if read(&tmp)? != d {
		let _ = std::fs::remove_file(&tmp);
		return Err("write check failed: the file does not hold the same data".into());
	}
	std::fs::rename(&tmp, path).map_err(|e| format!("{}: {e}", path.display()))
}

pub fn flag(d: &[u8], n: usize) -> u32 {
	debug_assert!(n < FLAGS_N);
	u32_at(d, FLAGS + n * 4)
}
pub fn set_flag(d: &mut [u8], n: usize, v: u32) {
	debug_assert!(n < FLAGS_N);
	set_u32(d, FLAGS + n * 4, v);
}

/// SF_GAMERANK
///
/// SF_GAMERANK
const DIFFICULTY_FLAG: usize = 404;
/// Difficulties in the order of the game's menu: (value, title).
///
/// Сложности в порядке меню игры: (значение, название).
pub const DIFFICULTY: [(u32, &str); 4] = [(1, "Beginner"), (0, "Normal"), (2, "Hard"), (3, "Infinite")];

pub fn difficulty(d: &[u8]) -> u32 {
	flag(d, DIFFICULTY_FLAG)
}
pub fn set_difficulty(d: &mut [u8], v: u32) {
	set_flag(d, DIFFICULTY_FLAG, v);
}
pub fn difficulty_name(v: u32) -> &'static str {
	DIFFICULTY.iter().find(|x| x.0 == v).map_or("?", |x| x.1)
}

/// SF_HIKITUGI_*: what is carried over to the new playthrough: level, mira, equipment, magic, skills, ratings, food, collection, enemies, shop, shards.
///
/// SF_HIKITUGI_*: что перенесено в новое прохождение — уровень, мира, снаряжение, заклинания, приёмы, оценки, еда, коллекция, враги,
/// магазин, осколки.
const CARRY: std::ops::RangeInclusive<usize> = 545..=555;

pub fn ng_plus(d: &[u8]) -> bool {
	CARRY.into_iter().any(|n| flag(d, n) == 1)
}
pub fn set_ng_plus(d: &mut [u8], on: bool) {
	for n in CARRY {
		set_flag(d, n, on as u32);
	}
}

/// Stats of a level (without equipment, the game adds it itself): HP, STR, DEF, INT. The formulas are from nys.exe.
///
/// Характеристики уровня (без снаряжения — его прибавляет сама игра): HP, STR, DEF, INT. Формулы — из nys.exe.
pub fn growth(level: u32) -> [f32; 4] {
	let p = |e: f32| (level as f64).powf(e as f64) as f32;
	[p(1.1) * 10.0 + 30.0, p(1.2) * 2.75 + 7.5, p(1.2) * 3.0 + 5.0, p(1.18) * 2.6 + 5.0]
}

/// EXP at which a level starts.
///
/// Опыт, с которого начинается уровень.
pub fn exp_of(level: u32) -> u32 {
	if level <= 1 { 0 } else { 3 * (level + 1).pow(3) }
}

pub fn level(d: &[u8]) -> u32 {
	u32_at(d, LEVEL)
}

/// Set the level: HP and stats by the game's formulas, EXP within the level.
///
/// Поставить уровень: HP и характеристики — по формулам игры, опыт — в пределах уровня.
pub fn set_level(d: &mut [u8], l: u32) {
	if l == level(d) {
		return;
	}
	let [hp, str_, def, int] = growth(l);
	set_u32(d, LEVEL, l);
	for (o, v) in [(HP_MAX, hp), (HP, hp), (STR, str_), (DEF, def), (INT, int)] {
		set_f32(d, o, v);
	}
	let e = u32_at(d, EXP);
	if e < exp_of(l) || e >= exp_of(l + 1) {
		set_u32(d, EXP, exp_of(l));
	}
}

/// A whole number as the game shows it.
///
/// Целое число, как его показывает игра.
pub fn shown(v: f32) -> u32 {
	(v + 0.01).floor().max(0.0) as u32
}

/// Kind of an item (item.tbl).
///
/// Вид предмета (item.tbl).
pub mod kind {
	pub const ARTS: i32 = 6;
	pub const DISH: i32 = 126;
	pub const EVENT: i32 = 130;
	pub const FIND: i32 = 131;
	pub const FOOD: i32 = 132;
	pub const RECORD: i32 = 135;
	/// Nayuta's weapon, body, legs, head and arms; Noi's head, body, ornament
	///
	/// оружие, тело, ноги, голова и руки Наюты; голова, тело, украшение Ной
	pub const GEAR: [i32; 7] = [1, 2, 3, 4, 8, 9, 10];
}

#[derive(Clone, Debug, Default)]
pub struct Item {
	pub id: u32,
	pub kind: i32,
	/// icon number (for achievements, the place on the page)
	///
	/// номер значка (у достижений — место на странице)
	pub icon: u32,
	pub name: String,
	pub desc: String,
	/// price; for achievements, points
	///
	/// цена; у достижений — очки
	pub price: i32,
	/// STR, INT, DEF
	///
	/// STR, INT, DEF
	pub stats: [i32; 3],
	/// achievement: how many must be collected
	///
	/// достижение: сколько нужно набрать
	pub goal: u32,
}

impl Item {
	/// The most there can be: one of equipment, key items and shards; for magic it is the count of uses.
	///
	/// Сколько самое большее бывает: снаряжение, важное, осколки — по одному, у заклинаний это счёт применений.
	pub fn max(&self) -> u32 {
		match self.kind {
			kind::ARTS => 9_999,
			0 | 133 | 134 | 136 | 138 | 139 | kind::EVENT => 1,
			k if kind::GEAR.contains(&k) => 1,
			_ => 99,
		}
	}
	/// Limit of the "Set all to" button: one for magic, not 9999 uses.
	///
	/// Предел кнопки «Всё …»: заклинание — одно, а не 9999 применений.
	pub fn all_max(&self) -> u32 {
		if self.kind == kind::ARTS { 1 } else { self.max() }
	}
}

pub fn items(tsv: &str) -> Vec<Item> {
	rows(tsv, 10)
		.filter_map(|c| {
			Some(Item { id: c[0].parse().ok()?, kind: c[1].parse().ok()?, icon: c[2].parse().ok()?, name: c[3].into(), desc: c[4].replace("\\n", "\n"), price: c[5].parse().ok()?, stats: [c[6].parse().ok()?, c[7].parse().ok()?, c[8].parse().ok()?], goal: c[9].parse().ok()? })
		})
		.collect()
}

fn rows(tsv: &str, n: usize) -> impl Iterator<Item = Vec<&str>> {
	tsv.lines().filter(|l| !l.starts_with('#')).map(|l| l.split('\t').collect::<Vec<_>>()).filter(move |c| c.len() >= n)
}

/// Sections of the Items tab, as in the game's menu: (title, groups: heading and kind). The last one has the internal items, shown with the tick.
///
/// Разделы вкладки «Предметы» — как в меню игры: (название, группы: заголовок и вид). Последний — служебные, по галке.
type Tab = (&'static str, &'static [(&'static str, i32)]);
pub const TABS: [Tab; 7] = [
	("Equip", &[("Nayuta — Weapon", 1), ("Nayuta — Head/Arm", 4), ("Nayuta — Body", 2), ("Nayuta — Leg", 3), ("Noi — Head", 8), ("Noi — Body", 9), ("Noi — Accessory", 10)]),
	("Arts", &[("Arts", kind::ARTS)]),
	("Dishes", &[("Dishes", kind::DISH)]),
	("Ingred.", &[("Ingredients", kind::FOOD)]),
	("Collectibles", &[("Collectibles", kind::FIND)]),
	("Event", &[("Event", kind::EVENT), ("Star Fragments", 134)]),
	("Other", &[("Upgrades", 133), ("Bonuses", 136), ("Slots", 138), ("Unlocks", 139), ("Menu", 0)]),
];
/// The section of internal items.
///
/// Раздел служебных предметов.
pub const SERVICE_TAB: usize = 6;

pub fn item_count(d: &[u8], id: u32) -> u32 {
	if id < ITEM_N { u16_at(d, ITEMS + id as usize * 2) } else { 0 }
}

/// The mark "item was shown"; the game doesn't set it for achievements (600–655).
///
/// Пометка «предмет показан»; достижениям (600–655) игра её не ставит.
fn set_seen(d: &mut [u8], id: u32) {
	if (RECORD..RECORD + 56).contains(&id) {
		return;
	}
	let (o, k) = (SEEN + (id >> 2) as usize, (id & 3) * 2);
	if d[o] >> k & 3 == 0 {
		d[o] |= 1 << k;
	}
}

/// Equipment and magic counted by the achievements 623 and 624.
///
/// Снаряжение и заклинания, которые считают достижения 623 и 624.
const GEAR_IDS: [std::ops::Range<u32>; 3] = [0..30, 100..120, 130..180];
const ARTS_IDS: std::ops::Range<u32> = 230..254;

pub fn set_item_count(d: &mut [u8], id: u32, n: u32) {
	if id >= ITEM_N {
		return;
	}
	let n = if n == 0 && worn(d).contains(&id) { 1 } else { n };
	set_progress(d, id, n);
	if n > 0 {
		set_seen(d, id);
	}
	let owned = |d: &[u8], r: std::ops::Range<u32>| r.filter(|&i| item_count(d, i) > 0).count() as u32;
	if GEAR_IDS.iter().any(|r| r.contains(&id)) {
		let n = GEAR_IDS.into_iter().map(|r| owned(d, r)).sum();
		set_progress(d, GEAR_GOAL, n);
	}
	if ARTS_IDS.contains(&id) {
		let n = owned(d, ARTS_IDS);
		set_progress(d, ARTS_GOAL, n);
	}
}

/// An item's number as is: the progress of an achievement that counts what is collected.
///
/// Число предмета как есть: ход достижения, которое считает собранное.
fn set_progress(d: &mut [u8], id: u32, n: u32) {
	set_u16(d, ITEMS + id as usize * 2, n);
}

/// What is worn (item numbers, 0xFFFF: empty): Nayuta: weapon, head and arms, body, legs; Noi: head, body, ornament.
///
/// Надетое (номера предметов, 0xFFFF — пусто): Наюта — оружие, голова и руки, тело, ноги; Ной — голова, тело, украшение.
pub const EQUIP: [(&str, &str, usize, i32); 7] = [
	("Nayuta", "Weapon", 0x1B0, 1),
	("Nayuta", "Head/Arm", 0x1B6, 4),
	("Nayuta", "Body", 0x1AC, 2),
	("Nayuta", "Leg", 0x1AE, 3),
	("Noi", "Head", 0x306, 8),
	("Noi", "Body", 0x2FC, 9),
	("Noi", "Accessory", 0x2FE, 10),
];

pub fn equip(d: &[u8], at: usize) -> Option<u32> {
	Some(u16_at(d, at)).filter(|&v| v != NONE)
}

fn worn(d: &[u8]) -> Vec<u32> {
	EQUIP.iter().filter_map(|e| equip(d, e.2)).collect()
}

/// STR, DEF, INT with equipment, as on the game's screen.
///
/// STR, DEF, INT вместе со снаряжением — как на экране игры.
pub fn totals<'a>(d: &[u8], item: impl Fn(u32) -> Option<&'a Item>) -> [u32; 3] {
	let mut s = [f32_at(d, STR), f32_at(d, DEF), f32_at(d, INT)];
	for it in worn(d).into_iter().filter_map(item) {
		s[0] += it.stats[0] as f32;
		s[1] += it.stats[2] as f32;
		s[2] += it.stats[1] as f32;
	}
	s.map(shown)
}

/// The collection, items 800…927; the flag 2300 + number: given to the museum (1: given, 2: also examined).
///
/// Коллекция — предметы 800…927; флаг 2300 + № — отдано в музей (1 — отдано, 2 — ещё и осмотрено).
pub const FIND: u32 = 800;
pub const FIND_N: u32 = 128;
const FIND_FLAG: usize = 2300;
/// how many are given: in all and by the four halls (32 each)
///
/// сколько отдано: всего и по четырём залам (по 32)
const FINDS: usize = 435;
const HALLS: usize = 461;

pub fn find(d: &[u8], k: u32) -> bool {
	flag(d, FIND_FLAG + k as usize) > 0
}
pub fn finds(d: &[u8]) -> u32 {
	flag(d, FINDS)
}

/// Give to the museum or take back; the halls, the total and the "First-Class Collector" achievement are recalculated.
///
/// Отдать в музей или убрать; пересчитываются залы, общее число и достижение «First-Class Collector».
pub fn set_find(d: &mut [u8], k: u32, on: bool) {
	set_flag(d, FIND_FLAG + k as usize, on as u32);
	for q in 0..4 {
		let n = (q * 32..q * 32 + 32).filter(|&i| find(d, i)).count() as u32;
		set_flag(d, HALLS + q as usize, n);
	}
	let n = (0..FIND_N).filter(|&i| find(d, i)).count() as u32;
	set_flag(d, FINDS, n);
	set_progress(d, FINDS_GOAL, n);
	if on {
		set_seen(d, FIND + k);
	}
}

/// Medals and known recipes: the game's counters.
///
/// Медали и известные рецепты — счётчики игры.
pub fn medals(d: &[u8]) -> u32 {
	flag(d, 432)
}
pub fn dishes(d: &[u8]) -> u32 {
	flag(d, 427)
}

/// An enemy of the journal (Enemy Information).
///
/// Враг журнала (Enemy Information).
#[derive(Clone, Debug, Default)]
pub struct Mon {
	pub area: String,
	pub season: String,
	/// the flag "the page is open"
	///
	/// флаг «страница открыта»
	pub page: usize,
	/// the byte of wins in the save
	///
	/// байт побед в сохранении
	pub no: usize,
	pub model: String,
	pub name: String,
	pub desc: String,
	pub level: i32,
	pub hp: i32,
	pub str: i32,
	pub def: i32,
	pub mira: i32,
	/// drop: item number
	///
	/// добыча — номер предмета
	pub drop: Option<u32>,
}

pub fn mons(tsv: &str) -> Vec<Mon> {
	rows(tsv, 13)
		.filter_map(|c| {
			let n = |k: usize| c[k].parse::<i32>().ok();
			Some(Mon { area: c[0].into(), season: c[1].into(), page: c[2].parse().ok()?, no: c[3].parse().ok()?, model: c[4].into(), name: c[5].into(), desc: c[6].replace("\\n", "\n"), level: n(7)?, hp: n(8)?, str: n(9)?, def: n(10)?, mira: n(11)?, drop: u32::try_from(n(12)?).ok() })
		})
		.collect()
}

pub fn beaten(d: &[u8], no: usize) -> bool {
	d[WINS + no] > 0
}
pub fn beaten_n(d: &[u8]) -> u32 {
	(0..WINS_N).filter(|&i| beaten(d, i)).count() as u32
}

/// Log an enemy in the journal or remove it. `was` is what the save had: the former number of wins and the closed page come back.
///
/// Записать врага в журнал или убрать. `was` — как было в сохранении: прежнее число побед и закрытая страница возвращаются.
pub fn set_beaten(d: &mut [u8], was: &[u8], all: &[Mon], m: &Mon, on: bool) {
	d[WINS + m.no] = if on { was[WINS + m.no].max(1) } else { 0 };
	if on {
		if flag(d, m.page) == 0 {
			set_flag(d, m.page, 1);
		}
	} else if flag(was, m.page) == 0 && !all.iter().any(|x| x.page == m.page && beaten(d, x.no)) {
		set_flag(d, m.page, 0);
	}
	let n = beaten_n(d);
	set_progress(d, FOES_GOAL, n);
}

/// Achievements are the items 600…655: the save has the progress, it is received when the progress reaches the goal.
///
/// Достижения — предметы 600…655: в сохранении ход выполнения, получено — когда дошёл до цели.
pub const RECORD: u32 = 600;
/// Achievements that count what is collected: enemies, equipment, magic, the museum; the last one: how many of the others are received.
///
/// Достижения, которые считают собранное: враги, снаряжение, заклинания, музей; последнее — сколько получено остальных.
pub const FOES_GOAL: u32 = 621;
const GEAR_GOAL: u32 = 623;
const ARTS_GOAL: u32 = 624;
const FINDS_GOAL: u32 = 625;
pub const LAST_GOAL: u32 = 635;

/// Achievements in the order of the game's page.
///
/// Достижения в порядке страницы игры.
pub fn records(items: &[Item]) -> Vec<Item> {
	let mut v: Vec<Item> = items.iter().filter(|it| it.kind == kind::RECORD).cloned().collect();
	v.sort_by_key(|it| it.icon);
	v
}

pub fn achieved(d: &[u8], it: &Item) -> bool {
	item_count(d, it.id) >= it.goal
}

/// The last achievement counts the others received.
///
/// Последнее достижение считает остальные полученные.
pub fn recount_goals(d: &mut [u8], records: &[Item]) {
	if records.iter().any(|x| x.id == LAST_GOAL) {
		let n = records.iter().filter(|x| x.id != LAST_GOAL && achieved(d, x)).count() as u32;
		set_progress(d, LAST_GOAL, n);
	}
}

pub fn set_achieved(d: &mut [u8], records: &[Item], it: &Item, on: bool) {
	set_progress(d, it.id, if on { it.goal } else { 0 });
	if it.id != LAST_GOAL {
		recount_goals(d, records);
	}
}

/// How much is collected, by the same counters the game's achievements use: (title, have, total).
///
/// Сколько собрано — теми же счётчиками, что у достижений игры: (название, есть, всего).
pub fn progress(d: &[u8], items: &[Item], records: &[Item]) -> [(&'static str, u32, u32); 9] {
	let own = |kinds: &[i32]| items.iter().filter(|it| kinds.contains(&it.kind) && item_count(d, it.id) > 0).count() as u32;
	[
		("Achievements", records.iter().filter(|it| achieved(d, it)).count() as u32, records.len() as u32),
		("Medals", medals(d), 180),
		("Quests", item_count(d, 620), 26),
		("Stages", item_count(d, 627), 60),
		("Equipment", own(&kind::GEAR), 80),
		("Arts", own(&[kind::ARTS]), 24),
		("Enemies", item_count(d, FOES_GOAL), 165),
		("Dishes", dishes(d), 60),
		("Collectibles", finds(d), FIND_N),
	]
}

