//! Saves of Cold Steel I–IV and Trails into Reverie (Erebonia-SaveEditor): reading, fields, writing with a backup copy.
//!
//! CS-1, CS-2: the file has no compression and no checksum, the u32 at the start = the file size. CS-3, CS-4: u32 2, 1 / 3, 2, the file size in
//! the u32 at 0x08; in CS-4 the u32 at 0x0C is the CRC32 of the data from 0x10 (the initial value is the data length, no final XOR;
//! ed8_4_PC.exe 0x9C010), it is recalculated on writing. Reverie: the file is one Zstandard frame with 1,720,032 bytes inside, the sum is as in
//! CS-4. Slots are `saveNNN.dat` and `autosaveNN.dat` in `Saved Games\Falcom\ed8` (CS-1), `ed8_2` (CS-2) and so on; `*_t.dat`, `thumbNNN.bmp`,
//! `sdslot.dat` are thumbnails and shared data.
//!
//! Сохранения Cold Steel I–IV и Trails into Reverie (Erebonia-SaveEditor): чтение, поля, запись с резервной копией.
//!
//! CS-1, CS-2: файл без сжатия и без контрольной суммы, u32 в начале = размер файла. CS-3, CS-4: u32 2, 1 / 3, 2, размер файла в u32 0x08;
//! у CS-4 в u32 0x0C — CRC32 данных с 0x10 (начальное значение — длина данных, без обращения в конце; ed8_4_PC.exe 0x9C010), при записи
//! пересчитывается. Reverie: файл — один кадр Zstandard, внутри 1 720 032 байта, сумма как у CS-4. Слоты — `saveNNN.dat` и `autosaveNN.dat` в
//! `Saved Games\Falcom\ed8` (CS-1), `ed8_2` (CS-2) и так далее; `*_t.dat`, `thumbNNN.bmp`, `sdslot.dat` — миниатюры и общие данные.

use super::Game;
use std::path::{Path, PathBuf};

/// Layout of one game's save.
///
/// Устройство сохранения одной игры.
pub struct Profile {
	pub game: Game,
	/// the game's key in the tables and settings: "cs1", "cs2"
	///
	/// ключ игры в таблицах и настройках: "cs1", "cs2"
	pub key: &'static str,
	/// save folder from the user's profile
	///
	/// папка сохранений от профиля пользователя
	pub folder: &'static str,
	/// size of a save file
	///
	/// размер файла сохранения
	pub size: usize,
	/// character records: start, step, how many (record number = character number in t_name)
	///
	/// записи персонажей: начало, шаг, сколько мест (номер записи = номер персонажа в t_name)
	pub chars: usize,
	pub char_step: usize,
	pub char_count: usize,
	/// equipment: start, step, how many places (weapon, armor, shoes, 2 accessories, costumes)
	///
	/// снаряжение: начало, шаг, сколько мест (оружие, броня, обувь, 2 аксессуара, костюмы)
	pub equip: usize,
	pub equip_slots: usize,
	pub equip_count: usize,
	/// orbment: master quartz and 8 slots (9 x u16), step 0x12
	///
	/// орбмент: мастер-кварц и 8 гнёзд (9 × u16), шаг 0x12
	pub orb: usize,
	pub orb_count: usize,
	/// inventory: 2048 records (u16 number, u16 amount, then zeros)
	///
	/// инвентарь: 2048 записей (u16 номер, u16 количество, дальше нули)
	pub items: usize,
	pub item_step: usize,
	/// sepith 7 x u32 (Earth, Water, Fire, Wind, Time, Space, Mirage), the number shown with an icon in the menu, mira
	///
	/// сепит 7 × u32 (Earth, Water, Fire, Wind, Time, Space, Mirage), число со значком в меню, мира
	pub sepith: usize,
	pub mass: usize,
	pub mira: usize,
	/// casino tokens (Token), u32, only in CS-4
	///
	/// жетоны казино (Token), u32 — только CS-4
	pub tokens: Option<usize>,
	/// play time of the slot: f64, seconds. (The u32 in 1/60 s at CS-1 0xB74 / CS-2 0x2AB8 is not the slot's time: it is the same in dozens of saves; its meaning is unknown.)
	///
	/// время игры слота — f64, секунды. (u32 в 1/60 с по CS-1 0xB74 / CS-2 0x2AB8 — не время слота: одно и то же в десятках сохранений; что это — не выяснено)
	pub playtime: usize,
	/// difficulty, a byte: Easy 1, Normal 0, Hard 2, Nightmare 3
	///
	/// сложность — байт: Easy 1, Normal 0, Hard 2, Nightmare 3
	pub difficulty: usize,
	/// map name (an ASCII string)
	///
	/// имя карты (строка ASCII)
	pub map: usize,
	/// slot description the game shows on loading (UTF-8 in the game's language: a place or a note)
	///
	/// описание слота, которое игра показывает при загрузке (UTF-8 на языке игры: место или пометка слота)
	pub desc: usize,
	/// chapter (u32): the place in `chapters` after subtracting `chapter_base`
	///
	/// глава (u32): место в `chapters` после вычета `chapter_base`
	pub chapter: usize,
	pub chapter_base: u32,
	/// chapters as on the game's save screen (t_text); an empty string is a value the game has no title for
	///
	/// главы — как на экране сохранений игры (t_text); пустая строка — значение, которому игра названия не даёт
	pub chapters: &'static [&'static str],
	/// battle records (Note -> Battle -> Record, "Combat History"): u32 in a row, captions as in the game
	///
	/// боевые записи (Note → Battle → Record, «Combat History»): u32 подряд, подписи — как в игре
	pub battle: usize,
	pub battle_stats: &'static [&'static str],
	/// enemy journal (Note -> Battle), right after the play time; a record is the name char[0x20] and a u16: the high byte is what is open (0x7F:
	/// everything), the low one is apparently the number of wins (up to 255); CS-2 also has a u16 level; the list has no gaps up to the first
	/// empty record; there is room up to the next data of the file
	///
	/// журнал врагов (Note → Battle): сразу после времени игры; запись — имя char[0x20] и u16: старший байт — что открыто
	/// (0x7F — всё), младший — похоже, число побед (до 255); у CS-2 ещё u16 уровень; список без пропусков до первой пустой записи; мест — до следующих данных файла
	pub journal: usize,
	pub journal_step: usize,
	pub journal_cap: usize,
	/// fishing (Note -> Fishing): the fish number k of t_notefish: F = fish + k*fish_step: u8x3, F+4 f32 record; fishing places u32x6 from F - fish_spots;
	/// times caught u16 at F - fish_caught + 2k (their sum = Times Fished)
	///
	/// рыбалка (Note → Fishing): рыба с номером k из t_notefish — F = fish + k·fish_step: u8×3, F+4 f32 рекорд; места ловли u32×6 с
	/// F − fish_spots; поймано u16 по F − fish_caught + 2k (сумма по рыбам = Times Fished)
	pub fish: usize,
	pub fish_step: usize,
	pub fish_spots: usize,
	pub fish_caught: usize,
	/// angler points: current and total (u32 in a row); Times Fished (u32)
	///
	/// очки рыболова: текущие и всего (u32 подряд); Times Fished (u32)
	pub angler: usize,
	pub times_fished: usize,
	/// numbers of ordinary slots (for "Save to new slot")
	///
	/// номера обычных слотов (для «Записать в новый слот»)
	pub slots: (u32, u32),
	/// party (u16, 0xFFFF: empty): 4 places in battle, 4 in reserve, a copy of the reserve; right before the character records
	///
	/// состав отряда (u16, 0xFFFF — пусто): 4 места в бою, 4 места запаса, копия запаса; сразу перед записями персонажей
	pub lineup: usize,
	/// the second party list with the same layout (in CS-2: aboard the "Courageous"): when it isn't empty, the party is in it and the first one has only the one who walks around the map (Rean)
	///
	/// второй список отряда той же раскладки (у CS-2 — на борту «Courageous»): когда он не пуст, отряд в нём, а в первом — только тот, кто ходит по карте (Rean)
	pub lineup2: Option<usize>,
	/// playable characters: Class VII and playable guests: Sara and Angelica in CS-1, Sara … Crow in CS-2. The records 16–28 of CS-1 and 48–71 of CS-2 (tests, horses, the bike, knights) are not party characters.
	///
	/// играбельные персонажи: Class VII и играбельные гости — у CS-1 Sara и Angelica, у CS-2 Sara … Crow. Записи 16–28 CS-1 и 48–71 CS-2 (пробные, лошади, байк, рыцари) не персонажи отряда.
	pub main: &'static [u32],
	/// who else can be added, which of them are guests and which are hidden (visible with the "Show hidden characters" tick in About)
	///
	/// кого ещё можно добавить, кто из них гость и кто спрятан — виден с галкой «Показывать скрытых персонажей» в «О программе»
	pub more: &'static [u32],
	pub guests: &'static [u32],
	pub hidden: &'static [u32],
	/// Guest/Extra seats in Party (CS-4, Reverie): how many to show and who can be placed only there. In CS-4 and in Reverie's story a guest stands at the end of the party list with the mark 0x1000000 in their word
	///
	/// места Guest/Extra в «Отряде» (CS-4, Reverie): сколько показывать и кого можно поставить только туда. У CS-4 и в сюжете Reverie гость стоит в конце списка отряда с отметкой 0x1000000 в своём слове
	pub guest_slots: usize,
	pub extra_only: &'static [u32],
	/// Angler Rank, a script variable (u32; in CS-1 no. 41 of 64 from 0x67818, in CS-2 no. 22 of 96 from 0x69AEC, this is how the game writes them):
	/// 0…3, the titles are in t_text; after a new fish is caught, the game raises it by one if there are enough varieties
	/// (ed8.exe 0x60F6CD, ed8_2_PC_US.exe 0x5A8C1D); the highest rank comes only from a story event
	///
	/// Angler Rank — переменная сценария (u32; у CS-1 №41 из 64 с 0x67818, у CS-2 №22 из 96 с 0x69AEC — так их пишет игра):
	/// 0…3, названия — t_text; после поимки новой рыбы игра поднимает его на ступень, если видов не меньше порога
	/// (ed8.exe 0x60F6CD, ed8_2_PC_US.exe 0x5A8C1D); высший ранг — только сюжетное событие
	pub angler_rank: usize,
	pub anglers: [&'static str; 4],
	pub rank_up: (usize, usize),
	/// the student's rank (the Quest page and Student Identification of the notebook): rank 0…14 and AP (u16) are script variables; the rank is always the highest the AP is enough for, thresholds and rewards are in t_quest QSRank
	///
	/// ранг студента (страница Quest и Student Identification записной книжки): ранг 0…14 и AP (u16) — переменные сценария; ранг — всегда наибольший, на который хватает AP, пороги и награды — t_quest QSRank
	pub rank: usize,
	pub ap: usize,
	pub ranks: &'static [(&'static str, u32, [u16; 2])],
	/// Student Identification: Current AP = AP + bonus AP; Extracurricular Activities; Field Study Tasks (not in CS-2)
	///
	/// Student Identification: Current AP = AP + бонусные AP; Extracurricular Activities; Field Study Tasks (у CS-2 нет)
	pub bonus_ap: usize,
	pub extra: usize,
	pub field_study: Option<usize>,
	/// script flags (a bit per flag), this is how the game writes them; medals are flags; CS-2 also has the large medal and the flag "don't show the rank" (Prologue / Act 1, Rean is away from the academy)
	///
	/// флаги сценария (бит на флаг) — так их пишет игра; медали — флаги; у CS-2 ещё большая медаль и флаг «ранг не показывать»
	/// (Prologue / Act 1, Рин вне академии)
	pub flags: usize,
	/// the flag "this is New Game+" (set in all the slots with carried-over data and in no ordinary one), by which the scripts open what an ordinary game doesn't have; in CS-4 and Reverie it only skips the tutorials, every game has the tick
	///
	/// флаг «это новая игра+» (стоит во всех слотах с перенесёнными данными и ни в одном обычном), по которому сцены открывают то, чего нет в обычной игре; у CS-4 и Reverie он лишь пропускает обучение, галка есть у всех
	pub ng_flag: u16,
	pub medals: &'static [u16],
	pub medal_big: Option<u16>,
	pub rank_hidden: Option<u16>,
	/// name, class and captions of the medals on the student page (t_text, I_SYSTEM.note2)
	///
	/// имя, класс и подпись медалей страницы студента (t_text, I_SYSTEM.note2)
	pub student: [&'static str; 3],
	/// enemies' difficulty factor, %, by the difficulty byte (Normal 0, Easy 1, Hard 2, Nightmare 3): in CS-1 a shift from the exe (0 / +6 / -4 / -9 -> (20 - shift) * 5 %), in CS-2 t_status game_difficulty
	///
	/// множитель сложности врагов, % — по байту сложности (Normal 0, Easy 1, Hard 2, Nightmare 3): CS-1 — сдвиг из exe
	/// (0 / +6 / −4 / −9 → (20 − сдвиг) × 5 %), CS-2 — t_status game_difficulty
	pub diff_pct: [u32; 4],
	/// where the u32 with the file size is: at the start in CS-1, CS-2, at 0x08 in CS-3, CS-4
	///
	/// где u32 с размером файла: CS-1, CS-2 — с начала, CS-3, CS-4 — с 0x08
	pub size_at: usize,
	/// CS-4: CRC32 of the data from 0x10 in the u32 at 0x0C (recalculated on writing)
	///
	/// CS-4: CRC32 данных с 0x10 в u32 0x0C (пересчитывается при записи)
	pub crc: bool,
	/// length of the slot description (up to 0x80 bytes in CS-3, CS-4)
	///
	/// длина описания слота (CS-3, CS-4 — до 0x80 байт)
	pub desc_len: usize,
	/// LV (u16) and EXP (u32) in a character record; the character's fields (STR…ADF are u32 in CS-4)
	///
	/// LV (u16) и EXP (u32) в записи персонажа; поля персонажа (у CS-4 STR…ADF — u32)
	pub level_off: usize,
	pub exp_off: usize,
	pub char_fields: &'static [CharField],
	/// difficulties in the order of the game's menu: (value, title)
	///
	/// сложности в порядке меню игры: (значение, название)
	pub difficulties: &'static [(u8, &'static str)],
	/// cell of the Earth crystal in icons.png (then in the order of the elements, +7: Sepith Mass)
	///
	/// клетка кристалла Earth в icons.png (дальше по порядку стихий, +7 — Sepith Mass)
	pub sepith_cell: u32,
	/// CS-3, CS-4: the party is 4 in battle and `lineup_len - 4` places "support, then reserve" in a row; the support also has a list of its own (4 places, no more than 3 are taken in CS-3); CS-4 has a second party (split by the story) with its own support. 0: CS-1, CS-2
	///
	/// CS-3, CS-4: отряд — 4 в бою и `lineup_len − 4` мест «поддержка, затем запас» подряд; поддержка — ещё и свой список
	/// (4 места, у CS-3 занято не больше 3); у CS-4 есть второй отряд (сюжетно разделённый) со своей поддержкой. 0 — CS-1, CS-2
	pub lineup_len: usize,
	pub support: usize,
	pub support_max: usize,
	pub support2: Option<usize>,
	/// enemy journal: +0x22 is the enemy's level (CS-2…CS-4)
	///
	/// журнал врагов: +0x22 — уровень врага (CS-2…CS-4)
	pub journal_level: bool,
	/// CS-3, CS-4: the page Note -> Main (Student Identification in CS-1, CS-2)
	///
	/// CS-3, CS-4: страница Note → Main (у CS-1, CS-2 — Student Identification)
	pub main_page: Option<MainPage>,
	/// CS-3, CS-4: fishing (in CS-1, CS-2: fish, fish_step…)
	///
	/// CS-3, CS-4: рыбалка (у CS-1, CS-2 — fish, fish_step …)
	pub fish34: Option<Fish34>,
	/// CS-3, CS-4: enemies' difficulty: (value, game_difficulty addition, status_revise shares [HP, STR, DEF, ATS, ADF, SPD, BRK], %): a number's percentage = 100 + addition * share * the enemy's share (t_status char_revise, knights and some bosses in CS-3) / 10000
	///
	/// CS-3, CS-4: сложность врагов — (значение, прибавка game_difficulty, доли status_revise [HP, STR, DEF, ATS, ADF, SPD, BRK], %):
	/// процент числа = 100 + прибавка × доля × доля врага (t_status char_revise, у CS-3 рыцари и часть боссов) / 10000
	pub diff34: &'static [(u8, i32, [i32; 7])],
	/// CS-4: the "with us" marks (a u32 per character, bit 0). When the second party is shown, the reserve in the game's menu is everyone with the mark who is neither in the party nor in support, not only the list
	///
	/// CS-4: отметки «с нами» (u32 на персонажа, бит 0). Показан второй отряд — запас в меню игры — все с отметкой, кто не в отряде и не в поддержке, а не только список
	pub roster: Option<usize>,
	/// the bit of this mark (0 in CS-4; in Reverie 0x20000000, "is in the Reverie Corridor") and how many equal sets of marks there are, 0x100 apart
	///
	/// бит этой отметки (CS-4 — 0; Reverie — 0x20000000 «есть в Reverie Corridor») и сколько одинаковых наборов отметок через 0x100
	pub roster_bit: u32,
	pub roster_sets: usize,
	/// places in the inventory; in Reverie the amount is a u32 at +4, not a u16 at +2
	///
	/// мест в инвентаре; Reverie: количество — u32 с +4, а не u16 с +2
	pub item_slots: usize,
	pub item_wide: bool,
	/// number of the item "Earth Sepith" (then in the order of the elements, +7: Sepith Mass): 241 in CS-1…CS-4, 310 in Reverie
	///
	/// номер предмета «Earth Sepith» (дальше по порядку стихий, +7 — Sepith Mass): CS-1…CS-4 — 241, Reverie — 310
	pub sepith_item: u16,
	/// items the game's menu keeps next to mira: (number, caption, full name); in Reverie: U-Material, Phantasmal Shard
	///
	/// предметы, которые меню игры держит рядом с мирой: (номер, подпись, полное название) — Reverie: U-Material, Phantasmal Shard
	pub materials: &'static [(u16, &'static str, &'static str)],
	pub tabs: &'static [(&'static str, &'static str)],
	/// the save file is compressed (one Zstandard frame): Reverie
	///
	/// файл сохранения сжат (один кадр Zstandard) — Reverie
	pub packed: bool,
	/// medal items of the Main page (name and description are in the tip)
	///
	/// предметы-медали страницы Main (название и описание — в подсказке)
	pub medal_items: &'static [u16],
	/// Reverie's own: Extra seats, order of the reserve, the notebook, Rufus's reveal
	///
	/// Reverie — своё: места Extra, порядок запаса, книжка записной, раскрытие Rufus
	pub rv: Option<Reverie>,
}

