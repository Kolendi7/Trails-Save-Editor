//! Saves of the Trails in the Sky 1st / 2nd Chapter remakes: reading, editing, writing.
//!
//! 1st: saveNNN\user.dat, one zstd frame, with detail.json and icon0.png next to it.
//! 2nd: saveNNN\savedata, a container: a table of parts {u64 offset, u64 size}; the first is the zstd frame with the save,
//! the second the slot picture, the third the slot description (date, chapter name, place, party, play time).
//! Inside: 0x0 u32, 0x4 u32, 0x8 u32 CRC32 (table 0xEDB88320, initial value = length - 0xC, no final XOR) over the bytes from
//! 0xC to the end (save::checksum). The zstd frame has the size in its header and no checksum.
//! Found from saves and screenshots (Sky 1st save043, Sky 2nd save033).
//!
//! Сохранения ремейков Trails in the Sky 1st / 2nd Chapter: чтение, правка, запись.
//!
//! 1st: saveNNN\user.dat — один кадр zstd, рядом detail.json и icon0.png.
//! 2nd: saveNNN\savedata — контейнер: таблица {u64 смещение, u64 размер} частей; первая — кадр zstd с сохранением,
//! вторая — картинка слота, третья — описание слота (дата, название главы, место, отряд, время игры).
//! Внутри: 0x0 u32, 0x4 u32, 0x8 u32 — CRC32 (таблица 0xEDB88320, начало — длина − 0xC, без
//! финального XOR) по байтам с 0xC до конца (save::checksum). Кадр zstd — с размером в заголовке, без суммы.
//! Найдено по сохранениям и снимкам экрана (Sky 1st save043, Sky 2nd save033).

use std::collections::HashMap;
use std::io::Read;
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Sky {
	First,
	Second,
}

