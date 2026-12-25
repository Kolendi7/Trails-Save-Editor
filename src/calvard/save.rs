//! Saves of the Calvard games (user.dat in a saveNNN folder): reading, editing, writing with the checksum.
//! The format was found by taking saves and kuro.exe apart.
//!
//! user.dat is one zstd frame. Inside, for Trails through Daybreak (PC 1.4), 1,639,344 bytes: 0x0 u32 = 1, 0x4 u32 = 1,
//! 0x8 u32 = checksum: CRC32 (table 0xEDB88320) with the initial value 0x1903A4 (the size of the data after the field) and no
//! final XOR, over the bytes from 0xC to the end (kuro.exe, function RVA 0x1E7430). Without the right sum the game says
//! "corrupted". The game expects the zstd frame with the content size in the header (FHD 0xA0) and without a zstd checksum.
//!
//! Сохранения игр Калварда (user.dat в папке saveNNN): чтение, правка, запись с контрольной суммой.
//! Формат найден разбором сохранений и kuro.exe.
//!
//! user.dat — один кадр zstd. Внутри у Trails through Daybreak (PC 1.4) 1 639 344 байт: 0x0 u32 = 1, 0x4 u32 = 1,
//! 0x8 u32 — контрольная сумма: CRC32 (таблица 0xEDB88320) с начальным значением 0x1903A4 (размер данных после поля) и без
//! финального XOR, по байтам с 0xC до конца (kuro.exe, функция RVA 0x1E7430). Без верной суммы игра пишет «corrupted».
//! Кадр zstd игра ждёт с размером содержимого в заголовке (FHD 0xA0) и без контрольной суммы zstd.

use std::io::Read;
use std::path::Path;

/// Editor table (items, names, skills, kinds, DLC, quartz lines) by file name, e.g. "db1_items.tsv":
/// from data.dat next to the program ("tables/..."), otherwise from the source folder (for local builds and tests).
/// The tables are not built into the exe: they hold the games' texts and go only into the release's data.dat. Not found = an empty string.
///
/// Таблица редактора (предметы, имена, навыки, виды, DLC, линии кварца) по имени файла «db1_items.tsv»:
/// из data.dat рядом с программой («tables/…»), а если там нет — из папки исходников (сборка у себя и тесты).
/// В exe таблицы не вшиваются: в них тексты игр, они идут только в data.dat релиза. Нет нигде — пустая строка.
pub fn table(name: &str) -> &'static str {
	use std::collections::HashMap;
	use std::sync::{Mutex, OnceLock};
	if let Some(t) = crate::pack::text(&format!("tables/{name}")) {
		return t;
	}
	static DEV: OnceLock<Mutex<HashMap<String, &'static str>>> = OnceLock::new();
	let mut m = DEV.get_or_init(|| Mutex::new(HashMap::new())).lock().unwrap();
	m.entry(name.to_string())
		.or_insert_with(|| {
			let p = Path::new(env!("CARGO_MANIFEST_DIR")).join("src").join("calvard_save").join(name);
			Box::leak(std::fs::read_to_string(p).unwrap_or_default().into_boxed_str())
		})
}

/// Size of an unpacked Daybreak save.
///
/// Размер распакованного сохранения Daybreak.
pub const DB1_SIZE: usize = 0x1903B0;

/// Where things are in a Daybreak save.
///
/// Где что лежит в сохранении Daybreak.
pub mod db1 {
	/// character records of 1000 bytes: u32 level, u32 EXP, u32 HP, u32 max HP, EP, max EP, CP, max CP, stats...
	///
	/// записи персонажей по 1000 байт: u32 уровень, u32 опыт, u32 HP, u32 макс. HP, EP, макс. EP, CP, макс. CP, характеристики…
	pub const CHARS: usize = 0x9BCE0;
	/// size of one character record, bytes
	///
	/// размер одной записи персонажа, байт
	pub const CHAR_SIZE: usize = 1000;
	/// number of character records
	///
	/// число записей персонажей
	pub const CHAR_COUNT: usize = 21;
	/// item count: the byte at ITEMS + number x 4 (the second byte holds internal flags)
	///
	/// количество предмета — байт по адресу ITEMS + номер × 4 (второй байт — служебные флаги)
	pub const ITEMS: usize = 0xB7068;
	/// the highest item number of the game (t_item)
	///
	/// наибольший номер предмета игры (t_item)
	pub const ITEM_MAX_ID: usize = 4503;
	/// sepith: 8 x u32 (earth, water, fire, wind, time, space, mirage, the eighth as in the main menu)
	///
	/// сепит: 8 × u32 (земля, вода, огонь, ветер, время, пространство, иллюзия, восьмой — как в главном меню)
	pub const SEPITH: usize = 0x190178;
	/// mira (u32)
	///
	/// мира (u32)
	pub const MIRA: usize = 0x190198;
	/// play time, seconds (f64)
	///
	/// время игры, секунды (f64)
	pub const PLAYTIME: usize = 0x1901A8;
	/// party line-up: up to 64 x u16 t_name numbers, ending with 0xFFFF; the first four are in battle,
	/// then the reserve, guests at the end (checked: save077 has Elaine fourth, save078 has Yin fourth)
	///
	/// состав отряда (Line-up): до 64 × u16 номеров t_name, конец — 0xFFFF; первые четверо — в бою,
	/// дальше запас, в конце гости (сверено: save077 — Elaine четвёртая, save078 — Yin четвёртая)
	pub const LINEUP: usize = 0x1154C;
	/// places in the line-up list
	///
	/// мест в списке состава
	pub const LINEUP_MAX: usize = 64;
	/// the first places of the line-up are in battle
	///
	/// первые места состава — в бою
	pub const LINEUP_ACTIVE: usize = 4;
	/// the equipped weapon (u16) in a character record: its owner (t_item +4) tells who this is
	///
	/// надетое оружие (u16) в записи персонажа: его владелец (t_item +4) — кто это
	pub const CHAR_WEAPON: usize = 672;
	/// characters by record (t_name number): found from the owner of the crafts and weapons, the same in all 98 saves; from 8 on, guests:
	/// Zin, Kincaid, Walter, Cao, Kurogane, Elaine, Fie, Rixia, Shizuna, Lucrezia, Sherid, Naje; 20 is Van/Grendel
	///
	/// персонажи по записям (номер в t_name): по владельцу крафтов и оружия, одинаково во всех 98 сохранениях; с 8 — гости:
	/// Zin, Kincaid, Walter, Cao, Kurogane, Elaine, Fie, Rixia, Shizuna, Lucrezia, Sherid, Naje; 20 — Van/Grendel
	pub const RECORD_CHR: [Option<u32>; 21] = [
		Some(0), Some(1), Some(2), Some(3), Some(6), Some(4), Some(10), Some(5), Some(8), Some(9), Some(7), Some(107), Some(13), Some(11), Some(63), Some(62),
		Some(12), Some(14), Some(108), Some(112), Some(15),
	];
	/// quests (a copy of the game's table, kuro.exe 0x2EEEAA): the record of id is 80 bytes at QUESTS + id*80,
	/// +0x0A flags (0x04 = completed), +0x4C bonus SP (u16); Total SP = sum over the completed ones (base + bonus)
	///
	/// задания (копия таблицы игры, kuro.exe 0x2EEEAA): запись id — 80 байт с QUESTS + id*80,
	/// +0x0A флаги (0x04 — выполнено), +0x4C бонус SP (u16); Total SP = Σ по выполненным (база + бонус)
	pub const QUESTS: usize = 0x18AB70;
	/// number of quest records
	///
	/// число записей заданий
	pub const QUEST_COUNT: usize = 256;
	/// base SP of the quests (t_quest, QuestTitle +40): (id, SP)
	///
	/// базовые SP заданий (t_quest, QuestTitle +40): (id, SP)
	pub const QUEST_SP: [(u16, u8); 73] = [
		(1, 4), (2, 4), (3, 4), (4, 3), (5, 3), (6, 5), (7, 4), (20, 4), (21, 3), (22, 5), (23, 4), (24, 4), (25, 4), (26, 4), (27, 3), (28, 3), (30, 4),
		(40, 4), (41, 4), (42, 4), (43, 5), (44, 4), (45, 4), (46, 3), (47, 4), (48, 4), (49, 3), (50, 4), (51, 4), (52, 4), (60, 3), (61, 4), (62, 4),
		(63, 3), (64, 4), (65, 4), (66, 3), (67, 4), (69, 4), (70, 4), (72, 4), (73, 4), (75, 5), (76, 4), (80, 3), (81, 4), (82, 5), (85, 3), (86, 4),
		(87, 3), (88, 3), (89, 4), (90, 4), (91, 4), (100, 4), (101, 5), (102, 5), (103, 5), (105, 5), (106, 4), (107, 5), (108, 4), (151, 4), (153, 6),
		(156, 8), (157, 4), (160, 10), (164, 12), (166, 5), (168, 9), (169, 4), (171, 15), (174, 5),
	];
	/// office rank by Total SP (t_quest, QuestRank)
	///
	/// ранг офиса по Total SP (t_quest, QuestRank)
	pub const RANKS: [(&str, u32); 15] = [("E", 0), ("E+", 5), ("E++", 20), ("D", 40), ("D+", 60), ("D++", 80), ("C", 110), ("C+", 140), ("C++", 170), ("B", 200), ("B+", 230), ("B++", 260), ("A", 290), ("AA", 320), ("AAA", 350)];
	/// rank rewards: two item numbers per rank, 0 = none
	///
	/// награды рангов: два номера предметов на ранг, 0 — нет
	pub const RANK_REWARDS: [[usize; 2]; 15] = [[0, 0], [3750, 0], [1759, 0], [703, 0], [3406, 15], [1761, 0], [4060, 0], [280, 15], [1760, 0], [3416, 16], [3315, 16], [3960, 0], [1219, 0], [1018, 0], [1763, 0]];
	/// L.G.C.: Law, Gray, Chaos as u32, points in the low 30 bits. Checked on 74 saves: the levels by threshold
	/// match the game's levels (achievement counters 0x110D4..). 0x11130 used to be here: those are the counters of
	/// "gifts / topics / Onyx forging", not L.G.C.
	///
	/// L.G.C.: Law, Gray, Chaos — u32, очки в младших 30 битах. Сверено по 74 сохранениям: уровни по порогам
	/// совпадают с уровнями игры (счётчики достижений 0x110D4..). Раньше здесь было 0x11130 — это счётчики
	/// «подарки / темы / ковка Onyx», а не L.G.C.
	pub const LGC: usize = 0x11044;
	/// point thresholds for levels 0-5 (t_connect.tbl, LGCParam: type 14 Law, 15 Gray, 16 Chaos)
	///
	/// пороги очков по уровням 0–5 (t_connect.tbl, LGCParam: тип 14 Law, 15 Gray, 16 Chaos)
	pub const LGC_STEPS: [[u32; 6]; 3] = [[0, 10, 30, 60, 90, 120], [0, 8, 25, 50, 75, 100], [0, 5, 15, 30, 45, 75]];
	/// who can be put in the party (t_name number, record): the eight main characters and the guests the player controls:
	/// Elaine, Shizuna, Yin (Rixia), Van/Grendel (records checked by weapon in save077/078/033)
	///
	/// кого можно поставить в отряд (номер t_name, запись): восемь основных и гости, которыми управляет игрок —
	/// Elaine, Shizuna, Yin (Rixia), Van/Grendel (записи сверены по оружию в save077/078/033)
	pub const ADDABLE: [(u32, usize); 12] = [(0, 0), (1, 1), (2, 2), (3, 3), (6, 4), (4, 5), (10, 6), (5, 7), (11, 13), (12, 16), (62, 15), (15, 20)];
	/// fields of a character record (u32 in order): level, EXP, HP, max HP, EP, max EP, CP, max CP, stats
	/// (checked against the Status screen: Van's 115 SPD, 36 AGL, 68 DEX, 18 MOV are in exactly this order in the record)
	///
	/// поля записи персонажа (u32 по порядку): уровень, опыт, HP, макс. HP, EP, макс. EP, CP, макс. CP, характеристики
	/// (сверено с экраном Status: у Van 115 SPD, 36 AGL, 68 DEX, 18 MOV — именно в таком порядке в записи)
	pub const STATS: [&str; 8] = ["STR", "DEF", "ATS", "ADF", "SPD", "AGL", "DEX", "MOV"];
	/// portraits (t_name number -> PNG) and the item icon atlas (a 21x21 grid of 48 pixels) in data.dat
	///
	/// портреты (номер t_name → PNG) и атлас значков предметов (сетка 21×21 по 48 точек) в data.dat
	pub const FACES: &str = "Daybreak-1/faces.bin";
	/// item icon atlas in data.dat
	///
	/// атлас значков предметов в data.dat
	pub const ICONS: &str = "Daybreak-1/icons.png";
	/// editor tables in data.dat (tables/...)
	///
	/// таблицы редактора в data.dat (tables/…)
	pub const ITEMS_TSV: &str = "db1_items.tsv";
	pub const NAMES_TSV: &str = "db1_names.tsv";
	pub const SKILLS_TSV: &str = "db1_skills.tsv";
	/// in a character record: crafts, 16 x u16 from +340 (t_skill numbers, 0 = empty)
	///
	/// в записи персонажа: крафты — 16 × u16 с +340 (номера t_skill, 0 — пусто)
	pub const CHAR_CRAFTS: usize = 340;
	/// craft places in a character record
	///
	/// мест под крафты в записи персонажа
	pub const CHAR_CRAFT_SLOTS: usize = 16;
	/// equipment: 6 x u32 from +672 (item number): Main, Sub, Armor, Shoes, Slot 1, Slot 2
	///
	/// снаряжение — 6 × u32 с +672 (номер предмета): Main, Sub, Armor, Shoes, Slot 1, Slot 2
	pub const CHAR_EQUIP: usize = 672;
	/// names of the 6 equipment places, in record order
	///
	/// названия 6 мест снаряжения в порядке записи
	pub const EQUIP_SLOTS: [&str; 6] = ["Main", "Sub", "Armor", "Shoes", "Slot 1", "Slot 2"];
	/// what the game recalculates itself (u32 at an offset in the record), checked against the Status screen (Van, save085):
	/// RNG +64, Attack (physical attack / defence) +72/+76, Arts (attack / defence) +80/+84, ACC +92, EVA +96, AEV +100, CRT +104 (%)
	///
	/// что игра пересчитывает сама (u32 по смещению в записи), сверено с экраном Status (Van, save085):
	/// RNG +64, Attack (физ. атака / защита) +72/+76, Arts (атака / защита) +80/+84, ACC +92, EVA +96, AEV +100, CRT +104 (%)
	pub const CHAR_DERIVED: [(&str, usize, &str); 9] = [
		("Attack", 72, ""),
		("Attack DEF", 76, ""),
		("Arts", 80, ""),
		("Arts DEF", 84, ""),
		("ACC", 92, "%"),
		("CRT", 104, "%"),
		("EVA", 96, "%"),
		("AEV", 100, "%"),
		("RNG", 64, ""),
	];
}