/// Reverie's own. A character's word 0x17F04 + 4*no., three sets 0x100 apart: 0: story, 1: Reverie Corridor, 2: Daydream episodes (the story mark `daydream`); the set in use is `roster_o`.
///
/// Своё у Reverie. Слово персонажа 0x17F04 + 4·№ — три набора через 0x100: 0 — сюжет, 1 — Reverie Corridor, 2 — эпизоды Daydream
/// (отметка сюжета `daydream`); какой действует — `roster_o`.
#[derive(Clone, Copy)]
pub struct Reverie {
	/// bit of an Extra seat on the Party Select screen (Scherazard and KeA: Profile::extra_only)
	///
	/// бит места Extra экрана Party Select (Scherazard и KeA — Profile::extra_only)
	pub extra_bit: u32,
	pub daydream: u16,
	/// order of the reserve on the Party Select screen: the byte 32 + place, 0 for the party
	///
	/// порядок запаса на экране Party Select: байт 32 + место, у команды 0
	pub order: usize,
	/// which notebook is opened (u32: 0 Rean, 1 Lloyd, 2 Rufus)
	///
	/// какая записная книжка открыта (u32: 0 Rean, 1 Lloyd, 2 Rufus)
	pub notebook: usize,
	/// the story mark "C is Rufus": before it the game writes "C" and shows the mask
	///
	/// отметка сюжета «C — это Rufus»: до неё игра пишет «C» и показывает маску
	pub unmasked: u16,
	/// progress (u32: 8 and 12: Coda, 9…11: routes) and route (1 Rean, 2 Lloyd, 4 Rufus): the slot's caption on the loading screen
	///
	/// ход (u32: 8 и 12 — Coda, 9…11 — маршруты) и маршрут (1 Rean, 2 Lloyd, 4 Rufus) — подпись слота на экране загрузки
	pub turn: usize,
	pub route: usize,
}

/// Guest mark in a character's word (CS-4, Reverie): this is how the game keeps KeA, Elise and Alfin at the end of the party list.
///
/// Отметка гостя в слове персонажа (CS-4, Reverie): так игра держит KeA, Elise и Alfin в конце списка отряда.
const GUEST_BIT: u32 = 0x0100_0000;

/// Reverie: the records 0…55 are characters, 56…63 are empty (HP 0) in all the slots.
///
/// Reverie: записи 0…55 — персонажи, 56…63 пустые (HP 0) во всех слотах.
const RV_REAL: u32 = 56;

/// Rufus in Reverie: "C" until the reveal.
///
/// Rufus у Reverie: до раскрытия — «C».
pub const RUFUS: usize = 44;

/// The party of CS-3 / CS-4 as shown: where it is (list, support), whether it is the second party, and who is in battle, in support, in reserve.
///
/// Показанный отряд CS-3 / CS-4: где он лежит (список, поддержка), второй ли это отряд, и кто в бою, в поддержке, в запасе.
pub struct Lineup34 {
	pub at: usize,
	pub sup: usize,
	pub two: bool,
	pub battle: Vec<u32>,
	pub support: Vec<u32>,
	pub reserve: Vec<u32>,
	/// the reserve comes from the "with us" marks (Profile::roster), places are not counted
	///
	/// запас — по отметкам «с нами» (Profile::roster), мест не считается
	pub roster: bool,
}

/// Note -> Main of CS-3 (Instructor Certification) and CS-4: script variables (u32): rank no. 14, AP no. 15, addition no. 16 (the profile's fields rank,
/// ap, bonus_ap), rating no. 18, class no. 19; Requests Completed: no. 20 in CS-3, in CS-4 the number of quests 1…41 marked as completed (bit 2
/// of the byte +2 of a quest record, 256 x 0x40); CS-4 also has chests, script flags (Chests 0x1400…0x17AF, Trial Chests 0x17B0…0x17E7,
/// only even ones).
///
/// Note → Main у CS-3 (Instructor Certification) и CS-4: переменные сценария (u32) — ранг №14, AP №15, добавка №16 (поля профиля rank, ap,
/// bonus_ap), рейтинг №18, ступень №19; Requests Completed — у CS-3 №20, у CS-4 — число заданий 1…41 с отметкой «выполнено» (бит 2
/// байта +2 записи задания, 256 × 0x40); у CS-4 ещё сундуки — флаги сценария (Chests 0x1400…0x17AF, Trial Chests 0x17B0…0x17E7,
/// только чётные).
#[derive(Clone, Copy)]
pub struct MainPage {
	pub title: &'static str,
	pub name: &'static str,
	pub class: &'static str,
	pub rank_label: &'static str,
	pub rating_label: &'static str,
	pub grade_label: &'static str,
	pub rating: usize,
	pub grade: usize,
	pub requests: Option<usize>,
	pub quests: Option<usize>,
	/// the second "Class" line (CS-3: the instructor's subjects)
	///
	/// вторая строка «Class» (CS-3 — предметы преподавателя)
	pub class2: &'static str,
	/// CS-4: the flag "Act 2 and later": the photo with white hair, before it the former one; the flag with which the rank on the page is empty (ed8_4_PC.exe 0x4C5309, 0x4C564A)
	///
	/// CS-4: флаг «Act 2 и дальше» — фото с белыми волосами, до него — прежнее; флаг, при котором ранг на странице пуст
	/// (ed8_4_PC.exe 0x4C5309, 0x4C564A)
	pub photo_flag: Option<u16>,
	pub rank_blank: Option<u16>,
	/// classes: title and rating threshold (t_quest SchoolGrade); the game raises the class not at once but at story moments
	///
	/// ступени: название и порог рейтинга (t_quest SchoolGrade) — игра поднимает ступень не сразу, в сюжетные моменты
	pub grades: &'static [(&'static str, u32)],
}

impl MainPage {
	/// Class by the rating: the highest it is enough for.
	///
	/// Ступень по рейтингу — наибольшая, на которую его хватает.
	pub fn grade_for(&self, rating: u32) -> usize {
		self.grades.iter().rposition(|g| rating >= g.1).unwrap_or(0)
	}
}

/// Fishing of CS-3, CS-4, Reverie: fish k: R = r + k * 0xB0; R - 0x10 u32 x 3: fishing places; R - 4 u8 x 3: "a fish of this size was caught"; R f32: record;
/// R + 4 u16: Record Holder (0xFFFF: nobody); R + 6 + 2k u16: Times Caught. Catches are pairs of u16 "character, count" (catch_n places), their
/// sum = the sum of Times Caught; Fish Types Caught u32: varieties with Times Caught > 0. CS-3 shows Catches in rows by angler `rows` (empty
/// ones too), CS-4 one after another.
///
/// Рыбалка CS-3, CS-4, Reverie: рыба k — R = r + k × 0xB0; R − 0x10 u32 × 3 — места ловли; R − 4 u8 × 3 — «ловил рыбу этого размера»; R f32 —
/// рекорд; R + 4 u16 — Record Holder (0xFFFF — никто); R + 6 + 2k u16 — Times Caught. Catches — пары u16 «персонаж, число» (catch_n мест),
/// сумма = сумме Times Caught; Fish Types Caught u32 — видов с Times Caught > 0. CS-3 показывает Catches строками по рыбакам `rows` (пустые
/// тоже), CS-4 — подряд.
#[derive(Clone, Copy)]
pub struct Fish34 {
	pub r: usize,
	pub types: usize,
	pub catches: usize,
	pub catch_n: usize,
	pub rows: &'static [u16],
	/// step of a fish record: 0xB0 in CS-3, CS-4, 0xA0 in Reverie
	///
	/// шаг записи рыбы: CS-3, CS-4 — 0xB0, Reverie — 0xA0
	pub step: usize,
	/// fishing gear: number of the first of 12
	///
	/// снасти: номер первой из 12
	pub gear: u16,
	/// Reverie: `rows` lists only those who have already appeared in this story line (Profile::met)
	///
	/// Reverie: строки `rows` — только у тех, кто уже появился в этой линии сюжета (Profile::met)
	pub met: bool,
}

pub const CS1: Profile = Profile {
	game: Game::Cs1,
	key: "cs1",
	folder: r"Saved Games\Falcom\ed8",
	size: 460_992,
	chars: 0x480,
	char_step: 0x50,
	char_count: 32,
	equip: 0xE80,
	equip_slots: 7,
	equip_count: 20,
	orb: 0x11C0,
	orb_count: 20,
	items: 0x40C24,
	item_step: 0x24,
	sepith: 0x657D4,
	mass: 0x657F0,
	mira: 0x65814,
	tokens: None,
	playtime: 0x6B748,
	difficulty: 0x67848,
	map: 0x40C,
	desc: 0x414,
	chapter: 0x67824,
	chapter_base: 0,
	battle: 0x671B8,
	journal: 0x6B750,
	fish: 0x66124,
	fish_step: 0xA4,
	fish_spots: 0x7C,
	fish_caught: 0x64,
	angler: 0x658D0,
	times_fished: 0x673E0,
	journal_step: 0x42,
	journal_cap: 312,
	battle_stats: &["Battles", "Victories", "Character K.O.s", "Escapes", "Enemies Slain", "Advantage", "Double Advantage", "Triple Advantage", "Enemy Advantage", "Retries", "S-Breaks", "Counters", "Link Attacks", "Assists", "Rushes", "Bursts"],
	chapters: &["Prologue", "Chapter 1", "Chapter 2", "Chapter 3", "Chapter 4", "Chapter 5", "Chapter 6", "", "Final Chapter"],
	slots: (0, 398),
	lineup: 0x466,
	lineup2: None,
	main: &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12],
	more: &[],
	guests: &[],
	hidden: &[],
	guest_slots: 0,
	extra_only: &[],
	angler_rank: 0x678BC,
	anglers: ["White Angler", "Brown Angler", "Black Angler", "Red Angler"],
	rank_up: (6, 12),
	rank: 0x6785C,
	ap: 0x67860,
	ranks: &[("Rank B7", 0, [0, 0]), ("Rank B6", 20, [2313, 0]), ("Rank B5", 45, [611, 0]), ("Rank B4", 70, [2116, 0]), ("Rank B3", 100, [612, 0]), ("Rank B2", 130, [2188, 0]), ("Rank B1", 160, [613, 0]), ("Rank A7", 190, [2224, 0]), ("Rank A6", 220, [640, 0]), ("Rank A5", 250, [575, 0]), ("Rank A4", 280, [2258, 0]), ("Rank A3", 310, [614, 0]), ("Rank A2", 340, [524, 0]), ("Rank A1", 380, [2026, 2288]), ("Rank A0", 430, [663, 0])],
	bonus_ap: 0x678CC,
	extra: 0x67868,
	field_study: Some(0x67864),
	flags: 0x67418,
	ng_flag: 259,
	medals: &[0x1AA, 0x1AB, 0x1AC, 0x1AD],
	medal_big: None,
	rank_hidden: None,
	student: ["Rean Schwarzer", "Year 1 Class VII", "Lionheart Medals"],
	diff_pct: [100, 70, 120, 145],
	journal_level: false,
	size_at: 0,
	crc: false,
	desc_len: 0x40,
	level_off: 0x24,
	exp_off: 0x28,
	char_fields: &CHAR_FIELDS,
	difficulties: &DIFFICULTY,
	sepith_cell: 87,
	lineup_len: 0,
	support: 0,
	support_max: 0,
	support2: None,
	main_page: None,
	fish34: None,
	diff34: &[],
	roster: None,
	roster_bit: 1,
	roster_sets: 1,
	item_slots: ITEM_SLOTS,
	item_wide: false,
	sepith_item: 241,
	materials: &[],
	tabs: &TABS,
	packed: false,
	medal_items: &[658, 659, 657, 660],
	rv: None,
};

pub const CS2: Profile = Profile {
	game: Game::Cs2,
	key: "cs2",
	folder: r"Saved Games\Falcom\ed8_2",
	size: 493_976,
	chars: 0x484,
	char_step: 0x40,
	char_count: 96,
	equip: 0x1C84,
	equip_slots: 8,
	equip_count: 48,
	orb: 0x26A4,
	orb_count: 48,
	items: 0x354EC,
	item_step: 0x20,
	sepith: 0x66194,
	mass: 0x661B0,
	mira: 0x661D4,
	tokens: None,
	playtime: 0x71208,
	difficulty: 0x69B1C,
	map: 0x40C,
	desc: 0x414,
	chapter: 0x69AF8,
	chapter_base: 0,
	battle: 0x68E54,
	journal: 0x71210,
	fish: 0x66B1C,
	fish_step: 0xB0,
	fish_spots: 0x98,
	fish_caught: 0x80,
	angler: 0x6627C,
	times_fished: 0x69264,
	journal_step: 0x30,
	journal_cap: 512,
	battle_stats: &["Battles", "Victories", "Character K.O.s", "Escapes", "Enemies Slain", "Advantage", "Double Advantage", "Triple Advantage", "Enemy Advantage", "Retries", "S-Breaks", "Counters", "Canceled Arts", "Lost Arts", "Link Attacks", "Assists", "Rushes", "Bursts", "Overdrives"],
	chapters: &["Prologue", "Act 1", "Intermission", "Act 2", "Finale", "Divertissement", "Epilogue"],
	slots: (0, 199),
	lineup: 0x46C,
	lineup2: Some(0x78580),
	main: &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23],
	more: &[],
	guests: &[],
	hidden: &[19, 22, 23],
	guest_slots: 0,
	extra_only: &[],
	angler_rank: 0x69B44,
	anglers: ["Bronze Angler", "Silver Angler", "Gold Angler", "Platinum Angler"],
	rank_up: (7, 14),
	rank: 0x69B20,
	ap: 0x69B24,
	ranks: &[("Rank B7", 0, [0, 0]), ("Rank B6", 15, [786, 0]), ("Rank B5", 30, [3571, 0]), ("Rank B4", 45, [752, 0]), ("Rank B3", 60, [3328, 0]), ("Rank B2", 75, [787, 0]), ("Rank B1", 95, [3429, 0]), ("Rank A7", 115, [754, 0]), ("Rank A6", 135, [3387, 0]), ("Rank A5", 155, [572, 0]), ("Rank A4", 175, [3578, 0]), ("Rank A3", 200, [750, 0]), ("Rank A2", 225, [422, 0]), ("Rank A1", 270, [3230, 10]), ("Rank A0", 315, [788, 0])],
	bonus_ap: 0x69B50,
	extra: 0x69B28,
	field_study: None,
	flags: 0x692EC,
	ng_flag: 6403,
	medals: &[0x1950, 0x1951, 0x1952],
	medal_big: Some(0x1953),
	rank_hidden: Some(0x1957),
	student: ["Rean Schwarzer", "Year 1 Class VII", "Order of the Phoenix Wings Medals"],
	diff_pct: [100, 75, 110, 125],
	journal_level: true,
	size_at: 0,
	crc: false,
	desc_len: 0x40,
	level_off: 0x24,
	exp_off: 0x28,
	char_fields: &CHAR_FIELDS,
	difficulties: &DIFFICULTY,
	sepith_cell: 87,
	lineup_len: 0,
	support: 0,
	support_max: 0,
	support2: None,
	main_page: None,
	fish34: None,
	diff34: &[],
	roster: None,
	roster_bit: 1,
	roster_sets: 1,
	item_slots: ITEM_SLOTS,
	item_wide: false,
	sepith_item: 241,
	materials: &[],
	tabs: &TABS,
	packed: false,
	medal_items: &[780, 781, 782, 783],
	rv: None,
};

/// Difficulties of CS-3 and CS-4 (u32): Normal 0, Very Easy 1, Easy 2, Hard 3, Nightmare 4.
///
/// Сложности CS-3 и CS-4 (u32): Normal 0, Very Easy 1, Easy 2, Hard 3, Nightmare 4.
pub const DIFFICULTY34: [(u8, &str); 5] = [(1, "Very Easy"), (2, "Easy"), (0, "Normal"), (3, "Hard"), (4, "Nightmare")];

/// Character fields of CS-3 (record 0x5C): HP, Max HP are u32, the rest u16; LV 0x38, EXP 0x34.
///
/// Поля персонажа CS-3 (запись 0x5C): HP, Max HP — u32, остальное u16; LV 0x38, EXP 0x34.
pub const CHAR_FIELDS3: [CharField; 15] = [
	cf("HP", 0, true),
	cf("Max HP", 4, true),
	cf("EP", 8, false),
	cf("Max EP", 0xA, false),
	cf("CP", 0xC, false),
	cf("Max CP", 0xE, false),
	cf("STR", 0x10, false),
	cf("DEF", 0x12, false),
	cf("ATS", 0x14, false),
	cf("ADF", 0x16, false),
	cf("DEX", 0x18, false),
	cf("AGL", 0x1A, false),
	cf("SPD", 0x1C, false),
	cf("MOV", 0x1E, false),
	cf("RNG", 0x20, false),
];
/// CS-4: STR, DEF, ATS, ADF are u32, then u16; LV 0x40, EXP 0x3C.
///
/// CS-4: STR, DEF, ATS, ADF — u32, дальше u16; LV 0x40, EXP 0x3C.
pub const CHAR_FIELDS4: [CharField; 15] = [
	cf("HP", 0, true),
	cf("Max HP", 4, true),
	cf("EP", 8, false),
	cf("Max EP", 0xA, false),
	cf("CP", 0xC, false),
	cf("Max CP", 0xE, false),
	cf("STR", 0x10, true),
	cf("DEF", 0x14, true),
	cf("ATS", 0x18, true),
	cf("ADF", 0x1C, true),
	cf("DEX", 0x20, false),
	cf("AGL", 0x22, false),
	cf("SPD", 0x24, false),
	cf("MOV", 0x26, false),
	cf("RNG", 0x28, false),
];