/// Where things are. Sepith, mira and play time are at the same distance from the end of the data in both games.
///
/// Где что лежит. Сепит, мира и время игры — у обеих игр на одном расстоянии от конца данных.
pub struct Profile {
	/// which game
	///
	/// какая игра
	pub game: Sky,
	/// size of the unpacked save; sepith, mira and play time are counted from its end
	///
	/// размер распакованного сохранения; сепит, мира и время игры — от его конца
	pub size: usize,
	/// character records: u32 level, EXP, HP, max HP, EP, max EP, CP, max CP, STR, DEF, ATS, ADF, SPD, ...
	///
	/// записи персонажей: u32 уровень, опыт, HP, макс. HP, EP, макс. EP, CP, макс. CP, STR, DEF, ATS, ADF, SPD, …
	pub chars: usize,
	/// size of one character record
	///
	/// размер одной записи персонажа
	pub char_size: usize,
	/// number of character records
	///
	/// число записей персонажей
	pub char_count: usize,
	/// item count: u16 at items + number x 4
	///
	/// количество предмета: u16 по items + номер × 4
	pub items: usize,
	/// the highest item number
	///
	/// наибольший номер предмета
	pub item_max_id: usize,
	/// script variables (u32 = 0x40000000 | value): Total BP, battles won, enemies defeated
	///
	/// переменные скриптов (u32 = 0x40000000 | число): Total BP, побед в боях, врагов побеждено
	pub bp: usize,
	/// battles won (script variable)
	///
	/// побед в боях (переменная скрипта)
	pub victories: usize,
	/// enemies defeated (script variable)
	///
	/// побеждено врагов (переменная скрипта)
	pub enemies: usize,
	/// quests: 256 records of 80 bytes: flags u16 +10 (4 = completed, 0x100 = was ever active), bonus BP u16 +0x4C
	///
	/// задания: 256 записей по 80 байт: признаки — u16 +10 (4 — выполнено, 0x100 — выполнялось хоть раз), бонус BP — u16 +0x4C
	pub quests: usize,
	/// all quests of t_quest (QuestTitle) and the base BP (+40): (number, BP); those with base 0 too, since they can have a bonus
	///
	/// все задания t_quest (QuestTitle) и база BP (+40): (номер, BP); с базой 0 тоже — у них бывает бонус
	pub quest_bp: &'static [(u16, u8)],
	/// difficulty, a script variable: the index in the difficulties list (like the mark in the slot name)
	///
	/// сложность — переменная скрипта: номер в списке difficulties (как пометка в названии слота)
	pub difficulty: usize,
	/// difficulty names by the value of the difficulty variable
	///
	/// названия сложностей по значению переменной сложности
	pub difficulties: &'static [&'static str],
	/// bracer ranks: name, from which Total BP, and rewards as item numbers, 0 = none (t_quest, QuestRank [20] and [22])
	///
	/// ранги брейсера: название, с какого Total BP и награды — номера предметов, 0 — нет (t_quest, QuestRank [20] и [22])
	pub ranks: &'static [(&'static str, u32, [usize; 2])],
	/// editor tables of the game in data.dat
	///
	/// таблицы редактора этой игры в data.dat
	pub items_tsv: &'static str,
	/// names of the character records in order (the first eight are the main ones; then guests by record number)
	///
	/// имена записей персонажей по порядку (первые восемь — основные; дальше гости — по номеру записи)
	pub names: &'static [&'static str],
	/// known character records: (record number, t_name number). The main ones follow the t_name rows (Tita is the 5th
	/// record but t_name number 6); guests were recognised by their crafts (28xx Anelace, 33xx Kurt and so on)
	///
	/// записи персонажей, которые известны: (номер записи, номер t_name). Основные — как строки t_name (Tita — 5-я
	/// запись, но номер t_name 6), гости узнаны по крафтам (28xx — Anelace, 33xx — Kurt и т. д.)
	pub records: &'static [(usize, u32)],
	/// the other records of the save: temporary companions and residents (record number, t_name number, the game's name): the number is in the record itself, a u32 before the level. The games differ: 122 is Nial in the 1st and Lady Hilda in the 2nd
	///
	/// остальные записи сохранения — временные спутники и жители (номер записи, номер t_name, имя как в игре): номер лежит в самой записи, u32 перед уровнем. Номера у игр разные: 122 — Nial в 1st и Lady Hilda во 2nd
	pub extra: &'static [(usize, u32, &'static str)],
	/// who can be added to the party, which of them are guests and which are hidden (visible with the "Show hidden characters" tick in About); t_name numbers
	///
	/// кого можно добавить в отряд, кто из них гость и кто спрятан — виден с галкой «Показывать скрытых персонажей» в «О программе»; номера t_name
	pub cast: &'static [u32],
	pub guests: &'static [u32],
	pub hidden: &'static [u32],
	/// party line-up: u16 t_name numbers, ending with 0xFFFF; the first four are in battle
	///
	/// состав отряда: u16 номеров t_name, конец — 0xFFFF; первые четверо — в бою
	pub lineup: usize,
	/// in a character record: crafts (16 x u16), quartz (u32 per slot), equipment (weapon, armour, shoes, 2 accessories),
	/// appearance (6 x u32: costume, hair, head...)
	///
	/// в записи персонажа: крафты (16 × u16), кварц (u32 по ячейкам), снаряжение (оружие, броня, обувь, 2 аксессуара),
	/// внешний вид (6 × u32: костюм, волосы, на голову…)
	pub rec_crafts: usize,
	/// quartz in a character record: u32 per slot
	///
	/// кварц в записи персонажа: u32 на ячейку
	pub rec_quartz: usize,
	/// number of quartz slots
	///
	/// число ячеек кварца
	pub quartz_slots: usize,
	/// equipment in a character record
	///
	/// снаряжение в записи персонажа
	pub rec_equip: usize,
	/// appearance in a character record: 6 x u32
	///
	/// внешний вид в записи персонажа: 6 × u32
	pub rec_looks: usize,
}

/// Party line-up: how many places are read/written (the save has room for 80) and how many are in battle.
///
/// Состав отряда: сколько мест читаем/пишем (в сохранении место под 80) и сколько в бою.
pub const LINEUP_MAX: usize = 32;
/// the first places of the line-up are in battle
///
/// первые места состава — в бою
pub const LINEUP_ACTIVE: usize = 4;

/// A guest: marked in the list, or not in the list at all (such a one can only be removed).
///
/// Гость — отмечен в списке или не из списка (такого можно только убрать).
pub fn is_guest(g: &Profile, tid: u32) -> bool {
	g.guests.contains(&tid) || !g.cast.contains(&tid)
}

/// All the character records: (record number, t_name number): the main ones, controlled guests and the others.
///
/// Все записи персонажей: (номер записи, номер t_name) — основные, управляемые гости и остальные.
pub fn all_records(g: &Profile) -> impl Iterator<Item = (usize, u32)> + '_ {
	g.records.iter().copied().chain(g.extra.iter().map(|&(r, t, _)| (r, t)))
}