/// Where things are in a Daybreak II save (checked on save080 against the game's screens).
///
/// Где что лежит в сохранении Daybreak II (Kuro2, сверено по save080 с экранами игры).
pub mod db2 {
	/// size of an unpacked Daybreak II save
	///
	/// размер распакованного сохранения Daybreak II
	pub const SIZE: usize = 0x271918;
	/// character records of 1132 bytes; the fields up to +104 are as in Daybreak
	///
	/// записи персонажей по 1132 байта; поля до +104 — как в Daybreak
	pub const CHARS: usize = 0x17762C;
	/// size of one character record, bytes
	///
	/// размер одной записи персонажа, байт
	pub const CHAR_SIZE: usize = 1132;
	/// number of character records
	///
	/// число записей персонажей
	pub const CHAR_COUNT: usize = 26;
	/// count: u16 at ITEMS + number x 4 (it can be above 255), byte +2 holds flags
	///
	/// количество — u16 по ITEMS + номер × 4 (бывает больше 255), байт +2 — флаги
	pub const ITEMS: usize = 0x196AD8;
	/// the highest item number of the game (t_item)
	///
	/// наибольший номер предмета игры (t_item)
	pub const ITEM_MAX_ID: usize = 4940;
	/// sepith: 8 x u32
	///
	/// сепит: 8 × u32
	pub const SEPITH: usize = 0x270CB8;
	/// mira (u32)
	///
	/// мира (u32)
	pub const MIRA: usize = 0x270CD8;
	/// S-Token (u32), right after the mira
	///
	/// S-Token (u32), сразу за мирой
	pub const S_TOKEN: usize = 0x270CDC;
	/// play time, seconds (f64)
	///
	/// время игры, секунды (f64)
	pub const PLAYTIME: usize = 0x270CF0;
	/// party line-up of party 0 (see party_sel for the others)
	///
	/// состав отряда 0 (остальные — см. party_sel)
	pub const LINEUP: usize = 0x41874;
	/// equipment: 6 x u32 from +800; quartz: 6 x u32 from +672
	///
	/// снаряжение — 6 × u32 с +800; кварц — 6 × u32 с +672
	pub const CHAR_EQUIP: usize = 800;
	/// crafts as the game shows them (with upgrades: Magna Slash II, Raging Buster χ...): 16 x u16 from +468;
	/// EX Chain (502) comes first, the game does not list it under CRAFT. From +340, the learned base crafts (8 bytes each: number, 0, 15, 0)
	///
	/// крафты, как их показывает игра (с улучшениями: Magna Slash II, Raging Buster χ…) — 16 × u16 с +468;
	/// первым стоит EX Chain (502), игра его в CRAFT не выводит. С +340 — изученные базовые (по 8 байт: номер, 0, 15, 0)
	pub const CHAR_CRAFTS: usize = 468;
	/// quests: 256 records of 80 bytes, as in Daybreak
	///
	/// задания: 256 записей по 80 байт, как в Daybreak
	pub const QUESTS: usize = 0x26B1F0;
	/// addition to Total SP beyond the quests (u32, low 30 bits; tested in the game: 75 -> 10 turned 260 into 195)
	///
	/// прибавка к Total SP сверх заданий (u32, младшие 30 бит; проверено в игре: 75 → 10 дало 260 → 195)
	pub const SP_EXTRA: usize = 0x4109C;
	/// L.G.C.: Law, Gray, Chaos as script variables (u32, value in the low 30 bits)
	///
	/// L.G.C.: Law, Gray, Chaos — переменные скриптов (u32, значение в младших 30 битах)
	pub const LGC: usize = 0x41044;
	/// thresholds of levels 3-6 (t_connect LGCParam: type 14 Law, 15 Gray, 16 Chaos)
	///
	/// пороги уровней 3–6 (t_connect LGCParam: тип 14 Law, 15 Gray, 16 Chaos)
	pub const LGC_STEPS: [&[u32]; 3] = [&[0, 20, 40, 60], &[0, 16, 32, 48], &[0, 10, 20, 30]];
	/// office ranks: name and the Total SP it starts from
	///
	/// ранги офиса: название и с какого Total SP
	pub const RANKS: [(&str, u32); 15] = [("E", 0), ("E+", 5), ("E++", 15), ("D", 30), ("D+", 50), ("D++", 75), ("C", 100), ("C+", 125), ("C++", 150), ("B", 180), ("B+", 210), ("B++", 240), ("A", 270), ("AA", 300), ("AAA", 330)];
	/// rank rewards: two item numbers per rank, 0 = none
	///
	/// награды рангов: два номера предметов на ранг, 0 — нет
	pub const RANK_REWARDS: [[usize; 2]; 15] = [[0, 0], [3750, 0], [1759, 0], [3640, 15], [3850, 0], [1761, 0], [3643, 15], [4060, 0], [1760, 0], [3318, 16], [3960, 0], [3646, 16], [1227, 0], [1027, 0], [1763, 0]];
	/// base SP of the quests (t_quest QuestTitle +40)
	///
	/// базовые SP заданий (t_quest QuestTitle +40)
	pub const QUEST_SP: [(u16, u8); 51] = [
		(151, 4), (152, 4), (153, 6), (154, 5), (155, 3), (178, 5), (156, 8), (179, 15), (184, 9), (159, 5), (180, 6), (183, 12), (161, 12), (162, 12),
		(181, 15), (1, 2), (2, 3), (10, 2), (11, 2), (12, 2), (13, 2), (16, 2), (14, 3), (15, 3), (17, 4), (20, 2), (21, 2), (22, 2), (23, 2), (27, 2),
		(24, 3), (25, 1), (28, 3), (26, 3), (29, 3), (30, 4), (32, 4), (31, 2), (33, 5), (40, 4), (44, 4), (45, 4), (41, 4), (46, 4), (42, 4), (47, 4),
		(43, 4), (48, 4), (50, 4), (51, 4), (52, 4),
	];
	/// whose record it is (t_name number), by the weapon: 17: Grendel, 18–24: guests controlled by the game; 25: Bracer Xiaoling
	///
	/// кто в записи (номер t_name) — по оружию: 17 — Grendel, 18–24 — гости под управлением игры; 25 — Bracer Xiaoling
	pub const RECORD_CHR: [Option<u32>; 26] = [
		Some(0), Some(1), Some(2), Some(3), Some(6), Some(4), Some(10), Some(11), Some(9), Some(19), Some(12), Some(17), Some(18), Some(151), Some(152), Some(8),
		Some(63), Some(15), Some(7), Some(14), Some(149), Some(13), Some(159), Some(158), Some(104), Some(5350),
	];
	/// whom the game puts in the party (t_name number, record), as in Party Lineup
	///
	/// кого игра ставит в отряд (номер t_name, запись) — как в Party Lineup
	pub const ADDABLE: [(u32, usize); 17] = [(0, 0), (1, 1), (2, 2), (3, 3), (6, 4), (4, 5), (10, 6), (11, 7), (9, 8), (19, 9), (12, 10), (17, 11), (18, 12), (151, 13), (152, 14), (8, 15), (63, 16)];
	/// portraits and item icons in data.dat
	///
	/// портреты и значки предметов в data.dat
	pub const FACES: &str = "Daybreak-2/faces.bin";
	pub const ICONS: &str = "Daybreak-2/icons.png";
	/// editor tables in data.dat (tables/...)
	///
	/// таблицы редактора в data.dat (tables/…)
	pub const ITEMS_TSV: &str = "db2_items.tsv";
	pub const NAMES_TSV: &str = "db2_names.tsv";
	pub const SKILLS_TSV: &str = "db2_skills.tsv";
}

/// Where things are in a Trails beyond the Horizon save (checked on save060 against the game's screens).
///
/// Где что лежит в сохранении Horizon (Kai, сверено по save060 с экранами игры).
pub mod hz {
	/// size of an unpacked Horizon save
	///
	/// размер распакованного сохранения Horizon
	pub const SIZE: usize = 0x298C18;
	/// records of 1252 bytes; a field is inserted after HP (+16), everything from EP on is 4 bytes further than in Daybreak / Daybreak II
	///
	/// записи по 1252 байта; после HP вставлено поле (+16), всё от EP и дальше — на 4 байта дальше, чем в Daybreak / Daybreak II
	pub const CHARS: usize = 0x197398;
	/// size of one character record, bytes
	///
	/// размер одной записи персонажа, байт
	pub const CHAR_SIZE: usize = 1252;
	/// number of character records
	///
	/// число записей персонажей
	pub const CHAR_COUNT: usize = 62;
	/// item counts: u16 at ITEMS + number x 4, byte +2 holds flags
	///
	/// количество предметов: u16 по ITEMS + номер × 4, байт +2 — флаги
	pub const ITEMS: usize = 0x1BB4B0;
	/// the highest item number of the game (t_item)
	///
	/// наибольший номер предмета игры (t_item)
	pub const ITEM_MAX_ID: usize = 4921;
	/// sepith: 8 x u32
	///
	/// сепит: 8 × u32
	pub const SEPITH: usize = 0x297960;
	/// mira (u32)
	///
	/// мира (u32)
	pub const MIRA: usize = 0x297980;
	/// G-Tokens
	///
	/// G-Tokens
	pub const G_TOKEN: usize = 0x297984;
	/// casino tokens (Tokens), right after G-Tokens; checked on save080...084 (100...500)
	///
	/// жетоны казино (Tokens) — сразу за G-Tokens; сверено по save080…084 (100…500)
	pub const CASINO: usize = 0x297988;
	/// play time, seconds (f64)
	///
	/// время игры, секунды (f64)
	pub const PLAYTIME: usize = 0x297998;
	/// party line-up of party 0 (see party_sel for the others)
	///
	/// состав отряда 0 (остальные — см. party_sel)
	pub const LINEUP: usize = 0x43194;
	/// equipment: 6 x u32 from +920
	///
	/// снаряжение — 6 × u32 с +920
	pub const CHAR_EQUIP: usize = 920;
	/// crafts as in the game (with upgrades): 16 x u16 from +588; from +396, 12 bytes each: number, level, EXP
	///
	/// крафты как в игре (с улучшениями) — 16 × u16 с +588; с +396 — по 12 байт: номер, уровень, опыт
	pub const CHAR_CRAFTS: usize = 588;
	/// quests: 256 records of 80 bytes
	///
	/// задания: 256 записей по 80 байт
	pub const QUESTS: usize = 0x290798;
	/// addition to Total SP beyond the quests (script variable)
	///
	/// прибавка к Total SP сверх заданий (переменная скрипта)
	pub const SP_EXTRA: usize = 0x4209C;
	/// L.G.C.: Law, Gray, Chaos as script variables
	///
	/// L.G.C.: Law, Gray, Chaos — переменные скриптов
	pub const LGC: usize = 0x42044;
	/// thresholds of levels 0-5 (t_connect LGCParam)
	///
	/// пороги уровней 0–5 (t_connect LGCParam)
	pub const LGC_STEPS: [&[u32]; 3] = [&[0, 12, 24, 36, 48, 72], &[0, 12, 24, 36, 48, 72], &[0, 10, 20, 30, 45, 60]];
	/// office ranks: name and the Total SP it starts from
	///
	/// ранги офиса: название и с какого Total SP
	pub const RANKS: [(&str, u32); 15] = [("E", 0), ("E+", 25), ("E++", 50), ("D", 75), ("D+", 100), ("D++", 125), ("C", 150), ("C+", 175), ("C++", 200), ("B", 230), ("B+", 260), ("B++", 290), ("A", 320), ("AA", 350), ("AAA", 385)];
	/// rank rewards: two item numbers per rank, 0 = none
	///
	/// награды рангов: два номера предметов на ранг, 0 — нет
	pub const RANK_REWARDS: [[usize; 2]; 15] = [[0, 0], [4150, 0], [1741, 0], [3647, 15], [4250, 0], [1746, 0], [3649, 15], [3960, 0], [1743, 0], [3319, 16], [4361, 0], [3652, 16], [1236, 0], [1036, 0], [1748, 0]];
	/// base SP of the quests (t_quest QuestTitle, 80 bytes, +48); without the quests whose chapter is 0xFFFF (+26), Domain Bounty 57, 59, 62, 64:
	/// the game does not count their SP (tested in the game: only rewards 51-65 -> 34 SP, not 47)
	///
	/// базовые SP заданий (t_quest QuestTitle 80 байт, +48); без заданий с главой 0xFFFF (+26) — Domain Bounty 57, 59, 62, 64:
	/// игра их SP не считает (проверено в игре: только награды 51–65 → 34 SP, а не 47)
	pub const QUEST_SP: [(u16, u8); 79] = [
		(151, 4), (153, 3), (154, 2), (155, 1), (156, 3), (157, 3), (158, 1), (159, 4), (160, 2), (161, 5), (162, 6), (171, 5), (173, 5), (166, 5), (167, 3),
		(168, 3), (169, 1), (170, 3), (175, 3), (163, 5), (164, 7), (165, 9), (182, 5), (183, 5), (178, 4), (179, 3), (180, 2), (181, 5), (186, 5), (187, 8),
		(176, 4), (177, 7), (184, 8), (185, 12), (1, 3), (2, 2), (51, 3), (3, 1), (4, 2), (5, 2), (6, 2), (52, 3), (7, 2), (8, 3), (9, 2), (10, 2), (11, 2),
		(12, 3), (54, 3), (13, 2), (14, 4), (15, 3), (16, 2), (17, 2), (19, 2), (20, 2), (58, 3), (21, 2), (22, 2), (23, 2), (24, 3), (25, 2), (26, 2), (60, 4),
		(27, 2), (28, 3), (29, 4), (30, 2), (31, 3), (32, 4), (33, 4), (34, 2), (65, 3), (35, 1), (53, 3), (55, 3), (56, 3), (61, 3),
		(63, 3),
	];
	/// whose record it is (by the weapon): 8: Grendel, 26–31 and 33–38: guests and NPCs; 31: Senator Ryan, 33: Mint the Mechanic, 38: Bracer
	/// Regina; 59–61: the combat machines Tyrfing S, Tyrfing X and AF Excalibur (the number is in the record itself, u32 before the level)
	///
	/// кто в записи (по оружию): 8 — Grendel, 26–31 и 33–38 — гости и NPC; 31 — Senator Ryan, 33 — Mint the Mechanic, 38 — Bracer Regina;
	/// 59–61 — боевые машины Tyrfing S, Tyrfing X и AF Excalibur (номер лежит в самой записи, u32 перед уровнем)
	pub const RECORD_CHR: [Option<u32>; 62] = [
		Some(0), Some(1), Some(2), Some(3), Some(6), Some(4), Some(10), Some(5), Some(15), Some(8), Some(11), Some(9), Some(17), Some(18), Some(20), Some(21),
		Some(22), Some(24), Some(23), Some(63), Some(62), Some(19), Some(12), Some(152), Some(151), Some(159), Some(7), Some(104), Some(14), Some(149), Some(160),
		Some(5850), Some(169), Some(183), Some(106), Some(173), Some(119), Some(107), Some(5258), None,
		None, None, None, None, None, None, None, None, None, None, None, None, None, None, None, None, None, None, None,
		Some(98), Some(99), Some(97),
	];
	/// those the game puts in the party (t_name number, record), as in Party Lineup. Towa (169) and Lapis (173) are not there: in all the saves they have the mark 262, an Extra seat, they can't be put in battle
	///
	/// кого игра ставит в отряд (номер t_name, запись) — как в Party Lineup. Towa (169) и Lapis (173) — нет: у них во всех сохранениях отметка 262 — место Extra, в бой их не поставить
	pub const ADDABLE: [(u32, usize); 24] = [
		(0, 0), (3, 3), (11, 10), (12, 22), (4, 5), (10, 6), (6, 4), (20, 14), (21, 15), (22, 16), (17, 12), (18, 13), (24, 17), (23, 18), (151, 24), (152, 23),
		(63, 19), (8, 9), (5, 7), (62, 20), (1, 1), (19, 21), (2, 2), (159, 25),
	];
	/// portraits and item icons in data.dat
	///
	/// портреты и значки предметов в data.dat
	pub const FACES: &str = "Horizon/faces.bin";
	pub const ICONS: &str = "Horizon/icons.png";
	/// editor tables in data.dat (tables/...)
	///
	/// таблицы редактора в data.dat (tables/…)
	pub const ITEMS_TSV: &str = "hz_items.tsv";
	pub const NAMES_TSV: &str = "hz_names.tsv";
	pub const SKILLS_TSV: &str = "hz_skills.tsv";
}