/// Battle records of CS-3 and CS-4 (16 x u32, in the file's order): captions of the game's Battle Records page.
///
/// Боевые записи CS-3 и CS-4 (16 × u32, порядок файла) — подписи страницы Battle Records игры.
const BATTLE34: [&str; 16] = ["Battles", "Victories", "Character K.O.s", "Escapes", "Enemies Slain", "Single Advantage", "Double Advantage", "Triple Advantage", "Enemy Advantage", "Retries", "S-Crafts", "Breaks", "Assists", "Rushes", "Bursts", "Brave Orders"];

pub const CS3: Profile = Profile {
	game: Game::Cs3,
	key: "cs3",
	folder: r"Saved Games\Falcom\ed8_psv3",
	size: 1_311_424,
	size_at: 8,
	crc: false,
	chars: 0x49C,
	char_step: 0x5C,
	char_count: 48,
	level_off: 0x38,
	exp_off: 0x34,
	char_fields: &CHAR_FIELDS3,
	equip: 0x349C,
	equip_slots: 10,
	equip_count: 48,
	orb: 0x3F7C,
	orb_count: 48,
	items: 0x365A0,
	item_step: 0x20,
	sepith: 0x67648,
	mass: 0x67664,
	mira: 0x676A8,
	tokens: None,
	playtime: 0x78440,
	difficulty: 0x67EEC,
	difficulties: &DIFFICULTY34,
	map: 0x414,
	desc: 0x41C,
	desc_len: 0x80,
	chapter: 0x67EC4,
	chapter_base: 0,
	chapters: &["Introduction", "Chapter 1", "Chapter 2", "Chapter 3", "Chapter 4", "Final Chapter"],
	battle: 0x6AF8C,
	battle_stats: &BATTLE34,
	journal: 0x6D444,
	journal_step: 0x30,
	journal_cap: 512,
	journal_level: true,
	fish: 0,
	fish_step: 0,
	fish_spots: 0,
	fish_caught: 0,
	angler: 0,
	times_fished: 0,
	slots: (0, 255),
	lineup: 0x474,
	lineup2: None,
	lineup_len: 16,
	support: 0x494,
	support_max: 3,
	support2: None,
	main: &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24],
	more: &[25, 26],
	guests: &[25, 26],
	hidden: &[25, 26],
	guest_slots: 0,
	extra_only: &[],
	angler_rank: 0,
	anglers: ["", "", "", ""],
	rank_up: (0, 0),
	rank: 0x67EF0,
	ap: 0x67EF4,
	ranks: &[("G", 0, [0, 0]), ("G+", 20, [695, 0]), ("F", 40, [3327, 0]), ("F+", 65, [652, 0]), ("E", 90, [3591, 0]), ("E+", 120, [696, 0]), ("D", 150, [3487, 0]), ("D+", 180, [654, 0]), ("C", 210, [3525, 0]), ("C+", 240, [650, 0]), ("B", 270, [3563, 0]), ("B+", 300, [524, 0]), ("A", 330, [424, 0]), ("A+", 365, [3227, 18]), ("S", 415, [697, 0])],
	bonus_ap: 0x67EF8,
	extra: 0,
	field_study: None,
	flags: 0x676B8,
	ng_flag: 771,
	medals: &[],
	medal_big: None,
	rank_hidden: None,
	student: ["Rean Schwarzer", "Class VII: Special Operations", ""],
	diff_pct: [100; 4],
	sepith_cell: 112,
	main_page: Some(MainPage { title: "Instructor Certification", name: "Rean Schwarzer", class: "Class VII: Special Operations", rank_label: "Instructor Rank", rating_label: "Campus Enhancement Rating", grade_label: "Academy Grade", rating: 0x67F00, grade: 0x67F04, requests: Some(0x67F08), quests: None, class2: "Combat Studies / History", photo_flag: None, rank_blank: None, grades: &[("No-Name", 0), ("Newcomer", 30), ("Mid-Class", 80), ("First Class", 130), ("Prestigious", 200)] }),
	fish34: Some(Fish34 { r: 0x68BF0, types: 0x67F0C, catches: 0x6ACE0, catch_n: 6, rows: &[0, 10, 11, 12, 13, 14], step: 0xB0, gear: 2140, met: false }),
	diff34: &[(1, -40, [100; 7]), (2, -25, [100; 7]), (0, 0, [100; 7]), (3, 10, [200, 100, 100, 100, 100, 100, 200]), (4, 25, [160, 80, 80, 80, 80, 80, 160])],
	roster: None,
	roster_bit: 1,
	roster_sets: 1,
	item_slots: ITEM_SLOTS,
	item_wide: false,
	sepith_item: 241,
	materials: &[],
	tabs: &TABS,
	packed: false,
	medal_items: &[698, 699, 700, 701],
	rv: None,
};

pub const CS4: Profile = Profile {
	game: Game::Cs4,
	key: "cs4",
	folder: r"Saved Games\Falcom\ed8_psv4",
	size: 1_463_976,
	size_at: 8,
	crc: true,
	chars: 0x4D8,
	char_step: 0x5C,
	char_count: 64,
	level_off: 0x40,
	exp_off: 0x3C,
	char_fields: &CHAR_FIELDS4,
	equip: 0x44D8,
	equip_slots: 10,
	equip_count: 64,
	orb: 0x5358,
	orb_count: 64,
	items: 0x36F1C,
	item_step: 0x20,
	sepith: 0x68244,
	mass: 0x68260,
	mira: 0x682A4,
	tokens: Some(0x682B0),
	playtime: 0x7CA58,
	difficulty: 0x68EF0,
	difficulties: &DIFFICULTY34,
	map: 0x414,
	desc: 0x41C,
	desc_len: 0x80,
	chapter: 0x68EC8,
	chapter_base: 0,
	chapters: &["Prologue", "Act 1", "Fragments", "Act 2", "Act 3", "Eventide", "Finale", "Epilogue"],
	battle: 0x6BFB0,
	battle_stats: &BATTLE34,
	journal: 0x6EA58,
	journal_step: 0x30,
	journal_cap: 768,
	journal_level: true,
	fish: 0,
	fish_step: 0,
	fish_spots: 0,
	fish_caught: 0,
	angler: 0,
	times_fished: 0,
	slots: (0, 319),
	lineup: 0x478,
	lineup2: Some(0x4A8),
	lineup_len: 20,
	support: 0x4A0,
	support_max: 4,
	support2: Some(0x4D0),
	main: &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40],
	more: &[41, 44, 45, 46, 48, 49],
	guests: &[41, 44, 45, 46, 48, 49],
	hidden: &[],
	guest_slots: 2,
	extra_only: &[41, 44, 45, 46, 48, 49],
	angler_rank: 0,
	anglers: ["", "", "", ""],
	rank_up: (0, 0),
	rank: 0x68EF4,
	ap: 0x68EF8,
	ranks: &[("Rank B7", 0, [0, 0]), ("Rank B6", 10, [711, 0]), ("Rank B5", 25, [3437, 0]), ("Rank B4", 40, [653, 0]), ("Rank B3", 55, [3613, 0]), ("Rank B2", 75, [3207, 20]), ("Rank B1", 95, [3500, 0]), ("Rank A7", 115, [655, 0]), ("Rank A6", 135, [3544, 0]), ("Rank A5", 155, [651, 0]), ("Rank A4", 175, [3584, 0]), ("Rank A3", 200, [589, 0]), ("Rank A2", 225, [539, 0]), ("Rank A1", 265, [3229, 21]), ("Rank A0", 310, [712, 0])],
	bonus_ap: 0x68EFC,
	extra: 0,
	field_study: None,
	flags: 0x682BC,
	ng_flag: 771,
	medals: &[],
	medal_big: None,
	rank_hidden: None,
	student: ["Rean Schwarzer", "Class VII: Special Operations", ""],
	diff_pct: [100; 4],
	sepith_cell: 112,
	main_page: Some(MainPage { title: "CLASS VII - SPECIAL OPERATIONS", name: "Rean Schwarzer", class: "Class VII: Special Operations", rank_label: "Special Ops. Rank", rating_label: "Thors Unity Rating", grade_label: "Unity Grade", rating: 0x68F04, grade: 0x68F08, requests: None, quests: Some(0x77A58), class2: "", photo_flag: Some(0x378), rank_blank: Some(0x397), grades: &[("Scattered", 0), ("Reconnected", 50), ("Reunited", 125), ("Call to Arms", 200), ("Rising Up", 300), ("Unbreakable", 425)] }),
	fish34: Some(Fish34 { r: 0x69BF4, types: 0x68F10, catches: 0x6BCE4, catch_n: 8, rows: &[], step: 0xB0, gear: 2140, met: false }),
	diff34: &[(1, -10, [100, 0, 0, 0, 0, 100, 100]), (2, -5, [100, 0, 0, 0, 0, 100, 100]), (0, 0, [100; 7]), (3, 5, [100, 0, 0, 0, 0, 100, 100]), (4, 10, [100, 0, 0, 0, 0, 100, 100])],
	roster: Some(0x151DC),
	roster_bit: 1,
	roster_sets: 1,
	item_slots: ITEM_SLOTS,
	item_wide: false,
	sepith_item: 241,
	materials: &[],
	tabs: &TABS,
	packed: false,
	medal_items: &[715, 716, 717, 718, 719],
	rv: None,
};

/// Difficulties of Reverie: as in CS-3, CS-4, plus Abyss.
///
/// Сложности Reverie: как у CS-3, CS-4 и ещё Abyss.
pub const DIFFICULTY_RV: [(u8, &str); 6] = [(1, "Very Easy"), (2, "Easy"), (0, "Normal"), (3, "Hard"), (4, "Nightmare"), (5, "Abyss")];

/// Playable ones, 0…50.
///
/// Играбельные 0…50.
const RV_MAIN: [u32; 51] = {
	let mut a = [0u32; 51];
	let mut i = 0;
	while i < 51 {
		a[i] = i as u32;
		i += 1;
	}
	a
};

/// Trails into Reverie. The party is two lists of 64 places (4 in battle, support, reserve) and the support: the first list is who walks around the
/// map, the second one is used in the Reverie Corridor (only the leader walks there, the first in the second list). There the menu builds the
/// reserve from the mark 0x20000000. Script variables from 0x81EBC: no. 3 chapter, no. 13 difficulty, no. 14 rank, no. 15 RP, no. 16 addition to RP,
/// no. 39 progress, no. 92 route.
///
/// Trails into Reverie. Отряд — два списка по 64 места (4 в бою, поддержка, запас) и поддержка: первый — кто идёт по карте, второй занят в
/// Reverie Corridor (по саду ходит один лидер — первый во втором списке). Запас там меню собирает по отметке 0x20000000. Переменные
/// сценария с 0x81EBC: №3 глава, №13 сложность, №14 ранг, №15 RP, №16 добавка к RP, №39 ход, №92 маршрут.
pub const RV: Profile = Profile {
	game: Game::Reverie,
	key: "rv",
	folder: r"Saved Games\Falcom\ed8_psv5",
	size: 1_720_032,
	packed: true,
	chars: 0x588,
	char_step: 0x50,
	char_count: 64,
	level_off: 0x40,
	equip: 0x3788,
	equip_slots: 10,
	equip_count: 64,
	orb: 0x4B08,
	orb_count: 64,
	items: 0x38E84,
	item_step: 0x10,
	item_slots: 3584,
	item_wide: true,
	sepith: 0x80B68,
	mass: 0x80B84,
	mira: 0x80C08,
	tokens: None,
	sepith_item: 310,
	materials: &[(300, "U-Material", "U-Material"), (303, "Shards", "Phantasmal Shard")],
	playtime: 0x95AB0,
	difficulty: 0x81EF0,
	difficulties: &DIFFICULTY_RV,
	map: 0x414,
	desc: 0x41C,
	desc_len: 0x40,
	chapter: 0x81EC8,
	chapter_base: 0,
	chapters: &["Prologue", "Act I", "Act 2", "Act 3", "Act 4", "Finale"],
	battle: 0x84F7C,
	battle_stats: &["Battles", "Victories", "Character K.O.s", "Escapes", "Retries", "Enemies Slain", "Single Advantages", "Double Advantages", "Triple Advantages", "Enemy Advantages", "S-Crafts", "Breaks", "Assists", "Rushes", "Bursts", "Brave Orders", "", "United Attacks", "United Heals", "United Arts", "Arts Exploiting Weaknesses"],
	journal: 0x87AB0,
	journal_step: 0x30,
	journal_cap: 768,
	slots: (0, 259),
	lineup: 0x478,
	lineup_len: 64,
	support: 0x4F8,
	support_max: 4,
	lineup2: Some(0x500),
	support2: Some(0x580),
	roster: Some(0x17F04),
	roster_bit: 0x2000_0000,
	roster_sets: 3,
	main: &RV_MAIN,
	more: &[51, 53, 52],
	guests: &[],
	hidden: &[51],
	guest_slots: 2,
	extra_only: &[53, 52],
	rank: 0x81EF4,
	ap: 0x81EF8,
	bonus_ap: 0x81EFC,
	ranks: &[("G", 0, [0, 0]), ("F", 25, [2742, 0]), ("E", 75, [3765, 0]), ("D", 125, [3604, 20]), ("C", 200, [2743, 0]), ("B", 300, [4076, 0]), ("A", 400, [3607, 20]), ("S", 500, [2744, 0]), ("SS", 600, [4477, 0]), ("SSS", 700, [4472, 0])],
	flags: 0x80C3C,
	ng_flag: 771,
	student: ["Rean Schwarzer", "", ""],
	main_page: Some(MainPage { title: "", name: "Rean Schwarzer", class: "", class2: "", rank_label: "Rank", rating_label: "", grade_label: "", rating: 0, grade: 0, requests: None, quests: Some(0x90AB0), photo_flag: None, rank_blank: None, grades: &[("", 0)] }),
	fish34: Some(Fish34 { r: 0x82C74, types: 0x81F10, catches: 0x84A64, catch_n: 10, rows: &[29, 0, 10, 11, 12, 14, 13, 1, 4, 7, 23, 26, 46, 47], step: 0xA0, gear: 3380, met: true }),
	diff34: &[(1, -10, [100; 7]), (2, -5, [100; 7]), (0, 0, [100; 7]), (3, 25, [100, 0, 0, 0, 0, 40, 100]), (4, 50, [100, 0, 0, 0, 0, 40, 100]), (5, 100, [100, 0, 0, 0, 0, 200, 100])],
	medals: &[],
	medal_items: &[],
	tabs: &TABS_RV,
	rv: Some(Reverie { extra_bit: 0x0200_0000, daydream: 0x33A, order: 0x19_D660, notebook: 0x19_D8E0, unmasked: 0x49C, turn: 0x81F58, route: 0x8202C }),
	..CS4
};

/// Games of the save editor.
///
/// Игры редактора сохранений.
pub const SAVE_GAMES: [Game; 5] = [Game::Cs1, Game::Cs2, Game::Cs3, Game::Cs4, Game::Reverie];

pub fn profile(g: Game) -> &'static Profile {
	match g {
		Game::Cs1 => &CS1,
		Game::Cs2 => &CS2,
		Game::Cs3 => &CS3,
		Game::Cs4 => &CS4,
		Game::Reverie => &RV,
	}
}

/// Empty place in the inventory, equipment and orbment.
///
/// Пустое место в инвентаре, снаряжении и орбменте.
pub const EMPTY: u16 = 9999;
pub const ITEM_SLOTS: usize = 2048;
/// the game doesn't keep more than 99 of one item; in CS-3 and CS-4 the limit is in the item table (999 for U-Material in CS-4)
///
/// больше 99 штук одного предмета игра не держит; у CS-3 и CS-4 предел — в таблице предметов (у CS-4 U-Material — 999)
pub const ITEM_MAX: u32 = 99;
/// U-Material and Phantasmal Shard of Reverie (up to 99999 in saves).
///
/// U-Material и Phantasmal Shard Reverie (в сохранениях — до 99999).
pub const MATERIAL_MAX: u32 = 99_999;
pub const MIRA_MAX: u32 = 9_999_999;
pub const SEPITH_MAX: u32 = 99_999;
/// The game's limit of casino tokens is not known, the sepith limit is used.
///
/// Предел жетонов казино в игре не выяснен — как у сепита.
pub const TOKENS_MAX: u32 = 99_999;
pub const BATTLE_MAX: u32 = 999_999;
/// Play time: no more than 999 hours, the game doesn't show more than 999:59:59.
///
/// Время игры: часов не больше 999 — игра показывает не дальше 999:59:59.
pub const PLAYTIME_HOURS_MAX: u32 = 999;
/// A record of the enemy journal is fully open: the high byte is 0x7F (in all the enemies the game's page shows in full; their low byte differs).
///
/// Запись журнала врагов открыта целиком: старший байт 0x7F (у всех врагов, которых страница игры показывает целиком; младший байт у них разный).
pub const JOURNAL_FULL: u16 = 0x7F00;
/// Rating of CS-3 / CS-4 (Campus Enhancement, Thors Unity): less than 500 can be collected in the whole game.
///
/// Рейтинг CS-3 / CS-4 (Campus Enhancement, Thors Unity): за всю игру набирается меньше 500.
pub const RATING_MAX: u32 = 999;
/// What enemies of Reverie get by level (t_status status_lv_revise): level, HP %, STR and ATS %; smooth between the rows.
///
/// Прибавка врагов Reverie по уровню (t_status status_lv_revise): уровень, HP %, STR и ATS %; между строками — плавно.
const RV_LEVEL: [[u32; 3]; 15] = [[0, 0, 0], [50, 0, 0], [60, 0, 1], [70, 0, 2], [80, 0, 3], [90, 0, 4], [100, 0, 5], [110, 0, 10], [120, 0, 15], [130, 0, 20], [140, 0, 25], [150, 0, 30], [155, 0, 30], [200, 0, 40], [250, 100, 50]];

/// An enemy's number with the level addition: c is a column of `RV_LEVEL`, the fraction is dropped.
///
/// Число врага с прибавкой уровня: c — столбец `RV_LEVEL`, дробь отбрасывается.
fn rv_level(v: u32, level: u32, c: usize) -> u32 {
	let k = RV_LEVEL.iter().rposition(|r| r[0] <= level).unwrap_or(0);
	let a = RV_LEVEL[k];
	let Some(b) = RV_LEVEL.get(k + 1) else { return (v as u64 * (100 + a[c]) as u64 / 100) as u32 };
	let w = b[0] - a[0];
	(v as u64 * (100 * w + a[c] * w + (b[c] - a[c]) * (level - a[0])) as u64 / (100 * w) as u64) as u32
}
/// The student's AP is a u16 in the game; up to 9999 in the editor.
///
/// AP студента — u16 у игры; в редакторе до 9999.
pub const AP_MAX: u32 = 9999;
/// t_status status_revise (the same in CS-1 and CS-2) by the difficulty byte: HP, STR, DEF, ATS, ADF, SPD, %.
///
/// t_status status_revise (у CS-1 и CS-2 одинаковая) по байту сложности: HP, STR, DEF, ATS, ADF, SPD, %.
pub const STATUS_REVISE: [[u32; 6]; 4] = [[100; 6], [100; 6], [85, 90, 90, 100, 100, 25], [70, 70, 70, 70, 70, 20]];