/// Name by the t_name number in this game.
///
/// Имя по номеру t_name в этой игре.
pub fn who_in(g: &Profile, tid: u32) -> &'static str {
	g.extra.iter().find(|x| x.1 == tid).map_or_else(|| who(tid), |x| x.2)
}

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

/// Weapon class (icon 21 + class; "+" weapons of 2nd: 168 + class) of a character by t_name number.
///
/// Класс оружия (значок 21 + класс; «+»-оружие 2nd — 168 + класс) персонажа по номеру t_name.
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

/// Own weapon class of a 2nd guest (other than the one shared with a main hero): White Nova is Josette's, Vernal Edge Julia's,
/// Basara Mueller's (the table has no owner for the weapons).
///
/// Свой класс оружия гостя 2nd (кроме общего с основным героем): White Nova — Josette, Vernal Edge — Julia,
/// Basara — Mueller (в таблице владельца у оружия нет).
pub fn own_class_owner(class: u32) -> Option<u32> {
	match class {
		11 => Some(106),
		12 => Some(107),
		13 => Some(112),
		_ => None,
	}
}

/// Weapon class by the item's icon.
///
/// Класс оружия по значку предмета.
pub fn class_of_icon(icon: u32) -> Option<u32> {
	match icon {
		21..=41 => Some(icon - 21),
		168..=188 => Some(icon - 168),
		_ => None,
	}
}

/// "DLC set received" flags: a bit per set number (t_dlc +0) 0xA0 bytes before the mira (checked on saves: in 1st
/// bits 1, 3-6, 155-157, 207; in 2nd 105, Free Sample Set). A cleared bit makes the game give the set again (if the DLC is installed in Steam).
///
/// Флаги «набор DLC получен»: бит по номеру набора (t_dlc +0) за 0xA0 байт до миры (сверено по
/// сохранениям: в 1st биты 1, 3–6, 155–157, 207; во 2nd — 105, Free Sample Set). Снятый бит — игра выдаст набор снова
/// (если DLC установлен в Steam).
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

/// DLC set: only its items. 1: the set's items get its amounts (what is already there isn't reduced), 0: their amounts are 0. The "set received" bit is not touched, only the game with the DLC owned sets it. Without the DLC the game doesn't give the set, the editor puts its contents in.
///
/// Набор DLC: только его предметы. 1 — предметы набора получают его количество (больше уже имеющегося не убавляется), 0 — их количество 0. Бит «набор получен» не трогается — его ставит только игра с купленным DLC. Без DLC игра набор не выдаёт — содержимое кладёт редактор.
pub fn set_dlc(g: &Profile, d: &mut [u8], _id: u32, items: &[(usize, u32)], on: bool) {
	for &(it, n) in items {
		if it > g.item_max_id || g.items + it * 4 + 4 > d.len() {
			continue;
		}
		let v = if on { item_count(g, d, it).max(n) } else { 0 };
		set_item_count(g, d, it, v);
	}
}

/// The set is received: the game marked it (the bit) or all its items are in the inventory (the editor put them there).
///
/// Набор получен: отметила игра (бит) или все его предметы в инвентаре (положил редактор).
pub fn dlc_received(g: &Profile, d: &[u8], id: u32, items: &[(usize, u32)]) -> bool {
	dlc_opened(g, d, id) || (!items.is_empty() && items.iter().all(|&(it, n)| it <= g.item_max_id && g.items + it * 4 + 4 <= d.len() && item_count(g, d, it) >= n))
}

pub fn record_of(g: &Profile, tid: u32) -> Option<usize> {
	all_records(g).find(|r| r.1 == tid).map(|r| r.0)
}

pub fn rec_at(g: &Profile, rec: usize) -> usize {
	g.chars + rec * g.char_size
}

/// A character who isn't there yet by the story: their record has level and HP 0, in the game they are "dead" and outside battle the game over screen comes at once. So the level `lv` is set with its EXP and the stats they would have in the game (`growth`). 13 residents have no t_status row in the game, they get 200 of each.
///
/// Персонаж, которого по сюжету ещё нет: в его записи уровень и HP 0 — в игре он «мёртв», и вне боя сразу экран проигрыша. Ставим уровень `lv`, опыт этого уровня и параметры, какие были бы у него в игре (`growth`). У 13 жителей строки t_status в игре нет — им по 200.
pub fn join(g: &Profile, d: &mut [u8], tid: u32, lv: u32) {
	let Some(rec) = record_of(g, tid) else { return };
	let at = rec_at(g, rec);
	if at + 17 * 4 > d.len() {
		return;
	}
	if let Some(w) = crate::growth::parse(table(&format!("{}_growth.tsv", key(g.game)))).iter().find(|w| w.id == tid) {
		crate::growth::set_level(d, at, &crate::growth::Fields { ep: 16 }, w, lv);
		return;
	}
	set_u32(d, at, lv);
	set_u32(d, at + 4, crate::growth::exp_at(lv, 1.0));
	for k in 2..13 {
		set_u32(d, at + k * 4, 200);
	}
}