/// Everything in which the games differ for the editor: addresses in the save, the game's tables, inventory sections.
///
/// Всё, чем игры различаются для редактора: адреса в сохранении, таблицы игры, разделы инвентаря.
pub struct Profile {
	/// folder in the icons (Daybreak-1, Daybreak-2)
	///
	/// папка в «Значках» (Daybreak-1, Daybreak-2)
	pub dir: &'static str,
	/// size of the unpacked save; it tells the games apart
	///
	/// размер распакованного сохранения — по нему различаются игры
	pub size: usize,
	/// start of the character records
	///
	/// начало записей персонажей
	pub chars: usize,
	/// size of one character record
	///
	/// размер одной записи персонажа
	pub char_size: usize,
	/// number of character records
	///
	/// число записей персонажей
	pub char_count: usize,
	/// start of the item counts (4 bytes per item number)
	///
	/// начало количеств предметов (4 байта на номер предмета)
	pub items: usize,
	/// the highest item number
	///
	/// наибольший номер предмета
	pub item_max_id: usize,
	/// item count: u16 (Daybreak II) or a byte (Daybreak)
	///
	/// количество предмета — u16 (DB2) или байт (DB1)
	pub item_u16: bool,
	/// sepith: 8 x u32
	///
	/// сепит: 8 × u32
	pub sepith: usize,
	/// mira (u32); the DLC flags are 0xA0 bytes before it
	///
	/// мира (u32); за 0xA0 байт до неё — флаги DLC
	pub mira: usize,
	/// S-Token / G-Tokens (u32); None = the game has none
	///
	/// S-Token / G-Tokens (u32); None — в игре нет
	pub s_token: Option<usize>,
	/// casino tokens (Tokens); found only in Horizon so far
	///
	/// жетоны казино (Tokens); пока найдены только в Horizon
	pub casino: Option<usize>,
	/// what this currency is called in the game (S-Token in Daybreak II, G-Tokens in Horizon)
	///
	/// как называется эта валюта в игре (S-Token в DB2, G-Tokens в Horizon)
	pub token_name: &'static str,
	/// shift of the record fields from EP on (Horizon: +4, a new field before EP)
	///
	/// сдвиг полей записи от EP и дальше (Horizon: +4, перед EP новое поле)
	pub stat_shift: usize,
	/// play time, seconds (f64)
	///
	/// время игры, секунды (f64)
	pub playtime: usize,
	/// party line-up: u16 t_name numbers up to 0xFFFF
	///
	/// состав отряда: u16 номера t_name до 0xFFFF
	pub lineup: usize,
	/// a party member's mark after the list: 1 byte (DB1, DB2) or u32 (Horizon), see `seat_flag`
	///
	/// отметка участника отряда за списком: 1 байт (DB1, DB2) или u32 (Horizon) — см. `seat_flag`
	pub lineup_flag: usize,
	/// DB2, Horizon: there are several parties: (where the number of the current one is, u32; start of the parties; step); party = start + number * step.
	/// Horizon (11): 0: Van, 1: Rean, 2: Kevin, 8: Grim Garten (0x43194), 9 and 10: apparently Grim Garten of Rean's and Kevin's routes.
	/// DB2 (5): 0: ordinary, 4: 0x41874. None: one party at `lineup`
	///
	/// DB2, Horizon: отрядов несколько — (где номер текущего u32, начало отрядов, шаг); отряд = начало + номер × шаг. Horizon (11): 0 — Van,
	/// 1 — Rean, 2 — Kevin, 8 — Grim Garten (0x43194), 9 и 10 — похоже, Grim Garten путей Rean и Kevin. DB2 (5): 0 — обычный,
	/// 4 — 0x41874. None — один отряд по `lineup`
	pub party_sel: Option<(usize, usize, usize)>,
	/// difficulty: the battle one as u32 (0 Very Easy ... 4 Nightmare), 4 bytes before it the field one (1 Easy, 2 Normal, 3 Hard);
	/// checked on saves written at each difficulty (Daybreak save115-119, Daybreak II save105-109, Horizon save080-084)
	///
	/// сложность: боевая u32 (0 Very Easy … 4 Nightmare), на 4 байта раньше — на поле (1 Easy, 2 Normal, 3 Hard);
	/// сверено по сохранениям, записанным на каждой сложности (DB1 save115–119, DB2 save105–109, Horizon save080–084)
	pub difficulty: usize,
	/// equipment in a character record: 6 x u32 from this offset
	///
	/// снаряжение в записи персонажа: 6 × u32 с этого смещения
	pub equip: usize,
	/// crafts in a character record: u16 numbers from this offset
	///
	/// крафты в записи персонажа: u16 номера с этого смещения
	pub crafts: usize,
	/// craft levels (Daybreak II, Horizon): start of the entries in a character record, step, where the level (u16) is; the u16 number is at the start
	///
	/// уровни крафтов (DB2, Horizon): начало записей в записи персонажа, шаг, где уровень (u16) — номер u16 в начале
	pub craft_lv: Option<(usize, usize, usize)>,
	/// step of a craft entry and how many places
	///
	/// шаг записи крафта и сколько мест
	pub craft_step: usize,
	/// how many craft places
	///
	/// сколько мест под крафты
	pub craft_slots: usize,
	/// quest records (80 bytes each)
	///
	/// записи заданий (по 80 байт)
	pub quests: usize,
	/// base SP of each quest (from t_quest)
	///
	/// базовые SP каждого задания (из t_quest)
	pub quest_sp: &'static [(u16, u8)],
	/// addition to Total SP beyond the quests; None = Daybreak has none
	///
	/// прибавка к Total SP сверх заданий; None — в Daybreak нет
	pub sp_extra: Option<usize>,
	/// office ranks: name and the Total SP it starts from
	///
	/// ранги офиса: название и с какого Total SP
	pub ranks: &'static [(&'static str, u32)],
	/// rank rewards in order: item numbers, 0 = none (t_quest, QuestRank [20] and [22])
	///
	/// награды рангов по порядку: номера предметов, 0 — нет (t_quest, QuestRank [20] и [22])
	pub rank_rewards: &'static [[usize; 2]],
	/// L.G.C.: three script variables Law, Gray, Chaos
	///
	/// L.G.C.: три переменные скрипта Law, Gray, Chaos
	pub lgc: usize,
	/// L.G.C. level thresholds and the number of the first level (Daybreak 0-5, Daybreak II 3-6)
	///
	/// пороги уровней L.G.C. и номер первого уровня (DB1 0–5, DB2 3–6)
	pub lgc_steps: [&'static [u32]; 3],
	/// number of the first L.G.C. level
	///
	/// номер первого уровня L.G.C.
	pub lgc_first: usize,
	/// level digits in the alignment_chart texture: the area (x, y, w, h) and the order of the digits in it
	///
	/// цифры уровня в текстуре alignment_chart: область (x, y, w, h) и порядок цифр в ней
	pub lgc_digits: ([f32; 4], &'static str),
	/// whose each character record is by default (t_name number)
	///
	/// чья по умолчанию каждая запись персонажа (номер t_name)
	pub record_chr: &'static [Option<u32>],
	/// who can be put in the party: (t_name number, record)
	///
	/// кого можно поставить в отряд: (номер t_name, запись)
	pub addable: &'static [(u32, usize)],
	/// who can be added to the party (t_name numbers, in order), which of them are guests and which are hidden (visible with the "Show hidden characters" tick in About)
	///
	/// кого можно добавить в отряд (номера t_name, по порядку), кто из них гость и кто спрятан — виден с галкой «Показывать скрытых персонажей» в «О программе»
	pub cast: &'static [u32],
	pub guests: &'static [u32],
	pub cast_hidden: &'static [u32],
	/// portraits (faces.bin) in data.dat
	///
	/// портреты (faces.bin) в data.dat
	pub faces: &'static str,
	/// item icon atlas in data.dat
	///
	/// атлас значков предметов в data.dat
	pub icons: &'static str,
	/// tables are file names; the text is read with table() (they are not built into the exe: this is the games' data)
	///
	/// таблицы — имена файлов; текст — через table() (в exe они не вшиты: это данные игр)
	pub items_tsv: &'static str,
	/// editor tables of the game in data.dat
	///
	/// таблицы редактора этой игры в data.dat
	pub names_tsv: &'static str,
	pub skills_tsv: &'static str,
	/// item kind names and DLC sets (t_item ItemKindParam2, t_dlc)
	///
	/// названия видов предметов и наборы DLC (t_item ItemKindParam2, t_dlc)
	pub kinds_tsv: &'static str,
	pub dlc_tsv: &'static str,
	/// quartz lines from t_quartz_line: the element of each slot and the number of slots in the line (qlines)
	///
	/// линии кварца из t_quartz_line: стихия каждой ячейки и число ячеек в линии (qlines)
	pub qline_tsv: &'static str,
	/// inventory tabs as in the game
	///
	/// вкладки инвентаря, как в игре
	pub tabs: &'static [&'static str],
	/// items the game cannot handle (selecting one makes the character disappear and the game crash)
	///
	/// предметы, которые игра не переносит (выбрать — персонаж пропадает, игра вылетает)
	pub hidden: &'static [usize],
}

/// Trails through Daybreak.
///
/// Trails through Daybreak.
pub static DB1: Profile = Profile {
	dir: "Daybreak-1",
	size: DB1_SIZE,
	chars: db1::CHARS,
	char_size: db1::CHAR_SIZE,
	char_count: db1::CHAR_COUNT,
	items: db1::ITEMS,
	item_max_id: db1::ITEM_MAX_ID,
	item_u16: false,
	sepith: db1::SEPITH,
	mira: db1::MIRA,
	s_token: None,
	casino: None,
	token_name: "",
	stat_shift: 0,
	playtime: db1::PLAYTIME,
	lineup: db1::LINEUP,
	lineup_flag: 1,
	party_sel: None,
	difficulty: 0x11038,
	equip: db1::CHAR_EQUIP,
	crafts: db1::CHAR_CRAFTS,
	craft_lv: None,
	craft_step: 2,
	craft_slots: db1::CHAR_CRAFT_SLOTS,
	quests: db1::QUESTS,
	quest_sp: &db1::QUEST_SP,
	sp_extra: None,
	ranks: &db1::RANKS,
	rank_rewards: &db1::RANK_REWARDS,
	lgc: db1::LGC,
	lgc_steps: [&db1::LGC_STEPS[0], &db1::LGC_STEPS[1], &db1::LGC_STEPS[2]],
	lgc_first: 0,
	lgc_digits: ([339.0, 114.0, 218.0, 56.0], "123450"),
	record_chr: &db1::RECORD_CHR,
	addable: &db1::ADDABLE,
	cast: &[0, 1, 2, 3, 6, 4, 10, 5, 11, 12, 62, 15, 9, 107, 13, 14, 7, 8, 63],
	guests: &[7, 8, 9, 13, 14, 15, 63, 107],
	cast_hidden: &[7, 8, 9, 13, 14, 15, 63, 107],
	faces: db1::FACES,
	icons: db1::ICONS,
	items_tsv: db1::ITEMS_TSV,
	names_tsv: db1::NAMES_TSV,
	skills_tsv: db1::SKILLS_TSV,
	kinds_tsv: "db1_kinds.tsv",
	dlc_tsv: "db1_dlc.tsv",
	qline_tsv: "db1_qline.tsv",
	tabs: &TABS,
	hidden: &[2603, 2614],
};

/// Trails through Daybreak II.
///
/// Trails through Daybreak II.
pub static DB2: Profile = Profile {
	dir: "Daybreak-2",
	size: db2::SIZE,
	chars: db2::CHARS,
	char_size: db2::CHAR_SIZE,
	char_count: db2::CHAR_COUNT,
	items: db2::ITEMS,
	item_max_id: db2::ITEM_MAX_ID,
	item_u16: true,
	sepith: db2::SEPITH,
	mira: db2::MIRA,
	s_token: Some(db2::S_TOKEN),
	casino: None,
	token_name: "S-Token",
	stat_shift: 0,
	playtime: db2::PLAYTIME,
	lineup: db2::LINEUP,
	lineup_flag: 1,
	party_sel: Some((0x41934, 0x41554, 0xC8)),
	difficulty: 0x41038,
	equip: db2::CHAR_EQUIP,
	crafts: db2::CHAR_CRAFTS,
	craft_lv: Some((340, 8, 4)),
	craft_step: 2,
	craft_slots: 16,
	quests: db2::QUESTS,
	quest_sp: &db2::QUEST_SP,
	sp_extra: Some(db2::SP_EXTRA),
	ranks: &db2::RANKS,
	rank_rewards: &db2::RANK_REWARDS,
	lgc: db2::LGC,
	lgc_steps: db2::LGC_STEPS,
	lgc_first: 3,
	lgc_digits: ([690.0, 618.0, 324.0, 56.0], "012345678"),
	record_chr: &db2::RECORD_CHR,
	addable: &db2::ADDABLE,
	cast: &[0, 1, 2, 3, 6, 4, 10, 11, 9, 19, 12, 17, 18, 151, 152, 8, 63, 149, 15, 7, 14, 13],
	guests: &[7, 13, 14],
	cast_hidden: &[7, 13, 14, 15],
	faces: db2::FACES,
	icons: db2::ICONS,
	items_tsv: db2::ITEMS_TSV,
	names_tsv: db2::NAMES_TSV,
	skills_tsv: db2::SKILLS_TSV,
	kinds_tsv: "db2_kinds.tsv",
	dlc_tsv: "db2_dlc.tsv",
	qline_tsv: "db2_qline.tsv",
	tabs: &TABS_DB2,
	hidden: &[],
};

/// Trails beyond the Horizon.
///
/// Trails beyond the Horizon.
pub static HZ: Profile = Profile {
	dir: "Horizon",
	size: hz::SIZE,
	chars: hz::CHARS,
	char_size: hz::CHAR_SIZE,
	char_count: hz::CHAR_COUNT,
	items: hz::ITEMS,
	item_max_id: hz::ITEM_MAX_ID,
	item_u16: true,
	sepith: hz::SEPITH,
	mira: hz::MIRA,
	s_token: Some(hz::G_TOKEN),
	casino: Some(hz::CASINO),
	token_name: "G-Tokens",
	stat_shift: 4,
	playtime: hz::PLAYTIME,
	lineup: hz::LINEUP,
	lineup_flag: 4,
	party_sel: Some((0x43624, 0x42554, 0x188)),
	difficulty: 0x42038,
	equip: hz::CHAR_EQUIP,
	crafts: hz::CHAR_CRAFTS,
	craft_lv: Some((396, 12, 4)),
	craft_step: 2,
	craft_slots: 16,
	quests: hz::QUESTS,
	quest_sp: &hz::QUEST_SP,
	sp_extra: Some(hz::SP_EXTRA),
	ranks: &hz::RANKS,
	rank_rewards: &hz::RANK_REWARDS,
	lgc: hz::LGC,
	lgc_steps: hz::LGC_STEPS,
	lgc_first: 0,
	lgc_digits: ([690.0, 618.0, 324.0, 56.0], "012345678"),
	record_chr: &hz::RECORD_CHR,
	addable: &hz::ADDABLE,
	cast: &[0, 3, 11, 12, 4, 10, 6, 20, 21, 22, 17, 18, 24, 23, 151, 152, 63, 8, 5, 62, 1, 19, 2, 159, 9, 149, 169, 173, 15, 7, 104, 14, 107, 98, 99, 13, 158],
	guests: &[7, 13, 14, 104, 107, 158],
	cast_hidden: &[7, 13, 14, 15, 98, 99, 104, 107, 158],
	faces: hz::FACES,
	icons: hz::ICONS,
	items_tsv: hz::ITEMS_TSV,
	names_tsv: hz::NAMES_TSV,
	skills_tsv: hz::SKILLS_TSV,
	kinds_tsv: "hz_kinds.tsv",
	dlc_tsv: "hz_dlc.tsv",
	qline_tsv: "hz_qline.tsv",
	tabs: &TABS_HZ,
	hidden: &[],
};

/// Offset of a character record field in this game from the offset "as in Daybreak" (from EP on, with the shift).
///
/// Смещение поля записи персонажа в этой игре по смещению «как в DB1» (от EP и дальше — со сдвигом).
pub fn stat(g: &Profile, off: usize) -> usize {
	if off >= 16 { off + g.stat_shift } else { off }
}

/// A craft or art from t_skill.
///
/// Крафт или арт из t_skill.
pub struct Skill {
	pub chr: u32,
	pub cp: u32,
	pub power: String,
	pub en: String,
	pub ru: String,
	/// S = S-craft, P = physical, M = magic, U = support
	///
	/// S — S-крафт, P — физ., M — магия, U — поддержка
	pub kind: char,
	/// the area's shape: a cell of icons.png
	///
	/// фигура области — ячейка icons.png
	pub area: Option<u32>,
	/// Daybreak II / Horizon: power as a number and the CP / power corrections by craft level (index = level - 1)
	///
	/// DB2/Horizon: сила числом и поправки CP / силы по уровню крафта (индекс — уровень − 1)
	pub power_num: u32,
	pub cp_lv: Vec<i32>,
	pub power_lv: Vec<i32>,
	/// effect icon (t_skill +142): for crafts without power the game shows it instead of a letter (Heated Roar: STR up)
	///
	/// значок эффекта (t_skill +142): у крафтов без силы игра показывает его вместо буквы (Heated Roar — STR↑)
	pub effect: Option<u32>,
}

/// Cells of icons.png (21x21 grid): sepith in order Earth ... Mirage, Sepith Mass; craft kind icons; power letters.
///
/// Ячейки icons.png (сетка 21×21): сепит по порядку Earth … Mirage, Sepith Mass; значки вида крафта; буквы силы.
pub mod cells {
	/// icon cell of the first sepith (Earth); the other elements follow
	///
	/// ячейка значка первого сепита (Earth); остальные стихии — следом
	pub const SEPITH: u32 = 5 * 21 + 7;
	pub fn craft_kind(k: char) -> u32 {
		13 * 21 + match k {
			'S' => 20,
			'P' => 17,
			'M' => 18,
			_ => 19,
		}
	}
	/// Power letter by number (SkillPowerIcon, Daybreak II / Horizon): the largest threshold not above the power.
	///
	/// Буква силы по числу (SkillPowerIcon DB2/Horizon): наибольший порог не больше силы.
	pub fn power_of(n: u32) -> Option<u32> {
		const T: [(u32, u32); 15] = [(80, 285), (90, 284), (100, 283), (110, 282), (120, 281), (130, 280), (150, 279), (170, 278), (200, 277), (230, 276), (270, 275), (310, 274), (360, 273), (400, 191), (440, 190)];
		T.iter().rev().find(|&&(t, _)| n >= t).map(|&(_, c)| c)
	}
	pub fn power(p: &str) -> Option<u32> {
		["SS", "S+", "S", "A+", "A", "B+", "B", "C+", "C", "D+", "D", "E+", "E"].iter().position(|&x| x == p).map(|i| 13 * 21 + i as u32)
	}
}

pub fn skills(tsv: &str) -> std::collections::HashMap<u32, Skill> {
	tsv.lines()
		.filter(|l| !l.starts_with('#') && !l.trim().is_empty())
		.filter_map(|l| {
			let f: Vec<&str> = l.split('\t').collect();
			Some((
				f.first()?.parse().ok()?,
				Skill {
					chr: f.get(1)?.parse().ok()?,
					cp: f.get(2)?.parse().ok()?,
					power: f.get(3)?.to_string(),
					en: f.get(4)?.to_string(),
					ru: f.get(5).unwrap_or(&"").to_string(),
					kind: f.get(6).and_then(|s| s.chars().next()).unwrap_or('U'),
					area: f.get(7).and_then(|s| s.parse::<i64>().ok()).filter(|&v| v >= 0).map(|v| v as u32),
					power_num: f.get(8).and_then(|s| s.parse().ok()).unwrap_or(0),
					cp_lv: f.get(9).map(|s| s.split(',').filter_map(|x| x.parse().ok()).collect()).unwrap_or_default(),
					power_lv: f.get(10).map(|s| s.split(',').filter_map(|x| x.parse().ok()).collect()).unwrap_or_default(),
					effect: f.get(11).and_then(|s| s.parse::<u32>().ok()).filter(|&v| v > 0),
				},
			))
		})
		.collect()
}

/// The character's crafts (t_skill numbers in order, without empty ones).
///
/// Крафты персонажа (номера t_skill по порядку, без пустых).
pub fn crafts(g: &Profile, d: &[u8], k: usize) -> Vec<u32> {
	let o = g.chars + k * g.char_size + g.crafts;
	(0..g.craft_slots).map(|i| u16::from_le_bytes([d[o + i * g.craft_step], d[o + i * g.craft_step + 1]]) as u32).filter(|&v| (1000..0xFFFF).contains(&v)).collect()
}