pub fn journal_full(f: u16) -> bool {
	f & JOURNAL_FULL == JOURNAL_FULL
}
pub const ORB_SLOTS: usize = 9;
const ORB_STEP: usize = 0x12;

/// Difficulties in the order of the game's menu: (byte value, title).
///
/// Сложности в порядке меню игры: (значение байта, название).
pub const DIFFICULTY: [(u8, &str); 4] = [(1, "Easy"), (0, "Normal"), (2, "Hard"), (3, "Nightmare")];
pub const SEPITH: [&str; 7] = ["Earth", "Water", "Fire", "Wind", "Time", "Space", "Mirage"];
/// Party: 4 in battle and the reserve. The file has 4 places for the reserve, but the saves never use more than 3, so the editor doesn't either.
///
/// Отряд: 4 в бою и запас. Мест запаса в файле 4, но в сохранениях занято не больше 3 — больше не ставим.
pub const LINEUP_ACTIVE: usize = 4;
pub const LINEUP_MAX: usize = 7;
const LINEUP_SLOTS: usize = 4;

/// Field of a character record: (caption, offset, 4 bytes?).
///
/// Поле записи персонажа: (подпись, смещение, 4 байта?).
pub struct CharField {
	pub name: &'static str,
	pub off: usize,
	pub wide: bool,
}
const fn cf(name: &'static str, off: usize, wide: bool) -> CharField {
	CharField { name, off, wide }
}
/// Common to CS-1 and CS-2.
///
/// Общие для CS-1 и CS-2.
pub const LEVEL: CharField = cf("LV", 0x24, false);
pub const EXP: CharField = cf("EXP", 0x28, true);
pub const CHAR_FIELDS: [CharField; 15] = [
	cf("HP", 0, true),
	cf("Max HP", 4, true),
	cf("EP", 8, false),
	cf("Max EP", 0xA, false),
	cf("CP", 0xC, false),
	cf("Max CP", 0xE, false),
	cf("STR", 0x10, false),
	cf("DEF", 0x12, false),
	cf("ATS", 0x14, false),
	cf("ADF", 0x16, false),
	cf("DEX", 0x18, false),
	cf("AGL", 0x1A, false),
	cf("SPD", 0x1C, false),
	cf("MOV", 0x1E, false),
	cf("RNG", 0x20, false),
];