pub fn lineup(g: &Profile, d: &[u8]) -> Vec<u32> {
	(0..LINEUP_MAX).map(|i| u16::from_le_bytes([d[g.lineup + i * 2], d[g.lineup + i * 2 + 1]])).take_while(|&v| v != 0xFFFF).map(u32::from).collect()
}

/// Write the line-up: the remaining places are 0xFFFF.
///
/// Записать состав: остаток мест — 0xFFFF.
pub fn set_lineup(g: &Profile, d: &mut [u8], ids: &[u32]) {
	for i in 0..LINEUP_MAX {
		let v = ids.get(i).map_or(0xFFFF, |&x| x as u16);
		d[g.lineup + i * 2..g.lineup + i * 2 + 2].copy_from_slice(&v.to_le_bytes());
	}
}

/// Crafts of a record (t_skill numbers), without empty ones.
///
/// Крафты записи (номера t_skill), без пустых.
pub fn crafts(g: &Profile, d: &[u8], rec: usize) -> Vec<u32> {
	let o = rec_at(g, rec) + g.rec_crafts;
	(0..16).map(|i| u16::from_le_bytes([d[o + i * 2], d[o + i * 2 + 1]]) as u32).filter(|&c| c != 0 && c != 0xFFFF).collect()
}

/// Trails in the Sky 1st Chapter.
///
/// Trails in the Sky 1st Chapter.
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
	extra: &[(8, 122, "Nial"), (9, 123, "Dorothy"), (10, 10007, "Luke"), (11, 10005, "Pat"), (12, 10058, "Mine Chief Garton"), (13, 10507, "Hart"), (14, 116, "Professor Alba"), (15, 146, "Jill"), (16, 10073, "Orvid"), (17, 131, "Professor Russell"), (18, 12083, "Sister Ellen"), (19, 126, "Lila"), (20, 121, "Lady Hilda"), (21, 11506, "Antoine")],
	cast: &[0, 1, 2, 3, 4, 6, 5, 7, 101, 100],
	guests: &[101, 100],
	hidden: &[101, 100],
	lineup: 0x41454,
	rec_crafts: 360,
	rec_quartz: 552,
	quartz_slots: 6,
	rec_equip: 600,
	rec_looks: 620,
};

/// Trails in the Sky 2nd Chapter.
///
/// Trails in the Sky 2nd Chapter.
pub static SKY2: Profile = Profile {
	game: Sky::Second,
	size: 0x20BD50,
	chars: 0x114594,
	char_size: 672,
	char_count: 40,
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
	extra: &[(8, 123, "Nial"), (9, 124, "Dorothy"), (10, 10007, "Luke"), (11, 10005, "Pat"), (12, 10058, "Mine Chief Garton"), (13, 10507, "Hart"), (15, 147, "Jill"), (16, 10073, "Orvid"), (17, 132, "Professor Russell"), (18, 12083, "Sister Ellen"), (19, 127, "Lila"), (20, 122, "Lady Hilda"), (21, 11506, "Antoine"), (28, 11002, "Jimmy"), (29, 158, "Renne"), (30, 104, "Don"), (31, 105, "Kyle"), (32, 10071, "Milano"), (33, 10061, "Bones"), (34, 10063, "Pilm"), (35, 10064, "Heine"), (36, 11081, "Mick"), (37, 165, "Estelle (chr5344)"), (38, 121, "Duke Dunan"), (39, 110, "Butler Phillip")],
	cast: &[0, 1, 2, 3, 4, 6, 5, 7, 101, 106, 119, 107, 112, 100, 104, 105],
	guests: &[100, 104, 105],
	hidden: &[100, 104, 105],
	lineup: 0x51454,
	rec_crafts: 360,
	rec_quartz: 552,
	quartz_slots: 7,
	rec_equip: 608,
	rec_looks: 628,
};