/// The character's craft levels (Daybreak II, Horizon): (number of the base craft, level).
///
/// Уровни крафтов персонажа (DB2, Horizon): (номер базового крафта, уровень).
pub fn craft_levels(g: &Profile, d: &[u8], k: usize) -> Vec<(u32, u32)> {
	let Some((at, step, lv)) = g.craft_lv else { return Vec::new() };
	let o = chr_at(g, k) + at;
	(0..16).map(|i| o + i * step).map(|r| (u16::from_le_bytes([d[r], d[r + 1]]) as u32, u16::from_le_bytes([d[r + lv], d[r + lv + 1]]) as u32)).filter(|&(id, l)| (1000..0xFFFF).contains(&id) && l > 0).collect()
}

/// Start of the record of character k.
///
/// Начало записи персонажа k.
pub fn chr_at(g: &Profile, k: usize) -> usize {
	g.chars + k * g.char_size
}

/// Item count (without the equipped ones, like "Unused" in the game).
///
/// Количество предмета (без надетого — как «Unused» в игре).
pub fn item_count(g: &Profile, d: &[u8], id: usize) -> u32 {
	let o = g.items + id * 4;
	if g.item_u16 { u16::from_le_bytes([d[o], d[o + 1]]) as u32 } else { d[o] as u32 }
}

/// Set the count; a new item is marked as obtained (flags as for the others).
///
/// Задать количество; новый предмет помечается как полученный (флаги — как у остальных).
pub fn set_item_count(g: &Profile, d: &mut [u8], id: usize, n: u32) {
	let o = g.items + id * 4;
	let flag = o + if g.item_u16 { 2 } else { 1 };
	if g.item_u16 {
		d[o..o + 2].copy_from_slice(&(n.min(u16::MAX as u32) as u16).to_le_bytes());
	} else {
		d[o] = n.min(255) as u8;
	}
	if d[flag] == 0 && n > 0 {
		d[flag] = 2;
	}
}

/// "DLC box opened" flags: a bit per set number (t_dlc +0) in an array 0xA0 bytes before the mira; the same in Daybreak,
/// Daybreak II and Horizon (checked: Horizon save061 -> save062 after opening the Free Sample Set: bit 500; Daybreak II: bits 201,
/// 206, 355-357; Daybreak: 150-152). A cleared bit puts the box back in the inventory (if the DLC is installed in Steam).
///
/// Флаги «коробка DLC открыта»: бит по номеру набора (t_dlc +0) в массиве за 0xA0 байт до миры — одинаково в DB1,
/// DB2, Horizon (сверено: Horizon save061 → save062 после открытия Free Sample Set — бит 500; DB2 — биты 201, 206,
/// 355–357; DB1 — 150–152). Снятый бит — коробка снова в инвентаре (если DLC установлен в Steam).
fn dlc_bit(g: &Profile, id: u32) -> (usize, u8) {
	(g.mira - 0xA0 + id as usize / 8, 1 << (id % 8))
}

pub fn dlc_opened(g: &Profile, d: &[u8], id: u32) -> bool {
	let (o, m) = dlc_bit(g, id);
	id < 1024 && d[o] & m != 0
}

pub fn set_dlc_opened(g: &Profile, d: &mut [u8], id: u32, opened: bool) {
	if id >= 1024 {
		return;
	}
	let (o, m) = dlc_bit(g, id);
	if opened { d[o] |= m } else { d[o] &= !m }
}

/// DLC set: only its items. 1: the set's items get its amounts (what is already there isn't reduced), 0: their amounts are 0. The "box opened" bit is not
/// touched: without the DLC owned the game would see a mark of a set that can't exist. Without the DLC the game doesn't give the set, the editor puts its contents in.
///
/// Набор DLC: только его предметы. 1 — предметы набора получают его количество (больше уже имеющегося не убавляется), 0 — их количество 0.
/// Бит «коробка открыта» не трогается: без купленного DLC игра видела бы отметку набора, которого быть не может. Без DLC игра
/// набор не выдаёт — содержимое кладёт редактор.
pub fn set_dlc(g: &Profile, d: &mut [u8], _id: u32, items: &[(usize, u32)], on: bool) {
	for &(it, n) in items {
		if it > g.item_max_id || g.items + it * 4 + 4 > d.len() {
			continue;
		}
		let v = if on { item_count(g, d, it).max(n).min(item_max(g)) } else { 0 };
		set_item_count(g, d, it, v);
	}
}

/// The set is received: the game opened the box (the bit) or all its items are in the inventory (the editor put them there).
///
/// Набор получен: коробку открыла игра (бит) или все его предметы лежат в инвентаре (положил редактор).
pub fn dlc_received(g: &Profile, d: &[u8], id: u32, items: &[(usize, u32)]) -> bool {
	dlc_opened(g, d, id) || (!items.is_empty() && items.iter().all(|&(it, n)| it <= g.item_max_id && item_count(g, d, it) >= n.min(item_max(g))))
}

/// How much the count field in the save holds (u16 in Daybreak II / Horizon, a byte in Daybreak).
///
/// Сколько вмещает поле количества в сохранении (u16 в DB2 / Horizon, байт в DB1).
pub fn item_max(g: &Profile) -> u32 {
	if g.item_u16 { u16::MAX as u32 } else { 255 }
}

/// Limit for an item: its own from the game's table ("Dumplings x3" has 1, Marduk Point 50000), but not more than
/// the field holds; not given in the table = 9999 (Daybreak: 255).
///
/// Предел для предмета: свой из таблицы игры (у «Dumplings x3» — 1, у Marduk Point — 50000), но не больше, чем
/// вмещает поле; не указан в таблице — 9999 (DB1 — 255).
pub fn item_limit(g: &Profile, it: &Item) -> u32 {
	if it.max == 0 { item_max(g).min(9999) } else { it.max.min(item_max(g)) }
}

fn crc_table() -> [u32; 256] {
	let mut t = [0u32; 256];
	for i in 0..256u32 {
		let mut c = i;
		for _ in 0..8 {
			c = if c & 1 != 0 { 0xEDB8_8320 ^ (c >> 1) } else { c >> 1 };
		}
		t[i as usize] = c;
	}
	t
}

/// Checksum of the save (field 0x8).
///
/// Контрольная сумма сохранения (поле 0x8).
pub fn checksum(d: &[u8]) -> u32 {
	let t = crc_table();
	let mut c = (d.len() - 0xC) as u32;
	for &b in &d[0xC..] {
		c = t[((c ^ b as u32) & 0xFF) as usize] ^ (c >> 8);
	}
	c
}

/// Unpack user.dat, check the size (that this is a save of the right game) and the sum.
///
/// Распаковать user.dat, проверить размер (что это сохранение нужной игры) и сумму.
pub fn read_for(g: &Profile, path: &Path) -> Result<Vec<u8>, String> {
	let d = read(path)?;
	if d.len() != g.size {
		let other = match d.len() {
			DB1_SIZE => "Trails through Daybreak",
			db2::SIZE => "Trails through Daybreak II",
			hz::SIZE => "Trails beyond the Horizon",
			_ => "another game",
		};
		return Err(format!("{}: this save is from {other}", path.display()));
	}
	Ok(d)
}

/// Unpack user.dat and check the sum.
///
/// Распаковать user.dat и проверить сумму.
pub fn read(path: &Path) -> Result<Vec<u8>, String> {
	let raw = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
	if raw.len() < 8 || raw[..4] != [0x28, 0xB5, 0x2F, 0xFD] {
		return Err(format!("{}: not a Calvard save (no zstd compression)", path.display()));
	}
	let mut dec = ruzstd::decoding::StreamingDecoder::new(&raw[..]).map_err(|e| format!("{}: {e}", path.display()))?;
	let mut d = Vec::new();
	dec.read_to_end(&mut d).map_err(|e| format!("{}: {e}", path.display()))?;
	if ![DB1_SIZE, db2::SIZE, hz::SIZE].contains(&d.len()) {
		return Err(format!("{}: data size {} — supported games are Trails through Daybreak, Daybreak II and beyond the Horizon", path.display(), d.len()));
	}
	if u32::from_le_bytes(d[8..12].try_into().unwrap()) != checksum(&d) {
		return Err(format!("{}: checksum mismatch — the save is damaged", path.display()));
	}
	Ok(d)
}

/// Recalculate the sum, compress the way the game expects and write (through a temporary file).
///
/// Пересчитать сумму, сжать так, как ждёт игра, и записать (через временный файл).
pub fn write(path: &Path, d: &mut [u8]) -> Result<(), String> {
	let c = checksum(d);
	d[8..12].copy_from_slice(&c.to_le_bytes());
	let out = pack(d);
	let tmp = path.with_extension("tmp");
	std::fs::write(&tmp, &out).map_err(|e| format!("{}: {e}", tmp.display()))?;
	let back = read(&tmp)?;
	if back != d {
		let _ = std::fs::remove_file(&tmp);
		return Err("write check failed: the file does not unpack to the same data".into());
	}
	std::fs::rename(&tmp, path).map_err(|e| format!("{}: {e}", path.display()))
}

/// zstd with a frame header like the game's: FHD 0xA0 (single segment, 4-byte content size), no zstd checksum.
///
/// zstd с заголовком кадра как у игры: FHD 0xA0 (один сегмент, размер содержимого 4 байта), без суммы zstd.
pub fn pack(d: &[u8]) -> Vec<u8> {
	let z = ruzstd::encoding::compress_to_vec(d, ruzstd::encoding::CompressionLevel::Fastest);
	let fhd = z[4];
	let single = fhd & 0x20 != 0;
	let fcs_len = match fhd >> 6 {
		0 => usize::from(single),
		1 => 2,
		2 => 4,
		_ => 8,
	};
	let did_len = [0usize, 1, 2, 4][(fhd & 3) as usize];
	let start = 5 + usize::from(!single) + did_len + fcs_len;
	let mut p = start;
	loop {
		let h = u32::from_le_bytes([z[p], z[p + 1], z[p + 2], 0]);
		let typ = (h >> 1) & 3;
		p += 3 + if typ == 1 { 1 } else { (h >> 3) as usize };
		if h & 1 != 0 {
			break;
		}
	}
	let mut out = vec![0x28, 0xB5, 0x2F, 0xFD, 0xA0];
	out.extend((d.len() as u32).to_le_bytes());
	out.extend(&z[start..p]);
	out
}

pub fn u32_at(d: &[u8], o: usize) -> u32 {
	u32::from_le_bytes(d[o..o + 4].try_into().unwrap())
}

pub fn set_u32(d: &mut [u8], o: usize, v: u32) {
	d[o..o + 4].copy_from_slice(&v.to_le_bytes());
}

fn quest_base(g: &Profile, id: usize) -> u32 {
	g.quest_sp.iter().find(|&&(q, _)| q as usize == id).map_or(0, |&(_, s)| s as u32)
}

fn quest_bonus_at(g: &Profile, id: usize) -> usize {
	g.quests + id * 80 + 0x4C
}

fn quest_done(g: &Profile, d: &[u8], id: usize) -> bool {
	d[g.quests + id * 80 + 0x0A] & 4 != 0
}

/// Whether there are completed quests (otherwise there is nowhere to put SP; Daybreak II still has the addition).
///
/// Есть ли выполненные задания (иначе SP раскладывать некуда; в DB2 остаётся прибавка).
pub fn any_quest_done(g: &Profile, d: &[u8]) -> bool {
	g.sp_extra.is_some() || (0..db1::QUEST_COUNT).any(|q| quest_done(g, d, q))
}

/// Daybreak II addition to Total SP beyond the quests (low 30 bits).
///
/// Прибавка DB2 к Total SP сверх заданий (младшие 30 бит).
fn sp_extra(g: &Profile, d: &[u8]) -> u32 {
	g.sp_extra.map_or(0, |o| u32_at(d, o) & 0x3FFF_FFFF)
}

/// Total SP as the game counts it: over the completed quests, the base from t_quest + the bonus from the save (+ the Daybreak II addition).
///
/// Total SP, как его считает игра: по выполненным заданиям база из t_quest + бонус из сохранения (+ прибавка DB2).
pub fn total_sp(g: &Profile, d: &[u8]) -> u32 {
	(0..db1::QUEST_COUNT).filter(|&q| quest_done(g, d, q)).map(|q| quest_base(g, q) + u16::from_le_bytes([d[quest_bonus_at(g, q)], d[quest_bonus_at(g, q) + 1]]) as u32).sum::<u32>() + sp_extra(g, d)
}

/// Set Total SP. Daybreak II: through the addition (beyond the quests); Daybreak: the difference goes to the bonuses of the
/// completed quests (the game takes the base from the table); without completed quests nothing changes in Daybreak. Returns what came out.
///
/// Задать Total SP. DB2 — через прибавку (сверх заданий), DB1 — разница уходит в бонусы выполненных заданий
/// (базу игра берёт из таблицы); без выполненных заданий в DB1 ничего не меняет. Возвращает, что получилось.
pub fn set_total_sp(g: &Profile, d: &mut [u8], want: u32) -> u32 {
	let mut delta = want as i64 - total_sp(g, d) as i64;
	if let Some(o) = g.sp_extra {
		let cur = sp_extra(g, d) as i64;
		let nv = (cur + delta).max(0);
		let hi = u32_at(d, o) & 0xC000_0000;
		set_u32(d, o, if nv == 0 { 0 } else { (if hi == 0 { 0x4000_0000 } else { hi }) | nv as u32 });
		delta -= nv - cur;
	}
	let done: Vec<usize> = (0..db1::QUEST_COUNT).filter(|&q| quest_done(g, d, q)).collect();
	for q in done {
		if delta == 0 {
			break;
		}
		let o = quest_bonus_at(g, q);
		let b = u16::from_le_bytes([d[o], d[o + 1]]) as i64;
		let nb = (b + delta).clamp(0, u16::MAX as i64);
		delta -= nb - b;
		d[o..o + 2].copy_from_slice(&(nb as u16).to_le_bytes());
	}
	total_sp(g, d)
}

/// Office rank by Total SP.
///
/// Ранг офиса по Total SP.
pub fn office_rank(g: &Profile, sp: u32) -> &'static str {
	g.ranks.iter().rev().find(|&&(_, t)| sp >= t).map_or("E", |&(r, _)| r)
}

/// L.G.C.: Law, Gray, Chaos points (k = 0, 1, 2).
///
/// L.G.C.: очки Law, Gray, Chaos (k = 0, 1, 2).
pub fn lgc(g: &Profile, d: &[u8], k: usize) -> u32 {
	u32_at(d, g.lgc + k * 4) & 0x3FFF_FFFF
}

/// L.G.C. level by the game's table (Daybreak 0-5, Daybreak II 3-6) and how many points to the next one (None = maximum).
///
/// Уровень L.G.C. по таблице игры (DB1 0–5, DB2 3–6) и сколько очков до следующего (None — максимум).
pub fn lgc_level(g: &Profile, k: usize, points: u32) -> (usize, Option<u32>) {
	let s = g.lgc_steps[k];
	let i = (0..s.len()).rev().find(|&i| points >= s[i]).unwrap_or(0);
	(g.lgc_first + i, s.get(i + 1).map(|&n| n - points))
}

/// Level together with the share of points to the next one: the corner of the L.G.C. triangle.
///
/// Уровень вместе с долей очков до следующего — вершина треугольника L.G.C.
pub fn lgc_exact(g: &Profile, k: usize, points: u32) -> f32 {
	let (lv, rest) = lgc_level(g, k, points);
	let s = g.lgc_steps[k];
	let i = lv - g.lgc_first;
	match rest {
		None => lv as f32,
		Some(_) => lv as f32 + points.saturating_sub(s[i]) as f32 / (s[i + 1] - s[i]) as f32,
	}
}

/// Corner of the L.G.C. triangle, a share of the axis: the scale has six notches (0.115 + 0.157 per step), the highest level is at the sixth. Daybreak
/// (0…5): zero is at the first notch, between the notches it is the share of points to the next level.
///
/// Вершина треугольника L.G.C. — доля оси: на шкале шесть засечек (0,115 + 0,157 на шаг), наибольший уровень — на шестой. Daybreak
/// (0…5): ноль — на первой, между засечками — доля очков до следующего уровня.
pub fn lgc_part(exact: f32, max: usize, least: f32) -> f32 {
	(0.9 - 0.157 * (max as f32 - exact.min(max as f32))).max(least)
}

/// The highest L.G.C. level in this game.
///
/// Наибольший уровень L.G.C. в этой игре.
pub fn lgc_max(g: &Profile) -> usize {
	g.lgc_first + g.lgc_steps[0].len() - 1
}

/// Play time, seconds.
///
/// Время игры, секунды.
pub fn playtime(g: &Profile, d: &[u8]) -> f64 {
	f64::from_le_bytes(d[g.playtime..g.playtime + 8].try_into().unwrap())
}

pub fn set_playtime(g: &Profile, d: &mut [u8], secs: f64) {
	d[g.playtime..g.playtime + 8].copy_from_slice(&secs.to_le_bytes());
}

/// Set the L.G.C. points; the high bits (the game keeps 0x40000000 there) stay as they were.
///
/// Задать очки L.G.C., верхние биты (игра держит там 0x40000000) — как были.
pub fn set_lgc(g: &Profile, d: &mut [u8], k: usize, v: u32) {
	let o = g.lgc + k * 4;
	let hi = u32_at(d, o) & 0xC000_0000;
	set_u32(d, o, hi | (v & 0x3FFF_FFFF));
}