pub fn u16_at(d: &[u8], o: usize) -> u16 {
	d.get(o..o + 2).map_or(0, |b| u16::from_le_bytes([b[0], b[1]]))
}
pub fn set_u16(d: &mut [u8], o: usize, v: u16) {
	if let Some(b) = d.get_mut(o..o + 2) {
		b.copy_from_slice(&v.to_le_bytes());
	}
}
pub fn u32_at(d: &[u8], o: usize) -> u32 {
	d.get(o..o + 4).map_or(0, |b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
}
pub fn set_u32(d: &mut [u8], o: usize, v: u32) {
	if let Some(b) = d.get_mut(o..o + 4) {
		b.copy_from_slice(&v.to_le_bytes());
	}
}

/// Which game it is: by the size of the data and the u32 with the size (at the start in CS-1, CS-2, at 0x08 in CS-3, CS-4, Reverie; the data of Reverie is unpacked). None: not a save.
///
/// Какая это игра: по размеру данных и u32 с размером (CS-1, CS-2 — в начале, CS-3, CS-4, Reverie — с 0x08; у Reverie данные —
/// распакованные). Не сохранение — None.
pub fn detect(d: &[u8]) -> Option<Game> {
	SAVE_GAMES.into_iter().find(|&g| d.len() == profile(g).size && u32_at(d, profile(g).size_at) as usize == d.len())
}

/// CRC32 of CS-4 and Reverie: the data from 0x10, the initial value is its length, no final XOR (ed8_4_PC.exe 0x9C010).
///
/// CRC32 CS-4 и Reverie: данные с 0x10, начальное значение — их длина, без обращения в конце (ed8_4_PC.exe 0x9C010).
pub fn crc4(d: &[u8]) -> u32 {
	let b = d.get(0x10..).unwrap_or(&[]);
	let mut c = b.len() as u32;
	for &x in b {
		c ^= x as u32;
		for _ in 0..8 {
			c = if c & 1 != 0 { (c >> 1) ^ 0xEDB8_8320 } else { c >> 1 };
		}
	}
	c
}

/// Set the checksum if the game has one (CS-4, Reverie), before writing.
///
/// Поставить контрольную сумму, если она у игры есть (CS-4, Reverie) — перед записью.
pub fn fix_checksum(d: &mut [u8]) {
	if detect(d).is_some_and(|g| profile(g).crc) {
		let c = crc4(d);
		set_u32(d, 0x0C, c);
	}
}

impl Profile {
	pub fn char_off(&self, i: usize) -> usize {
		self.chars + i * self.char_step
	}
	pub fn field(&self, d: &[u8], i: usize, f: &CharField) -> u32 {
		let o = self.char_off(i) + f.off;
		if f.wide { u32_at(d, o) } else { u16_at(d, o) as u32 }
	}
	pub fn set_field(&self, d: &mut [u8], i: usize, f: &CharField, v: u32) {
		let o = self.char_off(i) + f.off;
		if f.wide { set_u32(d, o, v) } else { set_u16(d, o, v.min(u16::MAX as u32) as u16) }
	}
	/// LV and EXP of a character (each game has its own place in the record).
	///
	/// LV и EXP персонажа (у каждой игры своё место в записи).
	pub fn level(&self, d: &[u8], i: usize) -> u32 {
		u16_at(d, self.char_off(i) + self.level_off) as u32
	}
	pub fn exp(&self, d: &[u8], i: usize) -> u32 {
		u32_at(d, self.char_off(i) + self.exp_off)
	}
	pub fn is34(&self) -> bool {
		self.lineup_len > 0
	}
	/// The game's difficulties in the menu order and the title of a value.
	///
	/// Сложности игры по порядку меню и название значения.
	pub fn difficulty_name(&self, v: u8) -> &'static str {
		self.difficulties.iter().find(|x| x.0 == v).map_or("?", |x| x.1)
	}
	/// Characters that have a record (Max HP is not 0). Empty places may have HP 1 and a level, but their Max HP is 0.
	///
	/// Персонажи, у которых есть запись (Max HP не 0). Пустые места бывают с HP 1 и уровнем, но Max HP у них 0.
	pub fn party(&self, d: &[u8]) -> Vec<usize> {
		(0..self.char_count).filter(|&i| self.field(d, i, &CHAR_FIELDS[1]) > 0).collect()
	}
	/// Where the party shown by the game's menu is: the second list if there is anyone in it (CS-2 on the "Courageous"), otherwise the first.
	///
	/// Где отряд, который показывает меню игры: второй список, если в нём кто-то есть (CS-2 на «Courageous»), иначе первый.
	pub fn lineup_at(&self, d: &[u8]) -> usize {
		self.lineup2.filter(|&o| u16_at(d, o) != 0xFFFF).unwrap_or(self.lineup)
	}
	/// CS-3, CS-4: the party shown is the second one if it isn't empty (as in the game's menu), otherwise the first: in battle (4), support (those of "support, then reserve" who are also in the support list), reserve: the rest.
	///
	/// CS-3, CS-4: показанный отряд — второй, если он не пуст (как меню игры), иначе первый: в бою (4), поддержка (из «поддержка,
	/// затем запас» — те, кто есть и в списке поддержки), запас — остальные.
	pub fn lineup34(&self, d: &[u8]) -> Lineup34 {
		let two = self.lineup2.is_some_and(|o| u16_at(d, o) != 0xFFFF);
		let (at, sup) = if two { (self.lineup2.unwrap_or(self.lineup), self.support2.unwrap_or(self.support)) } else { (self.lineup, self.support) };
		let list = |o: usize, n: usize| (0..n).map(|k| u16_at(d, o + k * 2)).filter(|&v| v != 0xFFFF).map(u32::from).collect::<Vec<u32>>();
		let battle = list(at, LINEUP_ACTIVE);
		let rest = list(at + LINEUP_ACTIVE * 2, self.lineup_len - LINEUP_ACTIVE);
		let support: Vec<u32> = list(sup, LINEUP_SLOTS).into_iter().filter(|v| rest.contains(v)).collect();
		let mut reserve: Vec<u32> = rest.into_iter().filter(|v| !support.contains(v)).collect();
		let with_us = if two { self.with_us(d) } else { Vec::new() };
		reserve.extend(with_us.iter().filter(|v| !battle.contains(v) && !support.contains(v)).copied().collect::<Vec<_>>());
		let mut seen = std::collections::HashSet::new();
		let extra = self.extras(d);
		reserve.retain(|v| seen.insert(*v) && !extra.contains(v) && !(self.rv.is_some() && self.extra_only.contains(v)));
		if let Some(rv) = self.rv.filter(|_| !with_us.is_empty()) {
			reserve.sort_by_key(|&v| (d[rv.order + v as usize], v));
		}
		Lineup34 { at, sup, two, battle, support, reserve, roster: !with_us.is_empty() }
	}
	/// Characters with the "with us" mark (CS-4, Reverie), by number.
	///
	/// Персонажи с отметкой «с нами» (CS-4, Reverie), по номерам.
	fn with_us(&self, d: &[u8]) -> Vec<u32> {
		let Some(o) = self.roster else { return Vec::new() };
		(0..self.char_count as u32).filter(|&i| u32_at(d, o + 4 * i as usize) & self.roster_bit != 0).collect()
	}
	/// Reverie: the mark "is in the Corridor" is in three equal sets.
	///
	/// Reverie: отметка «есть в Corridor» — в трёх одинаковых наборах.
	fn set_with_us(&self, d: &mut [u8], i: u32, on: bool) {
		let Some(at) = self.roster else { return };
		for k in 0..self.roster_sets {
			let o = at + 0x100 * k + 4 * i as usize;
			let v = u32_at(d, o);
			set_u32(d, o, if on { v | self.roster_bit } else { v & !self.roster_bit });
		}
	}
	/// Reverie: a character's word in the set in use (Daydream: 2, Corridor: 1, story: 0).
	///
	/// Reverie: слово персонажа в наборе, который сейчас действует (Daydream — 2, Corridor — 1, сюжет — 0).
	fn roster_o(&self, d: &[u8], i: u32) -> Option<usize> {
		let rv = self.rv?;
		let set = if self.flag(d, rv.daydream) {
			2
		} else if self.lineup2.is_some_and(|o| u16_at(d, o) != 0xFFFF) {
			1
		} else {
			0
		};
		Some(self.roster? + 0x100 * set + 4 * i as usize)
	}
	/// Reverie: the character has already appeared in this story line (mark 2); Catches shows only such anglers (hnk.exe 0x6C66E2).
	///
	/// Reverie: персонаж уже появился в этой линии сюжета (отметка 2) — только таких рыбаков показывает Catches (hnk.exe 0x6C66E2).
	pub fn met(&self, d: &[u8], i: u32) -> bool {
		self.roster_o(d, i).is_some_and(|o| u32_at(d, o) & 2 != 0)
	}
	/// The second party list is shown (it isn't empty).
	///
	/// Показан второй список отряда (он не пуст).
	fn two_lists(&self, d: &[u8]) -> bool {
		self.lineup2.is_some_and(|o| u16_at(d, o) != 0xFFFF)
	}
	/// Reverie: the Reverie Corridor party is shown (not the story or a Daydream episode).
	///
	/// Reverie: показан отряд Reverie Corridor (а не сюжет и не эпизод Daydream).
	fn in_corridor(&self, d: &[u8]) -> bool {
		self.rv.is_some_and(|rv| !self.flag(d, rv.daydream)) && self.two_lists(d)
	}
	/// A character's word with the marks: CS-4 has one set, Reverie the one in use of three.
	///
	/// Слово персонажа с отметками: у CS-4 набор один, у Reverie — действующий из трёх.
	fn mark_o(&self, d: &[u8], i: u32) -> Option<usize> {
		if self.rv.is_some() { self.roster_o(d, i) } else { self.roster.map(|o| o + 4 * i as usize) }
	}
	/// Who is in the Guest/Extra seats. CS-4 and the story of Reverie: the end of the party list with the guest mark (this is how the game keeps KeA, Elise, Alfin); Reverie Corridor: the Extra mark without the reserve mark (only Scherazard and KeA stand so in the game).
	///
	/// Кто на местах Guest/Extra. CS-4 и сюжет Reverie: конец списка отряда с отметкой гостя (так игра держит KeA, Elise, Alfin); Reverie Corridor: отметка Extra без отметки запаса — так в игре стоят только Scherazard и KeA.
	pub fn extras(&self, d: &[u8]) -> Vec<u32> {
		if self.guest_slots == 0 {
			return Vec::new();
		}
		let w = |i: u32| self.mark_o(d, i).map_or(0, |o| u32_at(d, o));
		let at = self.lineup_at(d);
		let listed = (LINEUP_ACTIVE..self.lineup_len).map(|k| u16_at(d, at + k * 2) as u32).filter(|&i| (i as usize) < self.char_count && w(i) & GUEST_BIT != 0);
		let mut v: Vec<u32> = Vec::new();
		match self.rv {
			None => v.extend(listed),
			Some(rv) => {
				v.extend(self.extra_only.iter().copied().filter(|&i| w(i) & rv.extra_bit != 0));
				if self.in_corridor(d) {
					v.extend((0..RV_REAL).filter(|&i| w(i) & rv.extra_bit != 0 && w(i) & self.roster_bit == 0));
				} else {
					v.extend(listed);
				}
			}
		}
		let mut seen = std::collections::HashSet::new();
		v.retain(|i| seen.insert(*i));
		v
	}
	/// Put into a Guest/Extra seat (the character is already removed from the party) or take out; false: there is no place in the party list.
	///
	/// Поставить на место Guest/Extra (из отряда персонаж уже убран) или снять; false — в списке отряда нет места.
	pub fn set_extra(&self, d: &mut [u8], i: u32, on: bool) -> bool {
		let Some(o) = self.mark_o(d, i).filter(|_| self.guest_slots > 0) else { return false };
		let own = self.rv.is_some() && self.extra_only.contains(&i);
		let corridor = self.in_corridor(d);
		let bits = match self.rv {
			Some(rv) if own || corridor => rv.extra_bit,
			Some(rv) => rv.extra_bit | GUEST_BIT,
			None => GUEST_BIT,
		};
		let at = self.lineup_at(d);
		let mut list: Vec<u16> = (0..self.lineup_len).map(|k| u16_at(d, at + k * 2)).collect();
		let place = |list: &[u16], x: u16| list.iter().skip(LINEUP_ACTIVE).position(|&v| v == x).map(|k| k + LINEUP_ACTIVE);
		if on {
			if !own && !corridor && place(&list, i as u16).is_none() {
				let Some(k) = place(&list, 0xFFFF) else { return false };
				set_u16(d, at + k * 2, i as u16);
			}
			if let Some(rv) = self.rv.filter(|_| corridor && !own) {
				self.set_with_us(d, i, false);
				d[rv.order + i as usize] = 0;
			}
			let v = u32_at(d, o);
			set_u32(d, o, v | bits);
			return true;
		}
		let v = u32_at(d, o);
		set_u32(d, o, v & !bits);
		if let Some(k) = place(&list, i as u16) {
			list.remove(k);
			list.push(0xFFFF);
			for (n, x) in list.into_iter().enumerate() {
				set_u16(d, at + n * 2, x);
			}
		}
		true
	}
	/// CS-3, CS-4: write the party shown: 4 places in battle, then support and reserve in a row, the support also into its own list.
	///
	/// CS-3, CS-4: записать показанный отряд — в бою 4 места, дальше поддержка и запас подряд, поддержка — ещё и в своём списке.
	pub fn set_lineup34(&self, d: &mut [u8], battle: &[u32], support: &[u32], reserve: &[u32]) {
		let l = self.lineup34(d);
		let extra = self.extras(d);
		let listed: Vec<u32> = (0..self.lineup_len).map(|k| u16_at(d, l.at + k * 2) as u32).collect();
		let with_us = if l.roster { self.with_us(d) } else { Vec::new() };
		let mut rest: Vec<u32> = support.iter().chain(reserve.iter().filter(|v| listed.contains(v) || !with_us.contains(v))).copied().collect();
		if let Some(rv) = self.rv {
			if l.roster {
				rest = support.to_vec();
				for i in 0..self.char_count as u32 {
					let on = battle.contains(&i) || support.contains(&i) || reserve.contains(&i);
					if on != with_us.contains(&i) && (on || !self.extra_only.contains(&i)) {
						self.set_with_us(d, i, on);
					}
				}
				if let Some(&c) = battle.first() {
					set_u16(d, self.lineup, c as u16);
				}
				let ord = |d: &[u8], v: u32| d[rv.order + v as usize];
				let now: Vec<u8> = reserve.iter().enumerate().map(|(k, &v)| if reserve.len() == l.reserve.len() { ord(d, l.reserve[k]) } else if l.reserve.contains(&v) { ord(d, v) } else { 0 }).collect();
				let mut top = now.iter().copied().max().unwrap_or(0).max(31);
				for (&v, &n) in reserve.iter().zip(&now) {
					d[rv.order + v as usize] = if n != 0 || l.reserve.contains(&v) {
						n
					} else {
						top = top.saturating_add(1);
						top
					};
				}
				for &i in with_us.iter().filter(|i| !reserve.contains(i)) {
					d[rv.order + i as usize] = 0;
				}
			}
		}
		let tail: Vec<u32> = listed.iter().copied().filter(|v| (extra.contains(v) || self.rv.is_some() && self.extra_only.contains(v)) && !rest.contains(v) && !battle.contains(v)).collect();
		rest.extend(tail);
		let at = |v: &[u32], k: usize| v.get(k).map_or(0xFFFF, |&x| x as u16);
		for k in 0..LINEUP_ACTIVE {
			set_u16(d, l.at + k * 2, at(battle, k));
		}
		for k in 0..self.lineup_len - LINEUP_ACTIVE {
			set_u16(d, l.at + (LINEUP_ACTIVE + k) * 2, at(&rest, k));
		}
		for k in 0..LINEUP_SLOTS {
			set_u16(d, l.sup + k * 2, at(support, k));
		}
	}
	/// How many places a zone of CS-3 / CS-4 has: battle 4, support up to support_max (and no more than the free places), reserve the rest. `roster`: the reserve comes from the "with us" marks (Lineup34::roster) and takes no places in the list. `extra` is how many are in the Guest/Extra seats: in CS-4 guests stand in the same list.
	///
	/// Сколько мест у зоны CS-3 / CS-4: в бою 4, поддержка — до support_max (и не больше свободных мест), запас — остальные места.
	/// `roster` — запас по отметкам «с нами» (Lineup34::roster): мест в списке он не занимает. `extra` — сколько на местах Guest/Extra: у CS-4
	/// гости стоят в том же списке.
	pub fn zone_cap34(&self, zone: usize, support: usize, reserve: usize, roster: bool, extra: usize) -> usize {
		let rest = self.lineup_len - LINEUP_ACTIVE - if self.guest_slots > 0 && self.rv.is_none() { extra } else { 0 };
		match zone {
			0 => LINEUP_ACTIVE,
			1 if roster => self.support_max,
			1 => self.support_max.min(rest.saturating_sub(reserve)),
			_ if roster => self.char_count,
			_ => rest.saturating_sub(support),
		}
	}
	/// The party: first in battle, then reserve (in CS-3, CS-4: battle, support, reserve). CS-1/CS-2 have a reserve only with four in battle.
	///
	/// Состав отряда: сначала в бою, потом запас (у CS-3, CS-4 — в бою, поддержка, запас). Запас CS-1/CS-2 бывает только при четырёх в бою.
	pub fn lineup(&self, d: &[u8]) -> Vec<u32> {
		if self.is34() {
			let l = self.lineup34(d);
			return l.battle.into_iter().chain(l.support).chain(l.reserve).collect();
		}
		let o = self.lineup_at(d);
		let part = |o: usize| (0..LINEUP_SLOTS).map(move |k| u16_at(d, o + k * 2)).take_while(|&v| v != 0xFFFF).map(u32::from);
		part(o).chain(part(o + LINEUP_SLOTS * 2)).collect()
	}
	/// Write the party: the first 4 in battle, the others in reserve and in its copy (in almost all the saves the copy is the same). The list that is shown is written (`lineup_at`), the other one doesn't change.
	///
	/// Записать состав: первые 4 — в бой, остальные — в запас и в его копию (почти во всех сохранениях копия такая же). Пишется тот список, который показан (`lineup_at`); другой не меняется.
	pub fn set_lineup(&self, d: &mut [u8], ids: &[u32]) {
		let o = self.lineup_at(d);
		let at = |i: usize| ids.get(i).filter(|_| i < LINEUP_MAX).map_or(0xFFFF, |&v| v as u16);
		for k in 0..LINEUP_SLOTS {
			set_u16(d, o + k * 2, at(k));
			set_u16(d, o + (LINEUP_SLOTS + k) * 2, at(LINEUP_ACTIVE + k));
			set_u16(d, o + (2 * LINEUP_SLOTS + k) * 2, at(LINEUP_ACTIVE + k));
		}
	}
	/// Who can be added to the party: the playable ones with a record and the extra ones of the list; hidden ones (`hidden`) are shown only with the tick in About.
	///
	/// Кого можно добавить в отряд: играбельные с записью и дополнительные из списка; спрятанных (`hidden`) окно показывает только с галкой «О программе».
	pub fn addable(&self, d: &[u8]) -> Vec<u32> {
		let joined = self.party(d);
		let mut v: Vec<u32> = self.main.iter().copied().filter(|t| joined.contains(&(*t as usize))).collect();
		v.extend(self.more);
		v
	}
	/// A guest: marked in the list, or not in the list at all (such a one can only be removed).
	///
	/// Гость — отмечен в списке или не из списка (такого можно только убрать).
	pub fn is_guest(&self, t: u32) -> bool {
		self.guests.contains(&t) || !(self.main.contains(&t) || self.more.contains(&t))
	}
	/// A character's equipment (item numbers, 9999: empty).
	///
	/// Снаряжение персонажа (номера предметов, 9999 — пусто).
	pub fn equipment(&self, d: &[u8], i: usize) -> Vec<u16> {
		if i >= self.equip_count {
			return Vec::new();
		}
		let o = self.equip + i * self.equip_slots * 2;
		(0..self.equip_slots).map(|k| u16_at(d, o + k * 2)).collect()
	}
	/// A character's orbment: master quartz and 8 slots.
	///
	/// Орбмент персонажа: мастер-кварц и 8 гнёзд.
	pub fn orbment(&self, d: &[u8], i: usize) -> Vec<u16> {
		if i >= self.orb_count {
			return Vec::new();
		}
		let o = self.orb + i * ORB_STEP;
		(0..ORB_SLOTS).map(|k| u16_at(d, o + k * 2)).collect()
	}
	pub fn sepith(&self, d: &[u8], k: usize) -> u32 {
		u32_at(d, self.sepith + k * 4)
	}
	pub fn set_sepith(&self, d: &mut [u8], k: usize, v: u32) {
		set_u32(d, self.sepith + k * 4, v.min(SEPITH_MAX));
	}
	/// Play time in seconds (f64 in the file).
	///
	/// Время игры в секундах (f64 в файле).
	pub fn playtime_s(&self, d: &[u8]) -> u32 {
		d.get(self.playtime..self.playtime + 8).map_or(0, |b| f64::from_le_bytes(b.try_into().unwrap()).clamp(0.0, u32::MAX as f64) as u32)
	}
	pub fn map_name(&self, d: &[u8]) -> String {
		let b = d.get(self.map..self.map + 16).unwrap_or(&[]);
		let n = b.iter().position(|&c| c == 0).unwrap_or(b.len());
		String::from_utf8_lossy(&b[..n]).into_owned()
	}

	/// Enemy journal: (record name, bits "what is open") in order.
	///
	/// Журнал врагов: (имя записи, биты «что открыто») по порядку.
	pub fn journal(&self, d: &[u8]) -> Vec<(String, u16)> {
		(0..self.journal_cap)
			.map(|k| self.journal + k * self.journal_step)
			.map_while(|o| {
				let b = d.get(o..o + 0x20)?;
				let n = b.iter().position(|&c| c == 0).unwrap_or(b.len());
				(n > 0).then(|| (String::from_utf8_lossy(&b[..n]).into_owned(), u16_at(d, o + 0x20)))
			})
			.collect()
	}
	/// Log an enemy fully (on) or remove it from the journal. A new record goes to the end of the list (in CS-2 with the level `level`); when one is removed the next ones move up and the last place is zeroed. Err: the journal is full.
	///
	/// Записать врага полностью (on) или убрать из журнала. Новая запись — в конец списка (у CS-2 с уровнем `level`);
	/// убранная — следующие сдвигаются, последнее место обнуляется. Журнал полон — Err.
	pub fn set_journal(&self, d: &mut [u8], id: &str, level: u32, on: bool) -> Result<(), &'static str> {
		let list = self.journal(d);
		let at = |k: usize| self.journal + k * self.journal_step;
		match (list.iter().position(|(n, _)| n == id), on) {
			(Some(k), true) => set_u16(d, at(k) + 0x20, u16_at(d, at(k) + 0x20) | JOURNAL_FULL),
			(Some(k), false) => {
				let (from, to) = (at(k + 1), at(list.len()));
				d.copy_within(from..to, at(k));
				d[at(list.len() - 1)..to].fill(0);
			}
			(None, true) => {
				if list.len() >= self.journal_cap {
					return Err("the enemy journal is full");
				}
				let o = at(list.len());
				d[o..o + self.journal_step].fill(0);
				let b = id.as_bytes();
				d[o..o + b.len().min(0x1F)].copy_from_slice(&b[..b.len().min(0x1F)]);
				set_u16(d, o + 0x20, JOURNAL_FULL);
				if self.journal_step >= 0x24 && self.journal_level {
					set_u16(d, o + 0x22, level.min(u16::MAX as u32) as u16);
				}
			}
			(None, false) => {}
		}
		Ok(())
	}

	/// The fish was caught at least once (its page is open in the Fishing Book). The bytes before the record are not a sign of it: some caught fish have 0 in the first one.
	///
	/// Рыба поймана хотя бы раз (страница рыбы открыта в Fishing Book). Байты перед рекордом — не признак: у некоторых пойманных рыб первый из них 0.
	pub fn fish_known(&self, d: &[u8], k: usize) -> bool {
		self.fish_count(d, k) > 0
	}
	/// F: the size marks (u8 x 3), F + 4: the record (in CS-3, CS-4, Reverie F = R - 4).
	///
	/// F — отметки размеров (u8 × 3), F + 4 — рекорд (у CS-3, CS-4, Reverie F = R − 4).
	fn fish_f(&self, k: usize) -> usize {
		match self.fish34 {
			Some(f) => f.r + k * f.step - 4,
			None => self.fish + k * self.fish_step,
		}
	}
	pub fn fish_record(&self, d: &[u8], k: usize) -> f32 {
		f32::from_bits(u32_at(d, self.fish_f(k) + 4))
	}
	pub fn set_fish_record(&self, d: &mut [u8], k: usize, v: f32) {
		set_u32(d, self.fish_f(k) + 4, v.max(0.0).to_bits());
	}
	/// A record typed by hand also sets the size marks: the record's size is set, larger ones are not, smaller ones stay as they were.
	///
	/// Рекорд рукой — и отметки размеров вслед за ним: размер рекорда — есть, больше него — нет, меньшие — как были.
	pub fn edit_fish_record(&self, d: &mut [u8], f: &Fish, v: f32) {
		self.set_fish_record(d, f.id, v);
		let (o, tier) = (self.fish_f(f.id), f.tier(v));
		for k in tier..3 {
			d[o + k] = u8::from(k == tier);
		}
	}
	fn fish_caught_at(&self, k: usize) -> usize {
		match self.fish34 {
			Some(f) => f.r + k * f.step + 6 + 2 * k,
			None => self.fish + k * self.fish_step - self.fish_caught + 2 * k,
		}
	}
	pub fn fish_count(&self, d: &[u8], k: usize) -> u16 {
		u16_at(d, self.fish_caught_at(k))
	}
	/// Times caught; Times Fished changes by the same difference: in the game it equals the sum over the fish. In CS-3, CS-4 the difference goes to the record holder's catch (Rean if there is none), Fish Types Caught is the number of varieties caught: this is how it is in the game's saves.
	///
	/// Сколько раз поймана; Times Fished меняется на ту же разницу — в игре он равен сумме по рыбам. У CS-3, CS-4 разница идёт в
	/// улов рекордсмена (нет — Rean), Fish Types Caught — число видов с уловом: так в сохранениях игры.
	pub fn set_fish_count(&self, d: &mut [u8], k: usize, v: u16) {
		let old = self.fish_count(d, k) as i64;
		set_u16(d, self.fish_caught_at(k), v);
		if let Some(f) = self.fish34 {
			let h = self.fish_holder(d, k);
			self.add_catch(d, if h == 0xFFFF { 0 } else { h }, v as i64 - old);
			let types = u32_at(d, f.types) as i64 + i64::from(old == 0 && v > 0) - i64::from(old > 0 && v == 0);
			set_u32(d, f.types, types.max(0) as u32);
			return;
		}
		let t = (u32_at(d, self.times_fished) as i64 + v as i64 - old).clamp(0, u32::MAX as i64) as u32;
		set_u32(d, self.times_fished, t);
	}
	/// Places where the fish was caught (t_place numbers), in order (up to three in CS-3, CS-4).
	///
	/// Места, где рыба поймана (номера t_place), по порядку (у CS-3, CS-4 — до трёх).
	pub fn fish_spots(&self, d: &[u8], k: usize) -> Vec<u32> {
		let (o, n) = match self.fish34 {
			Some(_) => (self.fish_f(k) + 4 - 0x10, 3),
			None => (self.fish + k * self.fish_step - self.fish_spots, 6),
		};
		(0..n).map(|j| u32_at(d, o + j * 4)).take_while(|&v| v != 0).collect()
	}
	/// CS-3, CS-4: Record Holder (character number, 0xFFFF: nobody).
	///
	/// CS-3, CS-4: Record Holder (номер персонажа, 0xFFFF — никто).
	pub fn fish_holder(&self, d: &[u8], k: usize) -> u16 {
		if self.fish34.is_none() {
			return 0xFFFF;
		}
		u16_at(d, self.fish_f(k) + 8)
	}
	/// CS-3, CS-4: Catches: pairs (character, count) by place (0xFFFF: empty).
	///
	/// CS-3, CS-4: Catches — пары (персонаж, число) по местам (0xFFFF — пусто).
	pub fn catches(&self, d: &[u8]) -> Vec<(u16, u16)> {
		let Some(f) = self.fish34 else { return Vec::new() };
		(0..f.catch_n).map(|j| (u16_at(d, f.catches + 4 * j), u16_at(d, f.catches + 4 * j + 2))).collect()
	}
	/// The catch of the angler `who` changes by dv (not below 0); if they aren't in the list, the first free place is taken.
	///
	/// Улов рыбака `who` меняется на dv (не ниже 0); его нет в списке — первое свободное место.
	fn add_catch(&self, d: &mut [u8], who: u16, dv: i64) {
		let Some(f) = self.fish34 else { return };
		let list = self.catches(d);
		let j = match list.iter().position(|x| x.0 == who) {
			Some(j) => j,
			None if dv > 0 => match list.iter().position(|x| x.0 == 0xFFFF) {
				Some(j) => {
					set_u16(d, f.catches + 4 * j, who);
					set_u16(d, f.catches + 4 * j + 2, 0);
					j
				}
				None => return,
			},
			None => return,
		};
		let o = f.catches + 4 * j + 2;
		set_u16(d, o, (u16_at(d, o) as i64 + dv).clamp(0, u16::MAX as i64) as u16);
	}
	/// The "caught" tick, as the game writes the first catch: caught 1 (Times Fished +1), the record is `size`, the size mark is `tier` (F+0…2: "a fish of this
	/// size was caught", its reward is given). Places: all where the fish lives, as many as "Locations Found" holds: 6 cells in CS-1, CS-2, 3 in
	/// CS-3…Reverie; as in the other editors, the tick opens everything. The editor sets the largest size, the highest rank. Untick: everything
	/// becomes 0 and the page is closed again.
	///
	/// Галка «поймана» — как пишет игра при первой поимке: поймано 1 (Times Fished +1), рекорд — `size`, отметка размера `tier` (F+0…2 — «ловил рыбу
	/// этого размера», награда этого размера выдана). Места — все, где рыба ловится, сколько вмещает «Locations Found»: CS-1, CS-2 — 6 клеток,
	/// CS-3…Reverie — 3; как у других редакторов, где галка открывает всё. Редактор ставит самый крупный размер — высший ранг. Снять — всё в 0:
	/// страница снова закрыта.
	pub fn set_fish_caught(&self, d: &mut [u8], k: usize, on: bool, size: f32, tier: usize, places: &[u32]) {
		let f = self.fish_f(k);
		let (o, n) = if self.fish34.is_some() { (f + 4 - 0x10, 3) } else { (f - self.fish_spots, 6) };
		if on {
			if self.fish_known(d, k) {
				return;
			}
			if self.fish34.is_some() && self.fish_holder(d, k) == 0xFFFF {
				set_u16(d, f + 8, 0);
			}
			self.set_fish_count(d, k, 1);
			self.set_fish_record(d, k, size);
			d[f + tier.min(2)] = 1;
			let mut have: Vec<u32> = (0..n).map(|j| u32_at(d, o + 4 * j)).take_while(|&v| v != 0).collect();
			for &id in places {
				if have.len() < n && !have.contains(&id) {
					set_u32(d, o + 4 * have.len(), id);
					have.push(id);
				}
			}
		} else {
			self.set_fish_count(d, k, 0);
			self.set_fish_record(d, k, 0.0);
			d[f..f + 3].fill(0);
			for j in 0..n {
				set_u32(d, o + j * 4, 0);
			}
			if self.fish34.is_some() {
				set_u16(d, f + 8, 0xFFFF);
			}
		}
	}
	/// Angler Rank 0…3 (below 0: 0, above 3: 3, as the Fishing Book shows it).
	///
	/// Angler Rank 0…3 (меньше 0 — 0, больше 3 — 3, как показывает Fishing Book).
	pub fn angler_rank(&self, d: &[u8]) -> usize {
		if self.fish34.is_some() {
			return 0;
		}
		(u32_at(d, self.angler_rank) as i32).clamp(0, 3) as usize
	}
	pub fn set_angler_rank(&self, d: &mut [u8], v: usize) {
		if self.fish34.is_none() {
			set_u32(d, self.angler_rank, v.min(3) as u32);
		}
	}
	/// As the game does after a new fish is caught: enough varieties raise the rank by one (one step per catch). CS-3, CS-4 have no angler rank.
	///
	/// Как игра после поимки новой рыбы: видов не меньше порога — ранг на ступень выше (за поимку — одна ступень). У CS-3, CS-4
	/// ранга рыболова нет.
	pub fn angler_rank_after_catch(&self, d: &mut [u8], varieties: usize) {
		if self.fish34.is_some() {
			return;
		}
		match u32_at(d, self.angler_rank) {
			0 if varieties >= self.rank_up.0 => set_u32(d, self.angler_rank, 1),
			1 if varieties >= self.rank_up.1 => set_u32(d, self.angler_rank, 2),
			_ => {}
		}
	}
	/// The student's rank by AP: the highest it is enough for (like ed8.exe 0x643CB2).
	///
	/// Ранг студента по AP — наибольший, на который хватает (как ed8.exe 0x643CB2).
	pub fn rank_for(&self, ap: u32) -> usize {
		self.ranks.iter().rposition(|r| ap >= r.1).unwrap_or(0)
	}
	pub fn student_rank(&self, d: &[u8]) -> usize {
		(u32_at(d, self.rank) as usize & 0xFFFF).min(self.ranks.len() - 1)
	}
	pub fn ap(&self, d: &[u8]) -> u32 {
		u32_at(d, self.ap) & 0xFFFF
	}
	pub fn bonus_ap(&self, d: &[u8]) -> u32 {
		u32_at(d, self.bonus_ap) & 0xFFFF
	}
	/// AP, and the rank with it, as the game would do.
	///
	/// AP — и ранг вслед за ним, как сделала бы игра.
	pub fn set_ap(&self, d: &mut [u8], v: u32) {
		let v = v.min(AP_MAX);
		set_u32(d, self.ap, v);
		set_u32(d, self.rank, self.rank_for(v) as u32);
	}
	/// Current AP of the student page = AP + bonus; editing the page's number changes AP (the bonus stays).
	///
	/// Current AP страницы студента = AP + бонусные; правка числа страницы меняет AP (бонус остаётся).
	pub fn shown_ap(&self, d: &[u8]) -> u32 {
		self.ap(d) + self.bonus_ap(d)
	}
	pub fn set_shown_ap(&self, d: &mut [u8], v: u32) {
		let b = self.bonus_ap(d);
		self.set_ap(d, v.saturating_sub(b));
	}
	/// Script flag (a bit per flag).
	///
	/// Флаг сценария (бит на флаг).
	pub fn flag(&self, d: &[u8], i: u16) -> bool {
		d[self.flags + (i as usize >> 3)] >> (i & 7) & 1 == 1
	}
	pub fn set_flag(&self, d: &mut [u8], i: u16, on: bool) {
		let o = self.flags + (i as usize >> 3);
		if on { d[o] |= 1 << (i & 7) } else { d[o] &= !(1 << (i & 7)) }
	}
	/// The enemy's level in the journal (+0x22 of the record in CS-2…CS-4; 0: no record or CS-1): the game shows the numbers for this level.
	///
	/// Уровень врага в журнале (у CS-2…CS-4 +0x22 записи; 0 — нет записи или у CS-1): игра показывает числа на этом уровне.
	pub fn journal_level(&self, d: &[u8], id: &str) -> u32 {
		if !self.journal_level {
			return 0;
		}
		(0..self.journal_cap)
			.map(|k| self.journal + k * self.journal_step)
			.map_while(|o| d.get(o..o + 0x20).filter(|b| b[0] != 0).map(|b| (o, b)))
			.find(|(_, b)| b.split(|&c| c == 0).next() == Some(id.as_bytes()))
			.map_or(0, |(o, _)| u16_at(d, o + 0x22) as u32)
	}
	/// An enemy's number on a difficulty (ed8.exe 0x5E2E40, ed8_2 0x577BC0): c is the difficulty factor; above 100 % the addition is cut by t_status status_revise of the parameter (0 HP, 1 STR, 2 DEF, 3 ATS, 4 ADF, 5 SPD). Number = floor(v * c / 100), at least 1.
	///
	/// Число врага на сложности (ed8.exe 0x5E2E40, ed8_2 0x577BC0): c — множитель сложности; больше 100 % — прибавку режет
	/// t_status status_revise по характеристике (0 HP, 1 STR, 2 DEF, 3 ATS, 4 ADF, 5 SPD). Число = ⌊v × c / 100⌋, не меньше 1.
	pub fn diff_scale(&self, v: u32, stat: usize, difficulty: u8) -> u32 {
		let c0 = self.diff_pct.get(difficulty as usize).copied().unwrap_or(100);
		if c0 == 100 {
			return v;
		}
		let mut c = c0.max(10) as i64;
		if c > 100 {
			let rev = STATUS_REVISE.get(difficulty as usize).map_or(100, |r| r[stat]) as i64;
			c = 100 + rev * (c - 100) / 100;
		}
		let r = (v as i64 * c / 100) as u32;
		if v > 0 && r == 0 { 1 } else { r }
	}
	/// HP, EXP, STR, DEF, ATS, ADF, SPD on a difficulty (EXP doesn't change).
	///
	/// HP, EXP, STR, DEF, ATS, ADF, SPD на сложности (EXP не меняется).
	pub fn mon_nums(&self, n: [u32; 7], difficulty: u8) -> [u32; 7] {
		let s = |v, k| self.diff_scale(v, k, difficulty);
		[s(n[0], 0), n[1], s(n[2], 1), s(n[3], 2), s(n[4], 3), s(n[5], 4), s(n[6], 5)]
	}
	/// CS-3, CS-4: HP, EXP, STR, DEF, ATS, ADF, SPD, BRK of an enemy at a level and difficulty (floor(v * % / 100), at least 1; BRK = HP without the difficulty * BRK % / 100). None: the enemy has no numbers. The percentages are `diff34` and the enemy's own `Mon::revise`.
	///
	/// CS-3, CS-4: HP, EXP, STR, DEF, ATS, ADF, SPD, BRK врага на уровне и сложности (⌊v × % / 100⌋, не меньше 1; BRK = HP без
	/// сложности × BRK % / 100). None — у врага нет чисел. Проценты — `diff34` и поправка врага `Mon::revise`.
	pub fn mon_nums34(&self, m: &Mon, level: u32, difficulty: u8) -> Option<[u32; 8]> {
		if self.rv.is_some() {
			return self.mon_nums_rv(m, level, difficulty);
		}
		let b = m.base(level)?;
		let &(_, add, status) = self.diff34.iter().find(|x| x.0 == difficulty)?;
		let own = m.revise.unwrap_or([100; 7]);
		let brk = (b[0] as u64 * m.brk as u64 / 100) as u32;
		let s = |v: u32, k: usize| {
			let pc = (100 + add * status[k] * own[k] / 10_000).max(0) as u64;
			((v as u64 * pc / 100) as u32).max(u32::from(v > 0))
		};
		Some([s(b[0], 0), b[1], s(b[2], 1), s(b[3], 2), s(b[4], 3), s(b[5], 4), s(b[6], 5), s(brk, 6)])
	}
	/// The same in Reverie: first the level addition (`RV_LEVEL`) on all the difficulties, then the difficulty. Very Easy and Easy: -10 and -5 % of everything; the others' addition is cut by status_revise * char_revise (hnk.exe 0x371840, 0x6B8607).
	///
	/// То же у Reverie: сначала прибавка уровня (`RV_LEVEL`) — у всех сложностей, потом сложность. Very Easy и Easy — −10 и −5 % на всё; у прибавки остальных — доля status_revise × char_revise (hnk.exe 0x371840, 0x6B8607).
	fn mon_nums_rv(&self, m: &Mon, level: u32, difficulty: u8) -> Option<[u32; 8]> {
		let b = m.base(level)?;
		let &(_, add, status) = self.diff34.iter().find(|x| x.0 == difficulty)?;
		let own = m.revise.unwrap_or([100, 0, 0, 0, 0, 100, 100]);
		let s = |v: u32, k: usize| {
			let pc = 100 + if add < 0 { add } else { add * (status[k] * own[k] / 100) / 100 };
			((v as u64 * pc.max(0) as u64 / 100) as u32).max(u32::from(v > 0))
		};
		let zoa = m.id == "rob007_0" || m.id == "rob007_1";
		let up = |v: u32, c: usize| if zoa { v } else { rv_level(v, level, c) };
		let hp = up(b[0], 1);
		let brk = (hp as u64 * m.brk as u64 / 100) as u32;
		Some([s(hp, 0), b[1], s(up(b[2], 2), 1), s(b[3], 2), s(up(b[4], 2), 3), s(b[5], 4), s(b[6], 5), s(brk, 6)])
	}
	/// Rating, and the class with it, like AP and the rank: the class follows the rating's threshold (t_quest SchoolGrade), a medal is the class's reward. The game itself raises the class a little later, at a story moment (some saves have it one below the threshold); such ones are not touched until they are edited.
	///
	/// Рейтинг — и ступень вслед за ним, как AP и ранг: ступень — по порогу рейтинга (t_quest SchoolGrade), медаль — награда ступени. Сама игра поднимает ступень чуть позже, в сюжетный момент (в части сохранений она на одну ниже порога) — такие не трогаем, пока не правят.
	pub fn set_rating(&self, d: &mut [u8], v: u32) {
		let Some(m) = self.main_page else { return };
		let v = v.min(RATING_MAX);
		set_u32(d, m.rating, v);
		set_u32(d, m.grade, m.grade_for(v) as u32);
	}
	/// A class is chosen: a rating within its limits stays, otherwise it becomes the class's threshold.
	///
	/// Выбрана ступень: рейтинг внутри её границ остаётся, иначе встаёт на её порог.
	pub fn set_grade(&self, d: &mut [u8], i: usize) {
		let Some(m) = self.main_page else { return };
		let Some(&(_, at)) = m.grades.get(i) else { return };
		set_u32(d, m.grade, i as u32);
		if m.grade_for(u32_at(d, m.rating)) != i {
			set_u32(d, m.rating, at);
		}
	}
	/// Reverie, the Main page: (Daydreams Viewed: the quests 1…31 marked as completed, Trial Doors Cleared, Treasures Earned of 203), as the game counts them (hnk.exe 0x6B2B9F).
	///
	/// Reverie, страница Main: (Daydreams Viewed — задания 1…31 с отметкой «выполнено», Trial Doors Cleared, Treasures Earned из 203) — как
	/// считает игра (hnk.exe 0x6B2B9F).
	pub fn main_rv(&self, d: &[u8]) -> (u32, u32, u32) {
		let q = self.main_page.and_then(|m| m.quests).unwrap_or(0);
		let day = (1..=31).filter(|&n| d.get(q + n * 0x40 + 2).is_some_and(|&b| b & 2 != 0)).count() as u32;
		let doors = (0x17B0..0x17C2u16).filter(|&i| self.flag(d, i)).count() as u32;
		let treasures = (0x1400..0x17B0u16).step_by(2).filter(|&i| self.flag(d, i)).count() as u32;
		(day, doors, treasures)
	}
	/// Reverie: Rufus is not revealed yet, the game writes "C".
	///
	/// Reverie: Rufus ещё не раскрыт — игра пишет «C».
	pub fn masked(&self, d: &[u8], i: usize) -> bool {
		self.rv.is_some_and(|rv| i == RUFUS && !self.flag(d, rv.unmasked))
	}
	/// CS-3, CS-4: rank (no. 14, not above the last one) and class (no. 19).
	///
	/// CS-3, CS-4: ранг (№14, не больше последнего) и ступень (№19).
	pub fn rank34(&self, d: &[u8]) -> usize {
		(u32_at(d, self.rank) as usize).min(self.ranks.len() - 1)
	}
	pub fn grade34(&self, d: &[u8]) -> usize {
		self.main_page.map_or(0, |m| (u32_at(d, m.grade) as usize).min(m.grades.len() - 1))
	}
	/// Requests Completed of the Main page: no. 20 in CS-3, in CS-4 the ordinary quests 1…41 marked as completed.
	///
	/// Requests Completed страницы Main: у CS-3 — №20, у CS-4 — обычные задания 1…41 с отметкой «выполнено».
	pub fn requests34(&self, d: &[u8]) -> u32 {
		let Some(m) = self.main_page else { return 0 };
		match (m.requests, m.quests) {
			(Some(at), _) => u32_at(d, at),
			(None, Some(q)) => (1..=41).filter(|&n| d.get(q + n * 0x40 + 2).is_some_and(|&b| b & 2 != 0)).count() as u32,
			_ => 0,
		}
	}
	/// CS-4: chests opened (script flags, only even ones): (Trial Chests, Chests). There are 358 Chests in all (the number in the game's code).
	///
	/// CS-4: открыто сундуков (флаги сценария, только чётные): (Trial Chests, Chests). Всего Chests — 358 (число в коде игры).
	pub fn chests4(&self, d: &[u8]) -> (u32, u32) {
		let n = |a: u16, b: u16| (a..b).step_by(2).filter(|&i| self.flag(d, i)).count() as u32;
		(n(0x17B0, 0x17E8), n(0x1400, 0x17B0))
	}

	/// Slot description as the game wrote it (in CS-2 it ends with the space U+3000).
	///
	/// Описание слота, как его записала игра (у CS-2 в конце — пробел U+3000).
	pub fn desc(&self, d: &[u8]) -> String {
		let b = d.get(self.desc..self.desc + self.desc_len).unwrap_or(&[]);
		let n = b.iter().position(|&c| c == 0).unwrap_or(b.len());
		String::from_utf8_lossy(&b[..n]).trim_matches([' ', '\u{3000}']).to_string()
	}
	/// Chapter as on the game's save screen; an unknown value is empty. The chapter's number in `chapters` (None: unknown).
	///
	/// Глава — как на экране сохранений игры; неизвестное значение — пусто.
	/// Номер главы в `chapters` (None — неизвестная).
	pub fn chapter_index(&self, d: &[u8]) -> Option<usize> {
		u32_at(d, self.chapter).checked_sub(self.chapter_base).map(|k| k as usize).filter(|&k| self.chapters.get(k).is_some_and(|c| !c.is_empty()))
	}
	pub fn chapter_name(&self, d: &[u8]) -> &'static str {
		if let Some(rv) = self.rv
			&& u32_at(d, self.chapter) == 5
			&& !(9..=11).contains(&u32_at(d, rv.turn))
		{
			return "Coda";
		}
		self.chapter_index(d).map_or("", |k| self.chapters[k])
	}
	/// The slot's second line: the description; in Reverie the route goes before it, as on the loading screen ("C's Route" until Rufus is revealed).
	///
	/// Вторая строка слота: описание; у Reverie перед ним — маршрут, как на экране загрузки (до раскрытия Rufus — «C's Route»).
	pub fn place(&self, d: &[u8]) -> String {
		let loc = self.desc(d);
		let Some(rv) = self.rv else { return loc };
		if u32_at(d, self.chapter) == 0 || self.chapter_name(d) == "Coda" || loc.contains("Route") {
			return loc;
		}
		let way = match u32_at(d, rv.route) {
			1 => "Rean's Route",
			2 => "Lloyd's Route",
			_ if self.flag(d, rv.unmasked) => "Rufus' Route",
			_ => "C's Route",
		};
		if loc.is_empty() { way.into() } else { format!("{way} · {loc}") }
	}
	/// The slot's title, as in the other editors: chapter and difficulty.
	///
	/// Заголовок слота, как в других редакторах: глава и сложность.
	pub fn title(&self, d: &[u8]) -> String {
		format!("{} [{}]", self.chapter_name(d), self.difficulty_name(d[self.difficulty])).trim().to_string()
	}

	/// Amount in an inventory record (in Reverie a u32 at +4: there may be more than 65535 of U-Material and Phantasmal Shard).
	///
	/// Количество в записи инвентаря (Reverie — u32 с +4: U-Material и Phantasmal Shard бывают больше 65535).
	fn item_n(&self, d: &[u8], o: usize) -> u32 {
		if self.item_wide { u32_at(d, o + 4) } else { u16_at(d, o + 2) as u32 }
	}
	fn set_item_n(&self, d: &mut [u8], o: usize, n: u32) {
		if self.item_wide { set_u32(d, o + 4, n) } else { set_u16(d, o + 2, n.min(u16::MAX as u32) as u16) }
	}
	/// Inventory: (number, amount) in the game's order (the order of obtaining, without gaps).
	///
	/// Инвентарь: (номер, количество) по порядку, как в игре (порядок получения, без пропусков).
	pub fn inventory(&self, d: &[u8]) -> Vec<(u16, u32)> {
		let mut v = Vec::new();
		for k in 0..self.item_slots {
			let o = self.items + k * self.item_step;
			let id = u16_at(d, o);
			if id == EMPTY {
				break;
			}
			v.push((id, self.item_n(d, o)));
		}
		v
	}
	/// Sepith item of a DLC set: element 0…6, Sepith Mass is 7.
	///
	/// Предмет-сепит набора DLC: стихия 0…6, Sepith Mass — 7.
	pub fn sepith_k(&self, id: u16) -> Option<usize> {
		id.checked_sub(self.sepith_item).map(usize::from).filter(|&k| k < 8)
	}
	/// A DLC set is received: all its contents are in the inventory (no less sepith). The boxes themselves are not in the save, the game shows them by the DLC owned; empty contents: not received.
	///
	/// Набор DLC получен: всё из его состава лежит в инвентаре (сепит — не меньше). В сохранении самих коробок нет —
	/// игра показывает их по купленным DLC; пустой состав — не получен.
	pub fn dlc_received(&self, d: &[u8], items: &[(u16, u32)]) -> bool {
		!items.is_empty()
			&& items.iter().all(|&(id, n)| match self.sepith_k(id) {
				Some(k) if k < 7 => self.sepith(d, k) >= n.min(SEPITH_MAX),
				_ => self.count(d, id) >= n.min(ITEM_MAX),
			})
	}
	/// DLC set, as in Calvard: 1: the set's items get its amounts (what is already there isn't reduced), 0: they are removed (sepith is 0). The DLC doesn't have to be owned. Err: the inventory is full.
	///
	/// Набор DLC, как у Calvard: 1 — предметы набора получают его число (больше имеющегося не убавляется), 0 — их нет
	/// (сепит — 0). Купленный DLC не нужен. Места в инвентаре кончились — Err.
	pub fn set_dlc(&self, d: &mut [u8], items: &[(u16, u32)], on: bool) -> Result<(), String> {
		for &(id, n) in items {
			match self.sepith_k(id) {
				Some(k) if k < 7 => {
					let v = if on { self.sepith(d, k).max(n) } else { 0 };
					self.set_sepith(d, k, v);
				}
				_ if !on && self.materials.iter().any(|m| m.0 == id) => {}
				_ => {
					let have = self.count(d, id);
					let v = if on { have.max(n.min(ITEM_MAX)) } else { 0 };
					self.set_count_max(d, id, v, ITEM_MAX.max(have))?;
				}
			}
		}
		Ok(())
	}
	/// How many of an item are in the inventory (none: 0).
	///
	/// Сколько штук предмета в инвентаре (нет — 0).
	pub fn count(&self, d: &[u8], id: u16) -> u32 {
		self.inventory(d).iter().find(|e| e.0 == id).map_or(0, |e| e.1)
	}
	/// Set the amount: an existing record changes in place; 0 removes it and the next ones move up (as in the game: the list has no gaps); a new one is added at the end. Err: the inventory is full.
	///
	/// Поставить количество: есть — меняется на месте; 0 — запись убирается, следующие сдвигаются вверх
	/// (как у игры: список без пропусков); нового нет — дописывается в конец. Места кончились — Err.
	pub fn set_count(&self, d: &mut [u8], id: u16, n: u32) -> Result<(), String> {
		self.set_count_max(d, id, n, ITEM_MAX)
	}
	/// The same with the item's limit from the table (CS-3, CS-4: `ItemInfo::cap`).
	///
	/// То же с пределом предмета из таблицы (CS-3, CS-4: `ItemInfo::cap`).
	pub fn set_count_max(&self, d: &mut [u8], id: u16, n: u32, max: u32) -> Result<(), String> {
		let n = n.min(max.max(1));
		let inv = self.inventory(d);
		let at = |k: usize| self.items + k * self.item_step;
		match inv.iter().position(|e| e.0 == id) {
			Some(k) if n > 0 => self.set_item_n(d, at(k), n),
			Some(k) => {
				let last = inv.len() - 1;
				d.copy_within(at(k + 1)..at(last + 1), at(k));
				let e = at(last);
				d[e..e + self.item_step].fill(0);
				set_u16(d, e, EMPTY);
			}
			None if n == 0 => {}
			None => {
				if inv.len() >= self.item_slots {
					return Err("no free space in the inventory".into());
				}
				let e = at(inv.len());
				d[e..e + self.item_step].fill(0);
				set_u16(d, e, id);
				self.set_item_n(d, e, n);
			}
		}
		Ok(())
	}
}