impl Profile {
	/// sepith: 7 x u32 (earth, water, fire, wind, time, space, mirage) and Sepith Mass
	///
	/// сепит: 7 × u32 (земля, вода, огонь, ветер, время, пространство, мираж) и Sepith Mass
	pub fn sepith(&self) -> usize {
		self.size - 0x730
	}
	pub fn mira(&self) -> usize {
		self.sepith() + 0x20
	}
	/// casino medals (u32), right after the mira, 2nd only. Checked on all 64 saves: 0 in all without the Medal Pouch item (90),
	/// with it 1818 / 3080 / 4080; 1st has no casino
	///
	/// медали казино (u32), сразу за мира — только 2nd. Сверено по всем 64 сохранениям: 0 у всех без предмета
	/// Medal Pouch (90), с ним — 1818 / 3080 / 4080; в 1st казино нет
	pub fn medals(&self) -> Option<usize> {
		(self.game == Sky::Second).then(|| self.sepith() + 0x24)
	}
	/// play time, seconds (f64)
	///
	/// время игры, секунды (f64)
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

/// Enemy journal and achievements (found on 57 saves of 1st and the saves of 2nd):
/// journal: `log + int2 x 4`: u16 "recorded" (1) + u16 level when recorded; achievements: a byte at `ach + number`:
/// 0 none, 1 completed (the player claims the reward in the game), 3 claimed; condition counters are script variables
/// `counters + (type - 50) x 4` (0x40000000 | value), 51 = enemies recorded.
///
/// Журнал врагов и достижения (найдено по 57 сохранениям 1st и сохранениям 2nd):
/// журнал — `log + int2 × 4`: u16 «записан» (1) + u16 уровень при записи; достижения — байт `ach + номер`:
/// 0 нет, 1 выполнено (игрок забирает награду в игре), 3 забрано; счётчики условий — переменные скриптов
/// `counters + (тип − 50) × 4` (0x40000000 | число), 51 — записано врагов.
pub struct Notes {
	/// enemy journal: 4 bytes per enemy
	///
	/// журнал врагов: 4 байта на врага
	pub log: usize,
	/// achievements: a byte per achievement number
	///
	/// достижения: байт на номер достижения
	pub ach: usize,
	/// achievement condition counters (script variables)
	///
	/// счётчики условий достижений (переменные скриптов)
	pub counters: usize,
}

/// condition type of the first counter
///
/// тип условия первого счётчика
pub const FIRST_TYPE: u32 = 50;
/// condition type "enemies recorded"
///
/// тип условия «записано врагов»
pub const MONS_TYPE: u32 = 51;

pub fn notes(g: &Profile) -> Notes {
	match g.game {
		Sky::First => Notes { log: 0x1F2628, ach: 0x1F3658, counters: 0x410D4 },
		Sky::Second => Notes { log: 0x209950, ach: 0x20B3A0, counters: 0x510D4 },
	}
}

/// A journal entry (t_notemenu NoteMonsRecordData): int2 number, region, name and level from t_status.
///
/// Запись журнала (t_notemenu NoteMonsRecordData): номер int2, регион, имя и уровень из t_status.
pub struct Mon {
	pub id: usize,
	pub group: u32,
	pub group_name: String,
	pub name: String,
	pub level: u32,
	/// note from the game's journal (Notes; only Sky has them)
	///
	/// заметка из журнала игры (Notes; есть только в Sky)
	pub notes: String,
	/// as on the Enemy List card: elements (%), statuses (0 = no effect), dropped items (number, chance %)
	///
	/// как в карточке Enemy List: стихии (%), статусы (0 — не действует), выпадающие предметы (номер, шанс %)
	pub elems: Vec<(String, i32)>,
	pub stats: Vec<(String, i32)>,
	pub drops: Vec<(usize, u32)>,
	/// sepith on victory: Earth ... Mirage, Sepith Mass (Sky 1st; empty = not in the table)
	///
	/// сепит при победе: Earth … Mirage, Sepith Mass (Sky 1st; пусто — нет в таблице)
	pub sepith: Vec<u32>,
	/// ACC and EVA (+%), as in the game's Parameters; None = not in the table
	///
	/// ACC и EVA (+%), как в Parameters игры; None — нет в таблице
	pub acc_eva: Option<(i32, i32)>,
	/// it is on the game's Enemies screen
	///
	/// есть на экране Enemies игры
	pub shown: bool,
	/// the game records it in the journal (it counts for "record all")
	///
	/// игра записывает его в журнал (считается в «записать всех»)
	pub logs: bool,
}

/// "Name:value,Name:value" from the monster table.
///
/// «Имя:число,Имя:число» из таблицы монстров.
fn pairs<T: std::str::FromStr>(s: Option<&&str>) -> Vec<(String, T)> {
	s.map_or(Vec::new(), |s| s.split(',').filter_map(|x| x.rsplit_once(':')).filter_map(|(a, b)| Some((a.to_string(), b.parse().ok()?))).collect())
}

/// Journal list from <game>_mons.tsv; "hidden": 1 = not taken, 2 = shown without an entry, 3 = recorded without being shown.
///
/// Список журнала из <игра>_mons.tsv; «скрыт»: 1 — не берётся, 2 — показывается без записи, 3 — записывается без показа.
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

/// A journal enemy from <game>_enemy.tsv: list icon, bar, t_status stats (base and growth per level).
///
/// Враг журнала из <игра>_enemy.tsv: значок списка, полоска, характеристики t_status (основа и рост за уровень).
pub struct Enemy {
	/// icon cell (at_<name>) in the enemy atlas; None = no icon
	///
	/// клетка значка (at_<имя>) в атласе врагов; None — значка нет
	pub cell: Option<u32>,
	/// the red bar by the icon in the game's list
	///
	/// красная полоска у значка в списке игры
	pub boss: bool,
	pub unit: String,
	hp: (f32, f32),
	stun: u32,
	/// STR, DEF, ATS, ADF, SPD, EXP
	///
	/// STR, DEF, ATS, ADF, SPD, EXP
	p: [(f32, f32); 6],
	pub sepith: Vec<u32>,
}

/// Journal enemies by entry number.
///
/// Враги журнала по номеру записи.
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

/// Difficulty multipliers from t_btlsys (<game>_btl.tsv).
///
/// Множители сложности из t_btlsys (<игра>_btl.tsv).
#[derive(Default)]
pub struct Battle {
	/// difficulty -> HP, SPD (%)
	///
	/// сложность → HP, SPD (%)
	turn: HashMap<u32, [u32; 2]>,
	/// (difficulty, None = all the others; level) -> HP, STR, ATS, SPD (%)
	///
	/// (сложность, None — все остальные; уровень) → HP, STR, ATS, SPD (%)
	adj: HashMap<(Option<u32>, u32), [u32; 4]>,
	/// (enemy, difficulty) -> its own HP and SPD instead of turn
	///
	/// (враг, сложность) → свои HP и SPD вместо turn
	own: HashMap<(String, u32), [u32; 2]>,
	/// enemy -> story flag and level bonus, in table order
	///
	/// враг → флаг сюжета и прибавка к уровню, по порядку таблицы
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

/// Story flag: bits in a row from address 0xC (found on 60 and 64 saves of the two games).
///
/// Флаг сюжета: биты подряд с адреса 0xC (найдено по 60 и 64 сохранениям обеих игр).
pub fn story_flag(d: &[u8], f: usize) -> bool {
	d.get(0xC + f / 8).is_some_and(|b| b >> (f % 8) & 1 == 1)
}

/// "This is New Game+": set in all the slots with carried-over data and in no ordinary one. Next to it: +1: "levels carried over" (with it the game doesn't set the level of those who join the party), +4: "stronger enemies", chosen when New Game+ starts; the tick doesn't touch them.
///
/// «Это новая игра+»: стоит во всех слотах с перенесёнными данными и ни в одном обычном. Рядом: +1 — «уровни перенесены» (с ним игра не ставит уровень тем, кто приходит в отряд), +4 — «враги сильнее», это выбирают при начале новой игры+; их галка не трогает.
fn ng_flag(g: &Profile) -> usize {
	match g.game {
		Sky::First => 304,
		Sky::Second => 404,
	}
}

pub fn ng_plus(g: &Profile, d: &[u8]) -> bool {
	story_flag(d, ng_flag(g))
}
pub fn set_ng_plus(g: &Profile, d: &mut [u8], on: bool) {
	let f = ng_flag(g);
	if let Some(b) = d.get_mut(0xC + f / 8) {
		let m = 1u8 << (f % 8);
		*b = if on { *b | m } else { *b & !m };
	}
}

/// Enemy level bonus as the story goes on: the first set flag of its list.
///
/// Прибавка к уровню врага по ходу сюжета: первый поставленный флаг его списка.
pub fn level_add(b: &Battle, unit: &str, d: &[u8]) -> u32 {
	b.level.get(unit).and_then(|v| v.iter().find(|x| story_flag(d, x.0))).map_or(0, |x| x.1)
}

/// Numbers of the enemy card, as on the game's Enemies screen.
///
/// Числа карточки врага, как на экране Enemies игры.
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

/// The game's calculation (checked against 655 of its screens on Nightmare and 23 on Very Easy...Hard): base + the integer
/// part of growth*level (f32), each percentage with the fraction dropped.
///
/// Расчёт игры (сверен с 655 её экранами Nightmare и с 23 на Very Easy…Hard): основа + целая часть роста·уровень (f32),
/// каждый процент — с отбрасыванием дроби.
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

/// Achievement (t_achievement).
///
/// Достижение (t_achievement).
pub struct Ach {
	pub id: usize,
	pub cat: u32,
	pub cat_name: String,
	pub kind: u32,
	pub goal: u32,
	pub name: String,
	pub desc: String,
	/// rewards: item number and how many (Sky 2nd can have two)
	///
	/// награды: номер предмета и сколько (у Sky 2nd бывает две)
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

/// New Game+: the enemies are 50 levels higher (75 in Sky 2nd) and the game writes the level with this addition to the journal, which is how it is recognised. It is a separate setting of New Game+ (flag 308 in the 1st, 408 in the 2nd, chosen when it starts), the editor doesn't change it.
///
/// Новая игра+: враги на 50 уровней выше (в Sky 2nd на 75), и игра пишет в журнал уровень с этой прибавкой — по нему и узнаём. Это своя настройка новой игры+ (флаг 308 у 1st и 408 у 2nd, выбирается при её начале), редактор её не меняет.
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

/// Level when recorded.
///
/// Уровень при записи.
pub fn mon_level(g: &Profile, d: &[u8], id: usize) -> u16 {
	let o = notes(g).log + id * 4 + 2;
	u16::from_le_bytes([d[o], d[o + 1]])
}

/// Mark an enemy: u16 1 and the level from the game's table (+50 in New Game+; a recorded one is never lowered); unmarking clears it.
///
/// Отметить врага: u16 1 и уровень из таблицы игры (+50 в новой игре+; уже записанный не понижается); снять — обнуляется.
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

/// Condition counter (None = the type is outside the variable array).
///
/// Счётчик условия (None — тип вне массива переменных).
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

/// After editing the journal: counter = entries; achievements reached are completed (the reward is claimed in the game),
/// and those whose goal was reached before the edit (`before` entries) and is not now are "in progress" again, claimed ones
/// included. The others are left alone: in New Game+ the journal can start over while the rewards are already claimed.
///
/// После правки журнала: счётчик = записям; достижения, до которых дотянули, — выполнены (награду забирают в игре),
/// а те, чья цель была набрана до правки (`before` записей) и теперь нет, — снова «в процессе», в том числе забранные.
/// Остальные не трогаются: в новой игре+ журнал может начаться заново при забранных наградах.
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

/// A script variable: an integer is stored as 0x40000000 | value (the low 30 bits).
///
/// Переменная скрипта: целое хранится как 0x40000000 | число (младшие 30 бит).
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

/// Whether there are completed quests; otherwise there is nowhere to put BP.
///
/// Есть ли выполненные задания — иначе BP раскладывать некуда.
pub fn any_quest_done(g: &Profile, d: &[u8]) -> bool {
	g.quest_bp.iter().any(|q| quest_done(g, d, q.0 as usize))
}

/// Total BP as the game counts it (sora_2nd.exe 0x428CD0, sora_1st.exe 0x356B40): over the completed quests, the base from
/// t_quest and the bonus from the record. The variable `bp` usually equals it (111 of 121 slots) but lags until a report at the guild.
///
/// Total BP, как считает игра (sora_2nd.exe 0x428CD0, sora_1st.exe 0x356B40): по выполненным заданиям база из t_quest и бонус
/// из записи. Переменная `bp` обычно равна ему (111 из 121 слота), но отстаёт до отчёта в гильдии.
pub fn total_bp(g: &Profile, d: &[u8]) -> u32 {
	g.quest_bp.iter().filter(|q| quest_done(g, d, q.0 as usize)).map(|q| q.1 as u32 + u16_at(d, quest_bonus_at(g, q.0 as usize)) as u32).sum()
}

/// Set Total BP: the difference goes to the bonuses of the completed quests, the variable gets the same number. Without
/// completed quests nothing changes. Returns what came out.
///
/// Задать Total BP: разница уходит в бонусы выполненных заданий, переменная — тем же числом. Без выполненных заданий ничего
/// не меняет. Возвращает, что получилось.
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

/// "Requests Completed" of the bracer notebook: the game counts quests with the flags 0x100 (was ever completed) and 4 (in
/// this playthrough). 0x100 alone is the counter of the "Complete N quests" achievement (checked on 121 slots, 3 on the Sky 2nd screen).
///
/// «Requests Completed» книжки брейсера: игра считает задания с признаками 0x100 (выполнялось хоть раз) и 4 (в этом
/// прохождении). Один 0x100 — счётчик достижения «Complete N quests» (сверено на 121 слоте, 3 — на экране Sky 2nd).
pub fn requests_done(g: &Profile, d: &[u8]) -> usize {
	(0..256).map(|i| g.quests + i * 80 + 10).filter(|&o| u16::from_le_bytes([d[o], d[o + 1]]) & 0x104 == 0x104).count()
}

/// Set the count; a new item is marked as obtained (bit 1 after the count), as the game does; without it the item
/// shows "???".
///
/// Задать количество; новый предмет помечается полученным (бит 1 за количеством), как делает игра — без него у
/// предмета «???».
pub fn set_item_count(g: &Profile, d: &mut [u8], id: usize, n: u32) {
	let o = g.items + id * 4;
	d[o..o + 2].copy_from_slice(&(n.min(u16::MAX as u32) as u16).to_le_bytes());
	if n > 0 {
		d[o + 2] |= 1;
	}
}

/// The save file in the slot folder.
///
/// Файл сохранения в папке слота.
pub fn save_file(g: Sky, slot: &Path) -> PathBuf {
	slot.join(match g {
		Sky::First => "user.dat",
		Sky::Second => "savedata",
	})
}

/// Editor table by file name, e.g. "sky1_items.tsv": from data.dat next to the program ("tables/..."), otherwise from the
/// source folder (for local builds and tests). The tables are not built into the exe: they hold the games' texts.
///
/// Таблица редактора по имени файла «sky1_items.tsv»: из data.dat рядом с программой («tables/…»), а если там нет — из
/// папки исходников (сборка у себя и тесты). В exe таблицы не вшиваются: в них тексты игр.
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

/// Prefix of the game's table names.
///
/// Начало имён таблиц игры.
pub fn key(g: Sky) -> &'static str {
	match g {
		Sky::First => "sky1",
		Sky::Second => "sky2",
	}
}

/// A save read from disk: the data and (for 2nd) the other parts of the container.
///
/// Сохранение, прочитанное с диска: данные и (для 2nd) остальные части контейнера.
pub struct Loaded {
	pub data: Vec<u8>,
	/// 2nd: the container parts after the first one (picture, description), written back as they were
	///
	/// 2nd: части контейнера после первой (картинка, описание) — записываются обратно как были
	pub rest: Vec<Vec<u8>>,
}

fn unzstd(z: &[u8]) -> Result<Vec<u8>, String> {
	let mut d = Vec::new();
	let mut r = ruzstd::decoding::StreamingDecoder::new(z).map_err(|e| e.to_string())?;
	r.read_to_end(&mut d).map_err(|e| e.to_string())?;
	Ok(d)
}

/// Parts of the 2nd container. Header: {u64 offset, u64 size} of each part, only the offset for the last one (it runs
/// to the end of the file); the first part starts right after the header, so its offset = the header length.
/// Example (save033): 0x28, 0x11D05 | 0x11D2D, 0xEAFD | 0x2082A: three parts, a 40-byte header.
///
/// Части контейнера 2nd. Заголовок: {u64 смещение, u64 размер} каждой части, у последней — только смещение (она
/// до конца файла); первая часть начинается сразу за заголовком, так что её смещение = длина заголовка.
/// Пример (save033): 0x28, 0x11D05 | 0x11D2D, 0xEAFD | 0x2082A — три части, заголовок 40 байт.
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

/// Write: the sum, compression as the game does it, for 2nd the container with the previous parts. Through a temporary file and with a check.
///
/// Записать: сумма, сжатие как у игры, для 2nd — контейнер с прежними частями. Через временный файл и с проверкой.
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

/// Slot description for the list: title, place, play time. 1st: detail.json, 2nd: the third part of the container.
///
/// Описание слота для списка: заголовок, место, время игры. 1st — detail.json, 2nd — третья часть контейнера.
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