/// Members of the party in order (t_name numbers). Where the current party is: in DB2 and Horizon the party with the current number, otherwise
/// `lineup`. A party record: u32 seats (DB2, Horizon), 64 x u16 numbers, 64 marks.
///
/// Состав отряда по порядку (номера t_name).
/// Где в сохранении текущий отряд: в DB2 и Horizon — отряд с текущим номером, иначе `lineup`.
/// Запись отряда: u32 мест (DB2, Horizon), 64 × u16 номера, 64 отметки.
fn lineup_at(g: &Profile, d: &[u8]) -> usize {
	match g.party_sel {
		Some((sel, base, step)) => {
			let k = (u32_at(d, sel) & 0x3FFF_FFFF) as usize;
			let o = base + k * step;
			if k < 16 && o + db1::LINEUP_MAX * (2 + g.lineup_flag) <= d.len() { o } else { g.lineup }
		}
		None => g.lineup,
	}
}

/// Difficulty: (battle 0-4, field 1-3) in the low byte; long playthroughs have the flag 0x40000000 in the high bits
/// (Horizon save000-036: 0x40000002 = Normal); it is left alone.
///
/// Сложность: (боевая 0–4, на поле 1–3) — младший байт; в старших у долгих прохождений стоит флаг 0x40000000
/// (Horizon save000–036: 0x40000002 = Normal), его не трогаем.
pub fn difficulty(g: &Profile, d: &[u8]) -> (u32, u32) {
	(u32_at(d, g.difficulty) & 0xFF, u32_at(d, g.difficulty - 4) & 0xFF)
}

pub fn set_difficulty(g: &Profile, d: &mut [u8], command: u32, field: u32) {
	let keep = |o: usize, v: u32| (u32_at(d, o) & !0xFF) | v;
	let (c, f) = (keep(g.difficulty, command.min(4)), keep(g.difficulty - 4, field.clamp(1, 3)));
	set_u32(d, g.difficulty, c);
	set_u32(d, g.difficulty - 4, f);
}

/// The General notebook of whoever is played in this save. Horizon: the route u32 0x43624: 0: Van, 1: Rean, 2: Kevin; in the finale (8) and Grim
/// Garten (10) by the first in the party (t_name 20: Rean, 23: Kevin, otherwise Van). Daybreak II: 1: Swin and Nadia if the first in the
/// party is Swin (17) or Nadia (18), otherwise 0: Van. Daybreak: 0.
///
/// Записная книжка «Общего» — того, кем играют в этом сохранении. Horizon: маршрут u32 0x43624 — 0 Van, 1 Rean, 2 Kevin; в финале (8) и
/// Grim Garten (10) — по первому в отряде (t_name 20 Rean, 23 Kevin, иначе Van). Daybreak II: 1 — Swin и Nadia, если первый в отряде
/// Swin (17) или Nadia (18), иначе 0 — Van. Daybreak — 0.
pub fn notebook(g: &Profile, d: &[u8]) -> usize {
	let lead = lineup(g, d).first().copied();
	match g.dir {
		"Horizon" => match u32_at(d, 0x43624) & 0x3FFF_FFFF {
			k @ 0..=2 => k as usize,
			_ => match lead {
				Some(20) => 1,
				Some(23) => 2,
				_ => 0,
			},
		},
		"Daybreak-2" => usize::from(matches!(lead, Some(17 | 18))),
		_ => 0,
	}
}

pub fn lineup(g: &Profile, d: &[u8]) -> Vec<u32> {
	let at = lineup_at(g, d);
	(0..db1::LINEUP_MAX).map(|i| u16::from_le_bytes([d[at + i * 2], d[at + i * 2 + 1]])).take_while(|&v| v != 0xFFFF).map(u32::from).collect()
}

/// A party member's mark: after the list (64 x u16) there are 64 marks, a byte each in DB1 and DB2, a u32 each in Horizon (the same number as the third argument of party_join in the scripts).
///
/// Отметка участника отряда: за списком (64 × u16) — 64 отметки, DB1 и DB2 по байту, Horizon по u32 (то же число, что третий аргумент party_join в сценах).
pub mod seat_flag {
	/// guest who acts alone in battle (Zin, Fie in DB1); not in Party Lineup
	///
	/// гость, в бою действует сам (Zin, Fie в DB1); в Party Lineup его нет
	pub const GUEST: u32 = 1;
	/// only walks along with the party; in Horizon an Extra seat (Towa, Lapis), can't be put in battle
	///
	/// только идёт с отрядом; в Horizon — место Extra (Towa, Lapis), поставить в бой нельзя
	pub const WALK: u32 = 2 | 4;
	/// guest controlled by the player (Elaine in DB1), an ordinary seat
	///
	/// гость под управлением игрока (Elaine в DB1) — обычное место
	pub const PLAYABLE: u32 = 8;
	/// lock: can't be removed from the seat (Van in Horizon)
	///
	/// замок: убрать с места нельзя (Van в Horizon)
	pub const LOCK: u32 = 32;
	/// in the list but away from the party: Reserve in Party Lineup, pale, can't be chosen (DB2)
	///
	/// в списке, но сейчас не с группой: в Party Lineup — Reserve, бледный, выбрать нельзя (DB2)
	pub const AWAY: u32 = 0x40;
	/// Horizon, an Extra seat: the mark the game gives Towa and Lapis (2 + 4 + 256)
	///
	/// Horizon, место Extra: такую отметку игра ставит Towa и Lapis (2 + 4 + 256)
	pub const EXTRA: u32 = 262;
}

/// Guest/Extra seats to the right of "In party": there are two, like the Extra seats of Party Lineup in Horizon; if the save has more guests, all of them are shown. Anyone can be placed there except Van.
///
/// Места Guest/Extra справа в «В отряде» — их два, как мест Extra в Party Lineup у Horizon; гостей в сохранении больше — показаны все. Поставить можно любого, кроме Van.
pub const EXTRA_SLOTS: usize = 2;

/// Who can be placed only in the Guest/Extra seats: Towa (169) and Lapis (173) in Horizon.
///
/// Кого можно поставить только на места Guest/Extra: Horizon — Towa (169) и Lapis (173).
pub fn extra_only(g: &Profile) -> &'static [u32] {
	if g.dir == "Horizon" { &[169, 173] } else { &[] }
}

/// Where a party member is in the game's menu (Party Lineup).
///
/// Где участник отряда в меню игры (Party Lineup).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Seat {
	Attack,
	Support,
	Reserve,
	Away,
	Walk,
	Guest,
}

impl Seat {
	/// Whether the editor can move them: everyone except guests and those only walking along (the game places them). Someone away from the party can get a seat too, the mark is then removed (`set_lineup_placed`).
	///
	/// Можно ли переставлять в редакторе: всех, кроме гостей и только идущих с отрядом (их ставит игра). «Сейчас не с группой» тоже можно поставить на место — отметка снимается (`set_lineup_placed`).
	pub fn movable(self) -> bool {
		matches!(self, Seat::Attack | Seat::Support | Seat::Reserve | Seat::Away)
	}
}

/// Members of the current party in order: t_name number and mark (`seat_flag`).
///
/// Участники текущего отряда по порядку: номер t_name и отметка (`seat_flag`).
pub fn lineup_entries(g: &Profile, d: &[u8]) -> Vec<(u32, u32)> {
	let at = lineup_at(g, d);
	lineup(g, d).into_iter().enumerate().map(|(i, c)| (c, flag_at(g, d, at, i))).collect()
}

fn flag_at(g: &Profile, d: &[u8], at: usize, i: usize) -> u32 {
	let o = at + db1::LINEUP_MAX * 2 + i * g.lineup_flag;
	if g.lineup_flag == 4 { u32_at(d, o) } else { d[o] as u32 }
}

fn set_flag_at(g: &Profile, d: &mut [u8], at: usize, i: usize, v: u32) {
	let o = at + db1::LINEUP_MAX * 2 + i * g.lineup_flag;
	if g.lineup_flag == 4 { set_u32(d, o, v) } else { d[o] = v as u8 }
}

/// How many seats of the party are open (u32, 4 bytes before the list; party_set_max_count in the scripts): DB2 and Horizon. DB1 doesn't have this field: None (everyone there except guests has a seat).
///
/// Сколько мест в отряде открыто (u32 за 4 байта до списка; party_set_max_count в сценах): DB2 и Horizon. В DB1 этого поля
/// нет — None (там все, кроме гостей, на местах).
pub fn lineup_open(g: &Profile, d: &[u8]) -> Option<usize> {
	g.party_sel.map(|_| (u32_at(d, lineup_at(g, d) - 4) & 0x3FFF_FFFF) as usize)
}

/// The party never has more seats: 4 in battle and 4 in support.
///
/// Больше мест в отряде не бывает: 4 в бою и 4 в поддержке.
pub const PLACES_MAX: usize = 8;

/// Set the number of open seats (DB2, Horizon; nothing in DB1, which has no such field): 8 at most, the field's high bits stay. The game sets it by the story and may change it in the next scene.
///
/// Задать число открытых мест (DB2, Horizon; у DB1 поля нет — ничего): не больше 8, старшие биты поля — как были. Игра ставит его сама по сюжету и может снова поменять на следующей сцене.
pub fn set_lineup_open(g: &Profile, d: &mut [u8], m: usize) {
	if g.party_sel.is_none() {
		return;
	}
	let o = lineup_at(g, d) - 4;
	let hi = u32_at(d, o) & 0xC000_0000;
	set_u32(d, o, hi | m.min(PLACES_MAX) as u32);
}

/// Who can be added to the party (t_name number, record): `cast`; those without a record: `no_record`.
///
/// Кого можно добавить в отряд (номер t_name, запись) — `cast`; без записи — `no_record`.
pub fn candidates(g: &Profile) -> Vec<(u32, usize)> {
	let mut v = g.addable.to_vec();
	for (k, c) in g.record_chr.iter().enumerate() {
		if let Some(c) = *c
			&& !v.iter().any(|a| a.0 == c)
		{
			v.push((c, k));
		}
	}
	g.cast.iter().filter_map(|&c| v.iter().find(|a| a.0 == c).copied()).collect()
}

/// Story flag: bits in a row from the address 0xC, in all three games.
///
/// Флаг сюжета: биты подряд с адреса 0xC, у всех трёх игр.
fn story_flag(d: &[u8], f: usize) -> bool {
	d.get(0xC + (f >> 3)).is_some_and(|b| b >> (f & 7) & 1 != 0)
}

/// "This is New Game+": set in all the slots with carried-over data and in no ordinary one. Next to it are 305: opened from the start by the system, 306: "levels and equipment carried over" (with it the game doesn't raise the level of those who join the party): the tick doesn't touch them.
///
/// «Это новая игра+»: стоит во всех слотах с перенесёнными данными и ни в одном обычном. Рядом 305 — открытые с начала системы, 306 — «уровни и снаряжение перенесены» (с ним игра не поднимает уровень тем, кто приходит в отряд): их галка не трогает.
pub const NG_PLUS: usize = 304;

pub fn ng_plus(d: &[u8]) -> bool {
	story_flag(d, NG_PLUS)
}
pub fn set_ng_plus(d: &mut [u8], on: bool) {
	if let Some(b) = d.get_mut(0xC + (NG_PLUS >> 3)) {
		let m = 1u8 << (NG_PLUS & 7);
		*b = if on { *b | m } else { *b & !m };
	}
}

/// Daybreak, "Collected Geneses": which of the seven photos are visible: the Genesis is found (the end-of-chapter flag, t_notemenu NoteChapterMenu +4).
///
/// Daybreak, «Collected Geneses»: какие из семи фото видны — Геннезис найден (флаг конца главы, t_notemenu NoteChapterMenu +4).
pub fn geneses1(d: &[u8]) -> [bool; 7] {
	[10067, 10373, 10983, 12079, 13071, 15103, 16091].map(|f| story_flag(d, f))
}

/// Daybreak II, "Collected Geneses" of the notebook, as the game shows them.
///
/// Daybreak II, «Collected Geneses» блокнота — как показывает игра.
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub struct Geneses {
	/// the 8th Genesis: 0: none, 1: one part, 2: two, 3: whole (t_notemenu.tbl, NoteGenesisData)
	///
	/// 8-й Геннезис: 0 — нет, 1 — одна часть, 2 — две, 3 — целый (t_notemenu.tbl, NoteGenesisData)
	pub eighth: usize,
	/// which ones (1st … 8th) are taken away: the game draws them twice as dark
	///
	/// какие (1-й … 8-й) забраны: игра рисует их вдвое темнее
	pub taken: [bool; 8],
	/// finale: all the photos are old, black and white
	///
	/// финал: все фото старые, чёрно-белые
	pub old: bool,
}

/// After Nemeth Island (flag 18151) the Geneses 2–8 are taken away and come back one by one; the 1st is always bright. The flags are from the script `system`, the function NoteMenuGenesisState the notebook calls.
///
/// После острова Немет (флаг 18151) Геннезисы 2–8 забраны и возвращаются по одному; 1-й яркий всегда. Флаги — сцена system, функция NoteMenuGenesisState, которую зовёт блокнот.
pub fn geneses(d: &[u8]) -> Geneses {
	const BACK: [usize; 7] = [18177, 18185, 18205, 18211, 18195, 18211, 18216];
	let f = |n| story_flag(d, n);
	let whole = f(18151);
	let mut taken = [false; 8];
	for (t, back) in taken[1..].iter_mut().zip(BACK) {
		*t = whole && !f(back);
	}
	Geneses { eighth: if whole { 3 } else if f(18089) { 2 } else { f(18043) as usize }, taken, old: f(18250) && !f(18257) }
}

/// Those of `cast` without a record of their own in the save (the game has their battle skills, t_skill): Kurogane and Ixs in Horizon. They have no level or equipment, only their number goes to the party (`join` isn't called for them); the game may crash with them, the window marks them with "⚠".
///
/// Кто из `cast` без своей записи в сохранении (боевые приёмы в игре есть, t_skill): Horizon — Kurogane и Ixs. Уровня и снаряжения у
/// них нет, в отряд пишется только номер (`join` для них не зовётся); игра с ними может упасть — в окне пометка «⚠».
pub fn no_record(g: &Profile) -> &'static [u32] {
	if g.dir == "Horizon" { &[13, 158] } else { &[] }
}

/// A party member's mark by the t_name number (the first one with it); nothing if they aren't in the party.
///
/// Отметка участника отряда по номеру t_name (первого с этим номером); нет его в отряде — ничего.
pub fn set_lineup_flag(g: &Profile, d: &mut [u8], c: u32, f: u32) {
	let at = lineup_at(g, d);
	if let Some(i) = lineup(g, d).iter().position(|&x| x == c) {
		set_flag_at(g, d, at, i, f);
	}
}

/// Give seats to exactly the first `placed` of those who can be moved (DB2, Horizon; DB1 has no seat field: None): their 0x40 mark "away from the
/// party" is removed; as many seats are open as are taken if the reserve still has someone the game would seat itself (without 0x40: the
/// game seats the first M without marks, `seats`), and if the reserve has only those away from the party, no fewer than before.
/// Returns the number of open seats.
///
/// Поставить на места ровно первых `placed` из тех, кого можно переставлять (DB2, Horizon; у DB1 поля мест нет — None): у них
/// снимается отметка 0x40 «сейчас не с группой»; мест открыто столько, сколько поставлено, если в запасе остался тот, кого игра
/// иначе поставила бы сама (без 0x40: игра ставит первых M без отметок — `seats`), а если в запасе только «не с группой» —
/// не меньше прежнего. Возвращает число открытых мест.
pub fn set_lineup_placed(g: &Profile, d: &mut [u8], placed: usize) -> Option<usize> {
	let open = lineup_open(g, d)?;
	let entries = lineup_entries(g, d);
	let st = seats(&entries, Some(open));
	let at = lineup_at(g, d);
	let movable: Vec<usize> = (0..entries.len()).filter(|&i| st[i].movable()).collect();
	let placed = placed.min(movable.len()).min(PLACES_MAX);
	for &i in &movable[..placed] {
		set_flag_at(g, d, at, i, entries[i].1 & !seat_flag::AWAY);
	}
	let left = movable[placed..].iter().any(|&i| entries[i].1 & seat_flag::AWAY == 0);
	let m = if left { placed } else { open.max(placed) };
	set_lineup_open(g, d, m);
	Some(m)
}

/// Places of the members (parallel to `entries`) as the game shows them: first the marks (0x40: Away, 1: guest, 2/4: only walks along); the rest in
/// order: the first four in battle, then support up to `open` seats (8 at most), the others in reserve. `open` = None (DB1): there is no
/// reserve, everyone after the first four is in support.
///
/// Места участников (параллельно `entries`), как их показывает игра: сначала отметки — 0x40 Away, 1 гость, 2/4 только идёт; остальные по
/// порядку — первые четыре в бою, дальше поддержка до `open` мест (не больше 8), остальные — запас. `open` = None (DB1): запаса
/// нет, все после четырёх — поддержка.
pub fn seats(entries: &[(u32, u32)], open: Option<usize>) -> Vec<Seat> {
	let places = open.map_or(usize::MAX, |m| m.min(8));
	let mut n = 0;
	entries
		.iter()
		.map(|&(_, f)| {
			if f & seat_flag::AWAY != 0 {
				Seat::Away
			} else if f & seat_flag::GUEST != 0 {
				Seat::Guest
			} else if f & seat_flag::WALK != 0 {
				Seat::Walk
			} else {
				n += 1;
				match n {
					k if k > places => Seat::Reserve,
					k if k <= db1::LINEUP_ACTIVE => Seat::Attack,
					_ => Seat::Support,
				}
			}
		})
		.collect()
}