/// A slot in the save folder.
///
/// Слот в папке сохранений.
pub struct Slot {
	/// file name without .dat: "save166", "autosave07"
	///
	/// имя файла без .dat: "save166", "autosave07"
	pub name: String,
	pub path: PathBuf,
	/// time the file was changed
	///
	/// время изменения файла
	pub when: String,
	/// map (in CS-1 and CS-2 the internal name, for example m3003)
	///
	/// карта (у CS-1 и CS-2 — служебное имя, например m3003)
	pub map: String,
	/// chapter [difficulty], the first line of the slot's card
	///
	/// глава [сложность] — первая строка карточки слота
	pub title: String,
	/// slot description from the save, the second line
	///
	/// описание слота из сохранения — вторая строка
	pub sub: String,
	/// the first character of the party and their level
	///
	/// персонаж во главе списка и его уровень
	pub lead: String,
	pub playtime: String,
	pub auto: bool,
	/// Reverie: a copy the game makes itself ("(backup)" on the loading screen: save270…284)
	///
	/// Reverie: копия, которую игра делает сама («(backup)» на экране загрузки: save270…284)
	pub backup: bool,
	/// file number: save166 -> 166, autosave07 -> 7
	///
	/// номер файла: save166 → 166, autosave07 → 7
	pub num: u32,
	/// difficulty (the save's byte)
	///
	/// сложность (байт сохранения)
	pub difficulty: u8,
}