/// The new order of those who can be moved (`moved`) into the full list: the others (guests, Away, only walking along) keep their places in the list, the moved ones take the remaining places in the new order, the extra ones go to the end.
///
/// Новый порядок тех, кого можно переставлять (`moved`), — в полный список: остальные (гости, Away, только идущие) остаются на
/// своих местах списка, переставляемые занимают остальные места по новому порядку, лишние — в конец.
pub fn merge_lineup(entries: &[(u32, u32)], seats: &[Seat], moved: &[u32]) -> Vec<u32> {
	let mut next = moved.iter().copied();
	let mut out: Vec<u32> = entries.iter().zip(seats).filter_map(|(&(c, _), s)| if s.movable() { next.next() } else { Some(c) }).collect();
	out.extend(next);
	out
}

/// Write the party: the rest of the list is 0xFFFF. A mark goes with its character (from the previous place), a new one has 0; marks after the end of the list are not touched (the game doesn't clear them either).
///
/// Записать состав отряда: остаток списка — 0xFFFF. Отметка переходит вместе с человеком (с прежнего его места),
/// у нового — 0; отметки за концом списка не трогаются (игра их тоже не чистит).
pub fn set_lineup(g: &Profile, d: &mut [u8], ids: &[u32]) {
	let old = lineup_entries(g, d);
	let mut used = vec![false; old.len()];
	let at = lineup_at(g, d);
	for i in 0..db1::LINEUP_MAX {
		let v = ids.get(i).map_or(0xFFFF, |&c| c as u16);
		d[at + i * 2..at + i * 2 + 2].copy_from_slice(&v.to_le_bytes());
		if let Some(&c) = ids.get(i) {
			let f = old.iter().enumerate().position(|(k, e)| !used[k] && e.0 == c).map_or(0, |k| {
				used[k] = true;
				old[k].1
			});
			set_flag_at(g, d, at, i, f);
		}
	}
}

/// An item from the game's list: number, section (ItemKindParam2), names.
///
/// Предмет из списка игры: номер, раздел (ItemKindParam2), названия.
#[derive(Clone, Debug)]
pub struct Item {
	pub id: usize,
	pub kind: u8,
	/// owner (t_name number), for weapons; 65535 = anyone
	///
	/// владелец (номер t_name) — у оружия; 65535 — любой
	pub owner: u32,
	/// cell of the icons.png atlas; None = no icon
	///
	/// ячейка атласа icons.png; None — значка нет
	pub icon: Option<u32>,
	pub en: String,
	pub ru: String,
	/// category (t_item +24): it decides the inventory tab (item_tab)
	///
	/// категория (t_item +24) — по ней вкладка инвентаря (item_tab)
	pub cat: u8,
	/// count limit from t_item (+200): 99, 999, 9999; 1 for costumes, "Dumplings x3" sets and the like; 0 = not given
	///
	/// предел количества из t_item (+200): 99, 999, 9999; 1 — у костюмов, наборов «Dumplings x3» и т. п.; 0 — не указан
	pub max: u32,
	/// equipment bonuses: DMG, RES, ADMG, ARES (t_item +136...+148)
	///
	/// прибавки снаряжения: DMG, RES, ADMG, ARES (t_item +136…+148)
	pub eq: [i32; 4],
	/// who can wear it: 'M' only male characters (DLM), 'F' only female ones (DLF), ' ' everyone
	///
	/// кому можно надеть: 'M' — только мужским персонажам (DLM), 'F' — только женским (DLF), ' ' — всем
	pub sex: char,
	/// description from t_item (+224) without markup: English and Russian
	///
	/// описание из t_item (+224) без разметки: английское и русское
	pub desc_en: String,
	pub desc_ru: String,
	/// t_item bonuses (i32) in the order of ITEM_STATS
	///
	/// прибавки t_item (i32) в порядке ITEM_STATS
	pub stats: [i32; 16],
}

impl Item {
	/// An internal record of the game (◆ / ◇ in the name or description): spare book slots, debug weapons
	/// "... Main Verification Slot", guest equipment by chapter, placeholders for the notebook.
	///
	/// Служебная запись игры (◆ / ◇ в названии или описании): запасные слоты книг, отладочное оружие
	/// «… Main Verification Slot», снаряжение гостей по главам, заготовки для записной книжки.
	pub fn service(&self) -> bool {
		[&self.en, &self.ru, &self.desc_en, &self.desc_ru].iter().any(|s| s.contains('◆') || s.contains('◇'))
	}
}

/// Item bonuses in t_item: (name, offset), HP +128 ... MOV +196.
///
/// Прибавки предмета в t_item: (название, смещение) — HP +128 … MOV +196.
pub const ITEM_STATS: [(&str, usize); 16] = [("HP", 128), ("EP", 132), ("DMG", 136), ("RES", 140), ("ADMG", 144), ("ARES", 148), ("STR", 152), ("DEF", 156), ("ATS", 160), ("ADF", 164), ("ACC", 176), ("EVA", 180), ("AEV", 184), ("CRT", 188), ("SPD", 192), ("MOV", 196)];

pub fn items(tsv: &str) -> Vec<Item> {
	tsv.lines()
		.filter(|l| !l.starts_with('#') && !l.trim().is_empty())
		.filter_map(|l| {
			let f: Vec<&str> = l.split('\t').collect();
			Some(Item {
				id: f.first()?.parse().ok()?,
				kind: f.get(1)?.parse().ok()?,
				owner: f.get(2)?.parse().ok()?,
				icon: f.get(3)?.parse::<i64>().ok().filter(|&v| v >= 0).map(|v| v as u32),
				en: f.get(4)?.to_string(),
				ru: f.get(5).unwrap_or(&"").to_string(),
				cat: f.get(6).and_then(|s| s.parse().ok()).unwrap_or(0),
				max: f.get(7).and_then(|s| s.parse().ok()).unwrap_or(0),
				sex: match f.get(9).copied() {
					Some("M") => 'M',
					Some("F") => 'F',
					_ => ' ',
				},
				eq: {
					let v: Vec<i32> = f.get(8).map(|s| s.split(',').filter_map(|x| x.parse().ok()).collect()).unwrap_or_default();
					std::array::from_fn(|i| v.get(i).copied().unwrap_or(0))
				},
				desc_en: f.get(10).map(|s| s.replace("\\n", "\n")).unwrap_or_default(),
				desc_ru: f.get(11).map(|s| s.replace("\\n", "\n")).unwrap_or_default(),
				stats: {
					let v: Vec<i32> = f.get(12).map(|s| s.split(',').filter_map(|x| x.parse().ok()).collect()).unwrap_or_default();
					std::array::from_fn(|i| v.get(i).copied().unwrap_or(0))
				},
			})
		})
		.collect()
}

/// Item kind names: kind -> English name (like the sections in the game).
///
/// Названия видов предметов: вид → английское название (как разделы в игре).
pub fn kinds(tsv: &str) -> std::collections::HashMap<u8, String> {
	tsv.lines()
		.filter(|l| !l.starts_with('#'))
		.filter_map(|l| {
			let f: Vec<&str> = l.split('\t').collect();
			Some((f.first()?.parse().ok()?, f.get(1)?.to_string()))
		})
		.collect()
}

/// Quartz lines of a character: (t_name number, line 0 Weapon ... 3 Extra) -> (element of slots 1-4: 1 Earth ... 7 Mirage,
/// 0 = any; number of slots in the line). The game does not show slots beyond that number.
///
/// Линии кварца персонажа: (номер t_name, линия 0 Weapon … 3 Extra) → (стихия ячеек 1–4: 1 Earth … 7 Mirage, 0 — любая;
/// число ячеек в линии). Ячейки сверх числа игра не показывает.
pub fn qlines(tsv: &str) -> std::collections::HashMap<(u32, usize), ([u8; 4], usize)> {
	tsv.lines()
		.filter(|l| !l.starts_with('#') && !l.trim().is_empty())
		.filter_map(|l| {
			let f: Vec<&str> = l.split('\t').collect();
			let e: Vec<u8> = f.get(2)?.split(',').filter_map(|x| x.parse::<u8>().ok()).collect();
			let line: usize = f.get(1)?.parse().ok()?;
			Some(((f.first()?.parse().ok()?, line.checked_sub(1)?), (std::array::from_fn(|i| e.get(i).copied().unwrap_or(0)), f.get(3)?.parse().ok()?)))
		})
		.collect()
}

/// Quartz element by icon (diamonds in icons.png: 84...90 and 105...111 are Earth ... Mirage); None = not an elemental quartz.
///
/// Стихия кварца по значку (ромбы icons.png: 84…90 и 105…111 — Earth … Mirage); None — не кварц стихии.
pub fn quartz_element(it: &Item) -> Option<u8> {
	match it.icon? {
		c @ 84..=90 => Some((c - 83) as u8),
		c @ 105..=111 => Some((c - 104) as u8),
		_ => None,
	}
}

/// DLC set: what the game gives when it is used.
///
/// Набор DLC: что игра выдаёт, когда его используют.
pub struct Dlc {
	pub id: u32,
	pub en: String,
	pub ru: String,
	/// (item number, count)
	///
	/// (номер предмета, количество)
	pub items: Vec<(usize, u32)>,
}

pub fn dlcs(tsv: &str) -> Vec<Dlc> {
	tsv.lines()
		.filter(|l| !l.starts_with('#') && !l.trim().is_empty())
		.filter_map(|l| {
			let f: Vec<&str> = l.split('\t').collect();
			let items = f.get(3).unwrap_or(&"").split(',').filter_map(|p| p.split_once(':')).filter_map(|(a, b)| Some((a.parse().ok()?, b.parse().ok()?))).collect();
			Some(Dlc { id: f.first()?.parse().ok()?, en: f.get(1)?.to_string(), ru: f.get(2).unwrap_or(&"").to_string(), items })
		})
		.collect()
}

/// Character names: t_name number -> (English, Russian). A number can have several rows (in Daybreak II, costumes and
/// doubles: "Kincaid_Towel", "Elaine (Bracer Outfit)"); the first one is the main one.
///
/// Имена персонажей: номер t_name → (английское, русское). У номера бывает несколько строк (в DB2 — костюмы и
/// двойники: «Kincaid_Towel», «Elaine (Bracer Outfit)»), основная — первая.
pub fn names(tsv: &str) -> std::collections::HashMap<u32, (String, String)> {
	let mut m = std::collections::HashMap::new();
	for l in tsv.lines().filter(|l| !l.starts_with('#')) {
		let f: Vec<&str> = l.split('\t').collect();
		if let (Some(id), Some(en)) = (f.first().and_then(|s| s.parse::<u32>().ok()), f.get(1)) {
			m.entry(id).or_insert_with(|| (en.to_string(), f.get(2).unwrap_or(&"").to_string()));
		}
	}
	m
}

/// Character model (chr#### -> number) from t_name: for the pictures mp_c####, sn_c####, bp_c####.
///
/// Модель персонажа (chr#### → номер) по t_name: для рисунков mp_c####, sn_c####, bp_c####.
pub fn models(tsv: &str) -> std::collections::HashMap<u32, u32> {
	let mut m = std::collections::HashMap::new();
	for l in tsv.lines().filter(|l| !l.starts_with('#')) {
		let f: Vec<&str> = l.split('\t').collect();
		if let (Some(id), Some(md)) = (f.first().and_then(|s| s.parse::<u32>().ok()), f.get(3).and_then(|s| s.strip_prefix("chr")).and_then(|s| s.parse::<u32>().ok())) {
			m.entry(id).or_insert(md);
		}
	}
	m
}

/// Portraits from faces.bin: "KFACE1\0\0", a count, then number (u32), length (u32), PNG.
///
/// Портреты из faces.bin: «KFACE1\0\0», число, затем номер (u32), длина (u32), PNG.
pub fn faces(b: &[u8]) -> std::collections::HashMap<u32, Vec<u8>> {
	let mut m = std::collections::HashMap::new();
	if b.len() < 12 || &b[..6] != b"KFACE1" {
		return m;
	}
	let u = |o: usize| b.get(o..o + 4).map(|x| u32::from_le_bytes([x[0], x[1], x[2], x[3]]));
	let mut o = 12;
	for _ in 0..u(8).unwrap_or(0) {
		let (Some(id), Some(len)) = (u(o), u(o + 4)) else { break };
		let Some(png) = b.get(o + 8..o + 8 + len as usize) else { break };
		m.insert(id, png.to_vec());
		o += 8 + len as usize;
	}
	m
}

/// Portraits from an atlas: the picture `atlas` (cells `cell`x`cell`, 16 per row) and the table "character ID<TAB>cell".
/// Each portrait is returned as a PNG, like from faces.bin; one cell can belong to several IDs.
///
/// Портреты из атласа: картинка `atlas` (клетки `cell`×`cell`, по 16 в ряд) и таблица «ID персонажа<TAB>клетка».
/// Каждый портрет отдаётся PNG, как из faces.bin; одна клетка может принадлежать нескольким ID.
pub fn faces_atlas(atlas: &[u8], tsv: &str, cell: u32) -> std::collections::HashMap<u32, Vec<u8>> {
	let mut m = std::collections::HashMap::new();
	let Ok(img) = image::load_from_memory(atlas).map(|i| i.to_rgba8()) else { return m };
	let mut done: std::collections::HashMap<u32, Vec<u8>> = std::collections::HashMap::new();
	for l in tsv.lines() {
		let mut c = l.split('\t');
		let (Some(Ok(id)), Some(Ok(k))) = (c.next().map(|x| x.trim().parse::<u32>()), c.next().map(|x| x.trim().parse::<u32>())) else { continue };
		let (x, y) = ((k % 16) * cell, (k / 16) * cell);
		if x + cell > img.width() || y + cell > img.height() {
			continue;
		}
		let png = done.entry(k).or_insert_with(|| {
			let mut out = Vec::new();
			let _ = image::imageops::crop_imm(&img, x, y, cell, cell).to_image().write_to(&mut std::io::Cursor::new(&mut out), image::ImageOutputFormat::Png);
			out
		});
		m.insert(id, png.clone());
	}
	m
}

/// The character `c` (record `k`) who isn't there yet by the story: the level `lv`, its EXP and the stats they would have in the game (`growth`). The starting equipment is already counted in the record and isn't lost.
///
/// Персонаж `c` (запись `k`), которого по сюжету ещё нет: уровень `lv`, опыт этого уровня и параметры, какие были бы у него в игре (`growth`). Стартовое снаряжение в записи уже учтено — не теряется.
pub fn join(g: &Profile, d: &mut [u8], c: u32, k: usize, lv: u32) {
	let at = chr_at(g, k);
	set_u32(d, at, lv);
	let key = g.items_tsv.trim_end_matches("items.tsv");
	if let Some(w) = crate::growth::parse(table(&format!("{key}growth.tsv"))).iter().find(|w| w.id == c) {
		if u32_at(d, at - 4) & 0xFFFF == 0xFFFF {
			set_u32(d, at - 4, c);
		}
		crate::growth::set_level(d, at, &crate::growth::Fields { ep: 16 + g.stat_shift }, w, lv);
	}
}

/// Who is in a character record: the owner of the equipped weapon, otherwise by joining order.
/// The weapon's owner is not taken if he has his own live record elsewhere: in Horizon, Grendel Van (record 8) can wear
/// Van's weapon, and record 39 without its own character can hold Rean's weapon (save227); without this check the list
/// had two "Van" and two "Rean". Such a record belongs to its own character by order, or to nobody if there is none.
///
/// Кто в записи персонажа: владелец надетого оружия, иначе по порядку присоединения.
/// Владелец оружия не берётся, если у него своя действующая запись в другом месте: в Horizon на Grendel Van (запись 8)
/// бывает надето оружие Вана, а в записи 39 без своего персонажа — оружие Рина (save227); без этой проверки в списке
/// было по два «Van» и «Rean». Такая запись — своего персонажа по порядку, а если его нет — ничья.
pub fn record_chr(g: &Profile, d: &[u8], k: usize, owners: &std::collections::HashMap<usize, u32>) -> Option<u32> {
	let o = chr_at(g, k) + g.equip;
	let w = u16::from_le_bytes([d[o], d[o + 1]]) as usize;
	let own = owners.get(&w).copied().filter(|&c| c != 0xFFFF);
	let base = g.record_chr.get(k).copied().flatten();
	let has_own_record = |c: u32| g.record_chr.iter().enumerate().any(|(j, &r)| j != k && r == Some(c) && u32_at(d, chr_at(g, j)) > 0);
	match own {
		Some(c) if base != Some(c) && has_own_record(c) => base,
		_ => own.or(base),
	}
}

/// Enemy journal and achievements (found in the saves of all three games):
/// journal: Daybreak / Daybreak II a byte at `log + number` (0/1), Horizon `log + number x 4`: u16 "recorded" + u16 level;
/// achievements: a byte at `ach + number`: 0 none, 1 completed (the player claims the reward in the game), 3 claimed;
/// condition counters: u32 at `counters + (type - first type) x 4`, flag 0x40000000, the value in the low 30 bits.
///
/// Журнал врагов и достижения (найдено по сохранениям всех трёх игр):
/// журнал — DB1/DB2 байт `log + номер` (0/1), Horizon — `log + номер × 4`: u16 «записан» + u16 уровень;
/// достижения — байт `ach + номер`: 0 нет, 1 выполнено (игрок забирает награду в игре), 3 забрано;
/// счётчики условий — u32 `counters + (тип − первый тип) × 4`, флаг 0x40000000, значение в младших 30 битах.
pub struct Notes {
	/// enemy journal (a byte per enemy, Horizon: 4 bytes)
	///
	/// журнал врагов (байт на врага, в Horizon — 4 байта)
	pub log: usize,
	/// Horizon journal entry: 4 bytes with the level
	///
	/// запись журнала Horizon: 4 байта с уровнем
	pub wide: bool,
	/// achievements: a byte per achievement number
	///
	/// достижения: байт на номер достижения
	pub ach: usize,
	/// achievement condition counters (script variables)
	///
	/// счётчики условий достижений (переменные скриптов)
	pub counters: usize,
	/// condition type of the first counter
	///
	/// тип условия первого счётчика
	pub first_type: u32,
	/// condition type "record N enemies" (without EX)
	///
	/// тип условия «записать N врагов» (без EX)
	pub mons_type: u32,
	/// journal and achievement tables in data.dat
	///
	/// таблицы журнала и достижений в data.dat
	pub mons_tsv: &'static str,
	pub ach_tsv: &'static str,
}

/// Addresses of the enemy journal and achievements in each game.
///
/// Адреса журнала врагов и достижений в каждой игре.
pub static NOTES_DB1: Notes = Notes { log: 0x18FBB8, wide: false, ach: 0x18FFF8, counters: 0x110D4, first_type: 50, mons_type: 55, mons_tsv: "db1_mons.tsv", ach_tsv: "db1_ach.tsv" };
pub static NOTES_DB2: Notes = Notes { log: 0x270538, wide: false, ach: 0x270A38, counters: 0x410E8, first_type: 55, mons_type: 55, mons_tsv: "db2_mons.tsv", ach_tsv: "db2_ach.tsv" };
pub static NOTES_HZ: Notes = Notes { log: 0x295AE0, wide: true, ach: 0x2976E0, counters: 0x420CC, first_type: 48, mons_type: 48, mons_tsv: "hz_mons.tsv", ach_tsv: "hz_ach.tsv" };

pub fn notes(g: &Profile) -> &'static Notes {
	match g.size {
		db2::SIZE => &NOTES_DB2,
		hz::SIZE => &NOTES_HZ,
		_ => &NOTES_DB1,
	}
}

/// An enemy journal entry from the game's table (t_notemenu + t_status).
///
/// Запись журнала врагов из таблицы игры (t_notemenu + t_status).
pub struct Mon {
	pub id: usize,
	pub group: u32,
	pub group_name: String,
	pub name: String,
	pub level: u32,
	/// EX area (caption on the card)
	///
	/// область EX (подпись на карточке)
	pub ex: bool,
	/// does not count toward the achievement: the whole EX area, in Daybreak II also Shizuna 260 and Kurogane 261 (mark "A" in t_notemenu;
	/// checked: 76 of 76 slots)
	///
	/// в счётчик достижения не идёт: вся область EX, в DB2 ещё Shizuna 260 и Kurogane 261 (пометка «A» в t_notemenu;
	/// сверено: 76 из 76 слотов)
	pub uncounted: bool,
	/// note from the game's journal (the Calvard tables have none, so it is empty)
	///
	/// заметка из журнала игры (в таблицах Calvard её нет — пусто)
	pub notes: String,
	/// elements, statuses, dropped items: not checked against the game in Calvard, empty
	///
	/// стихии, статусы, выпадающие предметы — в Calvard не сверены с игрой, пусто
	pub elems: Vec<(String, i32)>,
	pub stats: Vec<(String, i32)>,
	pub drops: Vec<(usize, u32)>,
}

pub fn mons(tsv: &str) -> Vec<Mon> {
	tsv.lines()
		.filter(|l| !l.starts_with('#') && !l.trim().is_empty())
		.filter_map(|l| {
			let f: Vec<&str> = l.split('\t').collect();
			if f.get(6) == Some(&"1") {
				return None;
			}
			Some(Mon { id: f.first()?.parse().ok()?, group: f.get(1)?.parse().ok()?, group_name: f.get(2)?.trim().to_string(), name: f.get(3)?.to_string(), level: f.get(4)?.parse().unwrap_or(0), ex: f.get(5) == Some(&"1"), uncounted: f.get(5).is_some_and(|x| *x != "0"), notes: f.get(7).unwrap_or(&"").to_string(), elems: Vec::new(), stats: Vec::new(), drops: Vec::new() })
		})
		.collect()
}

/// Enemy card from <game>_enemy.tsv (t_status): portrait, numbers base:growth, EXP, elements, sepith, items.
/// Checked against screenshots of the journal: Daybreak and Daybreak II on Nightmare, Horizon on Normal.
///
/// Карточка врага из <игра>_enemy.tsv (t_status): портрет, числа основа:рост, EXP, стихии,
/// сепит, предметы. Сверено со скриншотами журнала: DB1 и DB2 на Nightmare, Horizon на Normal.
pub struct Enemy {
	/// notemons_<name> in enemy.dat (<game>/ui/mons/<name>.webp); empty = no picture
	///
	/// notemons_<имя> в enemy.dat (<игра>/ui/mons/<имя>.webp); пусто — картинки нет
	pub pic: String,
	/// pink Base Lv bar in the game's journal (letter O in flag)
	///
	/// розовая полоса Base Lv в журнале игры (буква O в flag)
	pub boss: bool,
	/// Daybreak / Daybreak II: the enemy's level; Horizon: int9 (the level for EXP; Base Lv comes from the save's journal)
	///
	/// DB1/DB2 — уровень врага; Horizon — int9 (уровень расчёта EXP, Base Lv берётся из журнала сохранения)
	pub level: u32,
	/// HP, STR, DEF, ATS, ADF, SPD: base and growth per level
	///
	/// HP, STR, DEF, ATS, ADF, SPD — основа и рост за уровень
	p: [(f32, f32); 6],
	pub exp: u32,
	/// Earth, Water, Fire, Wind, Time, Space, Mirage (%)
	///
	/// Earth, Water, Fire, Wind, Time, Space, Mirage (%)
	pub elems: [i32; 7],
	/// show Time/Space/Mirage (digit 7 in flag)
	///
	/// показывать Time/Space/Mirage (цифра 7 в flag)
	pub tsm: bool,
	/// Earth, Water, Fire, Wind, Time, Space, Mirage, Mass
	///
	/// Earth, Water, Fire, Wind, Time, Space, Mirage, Mass
	pub sepith: [u32; 8],
	/// item number and chance (%)
	///
	/// номер предмета и шанс (%)
	pub items: Vec<(usize, u32)>,
}

/// Journal enemies by entry number.
///
/// Враги журнала по номеру записи.
pub fn enemies(tsv: &str) -> std::collections::HashMap<usize, Enemy> {
	let pair = |s: &str| s.split_once(':').and_then(|(a, b)| Some((a.parse().ok()?, b.parse().ok()?)));
	let nums = |s: &str| s.split(',').filter_map(|x| x.parse().ok()).collect::<Vec<i64>>();
	tsv.lines()
		.filter(|l| !l.starts_with('#'))
		.filter_map(|l| {
			let f: Vec<&str> = l.split('\t').collect();
			if f.len() < 15 {
				return None;
			}
			let mut p = [(0.0, 0.0); 6];
			for (k, x) in p.iter_mut().enumerate() {
				*x = pair(f[4 + k])?;
			}
			let (el, sp) = (nums(f[11]), nums(f[13]));
			Some((
				f[0].parse().ok()?,
				Enemy {
					pic: f[1].to_string(),
					boss: f[2] == "1",
					level: f[3].parse().ok()?,
					p,
					exp: f[10].parse().ok()?,
					elems: std::array::from_fn(|k| el.get(k).copied().unwrap_or(100) as i32),
					tsm: f[12] == "1",
					sepith: std::array::from_fn(|k| sp.get(k).copied().unwrap_or(0) as u32),
					items: f[14].split(',').filter_map(|x| x.split_once(':')).filter_map(|(a, b)| Some((a.parse().ok()?, b.parse().ok()?))).collect(),
				},
			))
		})
		.collect()
}

/// Difficulty multipliers from t_btlsys (<game>_btl.tsv).
///
/// Множители сложности из t_btlsys (<игра>_btl.tsv).
#[derive(Default)]
pub struct Battle {
	/// difficulty 0-4 -> HP, SPD (%)
	///
	/// сложность 0–4 → HP, SPD (%)
	turn: std::collections::HashMap<u32, [u32; 2]>,
	/// (difficulty, None = the others; level) -> HP, STR, ATS, SPD (%); Horizon only
	///
	/// (сложность, None — остальные; уровень) → HP, STR, ATS, SPD (%); только Horizon
	adj: std::collections::HashMap<(Option<u32>, u32), [u32; 4]>,
}

pub fn battle(tsv: &str) -> Battle {
	let mut b = Battle::default();
	for l in tsv.lines().filter(|l| !l.starts_with('#')) {
		let f: Vec<&str> = l.split('\t').collect();
		let n = |k: usize| f.get(k).and_then(|x| x.parse::<u32>().ok()).unwrap_or(0);
		match f[0] {
			"T" => {
				b.turn.insert(n(1), [n(2), n(3)]);
			}
			"A" => {
				b.adj.insert((f.get(1).and_then(|x| x.parse().ok()), n(2)), [n(3), n(4), n(5), n(6)]);
			}
			_ => {}
		}
	}
	b
}

/// Numbers of the enemy card, as in the game's journal.
///
/// Числа карточки врага, как в журнале игры.
#[derive(Debug, PartialEq)]
pub struct EnemyNums {
	pub hp: u32,
	pub str: u32,
	pub def: u32,
	pub ats: u32,
	pub adf: u32,
	pub spd: u32,
}

/// The game's calculation: integer part of the base + integer part of growth*level (f32), the percentages one after another, the fraction is
/// dropped each time. DB1/DB2: the level is from the table, HP and SPD x difficulty (Nightmare 120 / 110). Horizon: level = Base Lv + 2,
/// x difficulty (hp_multiplier: Nightmare 150) and x BattleEnemyLevelStatusAdjust.
///
/// Расчёт игры: целая часть основы + целая часть роста·уровень (f32), проценты — по очереди, дробь отбрасывается каждый раз. DB1/DB2:
/// уровень — из таблицы, HP и SPD × сложность (Nightmare 120 / 110). Horizon: уровень = Base Lv + 2, × сложность (hp_multiplier:
/// Nightmare 150) и × BattleEnemyLevelStatusAdjust.
pub fn enemy_nums(b: &Battle, e: &Enemy, diff: u32, level: u32) -> EnemyNums {
	let x = |p: (f32, f32)| (p.1 * level as f32) as u64 + p.0 as u64;
	let pct = |v: u64, p: u32| v * p as u64 / 100;
	let t = b.turn.get(&diff).copied().unwrap_or([100, 100]);
	let key = b.adj.keys().any(|k| k.0 == Some(diff)).then_some(diff);
	let (lo, hi) = b.adj.keys().filter(|k| k.0 == key).fold((u32::MAX, 0), |(a, z), k| (a.min(k.1), z.max(k.1)));
	let a = b.adj.get(&(key, level.clamp(lo.min(hi), hi))).copied().unwrap_or([100; 4]);
	let [hp, st, df, at, ad, sp] = e.p;
	let hp = pct(pct(x(hp), t[0]), a[0]);
	EnemyNums { hp: hp as u32, str: pct(x(st), a[1]) as u32, def: x(df) as u32, ats: pct(x(at), a[2]) as u32, adf: x(ad) as u32, spd: pct(pct(x(sp), t[1]), a[3]).min(999) as u32 }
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
	/// rewards: item number and how many (in Daybreak II number 17 is written twice, 16 bits each; the low one is taken)
	///
	/// награды: номер предмета и сколько (в Daybreak II у 17 номер записан дважды, по 16 бит, — берётся младший)
	pub rewards: Vec<(usize, u32)>,
}

pub fn achs(tsv: &str) -> Vec<Ach> {
	tsv.lines()
		.filter(|l| !l.starts_with('#') && !l.trim().is_empty())
		.filter_map(|l| {
			let f: Vec<&str> = l.split('\t').collect();
			Some(Ach { id: f.first()?.parse().ok()?, cat: f.get(1)?.parse().ok()?, cat_name: f.get(2)?.to_string(), kind: f.get(3)?.parse().ok()?, goal: f.get(4)?.parse().ok()?, name: f.get(5)?.to_string(), desc: f.get(6).unwrap_or(&"").to_string(), rewards: [7, 9].iter().filter_map(|&k| Some((f.get(k)?.parse::<usize>().ok()? & 0xFFFF, f.get(k + 1)?.parse().ok()?))).filter(|r: &(usize, u32)| r.0 > 0 && r.1 > 0).collect() })
		})
		.collect()
}

pub fn mon_logged(g: &Profile, d: &[u8], id: usize) -> bool {
	let n = notes(g);
	if n.wide { d[n.log + id * 4] != 0 || d[n.log + id * 4 + 1] != 0 } else { d[n.log + id] != 0 }
}

/// Level when recorded (only Horizon stores it); None = this game has none.
///
/// Уровень при записи (хранит только Horizon); None — в этой игре его нет.
pub fn mon_level(g: &Profile, d: &[u8], id: usize) -> Option<u16> {
	let n = notes(g);
	n.wide.then(|| u16::from_le_bytes([d[n.log + id * 4 + 2], d[n.log + id * 4 + 3]]))
}

/// Mark an enemy in the journal. The level (Horizon) comes from the game's table; a recorded one is never lowered.
/// Unmarking clears the entry, as for an enemy never met.
/// Level for a new Horizon journal entry. The game writes the level of the encounter (Base Lv shows it; checked on save060:
/// Ogre Wasp 5, Pom - Brown 56), but t_status does not have it: a field that looks like the level is actually the DEF base. So
/// the highest recorded level in the same area is taken, otherwise in the whole journal, otherwise the first character's level.
/// Only a fallback: the editor takes the enemy's level from the table (Enemy.level) if the enemy is in it.
///
/// Отметить врага в журнале. Уровень (Horizon) — из таблицы игры, уже записанный не понижается.
/// Снять — запись обнуляется, как у не встреченного.
/// Уровень для новой записи журнала Horizon. Игра пишет уровень встречи (его показывает Base Lv; сверено save060:
/// Ogre Wasp 5, Pom - Brown 56), а в t_status его нет — поле, похожее на уровень, на деле база DEF. Поэтому берём
/// наибольший записанный уровень в той же области, нет — во всём журнале, нет — уровень первого персонажа.
/// Только запасной путь: редактор берёт уровень врага из таблицы (Enemy.level), если враг в ней есть.
pub fn area_level(g: &Profile, d: &[u8], list: &[Mon], group: u32) -> u16 {
	let lv = |m: &Mon| mon_level(g, d, m.id).filter(|_| mon_logged(g, d, m.id)).unwrap_or(0);
	let area = list.iter().filter(|m| m.group == group).map(lv).max().unwrap_or(0);
	let all = list.iter().map(lv).max().unwrap_or(0);
	[area, all, u32_at(d, g.chars).min(u16::MAX as u32) as u16, 1].into_iter().find(|&v| v > 0).unwrap_or(1)
}

/// Mark an enemy in the journal. Horizon: a recorded level is left alone, a new entry gets `new_lv` (see area_level).
///
/// Отметить врага в журнале. Horizon: уже записанный уровень не трогается, новому — `new_lv` (см. area_level).
pub fn set_mon_logged(g: &Profile, d: &mut [u8], m: &Mon, on: bool, new_lv: u16) {
	let n = notes(g);
	if n.wide {
		let o = n.log + m.id * 4;
		if on {
			let old = u16::from_le_bytes([d[o + 2], d[o + 3]]);
			let lv = if old > 0 { old } else { new_lv.max(1) };
			d[o..o + 2].copy_from_slice(&1u16.to_le_bytes());
			d[o + 2..o + 4].copy_from_slice(&lv.to_le_bytes());
		} else {
			d[o..o + 4].fill(0);
		}
	} else {
		d[n.log + m.id] = u8::from(on);
	}
}

/// Counter of an achievement condition (None = the type is outside the counter array).
///
/// Счётчик условия достижения (None — тип вне массива счётчиков).
pub fn ach_counter_at(g: &Profile, kind: u32) -> Option<usize> {
	let n = notes(g);
	(kind >= n.first_type && (kind - n.first_type < 64 || fish_kind(g, kind))).then(|| n.counters + (kind - n.first_type) as usize * 4)
}

pub fn ach_counter(g: &Profile, d: &[u8], kind: u32) -> Option<u32> {
	ach_counter_at(g, kind).map(|o| u32_at(d, o) & 0x3FFF_FFFF)
}

pub fn set_ach_counter(g: &Profile, d: &mut [u8], kind: u32, v: u32) {
	if let Some(o) = ach_counter_at(g, kind) {
		set_u32(d, o, if v == 0 && u32_at(d, o) == 0 { 0 } else { 0x4000_0000 | v.min(0x3FFF_FFFF) });
	}
}

pub fn ach_state(g: &Profile, d: &[u8], id: usize) -> u8 {
	d[notes(g).ach + id]
}

pub fn set_ach_state(g: &Profile, d: &mut [u8], id: usize, v: u8) {
	d[notes(g).ach + id] = v;
}

/// Enemies recorded without EX, as the game counts them for "N Enemies Logged".
///
/// Записано врагов без EX — как считает игра для «N Enemies Logged».
pub fn mons_logged_count(g: &Profile, d: &[u8], list: &[Mon]) -> u32 {
	list.iter().filter(|m| !m.uncounted && mon_logged(g, d, m.id)).count() as u32
}