/// "041:14:52", the time as in the slot lists of the other editors.
///
/// «041:14:52» — как время в списке слотов других редакторов.
pub fn playtime_text(s: u32) -> String {
	format!("{:03}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60)
}

/// Title of a difficulty by the save's byte.
///
/// Название сложности по байту сохранения.
pub fn difficulty_name(v: u8) -> &'static str {
	DIFFICULTY.iter().find(|x| x.0 == v).map_or("?", |x| x.1)
}

fn when(p: &Path) -> String {
	let Ok(t) = std::fs::metadata(p).and_then(|m| m.modified()) else { return String::new() };
	let s = t.duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs()) as i64;
	let (y, mo, d, h, mi) = civil(s + local_offset());
	format!("{d:02}.{mo:02}.{y} {h:02}:{mi:02}")
}

/// Offset of local time from UTC in seconds (Windows).
///
/// Сдвиг местного времени от UTC в секундах (Windows).
fn local_offset() -> i64 {
	#[cfg(windows)]
	{
		#[repr(C)]
		struct SystemTime {
			y: u16,
			m: u16,
			dow: u16,
			d: u16,
			h: u16,
			mi: u16,
			s: u16,
			ms: u16,
		}
		#[repr(C)]
		struct Tzi {
			bias: i32,
			sname: [u16; 32],
			sdate: SystemTime,
			sbias: i32,
			dname: [u16; 32],
			ddate: SystemTime,
			dbias: i32,
		}
		unsafe extern "system" {
			fn GetTimeZoneInformation(tz: *mut Tzi) -> u32;
		}
		unsafe {
			let mut tz: Tzi = std::mem::zeroed();
			let r = GetTimeZoneInformation(&mut tz);
			let extra = if r == 2 { tz.dbias } else { tz.sbias };
			-((tz.bias + extra) as i64) * 60
		}
	}
	#[cfg(not(windows))]
	{
		0
	}
}

/// Date from the seconds since 1970-01-01.
///
/// Дата по секундам от 1970-01-01.
fn civil(s: i64) -> (i64, u32, u32, u32, u32) {
	let days = s.div_euclid(86_400);
	let rem = s.rem_euclid(86_400);
	let z = days + 719_468;
	let era = z.div_euclid(146_097);
	let doe = z - era * 146_097;
	let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
	let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
	let mp = (5 * doy + 2) / 153;
	let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
	let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
	let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
	(y, m, d, (rem / 3600) as u32, (rem / 60 % 60) as u32)
}

/// Slots of the game in a folder: `autosaveNN.dat` first, then `saveNNN.dat` by number. Other files and short ones are skipped.
///
/// Слоты игры в папке: `autosaveNN.dat` сначала, потом `saveNNN.dat` по номеру. Чужие и короткие файлы пропускаются.
pub fn read_slots(dir: &Path, g: Game, names: &dyn Fn(usize) -> String) -> Vec<Slot> {
	let p = profile(g);
	let mut v: Vec<(bool, u32, PathBuf)> = std::fs::read_dir(dir)
		.map(|rd| {
			rd.flatten()
				.filter_map(|e| {
					let path = e.path();
					let n = path.file_name()?.to_str()?.to_ascii_lowercase();
					let stem = n.strip_suffix(".dat")?;
					let (auto, num) = if let Some(k) = stem.strip_prefix("autosave") { (true, k) } else { (false, stem.strip_prefix("save")?) };
					let num: u32 = num.parse().ok()?;
					(p.packed || std::fs::metadata(&path).ok()?.len() as usize == p.size).then_some((auto, num, path))
				})
				.collect()
		})
		.unwrap_or_default();
	if p.packed {
		for x in &mut v {
			x.0 = (260..270).contains(&x.1);
		}
	}
	let backup = |n: u32| p.packed && (270..285).contains(&n);
	v.sort_by_key(|(a, n, _)| (!*a, backup(*n), *n));
	v.into_iter()
		.filter_map(|(auto, num, path)| {
			let d = unpack(std::fs::read(&path).ok()?).ok()?;
			detect(&d).filter(|&x| x == g)?;
			let lead = p.party(&d).first().map(|&i| format!("{} · LV {}", names(i), p.level(&d, i))).unwrap_or_default();
			Some(Slot { name: path.file_stem()?.to_string_lossy().into_owned(), when: when(&path), map: p.map_name(&d), title: p.title(&d), sub: p.place(&d), lead, playtime: playtime_text(p.playtime_s(&d)), auto, backup: backup(num), num, difficulty: d[p.difficulty], path })
		})
		.collect()
}

const ZSTD: [u8; 4] = [0x28, 0xB5, 0x2F, 0xFD];

/// Save data from a file: in Reverie the file is a Zstandard frame, in the others it is taken as is.
///
/// Данные сохранения из файла: у Reverie файл — кадр Zstandard, у остальных — как есть.
pub fn unpack(raw: Vec<u8>) -> Result<Vec<u8>, String> {
	if raw.get(..4) != Some(&ZSTD) {
		return Ok(raw);
	}
	zstd::bulk::decompress(&raw, RV.size + 1).map_err(|e| format!("Zstandard: {e}"))
}

/// File for writing: in Reverie one Zstandard frame of level 1 (512 KB window, the data size in the header, no sum, as the game writes it); the others as is.
///
/// Файл для записи: Reverie — один кадр Zstandard уровня 1 (окно 512 КБ, размер данных в заголовке, без суммы — как пишет игра); остальные — как есть.
pub fn pack(d: &[u8]) -> Result<Vec<u8>, String> {
	if !detect(d).is_some_and(|g| profile(g).packed) {
		return Ok(d.to_vec());
	}
	zstd::bulk::compress(d, 1).map_err(|e| format!("Zstandard: {e}"))
}

/// Read a slot and find out the game.
///
/// Прочитать слот и узнать игру.
pub fn read(path: &Path) -> Result<(Game, Vec<u8>), String> {
	let d = unpack(std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?).map_err(|e| format!("{}: {e}", path.display()))?;
	match detect(&d) {
		Some(g) => Ok((g, d)),
		None => Err(format!("{}: not a Cold Steel I–IV or Reverie save (size {} bytes)", path.display(), d.len())),
	}
}

/// Write a slot: the previous file is first copied to `backups\<game>\<name>_<date>_<time>.dat`, the writing goes through a temporary file with a check (it replaces the old one only if it reads back the same).
///
/// Записать слот: прежний файл сначала копируется в `backups\<игра>\<имя>_<дата>_<время>.dat`, запись — через
/// временный файл с проверкой (прочитался тот же самый — тогда подменяется).
pub fn write(path: &Path, d: &[u8], backups: &Path) -> Result<PathBuf, String> {
	let g = detect(d).ok_or("the data doesn't look like a Cold Steel or Reverie save — not written")?;
	let stem = path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
	let back = crate::backup::path(backups, g.title(), &stem, ".dat");
	if let Some(dir) = back.parent() {
		std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
	}
	if path.is_file() {
		std::fs::copy(path, &back).map_err(|e| format!("{}: {e}", back.display()))?;
	}
	let mut fixed = d.to_vec();
	fix_checksum(&mut fixed);
	let file = pack(&fixed)?;
	if unpack(file.clone())? != fixed {
		return Err("the compression check failed — not written".into());
	}
	let d = &file[..];
	let tmp = path.with_extension("tmp");
	std::fs::write(&tmp, d).map_err(|e| format!("{}: {e}", tmp.display()))?;
	if std::fs::read(&tmp).ok().as_deref() != Some(d) {
		let _ = std::fs::remove_file(&tmp);
		return Err("write check failed: what was read is not what was written".into());
	}
	std::fs::rename(&tmp, path).map_err(|e| format!("{}: {e}", path.display()))?;
	Ok(back)
}

/// An item of the game from the data.dat table (`<game>_items.tsv`).
///
/// Предмет игры из таблицы data.dat (`<игра>_items.tsv`).
pub struct ItemInfo {
	pub id: u16,
	/// tab of the game's Item menu: items, weapons, armor, quartz, event, ingr, dlc; service: the internal ones "◆"
	///
	/// вкладка меню Item игры: items, weapons, armor, quartz, event, ingr, dlc; service — служебные «◆»
	pub tab: String,
	/// group within a tab: use, food, fish, armor, shoes, acc…; weapons: "w<character number>"
	///
	/// группа внутри вкладки: use, food, fish, armor, shoes, acc, …; оружие — «w<номер персонажа>»
	pub group: String,
	/// icon cell in the game's icons.png (CS-1, CS-2: 32x32, 16 in a row; CS-3, CS-4: 48x48, 21 in a row); from 1000: icons2.png; 0: no icon
	///
	/// клетка значка в icons.png игры (CS-1, CS-2 — 32×32, 16 в ряд; CS-3, CS-4 — 48×48, 21 в ряд); с 1000 — icons2.png; 0 — без значка
	pub icon: u32,
	pub name: String,
	pub desc: String,
	/// limit of the amount (CS-3, CS-4, Reverie: from the game's table; 0: 99)
	///
	/// предел количества (CS-3, CS-4, Reverie — из таблицы игры; 0 — 99)
	pub cap: u32,
}

impl ItemInfo {
	pub fn max(&self) -> u32 {
		if self.cap == 0 { ITEM_MAX } else { self.cap }
	}
}

impl ItemInfo {
	pub fn service(&self) -> bool {
		self.tab == "service"
	}
}

pub const TABS: [(&str, &str); 7] = [
	("items", "Items"),
	("weapons", "Weapons"),
	("armor", "Armor"),
	("quartz", "Quartz"),
	("event", "Event"),
	("ingr", "Ingredients"),
	("dlc", "DLC"),
];

pub const TABS_RV: [(&str, &str); 9] = [
	("items", "Items"),
	("droplets", "Droplets"),
	("weapons", "Weapons"),
	("armor", "Armor"),
	("quartz", "Quartz"),
	("costumes", "Costumes"),
	("event", "Event"),
	("ingr", "Ingredients"),
	("dlc", "DLC"),
];

pub const GROUPS: [(&str, &str); 27] = [
	("use", "Consumables"),
	("food", "Food"),
	("fish", "Fishing"),
	("armor", "Body armor"),
	("shoes", "Footwear"),
	("acc", "Accessories"),
	("hair", "Hair colors"),
	("mq", "Master Quartz"),
	("quartz", "Quartz"),
	("event", "Key items"),
	("gift", "Gifts"),
	("book", "Books"),
	("card", "Vantage Masters cards"),
	("orb", "Orbs"),
	("rod", "Fishing gear"),
	("forge", "Materials"),
	("seal", "Sealing stones"),
	("shard", "Shards"),
	("ingr", "Ingredients"),
	("emblem", "Faceplates"),
	("drop", "Droplets"),
	("costume", "Costumes"),
	("attach", "Attachments"),
	("cover", "Covers"),
	("color", "Colorings"),
	("w-", "Elliot & Emma"),
	("other", "Other"),
];

/// Quartz by elements, as in the Quartz tab of Calvard: the sections "Earth Type" … "Mirage Type", the gems of CS-2 are "Gems". Element and grade come from the icon's cell (as in the game's Item menu: 64 / 80 / 96 + element - 1, gems 117–121).
///
/// Кварц по стихиям, как во вкладке Quartz у Calvard: разделы «Earth Type» … «Mirage Type», камни CS-2 — «Gems». Стихия и ступень — по клетке значка (как в меню Item игры: 64 / 80 / 96 + стихия − 1, камни 117–121).
pub const QUARTZ_TYPES: [&str; 8] = ["Earth Type", "Water Type", "Fire Type", "Wind Type", "Time Type", "Space Type", "Mirage Type", "Gems"];

/// (element 1–7, 8 for gems; grade 0–2) by the quartz icon's cell. CS-3, CS-4 (48 cells, 21 in a row): 84 / 105 / 126 + element - 1 is the grade 0 / R / SR (like the stars on the icon in the game's menu).
///
/// (стихия 1–7, у камней 8; ступень 0–2) по клетке значка кварца. CS-3, CS-4 (клетки 48, 21 в ряд): 84 / 105 / 126 + стихия − 1 — ступень 0 / R / SR (как звёзды на значке в меню игры).
pub fn quartz_kind34(icon: u32) -> Option<(usize, usize)> {
	let k = icon.checked_sub(84)?;
	(k < 63 && k % 21 < 7).then_some(((k % 21 + 1) as usize, (k / 21) as usize))
}
pub fn quartz_kind(icon: u32) -> Option<(usize, usize)> {
	match icon {
		64..=70 | 80..=86 | 96..=102 => Some((((icon - 64) % 16 + 1) as usize, ((icon - 64) / 16) as usize)),
		117..=121 => Some((8, 0)),
		_ => None,
	}
}

/// Element of a master quartz by its icon's cell (48 + element - 1; in CS-3, CS-4 63 + element - 1).
///
/// Стихия мастер-кварца по клетке значка (48 + стихия − 1; CS-3, CS-4 — 63 + стихия − 1).
pub fn master_quartz_element(icon: u32) -> usize {
	if (48..=54).contains(&icon) { (icon - 47) as usize } else { 9 }
}
pub fn master_quartz_element34(icon: u32) -> usize {
	if (63..=69).contains(&icon) { (icon - 62) as usize } else { 9 }
}

/// Without the codes of colour, picture and width ("#11C … #0C", "#926I", "#85L"): the item descriptions keep them from the game's table.
///
/// Без кодов цвета, картинки и ширины («#11C … #0C», «#926I», «#85L») — в описаниях предметов они остались от таблицы игры.
fn no_codes(s: &str) -> String {
	let mut o = String::with_capacity(s.len());
	let mut rest = s;
	while let Some(k) = rest.find('#') {
		let t = &rest[k + 1..];
		let u = t.strip_prefix('-').unwrap_or(t);
		let n = u.bytes().take_while(u8::is_ascii_digit).count();
		if n > 0 && u.as_bytes().get(n).is_some_and(u8::is_ascii_alphabetic) {
			o.push_str(&rest[..k]);
			rest = &u[n + 1..];
		} else {
			o.push_str(&rest[..=k]);
			rest = t;
		}
	}
	o + rest
}

/// Parse the table `<game>_items.tsv` (number, tab, group, icon, name, description).
///
/// Разобрать таблицу `<игра>_items.tsv` (номер, вкладка, группа, значок, название, описание).
pub fn parse_items(tsv: &str) -> Vec<ItemInfo> {
	tsv.lines()
		.filter(|l| !l.starts_with('#') && !l.trim().is_empty())
		.filter_map(|l| {
			let f: Vec<&str> = l.split('\t').collect();
			Some(ItemInfo { id: f.first()?.parse().ok()?, tab: f.get(1)?.to_string(), group: f.get(2)?.to_string(), icon: f.get(3)?.parse().unwrap_or(0), name: f.get(4).unwrap_or(&"").to_string(), desc: no_codes(f.get(5).unwrap_or(&"")), cap: f.get(6).and_then(|x| x.parse().ok()).unwrap_or(0) })
		})
		.collect()
}

/// A character from `<game>_names.tsv`: name and face model (FC_PLY000, a cell in the portrait atlas).
///
/// Персонаж из `<игра>_names.tsv`: имя и модель лица (FC_PLY000 — клетка в атласе портретов).
#[derive(Clone, Default)]
pub struct NameInfo {
	pub name: String,
	pub face: String,
}

/// One number may have several rows in t_name (CS-2 no. 12: Angelica, Angelica (Sister Outfit), …, Sister Quelle); the first one, the main one, is taken.
///
/// У одного номера бывает несколько строк t_name (CS-2 №12: Angelica, Angelica (Sister Outfit), …, Sister Quelle) —
/// берётся первая, основная.
pub fn parse_names(tsv: &str) -> std::collections::HashMap<usize, NameInfo> {
	let mut m = std::collections::HashMap::new();
	for l in tsv.lines().filter(|l| !l.starts_with('#')) {
		let f: Vec<&str> = l.split('\t').collect();
		if let (Some(Ok(i)), Some(name)) = (f.first().map(|x| x.parse::<usize>()), f.get(1)) {
			m.entry(i).or_insert_with(|| NameInfo { name: name.to_string(), face: f.get(3).unwrap_or(&"").to_string() });
		}
	}
	m
}

/// `<game>_places.tsv`: map -> place title (the first one alphabetically if a map has several).
///
/// `<игра>_places.tsv`: карта → название места (первое по алфавиту, если у карты их несколько).
pub type MonFormula = ([(u32, f32); 10], [f32; 8]);

/// An enemy of the journal (the Battle tab), a row of `<game>_mons.tsv`: section and order are from t_notemons, numbers and description from t_mons.
///
/// Враг журнала (вкладка Battle): строка `<игра>_mons.tsv` — раздел и порядок из t_notemons, числа и описание из t_mons.
pub struct Mon {
	pub section: u16,
	pub area: String,
	/// name of the journal record (the enemy's model or script: mon004, mon233_c00)
	///
	/// имя записи журнала (модель или скрипт врага: mon004, mon233_c00)
	pub id: String,
	pub name: String,
	pub desc: String,
	pub level: u32,
	/// HP, EXP, STR, DEF, ATS, ADF, SPD: the table's numbers (in CS-2 for the table's level)
	///
	/// HP, EXP, STR, DEF, ATS, ADF, SPD — числа таблицы (у CS-2 — на уровне таблицы)
	pub nums: Option<[u32; 7]>,
	/// CS-2: (base, factor) of HP, STR, DEF, ATS, ADF, DEX, AGL, SPD, MOV, EXP and shares of sepith: the game counts them by the level
	///
	/// CS-2: (база, коэффициент) HP, STR, DEF, ATS, ADF, DEX, AGL, SPD, MOV, EXP и доли сепита — игра считает по уровню
	pub formula: Option<MonFormula>,
	/// an EX section (EXTRA in CS-1, "EX: …" and EXTRA in CS-2): the game's Entries Obtained doesn't count them: 197 and 331
	///
	/// раздел EX (CS-1 EXTRA, CS-2 «EX: …» и EXTRA): Entries Obtained игры их не считает — 197 и 331
	pub uncounted: bool,
	/// elements Earth, Water, Fire, Wind, Time, Space, Mirage
	///
	/// стихии Earth, Water, Fire, Wind, Time, Space, Mirage
	pub elems: [u32; 7],
	/// how many of them the game's page shows: in CS-3, CS-4 seven only with the "S" flag of the t_mons record, otherwise the first four
	///
	/// сколько из них показывает страница игры: у CS-3, CS-4 семь — только с флагом «S» записи t_mons, иначе первые четыре
	pub elems_shown: usize,
	/// CS-3: the enemy's own difficulty correction (t_status char_revise): knights, Panzer Soldats and some bosses
	///
	/// CS-3: поправка сложности врага (t_status char_revise) — рыцари, Panzer Soldats и часть боссов
	pub revise: Option<[i32; 7]>,
	/// PSN SEAL MUTE BLND SLP BURN FRZ PETR FNT CONF DBLW NMR DLAY VNSH S-DWN, the order of the game's page by columns; 16 in CS-3, CS-4 (also CHRM after CONF, `STATUS_NAMES34`)
	///
	/// PSN SEAL MUTE BLND SLP BURN FRZ PETR FNT CONF DBLW NMR DLAY VNSH S-DWN — порядок страницы игры по столбцам; у CS-3, CS-4 —
	/// 16 (после CONF ещё CHRM, `STATUS_NAMES34`)
	pub status: [u32; 16],
	/// CS-3, CS-4: base of the sepith (u8 x 8, share * level is added) and BRK, % of HP
	///
	/// CS-3, CS-4: основа сепита (u8 × 8, к ней — доля × уровень) и BRK, % от HP
	pub sep_base: Option<[f32; 8]>,
	pub brk: u32,
	/// Unbalance: 50: one star, 100: two, 200: three, 400: four, 65535: the attack doesn't work (`NO_UNBALANCE`)
	///
	/// Unbalance: 50 — одна звезда, 100 — две, 200 — три, 400 — четыре, 65535 — удар не применяется (`NO_UNBALANCE`)
	pub unbalance: [u32; 4],
	/// 7 kinds of sepith and Sepith Mass
	///
	/// сепит 7 и Sepith Mass
	pub sepith: [u32; 8],
	/// items: number and chance in percent; 0 or 9999: none
	///
	/// предметы: номер и шанс в процентах; 0 или 9999 — нет
	pub items: [(u16, u32); 2],
	/// Reverie: how many are given, from and to (0: not stated)
	///
	/// Reverie: сколько штук даётся — от и до (0 — не указано)
	pub item_range: [(u32, u32); 2],
}

pub const STATUS_NAMES: [&str; 15] = ["PSN", "SEAL", "MUTE", "BLND", "SLP", "BURN", "FRZ", "PETR", "FNT", "CONF", "DBLW", "NMR", "DLAY", "VNSH", "S-DWN"];
/// CS-3, CS-4: 16 statuses of the Monster Guide page (two columns of 8) and their icons in icons.png (48 cells, 21 in a row).
///
/// CS-3, CS-4: 16 статусов страницы Monster Guide (два столбца по 8) и их значки в icons.png (клетки 48, 21 в ряд).
pub const STATUS_NAMES34: [&str; 16] = ["PSN", "SEAL", "MUTE", "BLND", "SLP", "BURN", "FRZ", "PETR", "FNT", "CONF", "CHRM", "DBLW", "NMR", "DLAY", "VNSH", "S-DWN"];
pub const STATUS_CELL34: [u32; 16] = [336, 337, 338, 339, 340, 341, 342, 343, 344, 345, 393, 348, 346, 349, 347, 350];

/// The attack doesn't work on the enemy: the game shows three dashes (CS-2…Reverie: machines and knights).
///
/// Удар к врагу не применяется — игра ставит три чёрточки (CS-2…Reverie: машины и рыцари).
pub const NO_UNBALANCE: u32 = 65535;

/// Unbalance stars: 10: none, 50: one, 100: two, 200: three, 400: four; the same in all five games.
///
/// Звёзды Unbalance: 10 — ни одной, 50 — одна, 100 — две, 200 — три, 400 — четыре; у всех пяти игр одинаково.
pub fn unbalance_stars(v: u32) -> u32 {
	[50, 100, 200, 400].iter().filter(|&&x| v >= x).count() as u32
}

impl Mon {
	/// HP, EXP, STR, DEF, ATS, ADF, SPD at a level: in CS-2 (int)(base + factor * level) in float32, like ed8_2_PC_US.exe 0x5761B0; in CS-1 the table.
	///
	/// HP, EXP, STR, DEF, ATS, ADF, SPD на уровне: у CS-2 — (целое)(база + коэффициент × уровень) во float32, как ed8_2_PC_US.exe 0x5761B0; у CS-1 — таблица.
	pub fn base(&self, level: u32) -> Option<[u32; 7]> {
		let Some((k, _)) = &self.formula else { return self.nums };
		let at = |(b, c): (u32, f32)| (c * level as f32 + b as f32).max(0.0) as u32;
		let v: Vec<u32> = k.iter().map(|&x| at(x)).collect();
		Some([v[0], v[9], v[1], v[2], v[3], v[4], v[7]])
	}
	/// Sepith at a level (in CS-2 share * level; in CS-3, CS-4 base + share * level in float32).
	///
	/// Сепит на уровне (у CS-2 — доля × уровень; у CS-3, CS-4 — основа + доля × уровень во float32).
	pub fn sepith_at(&self, level: u32) -> [u32; 8] {
		match (&self.formula, &self.sep_base) {
			(Some((_, sep)), Some(b)) => std::array::from_fn(|k| (sep[k] * level as f32 + b[k]).max(0.0) as u32),
			(Some((_, sep)), None) => sep.map(|x| (x as f64 * level as f64 + 1e-4) as u32),
			(None, _) => self.sepith,
		}
	}
}

/// The game's Entries Obtained: (fully logged, total) without the EX sections.
///
/// Entries Obtained игры: (записано полностью, всего) без разделов EX.
pub fn mons_logged(p: &Profile, d: &[u8], mons: &[Mon]) -> (usize, usize) {
	let j: std::collections::HashMap<String, u16> = p.journal(d).into_iter().collect();
	let counted = mons.iter().filter(|m| !m.uncounted);
	(counted.clone().filter(|m| j.get(&m.id).is_some_and(|&f| journal_full(f))).count(), counted.count())
}

pub fn parse_mons(tsv: &str) -> Vec<Mon> {
	fn list<const N: usize>(s: &str) -> [u32; N] {
		let mut a = [0; N];
		for (k, v) in s.split(',').take(N).enumerate() {
			a[k] = v.trim().parse().unwrap_or(0);
		}
		a
	}
	tsv.lines()
		.filter(|l| !l.starts_with('#') && !l.trim().is_empty())
		.filter_map(|l| {
			let f: Vec<&str> = l.split('\t').collect();
			if f.len() < 18 {
				return None;
			}
			let n = |k: usize| f[k].trim().parse::<u32>().ok();
			let nums = (6..13).map(n).collect::<Option<Vec<u32>>>().map(|v| [v[0], v[1], v[2], v[3], v[4], v[5], v[6]]);
			let mut items = [(0u16, 0u32); 2];
			let mut item_range = [(0u32, 0u32); 2];
			for (k, it) in f[17].split(',').take(2).enumerate() {
				let v: Vec<u32> = it.split(':').map(|x| x.parse().unwrap_or(0)).collect();
				if v.len() >= 2 {
					items[k] = (v[0] as u16, v[1]);
				}
				if v.len() >= 4 {
					item_range[k] = (v[2], v[3]);
				}
			}
			let parts: Vec<&str> = f.get(18).map_or(Vec::new(), |x| x.split('|').collect());
			let formula = (parts.len() >= 2).then_some(()).and_then(|_| {
				let k: Vec<(u32, f32)> = parts[0].split(';').filter_map(|p| p.split_once(':').and_then(|(x, y)| Some((x.parse().ok()?, y.parse().ok()?)))).collect();
				let sep: Vec<f32> = parts[1].split(',').filter_map(|x| x.parse().ok()).collect();
				Some((k.try_into().ok()?, sep.try_into().ok()?))
			});
			let sep_base = parts.get(2).and_then(|x| x.split(',').filter_map(|v| v.parse::<f32>().ok()).collect::<Vec<_>>().try_into().ok());
			Some(Mon {
				formula,
				sep_base,
				brk: parts.get(3).and_then(|x| x.parse().ok()).unwrap_or(0),
				uncounted: f[1].to_ascii_uppercase().starts_with("EX") || f.get(19).is_some_and(|x| x.trim() == "1"),
				section: f[0].parse().ok()?,
				area: f[1].to_string(),
				id: f[2].to_string(),
				name: f[3].to_string(),
				desc: f[4].replace("\\n", "\n"),
				level: n(5).unwrap_or(0),
				nums,
				elems: list(f[13]),
				elems_shown: f[13].split(',').filter(|x| !x.trim().is_empty()).count().min(7),
				revise: f.get(20).and_then(|x| x.split(',').filter_map(|v| v.trim().parse().ok()).collect::<Vec<i32>>().try_into().ok()),
				status: list(f[14]),
				unbalance: list(f[15]),
				sepith: list(f[16]),
				items,
				item_range,
			})
		})
		.collect()
}

/// A fish of the Fishing Book, a row of `<game>_fish.tsv` (t_notefish).
///
/// Рыба Fishing Book: строка `<игра>_fish.tsv` (t_notefish).
pub struct Fish {
	/// number: the place of the record in the save
	///
	/// номер — место записи в сохранении
	pub id: usize,
	pub name: String,
	pub desc: String,
	/// Effect: CP+
	///
	/// Effect: CP+
	pub cp: u32,
	/// rewards by size: item and amount (9999 or 0: none)
	///
	/// награды по размеру: предмет и количество (9999 или 0 — нет)
	pub rewards: [(u16, u32); 3],
	/// Rarity (S A B C D, also SS in CS-2) and Cumulative Total Points, as on the fish page
	///
	/// Rarity (S A B C D, у CS-2 ещё SS) и Cumulative Total Points — как на странице рыбы
	pub rarity: String,
	pub points: String,
	/// length for the rewards: from-to (rege)
	///
	/// длина по наградам: от-до (rege)
	pub sizes: Vec<(f32, f32)>,
	/// where it lives: t_place places
	///
	/// где ловится — места t_place
	pub places: Vec<u32>,
}

impl Fish {
	/// Rank of a fish (size 0…2) by its length, as the game counts it: the size threshold is in t_notefish, the length is taken to tenths. The highest size mark always equals the record's rank. The "kings" have all the sizes equal, the last mark is used; Arch Tyrant (CS-2) has no third size, the first one is used.
	///
	/// Ранг рыбы (размер 0…2) по длине, как считает игра: порог размера — t_notefish, длина — до десятых. Старшая отметка размера всегда равна рангу рекорда. У «королей» все размеры равны — отметка последняя; у Arch Tyrant (CS-2) третьего размера нет — первая.
	pub fn tier(&self, v: f32) -> usize {
		if self.sizes.len() == 3 && self.sizes[2].0 <= 0.0 {
			return 0;
		}
		let v = (v as f64 * 10.0 + 0.001).floor() / 10.0;
		self.sizes.iter().rposition(|s| v >= tenth(s.0)).unwrap_or(0)
	}
	/// The largest size: (length, its number); the tick sets it.
	///
	/// Самый крупный размер: (длина, его номер) — галка ставит его.
	pub fn top(&self) -> (f32, usize) {
		let top = self.sizes.iter().map(|s| s.0).fold(0.0, f32::max);
		(top, self.tier(top))
	}
}

/// An f32 with one digit after the point to f64 without a tail (12.3 -> 12.3, not 12.300000190734863).
///
/// f32 с одной цифрой после точки — в f64 без хвоста (12.3 → 12.3, а не 12.300000190734863).
fn tenth(v: f32) -> f64 {
	(v as f64 * 10.0).round() / 10.0
}

/// A DLC set, a gift box of the DLC tab of the game's Item menu (`<game>_dlc.tsv`): contents (item, amount), sepith are the items 241–247 (Earth … Mirage); empty contents: not found in the game's data (five sets in CS-1), such a set is not given.
///
/// Набор DLC — подарочная коробка вкладки DLC меню Item игры (`<игра>_dlc.tsv`): состав (предмет, число), сепит — предметы
/// 241–247 (Earth … Mirage); пустой состав — в данных игры не найден (у CS-1 пять наборов), такой набор не выдаётся.
pub struct Dlc {
	pub id: u16,
	pub name: String,
	pub desc: String,
	pub items: Vec<(u16, u32)>,
}

/// Parse `<game>_dlc.tsv` (number, name, description, contents "item×amount,…").
///
/// Разобрать `<игра>_dlc.tsv` (номер, название, описание, состав «предмет×число,…»).
pub fn parse_dlc(tsv: &str) -> Vec<Dlc> {
	tsv.lines()
		.filter(|l| !l.starts_with('#') && !l.trim().is_empty())
		.filter_map(|l| {
			let f: Vec<&str> = l.split('\t').collect();
			let items = f.get(3).unwrap_or(&"").split(',').filter_map(|x| x.split_once('×')).filter_map(|(i, n)| Some((i.trim().parse().ok()?, n.trim().parse().ok()?))).collect();
			Some(Dlc { id: f.first()?.parse().ok()?, name: f.get(1).unwrap_or(&"").to_string(), desc: f.get(2).unwrap_or(&"").to_string(), items })
		})
		.collect()
}

pub fn parse_fish(tsv: &str) -> Vec<Fish> {
	tsv.lines()
		.filter(|l| !l.starts_with('#') && !l.trim().is_empty())
		.filter_map(|l| {
			let f: Vec<&str> = l.split('\t').collect();
			let mut rewards = [(0u16, 0u32); 3];
			for (k, it) in f.get(4)?.split(',').take(3).enumerate() {
				if let Some((a, b)) = it.split_once(':') {
					rewards[k] = (a.parse().unwrap_or(0), b.parse().unwrap_or(0));
				}
			}
			let col = |k: usize| f.get(k).copied().unwrap_or("");
			let sizes = col(7).split(',').filter_map(|x| x.split_once('-').and_then(|(a, b)| Some((a.parse().ok()?, b.parse().ok()?)))).collect();
			let places = col(8).split(',').filter_map(|x| x.parse().ok()).collect();
			Some(Fish { id: f[0].parse().ok()?, name: f[1].to_string(), desc: f[2].replace("\\n", "\n"), cp: f[3].parse().unwrap_or(0), rewards, rarity: col(5).to_string(), points: col(6).to_string(), sizes, places })
		})
		.collect()
}

/// Fishing places: number (as in the save) -> title.
///
/// Места ловли: номер (как в сохранении) → название.
pub fn parse_spots(tsv: &str) -> std::collections::HashMap<u32, String> {
	tsv.lines()
		.filter(|l| !l.starts_with('#'))
		.filter_map(|l| l.split_once('\t').and_then(|(a, b)| Some((a.parse().ok()?, b.to_string()))))
		.collect()
}

/// Sections of the journal in the game's order: (title, numbers of the enemies in the list).
///
/// Разделы журнала в порядке игры: (название, номера врагов в списке).
pub fn mon_areas(mons: &[Mon]) -> Vec<(String, Vec<usize>)> {
	let mut v: Vec<(u16, String, Vec<usize>)> = Vec::new();
	for (k, m) in mons.iter().enumerate() {
		match v.iter_mut().find(|x| x.0 == m.section) {
			Some(x) => x.2.push(k),
			None => v.push((m.section, m.area.clone(), vec![k])),
		}
	}
	v.into_iter().map(|x| (x.1, x.2)).collect()
}

pub fn parse_places(tsv: &str) -> std::collections::HashMap<String, String> {
	let mut m = std::collections::HashMap::new();
	for l in tsv.lines().filter(|l| !l.starts_with('#')) {
		if let Some((k, v)) = l.split_once('\t') {
			m.entry(k.to_string()).or_insert_with(|| v.to_string());
		}
	}
	m
}