/// After editing the journal: the "enemies recorded" counter = the entries; achievements reached now are completed
/// (1: the player claims the reward in the game); those whose goal was reached before the edit (`before` entries) and is not now
/// are "in progress" again, claimed ones included. The others are left alone: in New Game+ the journal can start over while
/// the rewards are already claimed.
///
/// После правки журнала: счётчик «записано врагов» = записям, достижения, до которых теперь дотянули, — выполнены
/// (1: награду игрок забирает в игре); те, чья цель была набрана до правки (`before` записей) и теперь нет, — снова
/// «в процессе», в том числе забранные. Остальные не трогаются: в новой игре+ журнал может начаться
/// заново при забранных наградах.
pub fn sync_mons_achs(g: &Profile, d: &mut [u8], list: &[Mon], achs: &[Ach], before: u32) {
	sync_achs(g, d, notes(g).mons_type, mons_logged_count(g, d, list), achs, before);
}

/// Condition counter `k` = `c` and the achievements that depend on it (rules as in sync_mons_achs).
///
/// Счётчик условия `k` = `c` и достижения по нему (правила — sync_mons_achs).
fn sync_achs(g: &Profile, d: &mut [u8], k: u32, c: u32, achs: &[Ach], before: u32) {
	set_ach_counter(g, d, k, c);
	for a in achs.iter().filter(|a| a.kind == k) {
		if c >= a.goal && ach_state(g, d, a.id) == 0 {
			set_ach_state(g, d, a.id, 1);
		} else if c < a.goal && before >= a.goal {
			set_ach_state(g, d, a.id, 0);
		}
	}
}

/// Fishing notebook (Daybreak II, Horizon; checked against screenshots and saves): 12 bytes per fish: f32 record
/// (rege), u32 how many caught, u16 whose record (character number), u16 "caught". Rank A is not stored separately: the game
/// computes it from the record (checked with the "Rank A" achievement counter in 16 states).
///
/// Блокнот рыбалки (Daybreak II, Horizon; сверено со снимками и сохранениями): на рыбу 12 байт — f32 рекорд
/// (rege), u32 сколько поймано, u16 чей рекорд (номер персонажа), u16 «поймана». Ранг A отдельно не хранится: игра
/// считает его по рекорду (проверено счётчиком достижения «Rank A» на 16 состояниях).
pub struct Fishing {
	/// start of the fishing notebook: 12 bytes per fish
	///
	/// начало блокнота рыбалки: 12 байт на рыбу
	pub at: usize,
	/// fish table in data.dat
	///
	/// таблица рыб в data.dat
	pub tsv: &'static str,
	/// the first row of the list, as in the game
	///
	/// первая строка списка, как в игре
	pub first: &'static str,
	/// "28 / 28" and "Caught: 5" (Daybreak II) or "28" and "Caught: 5 x" (Horizon)
	///
	/// «28 / 28» и «Caught: 5» (Daybreak II) или «28» и «Caught: 5 x» (Horizon)
	pub of_total: bool,
	/// tackle: one row of rods by level (Horizon)
	///
	/// снасти — одна строка удочек по уровням (Horizon)
	pub by_level: bool,
	/// achievement condition types: fish kinds, kinds with rank A, tackle
	///
	/// типы условий достижений: виды рыб, виды с рангом A, снасти
	pub kinds: [Option<u32>; 3],
	/// tackle: name and item numbers by level
	///
	/// снасти: название и номера предметов по уровням
	pub gear: &'static [(&'static str, &'static [usize])],
	/// tackle counted in the achievement and the level
	///
	/// снасти, которые считаются в достижении и уровне
	pub counted: std::ops::RangeInclusive<usize>,
	/// record holders: character number, cell of the pencil portrait, name
	///
	/// рекордсмены: номер персонажа, клетка карандашного портрета, имя
	pub faces: &'static [(u16, u32, &'static str)],
}

/// Fishing notebook of Daybreak II.
///
/// Блокнот рыбалки Daybreak II.
pub static FISHING_DB2: Fishing = Fishing {
	at: 0x2701F8,
	tsv: "db2_fish.tsv",
	first: "Caught",
	of_total: true,
	by_level: false,
	kinds: [Some(146), Some(147), Some(148)],
	gear: &[("Rod", &[349, 359, 350]), ("Reel", &[351, 352]), ("Line", &[353, 354]), ("Hook", &[355, 356]), ("Outfit", &[357, 358])],
	counted: 349..=358,
	faces: &[(0, 6, "Van"), (1, 0, "Agnès"), (2, 1, "Feri"), (3, 2, "Aaron"), (6, 3, "Risette"), (4, 4, "Quatre"), (10, 5, "Judith"), (17, 7, "Swin"), (18, 8, "Nadia"), (151, 9, "Celis"), (152, 10, "Leon"), (19, 11, "Renne"), (11, 12, "Elaine"), (9, 13, "Kincaid"), (12, 14, "Shizuna"), (8, 15, "Zin"), (63, 16, "Fie")],
};

/// Fishing notebook of Horizon.
///
/// Блокнот рыбалки Horizon.
pub static FISHING_HZ: Fishing = Fishing {
	at: 0x2957A0,
	tsv: "hz_fish.tsv",
	first: "Catch List",
	of_total: false,
	by_level: true,
	kinds: [Some(132), None, None],
	gear: &[("Rod", &[345, 346, 347, 348, 349, 350])],
	counted: 345..=350,
	faces: &[(0, 6, "Van"), (1, 0, "Agnès"), (2, 1, "Feri"), (3, 2, "Aaron"), (6, 3, "Risette"), (4, 4, "Quatre"), (10, 5, "Judith"), (5, 17, "Bergard"), (17, 7, "Swin"), (18, 8, "Nadia"), (151, 9, "Celis"), (152, 10, "Leon"), (19, 11, "Renne"), (11, 12, "Elaine"), (9, 13, "Kincaid"), (12, 14, "Shizuna"), (8, 15, "Zin"), (63, 16, "Fie"), (62, 18, "Rixia"), (159, 19, "Jorda"), (20, 20, "Rean"), (21, 21, "Altina"), (22, 22, "Crow"), (23, 23, "Kevin"), (24, 24, "Rufus")],
};

pub fn fishing(g: &Profile) -> Option<&'static Fishing> {
	match g.size {
		db2::SIZE => Some(&FISHING_DB2),
		hz::SIZE => Some(&FISHING_HZ),
		_ => None,
	}
}

/// An achievement condition from the Fishing tab.
///
/// Условие достижения из вкладки «Рыбалка».
pub fn fish_kind(g: &Profile, kind: u32) -> bool {
	fishing(g).is_some_and(|f| f.kinds.contains(&Some(kind)))
}

/// A fish from <game>_fish.tsv (t_minigame_fishing), in notebook order.
///
/// Рыба из <игра>_fish.tsv (t_minigame_fishing), по порядку блокнота.
pub struct Fish {
	pub item: usize,
	pub max: f32,
	pub min: f32,
	/// rewards of ranks A, B, C: item, how many, sepith
	///
	/// награды рангов A, B, C: предмет, сколько, сепит
	pub items: [usize; 3],
	pub counts: [u32; 3],
	pub sepith: [[u32; 8]; 3],
	pub desc: String,
}

impl Fish {
	/// Only rank A (Lion King): the game has no other cards; the bound is the largest length.
	///
	/// Только ранг A (Lion King): в игре других карточек нет, граница — наибольшая длина.
	fn single(&self) -> bool {
		self.items[1] == 0 && self.items[2] == 0
	}
	/// Lower bound of rank A, exact, without rounding (Blue Marlin in Daybreak II: 141.333, so a record of 141.3 is not A yet).
	///
	/// Нижняя граница ранга A — точно, без округления (Blue Marlin в Daybreak II: 141,333 — рекорд 141,3 ещё не A).
	pub fn rank_a(&self) -> f32 {
		if self.single() { self.max } else { self.min + (self.max - self.min) * 2.0 / 3.0 }
	}
	/// The smallest rank A record to 0.1, as the game shows it.
	///
	/// Наименьший рекорд ранга A с точностью до 0,1, как показывает игра.
	fn rec_a(&self) -> f32 {
		(self.rank_a() * 10.0 - 0.001).ceil() / 10.0
	}
	pub fn is_a(&self, rec: f32, count: u32) -> bool {
		count > 0 && rec + 0.0001 >= self.rank_a()
	}
	/// Whether a caught fish has rank `n` of the card (0 = A): the game only remembers the record; lower ranks count as reached.
	///
	/// Есть ли у пойманной рыбы ранг `n` карточки (0 — A): игра помнит только рекорд, меньшие ранги считаются взятыми.
	pub fn has_rank(&self, n: usize, rec: f32, count: u32) -> bool {
		match n {
			0 => self.is_a(rec, count),
			1 => count > 0 && rec + 0.0001 >= self.min + (self.max - self.min) / 3.0,
			_ => count > 0,
		}
	}
	/// Ranks of the card: letter, from, to (None = and above).
	///
	/// Ранги карточки: буква, от, до (None — и больше).
	pub fn ranks(&self) -> Vec<(&'static str, f32, Option<f32>)> {
		let round = |v: f32| (v * 10.0).round() / 10.0;
		let (a, b) = (round(self.rank_a()), round(self.min + (self.max - self.min) / 3.0));
		if self.single() { vec![("A", a, None)] } else { vec![("A", a, None), ("B", b, Some(a - 0.1)), ("C", self.min, Some(b - 0.1))] }
	}
}

pub fn fishes(tsv: &str) -> Vec<Fish> {
	fn list<T: std::str::FromStr + Copy + Default, const N: usize>(s: &str) -> Option<[T; N]> {
		let v: Vec<T> = s.split(',').filter_map(|x| x.parse().ok()).collect();
		v.try_into().ok()
	}
	tsv.lines()
		.filter(|l| !l.starts_with('#'))
		.filter_map(|l| {
			let f: Vec<&str> = l.split('\t').collect();
			let s: [u32; 24] = list(f.get(5)?)?;
			let mut sepith = [[0; 8]; 3];
			for (k, v) in s.into_iter().enumerate() {
				sepith[k / 8][k % 8] = v;
			}
			Some(Fish { item: f[0].parse().ok()?, max: f[1].parse().ok()?, min: f[2].parse().ok()?, items: list(f[3])?, counts: list(f[4])?, sepith, desc: f.get(6).unwrap_or(&"").to_string() })
		})
		.collect()
}

/// Record, how many caught, whose record.
///
/// Рекорд, сколько поймано, чей рекорд.
pub fn fish_rec(f: &Fishing, d: &[u8], i: usize) -> (f32, u32, u16) {
	let o = f.at + i * 12;
	(f32::from_bits(u32_at(d, o)), u32_at(d, o + 4), u16::from_le_bytes([d[o + 8], d[o + 9]]))
}

/// Write a fish; caught 0 clears the entry, as for a fish never caught.
///
/// Записать рыбу; поймано 0 — запись обнуляется, как у не пойманной.
pub fn set_fish(f: &Fishing, d: &mut [u8], i: usize, rec: f32, count: u32, who: u16) {
	let o = f.at + i * 12;
	if count == 0 {
		d[o..o + 12].fill(0);
		return;
	}
	set_u32(d, o, rec.to_bits());
	set_u32(d, o + 4, count);
	d[o + 8..o + 10].copy_from_slice(&who.to_le_bytes());
	d[o + 10..o + 12].copy_from_slice(&1u16.to_le_bytes());
}

/// Fish check mark: caught (a new one: once, the record at the lower bound of rank A, the record holder is the main hero;
/// what is recorded is never lowered) or cleared.
///
/// Галка рыбы: поймана (новая — 1 раз, рекорд по нижней границе ранга A, рекордсмен — главный герой; записанное не
/// уменьшается) или снята.
pub fn mark_fish(f: &Fishing, d: &mut [u8], i: usize, x: &Fish, on: bool) {
	let (rec, count, who) = fish_rec(f, d, i);
	if !on {
		set_fish(f, d, i, 0.0, 0, 0);
	} else {
		set_fish(f, d, i, if x.is_a(rec, count) { rec } else { x.rec_a() }, count.max(1), if count > 0 { who } else { 0 });
	}
}

/// Rank A: setting works like mark_fish; clearing puts the record just below the bound (a fish with one rank has nothing to clear).
///
/// Ранг A: поставить — как mark_fish; снять — рекорд чуть меньше границы (у рыбы с одним рангом снимать нечего).
pub fn set_rank_a(f: &Fishing, d: &mut [u8], i: usize, x: &Fish, on: bool) {
	let (rec, count, who) = fish_rec(f, d, i);
	if on {
		mark_fish(f, d, i, x, true);
	} else if x.is_a(rec, count) && !x.single() {
		set_fish(f, d, i, x.rec_a() - 0.1, count, who);
	}
}

/// Kinds caught, kinds with rank A, tackle (as the game's achievements count them).
///
/// Видов поймано, видов с рангом A, снастей (как считают достижения игры).
pub fn fish_counts(g: &Profile, f: &Fishing, d: &[u8], list: &[Fish]) -> [u32; 3] {
	let mut c = [0; 3];
	for (i, x) in list.iter().enumerate() {
		let (rec, n, _) = fish_rec(f, d, i);
		c[0] += u32::from(n > 0);
		c[1] += u32::from(x.is_a(rec, n));
	}
	c[2] = f.counted.clone().filter(|&id| item_count(g, d, id) > 0).count() as u32;
	c
}

/// After editing fishing: the counters and achievements (`before` = the numbers before the edit).
///
/// После правки рыбалки — счётчики и достижения (`before` — числа до правки).
pub fn sync_fish(g: &Profile, f: &Fishing, d: &mut [u8], list: &[Fish], achs: &[Ach], before: [u32; 3]) {
	let now = fish_counts(g, f, d, list);
	for k in 0..3 {
		if let Some(kind) = f.kinds[k]
			&& (now[k] != before[k] || ach_counter(g, d, kind).is_some_and(|c| c < now[k]))
		{
			sync_achs(g, d, kind, now[k], achs, before[k]);
		}
	}
}

/// Daybreak: when the L.G.C. scale reaches Lv3, the game gives the Holo Core Mare form of its side
/// (t_hollowcore 3301 Law, 3302 Gray, 3303 Chaos; checked on save020/021/034). The editor gives it the same way and takes nothing away.
///
/// Daybreak: когда шкала L.G.C. доходит до Lv3, игра выдаёт форму Holo Core Mare своей стороны
/// (t_hollowcore 3301 Law, 3302 Gray, 3303 Chaos; сверено save020/021/034). Выдаём так же; ничего не забираем.
pub fn give_mare_form(g: &Profile, d: &mut [u8], k: usize) {
	if g.size != DB1_SIZE || k > 2 {
		return;
	}
	let id = 3301 + k;
	if lgc_level(g, k, lgc(g, d, k)).0 >= 3 && item_count(g, d, id) == 0 {
		set_item_count(g, d, id, 1);
	}
}

/// Inventory tabs as in the game's English version (Daybreak has no "Droplets").
///
/// Вкладки инвентаря, как в английской версии игры (у DB1 нет «Droplets»).
pub const TABS: [&str; 9] = ["Items", "Cooking", "Weapons", "Armor", "Acc.", "Quartz", "Mats.", "Key", "Holo Cores"];
/// Inventory tabs of Daybreak II and Horizon.
///
/// Вкладки инвентаря Daybreak II и Horizon.
pub const TABS_DB2: [&str; 10] = ["Items", "Droplets", "Cooking", "Weapons", "Armor", "Acc.", "Quartz", "Mats.", "Key", "Holo Cores"];
pub const TABS_HZ: [&str; 10] = TABS_DB2;

/// The item's tab comes from the category in t_item (+24), the same in Daybreak, Daybreak II and Horizon:
/// 1 Items (kind 3/4 Cooking, 36 Droplets), 12-13 Weapons, 14-15 Armor, 16 Acc., 22 Quartz,
/// 30 Mats. (materials, Trade, ingredients, fish, bait, Analysis Support), 20/21/23/25 Holo Cores, the rest Key
/// (in Daybreak II / Horizon also Skill Stones, rods, BGM, like the game's ItemTabType).
/// Sepith and internal items (kind 0) go nowhere: they are fields of the main menu.
///
/// Вкладка предмета — по категории из t_item (+24), одинаково в DB1, DB2, Horizon:
/// 1 — Items (вид 3/4 — Cooking, 36 — Droplets), 12–13 — Weapons, 14–15 — Armor, 16 — Acc., 22 — Quartz,
/// 30 — Mats. (материалы, Trade, ингредиенты, рыба, наживка, Analysis Support), 20/21/23/25 — Holo Cores, остальное — Key
/// (в DB2/Horizon там и Skill Stone, удочки, BGM — как ItemTabType игры).
/// Сепит и служебные (вид 0) — ни в какую: это поля главного меню.
pub fn item_tab(g: &Profile, it: &Item) -> Option<usize> {
	if it.kind == 0 || (310..=319).contains(&it.id) || g.hidden.contains(&it.id) {
		return None;
	}
	let name = match it.cat {
		1 if it.kind == 36 => "Droplets",
		1 if matches!(it.kind, 3 | 4) => "Cooking",
		1 => "Items",
		12 | 13 => "Weapons",
		14 | 15 => "Armor",
		16 => "Acc.",
		22 => "Quartz",
		30 => "Mats.",
		20 | 21 | 23 | 25 => "Holo Cores",
		_ => "Key",
	};
	g.tabs.iter().position(|&t| t == name)
}

