#![cfg_attr(windows, windows_subsystem = "windows")]
//! Liberl Save Editor: save editor for the remakes Trails in the Sky 1st / 2nd Chapter (the third game when it is released). The game selection
//! screen (covers), then the save slots and the tabs: General (mira, bracer notebook and rank, sepith, battle records, play time,
//! difficulty), Party (level, EXP, HP, EP, CP by the character records), Items (counts by the tabs of the game's Item menu, with the
//! game's icons), Enemies, Fishing, Achievements. Before writing, the slot is copied to the Backups folder next to the program; the
//! checksum is recalculated. Tips, Ctrl+S, arrows for the next slot, a save file can be dropped onto the window, the slot list updates itself.
//!
//! Liberl Save Editor — редактор сохранений ремейков Trails in the Sky 1st / 2nd Chapter (третья игра — когда выйдет). Экран выбора
//! игры (обложки), затем слоты сохранений и вкладки: «Общее» (мира, книжка брейсера и ранг, сепит, боевые записи, время игры,
//! сложность), «Отряд» (уровень, опыт, HP, EP, CP по записям персонажей), «Предметы» (количество по вкладкам меню Item игры, со
//! значками игры), «Враги», «Рыбалка», «Достижения». Перед записью — копия слота в папке Backups рядом с программой; сумма
//! пересчитывается. Подсказки, Ctrl+S, стрелки — соседний слот, перетаскивание файла сохранения на окно, автообновление списка слотов.


mod cli_common;
mod save_cli;
mod gui_common;
mod extra;

use eframe::egui::{self, Align2, Color32, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2};
use gui_common::*;
use kiseki_tool::liberl::fish;
use kiseki_tool::liberl::liberl_save::{self as ls, Sky};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

const TITLE: &str = concat!("Liberl Save Editor ", env!("VER_LIBERLSAVEEDITOR"), env!("VER_SUFFIX"));

fn title() -> &'static str {
	TITLE
}

#[path = "liberl_notebook.rs"]
mod notebook;
#[path = "liberl_fish.rs"]
mod fish_tab;

/// Games on the selection screen: cover, arc, title, colour, game (None = not released yet)
///
/// Игры на экране выбора: обложка, арка, название, цвет, игра (None — ещё не вышла)
struct GameCard {
	/// cover name in data.dat (covers/<name>.png); None = the game is not released yet
	///
	/// имя обложки в data.dat (covers/<имя>.png); None — игра ещё не вышла
	cover: Option<&'static str>,
	arc: &'static str,
	title: &'static str,
	color: Color32,
	game: Option<Sky>,
	falcom: &'static str,
}

fn cards() -> [GameCard; 3] {
	[
		GameCard {
			cover: Some("sky1"),
			arc: "LIBERL ARC · I",
			title: "Trails in the Sky 1st Chapter",
			color: Color32::from_rgb(0xE5, 0xA2, 0x3A),
			game: Some(Sky::First),
			falcom: "Trails in the Sky 1st Chapter",
		},
		GameCard {
			cover: Some("sky2"),
			arc: "LIBERL ARC · II",
			title: "Trails in the Sky 2nd Chapter",
			color: Color32::from_rgb(0xD9, 0x5C, 0x8A),
			game: Some(Sky::Second),
			falcom: "Trails in the Sky 2nd Chapter",
		},
		GameCard { cover: None, arc: "LIBERL ARC · III", title: "Trails in the Sky 3rd Chapter", color: Color32::from_rgb(0x8F, 0xB0, 0xD0), game: None, falcom: "" },
	]
}

/// The game's icon atlas (image\icons.dds from pac\steam): 48-pixel cells, 21 per row.
/// The game's folder for enemy pictures ("Enemies\Sky 1st\...").
///
/// Атлас значков игры (image\icons.dds из pac\steam): ячейки 48 точек, 21 в ряду.
/// Папка игры для снимков врагов («Враги\Sky 1st\…»).
fn sky_folder(g: Sky) -> &'static str {
	match g {
		Sky::First => "Sky 1st",
		Sky::Second => "Sky 2nd",
	}
}

/// Enemies: enemy stats and difficulty multipliers.
///
/// «Враги»: характеристики врагов и множители сложности.
fn enemy_tables(g: Sky) -> (&'static str, &'static str) {
	(table(g, "enemy"), table(g, "btl"))
}

/// A game table from data.dat (sky1_<name>.tsv).
///
/// Таблица игры из data.dat (sky1_<имя>.tsv).
fn table(g: Sky, name: &str) -> &'static str {
	ls::table(&format!("{}_{name}.tsv", ls::key(g)))
}

/// A picture from data.dat.
///
/// Картинка из data.dat.
fn pack_image(name: &str) -> Option<image::RgbaImage> {
	kiseki_tool::pack::get(name).and_then(|b| image::load_from_memory(&b).ok()).map(|i| i.to_rgba8())
}

fn atlas_uv(t: &egui::TextureHandle, c: u32) -> Rect {
	let s = t.size();
	let (w, h) = (48.0 / s[0] as f32, 48.0 / s[1] as f32);
	Rect::from_min_size(Pos2::new((c % 21) as f32 * w, (c / 21) as f32 * h), Vec2::new(w, h))
}

fn atlas_cell(ui: &mut egui::Ui, atlas: &Option<egui::TextureHandle>, cell: u32, size: f32) {
	match atlas {
		Some(t) if cell != 0 => {
			ui.add(egui::Image::new(t).uv(atlas_uv(t, cell)).fit_to_exact_size(Vec2::splat(size)));
		}
		_ => {
			ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
		}
	}
}

/// as in the game's menu: 7 elements and Sepith Mass; icons are cells 112...119 of the atlas
///
/// как в меню игры: 7 стихий и Sepith Mass; значки — ячейки 112…119 атласа
const SEPITH: [&str; 8] = ["Earth", "Water", "Fire", "Wind", "Time", "Space", "Mirage", "Sepith Mass"];
const CELL_SEPITH: u32 = 112;
/// icons of the elements Earth, Water, Fire, Wind (as in the game's Weak Elements) and the colours of their bars
///
/// значки стихий Earth, Water, Fire, Wind (как в Weak Elements игры) и цвета их полос
const ELEM_CELL: u32 = 63;
/// status icons in the game's atlas (as in the Status Changes of the Enemy List)
///
/// значки статусов в атласе игры (как в Status Changes Enemy List)
const STATUS_CELL: [(&str, u32); 12] = [("Poison", 315), ("Petrify", 316), ("Burn", 317), ("Freeze", 318), ("Sleep", 319), ("Seal", 320), ("Mute", 321), ("Confuse", 322), ("Blind", 323), ("Delay", 324), ("Stat Debuff", 325), ("Deathblow", 326)];
const ELEM_COLOR: [Color32; 4] = [Color32::from_rgb(214, 150, 40), Color32::from_rgb(60, 150, 230), Color32::from_rgb(220, 60, 60), Color32::from_rgb(40, 190, 110)];
/// gift box (DLC sets)
///
/// подарочная коробка (наборы DLC)
const CELL_GIFT: u32 = 7;
/// weapons: cells 21... staff, daggers, whip, gun, rapier, greatsword, orbal cannon, knuckles
///
/// оружие: ячейки 21… — посох, кинжалы, хлыст, пистолет, рапира, двуручный меч, орбальная пушка, кастеты
const CELL_WEAPON: u32 = 21;
/// tabs of the game's Item menu (tab number in the item table -> caption)
///
/// вкладки меню Item игры (номер вкладки в таблице предметов -> подпись)
const ITEM_TABS: [(u32, &str); 8] = [(2, "Tools"), (3, "Droplets"), (4, "Weapons"), (5, "Armor"), (6, "Acces."), (7, "Quartz"), (8, "Mater."), (9, "Key")];

struct Item {
	id: usize,
	tab: u32,
	/// kind (ItemKindParam2): the section inside a tab, as in the game; for quartz, 20...26 is the element
	///
	/// вид (ItemKindParam2): раздел внутри вкладки, как в игре; у кварца 20…26 — стихия
	kind: u32,
	icon: u32,
	name: String,
	desc: String,
	/// equipment bonuses: (index in STAT_NAMES, value)
	///
	/// прибавки снаряжения: (номер в STAT_NAMES, число)
	stats: Vec<(usize, i32)>,
	/// element values of quartz (Earth ... Mirage)
	///
	/// значения стихий кварца (Earth … Mirage)
	values: [u8; 7],
}

/// Bonuses in t_item in order (like the "bonuses" column of the table); ACC ... CRT are percentages.
///
/// Прибавки в t_item по порядку (как столбец «прибавки» таблицы); ACC … CRT — проценты.
const STAT_NAMES: [&str; 14] = ["HP", "EP", "STR", "DEF", "ATS", "ADF", "", "", "ACC", "EVA", "AEV", "CRT", "SPD", "MOV"];

impl Item {
	/// An internal record of the game: ◆ in the name or description, or the description "Unavailable" (books, guest weapons that are never given).
	///
	/// Служебная запись игры: ◆ в названии или описании, описание «Unavailable» (книги, оружие гостей без выдачи).
	fn service(&self) -> bool {
		self.name.contains('◆') || self.desc.contains('◆') || self.desc.trim().trim_start_matches('◆') == "Unavailable"
	}
}

/// DLC set (t_dlc): number, name and what the game gives.
///
/// Набор DLC (t_dlc): номер, название и что игра выдаёт.
struct Dlc {
	id: u32,
	name: String,
	items: Vec<(usize, u32)>,
}

fn dlcs_of(g: Sky) -> Vec<Dlc> {
	let text = table(g, "dlc");
	text.lines()
		.filter(|l| !l.starts_with('#'))
		.filter_map(|l| {
			let c: Vec<&str> = l.split('\t').collect();
			let items = c.get(2).map_or(Vec::new(), |s| s.split(',').filter_map(|x| x.split_once(':')).filter_map(|(a, b)| Some((a.parse().ok()?, b.parse().ok()?))).collect());
			Some(Dlc { id: c.first()?.parse().ok()?, name: c.get(1)?.to_string(), items })
		})
		.collect()
}

/// Item kinds (ItemKindParam2): number and name in the game's order.
///
/// Виды предметов (ItemKindParam2): номер и название в порядке игры.
fn kinds_of(g: Sky) -> Vec<(u32, String)> {
	let text = table(g, "kinds");
	text.lines().filter(|l| !l.starts_with('#')).filter_map(|l| l.split_once('\t')).filter_map(|(k, n)| Some((k.parse().ok()?, n.trim().to_string()))).collect()
}

fn items_of(g: Sky) -> Vec<Item> {
	let text = table(g, "items");
	text.lines()
		.filter(|l| !l.starts_with('#'))
		.filter_map(|l| {
			let c: Vec<&str> = l.split('\t').collect();
			Some(Item {
				id: c.first()?.parse().ok()?,
				tab: c.get(1)?.parse().ok()?,
				kind: c.get(2)?.parse().ok()?,
				icon: c.get(3)?.parse().ok()?,
				name: c.get(4)?.to_string(),
				desc: c.get(5).map(|s| s.replace("\\n", "\n")).unwrap_or_default(),
				stats: c.get(6).map_or(Vec::new(), |s| s.split(',').filter_map(|x| x.split_once(':')).filter_map(|(a, b)| Some((a.parse().ok()?, b.parse().ok()?))).filter(|(a, _): &(usize, i32)| *a < STAT_NAMES.len()).collect()),
				values: {
					let v: Vec<u8> = c.get(7).map_or(Vec::new(), |s| s.split(',').filter_map(|x| x.parse::<u8>().ok()).collect());
					std::array::from_fn(|k| v.get(k).copied().unwrap_or(0))
				},
			})
		})
		.collect()
}

struct Slot {
	dir: PathBuf,
	/// number of the saveNNN folder; the game shows the slot 2 higher (folder save043 is "Save 45")
	///
	/// номер папки saveNNN; в игре слот показывается на 2 больше (папка save043 — «Save 45»)
	num: u32,
	title: String,
	sub: String,
	time: String,
}

#[derive(Clone)]
enum Act {
	SaveHere,
	Open(usize),
	Close,
	PickGame,
}

struct App {
	pal: Pal,
	settings: Settings,
	picked: Option<usize>,
	sel_card: usize,
	hover_card: Option<usize>,
	textures: Vec<Option<(egui::TextureHandle, egui::TextureHandle)>>,
	game: Option<Sky>,
	dir: String,
	slots: Vec<Slot>,
	cur: Option<usize>,
	loaded: Option<ls::Loaded>,
	/// the slot data as read: for "there are changes" and "Undo changes"
	///
	/// данные слота как прочитаны — «есть изменения» и «Отменить изменения»
	orig: Vec<u8>,
	tab: usize,
	item_tab: usize,
	search: String,
	owned_only: bool,
	/// show the internal items (◆, "Unavailable")
	///
	/// показывать служебные предметы (◆, «Unavailable»)
	show_service: bool,
	/// "Show hidden characters (◆)" in About: the hidden ones in "Can be added" and the IDs next to the names
	///
	/// «Показывать скрытых персонажей (◆)» в «О программе»: спрятанные в «Можно добавить» и ID у имён
	show_hidden: bool,
	collapsed: HashSet<String>,
	items: Vec<Item>,
	/// enemy journal and achievements (Enemies and Achievements tabs), search on the Enemies tab
	///
	/// журнал врагов и достижения (вкладки «Враги», «Достижения»), поиск во вкладке «Враги»
	mons: Vec<ls::Mon>,
	achs: Vec<ls::Ach>,
	/// fishing (Sky 2nd): fish, rods, the open section (0 = Fish Caught), the selected fish, pictures
	///
	/// рыбалка (Sky 2nd): рыбы, удочки, открытый раздел (0 — Fish Caught), выбранная рыба, рисунки
	fish: Vec<fish::Fish>,
	rods: Vec<fish::Rod>,
	fish_tab: usize,
	fish_sel: usize,
	/// opened folders Small / Medium / Large
	///
	/// раскрытые папки Small / Medium / Large
	fish_open: [bool; 3],
	fish_art: Option<fish_tab::FishArt>,
	/// Enemies: the chosen region and enemy; Achievements: the tab (in progress / completed / claimed) and the chosen one; opened area folders in the enemy list
	///
	/// «Враги»: выбранный регион и враг; «Достижения»: вкладка (в процессе / выполнено / забрано) и выбранное
	/// раскрытые папки мест в списке врагов
	mon_open: std::collections::HashSet<u32>,
	mon_sel: usize,
	ach_tab: usize,
	/// Enemies: New Game+ (level +50) set by hand for the slot; None = from the slot's journal
	///
	/// «Враги»: новая игра+ (уровень +50), заданная вручную для слота; None — по журналу слота
	mon_ng: Option<(usize, bool)>,
	/// Enemies: the difficulty on the card (slot, number); None or another slot = from the save
	///
	/// «Враги»: сложность на карточке (слот, номер); None или другой слот — из сохранения
	mon_diff: Option<(Option<usize>, u32)>,
	/// stats of the journal's enemies, difficulty multipliers and the list's icon atlases (128x64, 16 per row)
	///
	/// характеристики врагов журнала, множители сложности и атласы значков списка (128×64, 16 в ряд)
	enemies: HashMap<usize, ls::Enemy>,
	battle: ls::Battle,
	enemy_atlas: [Option<egui::TextureHandle>; 2],
	/// pictures of the enemy models (game folder, journal number)
	/// enemy and fish pictures, one at a time (enemy.dat, fish.dat)
	///
	/// снимки моделей врагов (папка игры, номер журнала)
	/// картинки врагов и рыб — по одной (enemy.dat, fish.dat)
	pics: Pics,
	/// the game's item kinds (sections of the tabs) in its order
	///
	/// виды предметов игры (разделы вкладок) в её порядке
	kinds: Vec<(u32, String)>,
	/// DLC sets (DLC tab)
	///
	/// наборы DLC (вкладка «DLC»)
	dlcs: Vec<Dlc>,
	/// item number -> place in items
	///
	/// номер предмета -> место в items
	item_of: HashMap<usize, usize>,
	/// Party: the selected card (for swapping), where one is dragged from, portraits
	///
	/// «Отряд»: выбранная карточка (для обмена), откуда тащат, портреты
	lsel: Option<LPos>,
	drag_src: Option<LPos>,
	faces: HashMap<u32, Option<egui::TextureHandle>>,
	atlas: [Option<egui::TextureHandle>; 2],
	status: (String, bool),
	/// how to build the status line again after a language change (relive)
	///
	/// как собрать строку состояния заново после смены языка (relive)
	status_live: Option<(String, LangText)>,
	dialog: Dialog<Act>,
	/// the "Save to slot" window
	///
	/// окно «Записать в слот»
	slot_pick: Option<SlotPick>,
	about: bool,
	tips: bool,
	zoom: f32,
	scan_at: f64,
	scan_sig: u64,
	scan_dir: String,
	scroll_sel: bool,
	/// slot search by number (digits only; not kept between runs)
	///
	/// поиск слота по номеру (только цифры; между запусками не хранится)
	slot_q: String,
	allow_close: bool,
	shown_title: String,
}

fn default_dir(card: &GameCard) -> String {
	let home = std::env::var("USERPROFILE").unwrap_or_default();
	format!("{home}\\Saved Games\\Falcom\\{}\\savedata", card.falcom)
}

/// A signature of "whether anything changed in the folder": names and modification times of the save files.
///
/// Подпись «изменилось ли что-то в папке»: имена и время изменения файлов сохранений.
fn dir_signature(g: Sky, root: &Path) -> u64 {
	let mut h: u64 = 0xcbf2_9ce4_8422_2325;
	let Ok(rd) = std::fs::read_dir(root) else { return 1 };
	let mut v: Vec<(String, u128)> = rd
		.flatten()
		.filter_map(|e| {
			let f = ls::save_file(g, &e.path());
			let t = std::fs::metadata(&f).ok()?.modified().ok()?.duration_since(std::time::UNIX_EPOCH).ok()?.as_nanos();
			Some((e.file_name().to_string_lossy().to_string(), t))
		})
		.collect();
	v.sort();
	for (n, t) in v {
		for b in n.bytes().chain(t.to_le_bytes()) {
			h = (h ^ b as u64).wrapping_mul(0x100_0000_01b3);
		}
	}
	h | 2
}

/// A small "?" in a circle: on hover it shows the tip next to it at once.
///
/// Маленький «?» в кружке: при наведении сразу показывает подсказку рядом.
fn help_icon(ui: &mut egui::Ui, p: &Pal, tip: impl FnOnce(&mut egui::Ui)) {
	let (r, resp) = ui.allocate_exact_size(Vec2::splat(18.0), Sense::hover());
	let col = if resp.hovered() { p.accent } else { p.muted };
	ui.painter().circle_stroke(r.center(), 7.5, Stroke::new(1.2_f32, col));
	ui.painter().text(r.center() + Vec2::new(0.0, 0.5), Align2::CENTER_CENTER, "?", f_semi(11.5), col);
	if resp.hovered() {
		egui::Area::new(resp.id.with("help"))
			.order(egui::Order::Tooltip)
			.fixed_pos(r.right_top() + Vec2::new(8.0, 0.0))
			.constrain(true)
			.interactable(false)
			.show(ui.ctx(), |ui| egui::Frame::popup(ui.style()).show(ui, tip));
	}
}

/// Item tooltip: name, the game's description, bonuses and quartz element values (as sepith icons).
///
/// Подсказка предмета: название, описание игры, прибавки и значения стихий кварца (значками сепита).
fn item_tip(ui: &mut egui::Ui, p: &Pal, it: &Item, atlas: &Option<egui::TextureHandle>) {
	ui.set_max_width(380.0);
	ui.label(egui::RichText::new(&it.name).font(f_semi(13.5)).color(p.text));
	if !it.desc.trim().is_empty() {
		ui.label(egui::RichText::new(it.desc.trim()).font(f_body(12.5)).color(p.text));
	}
	if !it.stats.is_empty() {
		let pct = |i: usize| (8..=11).contains(&i);
		let line = it.stats.iter().map(|&(i, v)| format!("{} {}{}{}", STAT_NAMES[i], if v < 0 { "−" } else { "+" }, v.abs(), if pct(i) { "%" } else { "" })).collect::<Vec<_>>().join(", ");
		ui.label(egui::RichText::new(line).font(f_semi(12.5)).color(p.text));
	}
	if it.values.iter().any(|&v| v > 0) {
		ui.horizontal(|ui| {
			ui.label(egui::RichText::new("Element Value").font(f_body(12.5)).color(p.muted));
			for (k, &v) in it.values.iter().enumerate().filter(|(_, v)| **v > 0) {
				ui.add_space(4.0);
				atlas_cell(ui, atlas, CELL_SEPITH + k as u32, 16.0);
				ui.label(egui::RichText::new(format!("×{v}")).font(f_semi(12.5)).color(p.text));
			}
		});
	}
}

/// Place of a card on the Party tab: in the party (index) or among those who can be added.
///
/// Место карточки в «Отряде»: в отряде (номер) или среди тех, кого можно добавить.
#[derive(Clone, Copy, PartialEq, Debug)]
enum LPos {
	Line(usize),
	Avail(usize),
}

/// Swap two cards (inside the party: reorder; with "Can be added": replace).
///
/// Поменять местами две карточки (в отряде — переставить; с «Можно добавить» — заменить).
fn lineup_swap(list: &mut [u32], have: &[u32], a: LPos, b: LPos) {
	match (a, b) {
		(LPos::Line(i), LPos::Line(j)) => list.swap(i, j),
		(LPos::Line(i), LPos::Avail(j)) | (LPos::Avail(j), LPos::Line(i)) => list[i] = have[j],
		(LPos::Avail(_), LPos::Avail(_)) => {}
	}
}

/// Move a card to a free place of a zone: 0 = battle, 1 = reserve, 2 = remove from the party.
///
/// Перенести карточку на свободное место зоны: 0 — в бой, 1 — в запас, 2 — убрать из отряда.
fn lineup_move(list: &mut Vec<u32>, have: &[u32], a: LPos, zone: u8) {
	match (a, zone) {
		(LPos::Line(i), 2) if list.len() > 1 => {
			list.remove(i);
		}
		(LPos::Line(i), 1) => {
			let c = list.remove(i);
			list.push(c);
		}
		(LPos::Avail(_), 0) if list.len() >= ls::LINEUP_ACTIVE => {}
		(LPos::Avail(j), 0 | 1) if list.len() < ls::LINEUP_MAX => list.push(have[j]),
		_ => {}
	}
}

fn who_name(g: &ls::Profile, tid: u32) -> String {
	match ls::who_in(g, tid) {
		"" => format!("#{tid}"),
		n => n.to_string(),
	}
}

/// The editor's portrait atlas (avfc busts): portraits_skyN.png, 128x128 cells, 16 per row,
/// .tsv: t_name number, cell, file.
///
/// Атлас портретов редактора (avfc по грудь): portraits_skyN.png — клетки 128×128 по 16 в ряд,
/// .tsv — номер t_name, клетка, файл.
fn portrait_atlas(g: Sky) -> Option<&'static image::RgbaImage> {
	static A: [std::sync::OnceLock<Option<image::RgbaImage>>; 2] = [const { std::sync::OnceLock::new() }; 2];
	A[usize::from(g == Sky::Second)].get_or_init(|| pack_image(&format!("{}/portraits.png", sky_folder(g)))).as_ref()
}

/// Portrait by t_name number: a cell of the editor's atlas.
///
/// Портрет по номеру t_name — клетка атласа редактора.
fn face_image(g: Sky, tid: u32) -> Option<image::RgbaImage> {
	const CELL: u32 = 128;
	let cell = kiseki_tool::pack::text(&format!("{}/portraits.tsv", sky_folder(g)))?.lines().find_map(|l| {
		let mut c = l.split('\t').map(|x| x.trim().parse::<u32>().ok());
		(c.next()?? == tid).then_some(())?;
		c.next()?
	})?;
	let a = portrait_atlas(g)?;
	let (x, y) = ((cell % 16) * CELL, (cell / 16) * CELL);
	(x + CELL <= a.width() && y + CELL <= a.height()).then(|| image::imageops::crop_imm(a, x, y, CELL, CELL).to_image())
}

impl App {
	fn new(cc: &eframe::CreationContext) -> App {
		setup_fonts(&cc.egui_ctx);
		editor_look();
		set_dialog_owner(cc);
		egui_extras::install_image_loaders(&cc.egui_ctx);
		let st = Settings::load("LiberlSaveEditor.ini", "LiberlSaveEditor");
		zones_load(st.get("zones"));
		let pal = Pal::get(st.get("dark") != Some("0"));
		apply_visuals(&cc.egui_ctx, &pal);
		let zoom = st.get("zoom").and_then(|v| v.parse().ok()).unwrap_or(1.0f32).clamp(0.7, 1.6);
		cc.egui_ctx.set_zoom_factor(zoom);
		let sel_card = st.get("game").and_then(|v| v.parse().ok()).filter(|&v: &usize| v < 2).unwrap_or(0);
		let tips = st.get("tips_seen") != Some("1");
		let textures = cards()
			.iter()
			.enumerate()
			.map(|(i, c)| {
				let png = kiseki_tool::pack::get(&format!("covers/{}.png", c.cover?))?;
				let img = image::load_from_memory(&png).ok()?.to_rgba8();
				let t = cc.egui_ctx.load_texture(format!("cover{i}"), egui::ColorImage::from_rgba_unmultiplied([img.width() as usize, img.height() as usize], img.as_raw()), egui::TextureOptions::LINEAR);
				let b = blurred_texture(&cc.egui_ctx, &format!("blur{i}"), &png)?;
				Some((t, b))
			})
			.collect();
		let show_service = st.get("show_service") == Some("1");
		let show_hidden = st.get("show_hidden") == Some("1");
		let collapsed = st.get("ach_folded").unwrap_or("").split(',').filter(|k| !k.is_empty()).map(str::to_string).collect();
		App {
			pal,
			settings: st,
			picked: None,
			sel_card,
			hover_card: None,
			textures,
			game: None,
			dir: String::new(),
			slots: Vec::new(),
			cur: None,
			loaded: None,
			orig: Vec::new(),
			tab: 0,
			item_tab: 0,
			search: String::new(),
			owned_only: true,
			show_service,
			show_hidden,
			collapsed,
			items: Vec::new(),
			mons: Vec::new(),
			achs: Vec::new(),
			fish: Vec::new(),
			rods: Vec::new(),
			fish_tab: 0,
			fish_sel: 0,
			fish_open: [false; 3],
			fish_art: None,
			mon_open: Default::default(),
			mon_sel: 0,
			ach_tab: 0,
			mon_ng: None,
			mon_diff: None,
			enemies: HashMap::new(),
			battle: ls::Battle::default(),
			enemy_atlas: [None, None],
			pics: Pics::default(),
			kinds: Vec::new(),
			dlcs: Vec::new(),
			item_of: HashMap::new(),
			lsel: None,
			drag_src: None,
			faces: HashMap::new(),
			atlas: [None, None],
			status: (String::new(), false),
			status_live: None,
			dialog: Dialog::None,
			slot_pick: None,
			about: false,
			tips,
			zoom,
			scan_at: 0.0,
			scan_sig: 0,
			scan_dir: String::new(),
			scroll_sel: false,
			slot_q: String::new(),
			allow_close: false,
			shown_title: String::new(),
		}
	}

	fn profile(&self) -> &'static ls::Profile {
		ls::profile(self.game.unwrap_or(Sky::First))
	}

	fn enemy_atlas(&mut self, ctx: &egui::Context) -> Option<egui::TextureHandle> {
		let g = self.game?;
		let k = if g == Sky::First { 0 } else { 1 };
		if self.enemy_atlas[k].is_none() {
			let img = pack_image(&format!("{}/icons.png", sky_folder(g)))?;
			self.enemy_atlas[k] = Some(ctx.load_texture(format!("enemies{k}"), egui::ColorImage::from_rgba_unmultiplied([img.width() as usize, img.height() as usize], img.as_raw()), FACE_TEX));
		}
		self.enemy_atlas[k].clone()
	}

	/// Sheet under the enemy card: the right page of the game's own General notebook, `<game>/general/pages-light|graphite.png`; without the picture, the sheet's colour.
	///
	/// Лист под карточкой врага — правая страница книжки «Общего» своей игры, `<игра>/general/pages-light|graphite.png`; без картинки — цвет листа.
	fn enemy_sheet(&self, ui: &egui::Ui, pt: &egui::Painter, rect: Rect) {
		let p = self.pal;
		pt.rect_filled(rect, 5, if p.dark { Color32::from_rgb(48, 50, 54) } else { Color32::from_rgb(246, 247, 248) });
		if let Some(g) = self.game {
			let name = format!("{}/general/pages-{}.png", sky_folder(g), if p.dark { "graphite" } else { "light" });
			if let Some(t) = self.pics.get(ui.ctx(), &name, egui::TextureOptions::LINEAR, plain, || kiseki_tool::pack::get(&name)) {
				egui::Image::new(&t).uv(Rect::from_min_max(Pos2::new(0.5, 0.0), Pos2::new(1.0, 1.0))).corner_radius(5).paint_at(ui, rect);
			}
		}
		pt.rect_stroke(rect, 5, Stroke::new(2.0_f32, if p.dark { p.div } else { Color32::from_rgb(164, 166, 173) }), StrokeKind::Inside);
	}

	/// Paper under an enemy picture (light theme): the common background of the game's Enemies screen, cut out of the enemy pictures.
	///
	/// Бумага под картинкой врага (светлая тема): общий фон снимков экрана Enemies, вырезан из картинок врагов.
	fn model_bg(&self, ctx: &egui::Context) -> Option<egui::TextureHandle> {
		let name = format!("{}/enemies/model-bg.webp", sky_folder(self.game?));
		self.pics.get(ctx, &name, egui::TextureOptions::LINEAR, plain, || kiseki_tool::pack::get(&name))
	}

	/// Enemy picture (journal number): your own `<number>.png` in the enemy folder next to the program, otherwise from data.dat; None if there is none. The background of the data.dat pictures is cut out (transparency as in the game, `premultiplied`).
	///
	/// Картинка врага (номер журнала): своя `<номер>.png` в папке врагов рядом с программой, иначе из data.dat; нет — None. Фон у картинок data.dat вырезан (прозрачность — как в игре, `premultiplied`).
	fn mon_model(&self, ctx: &egui::Context, id: usize) -> Option<egui::TextureHandle> {
		let name = format!("{}/{id}.webp", sky_folder(self.game?));
		self.pics.get(ctx, &name, egui::TextureOptions::LINEAR, premultiplied, || {
			let own = std::env::current_exe().ok()?.parent()?.join("Enemies").join(name.replace(".webp", ".png"));
			std::fs::read(own).ok().or_else(|| kiseki_tool::pack::get(&name))
		})
	}

	/// Back to the game selection screen (changes are not written).
	///
	/// Назад к экрану выбора игры (изменения не записываются).
	fn back_to_game_pick(&mut self) {
		self.save_settings();
		self.game = None;
		self.picked = None;
		self.loaded = None;
		self.shown_title.clear();
	}

	fn changed(&self) -> bool {
		self.loaded.as_ref().is_some_and(|l| l.data != self.orig)
	}

	fn atlas(&mut self, ctx: &egui::Context) -> Option<egui::TextureHandle> {
		let g = self.game?;
		let k = if g == Sky::First { 0 } else { 1 };
		if self.atlas[k].is_none() {
			let img = pack_image(&format!("{}/items.png", sky_folder(g)))?;
			let opt = egui::TextureOptions::LINEAR.with_mipmap_mode(Some(egui::TextureFilter::Linear));
			self.atlas[k] = Some(ctx.load_texture(format!("icons{k}"), premultiplied(&img), opt));
		}
		self.atlas[k].clone()
	}

	fn save_settings(&mut self) {
		self.settings.set("dark", if self.pal.dark { "1" } else { "0" });
		self.settings.set("game", &self.sel_card.to_string());
		self.settings.set("zones", &zones_text());
		self.settings.set("zoom", &format!("{:.2}", self.zoom));
		if let Some(g) = self.game {
			self.settings.set(&format!("dir_{}", if g == Sky::First { 1 } else { 2 }), &self.dir);
		}
		self.settings.save();
	}

	fn open_game(&mut self, card: usize) {
		let cs = cards();
		let Some(g) = cs[card].game else { return };
		self.game = Some(g);
		self.picked = Some(card);
		self.sel_card = card;
		self.dir = self.settings.get(&format!("dir_{}", card + 1)).map(str::to_string).unwrap_or_else(|| default_dir(&cs[card]));
		self.items = items_of(g);
		self.mons = ls::mons(table(g, "mons"));
		let (en, bt) = enemy_tables(g);
		self.enemies = ls::enemies(en);
		self.battle = ls::battle(bt);
		self.achs = ls::achs(table(g, "ach"));
		self.load_fish();
		self.kinds = kinds_of(g);
		self.dlcs = dlcs_of(g);
		self.item_of = self.items.iter().enumerate().map(|(k, it)| (it.id, k)).collect();
		self.lsel = None;
		self.drag_src = None;
		self.tab = 0;
		self.item_tab = 0;
		self.scan();
		self.save_settings();
		self.shown_title.clear();
	}

	fn scan(&mut self) {
		let keep = self.cur.and_then(|i| self.slots.get(i)).map(|s| s.dir.clone());
		self.slots.clear();
		self.cur = None;
		let Some(g) = self.game else { return };
		let Ok(rd) = std::fs::read_dir(self.dir.trim()) else {
			self.status = (format!("Folder not found: {}", self.dir.trim()), true);
			return;
		};
		for e in rd.flatten() {
			let name = e.file_name().to_string_lossy().to_string();
			let Some(num) = name.strip_prefix("save").and_then(|n| n.parse::<u32>().ok()) else { continue };
			if !ls::save_file(g, &e.path()).is_file() {
				continue;
			}
			let (title, sub, time) = ls::slot_info(g, &e.path()).unwrap_or_default();
			self.slots.push(Slot { dir: e.path(), num, title, sub, time });
		}
		self.slots.sort_by_key(|s| s.num);
		self.cur = keep.and_then(|k| self.slots.iter().position(|s| s.dir == k));
		if self.cur.is_none() && self.loaded.is_some() && !self.changed() {
			self.loaded = None;
		}
		self.status = (format!("Slots: {}", self.slots.len()), false);
	}

	fn ask_open(&mut self, i: usize) {
		if self.cur == Some(i) && self.loaded.is_some() {
			return;
		}
		if self.changed() {
			self.dialog = Dialog::Ask("There are unsaved changes. Open another slot without saving?".into(), Act::Open(i));
		} else {
			self.open_slot(i);
		}
	}

	fn open_slot(&mut self, i: usize) {
		let g = self.profile();
		match ls::read(g, &self.slots[i].dir) {
			Ok(l) => {
				self.orig = l.data.clone();
				self.loaded = Some(l);
				self.cur = Some(i);
				self.scroll_sel = true;
				let (game, num, t) = (self.game, self.slots[i].num, self.slots[i].title.clone());
				let f = lang_text(move || format!("Opened: {} — {}", slot_label(game, num), t));
				self.status = (f(), false);
				self.status_live = Some((self.status.0.clone(), f));
			}
			Err(e) => self.status = (format!("✖ {e}"), true),
		}
	}

	/// A save file from any folder ("Browse..." or drag and drop): user.dat is 1st, savedata is 2nd.
	///
	/// Файл сохранения из любой папки («Обзор…» или перетаскивание): user.dat — 1st, savedata — 2nd.
	fn open_file(&mut self, file: &Path) {
		let name = file.file_name().map(|n| n.to_string_lossy().to_lowercase()).unwrap_or_default();
		let g = match name.as_str() {
			"user.dat" => Sky::First,
			"savedata" => Sky::Second,
			_ => {
				self.dialog = Dialog::Info(format!("{} is not a Trails in the Sky save (expected saveNNN\\user.dat for 1st or saveNNN\\savedata for 2nd).", file.display()));
				return;
			}
		};
		let (Some(slot), Some(root)) = (file.parent(), file.parent().and_then(|p| p.parent())) else { return };
		let card = if g == Sky::First { 0 } else { 1 };
		if self.game != Some(g) {
			self.open_game(card);
		}
		self.dir = root.display().to_string();
		self.loaded = None;
		self.scan();
		self.save_settings();
		match self.slots.iter().position(|s| s.dir == slot) {
			Some(i) => self.open_slot(i),
			None => self.status = (format!("✖ {} — the slot folder must be named saveNNN", slot.display()), true),
		}
	}

	/// Copy of a slot before writing: Backups\<game>\saveNNN_<date>_<time> next to the program (as in the other editors)
	///
	/// Копия слота перед записью: Backups\<игра>\saveNNN_<дата>_<время> рядом с программой (как у остальных редакторов)
	fn backup(game: Option<Sky>, dir: &Path) -> Result<PathBuf, String> {
		let name = dir.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
		let dst = kiseki_tool::backup::path(&exe_dir().join("Backups"), game_title(game), &name, "");
		std::fs::create_dir_all(&dst).map_err(|e| format!("{}: {e}", dst.display()))?;
		for e in std::fs::read_dir(dir).map_err(|e| e.to_string())?.flatten() {
			if e.path().is_file() {
				std::fs::copy(e.path(), dst.join(e.file_name())).map_err(|x| format!("{}: {x}", e.path().display()))?;
			}
		}
		Ok(dst)
	}

	/// The "Save to slot" window (numbers as in the game: folder number + 2).
	///
	/// Окно «Записать в слот» (номера — как в игре: номер папки + 2).
	fn ask_slot(&mut self) {
		let mut used = std::collections::BTreeMap::new();
		for e in std::fs::read_dir(self.dir.trim()).into_iter().flatten().flatten() {
			let name = e.file_name().to_string_lossy().to_string();
			let Some(n) = name.strip_prefix("save").filter(|n| n.len() == 3).and_then(|n| n.parse::<u32>().ok()) else { continue };
			let s = self.slots.iter().find(|s| s.num == n);
			used.insert(n + 2, UsedSlot { title: s.map(|s| s.title.clone()).unwrap_or_default(), when: s.map(|s| s.time.clone()).unwrap_or_default(), locked: s.is_none() });
		}
		self.slot_pick = Some(SlotPick::new((2, last_slot(self.game)), used));
	}

	/// Write: None = to the open slot, Some(n) = to the folder saveNNN with number n. A taken slot is copied first.
	///
	/// Записать: None — в открытый слот, Some(n) — в папку saveNNN с номером n. Занятый слот сначала копируется.
	fn do_save(&mut self, to: Option<u32>) {
		let (Some(i), Some(g)) = (self.cur, self.game) else { return };
		let p = ls::profile(g);
		let src = self.slots[i].dir.clone();
		let target = match to {
			Some(n) => src.parent().unwrap_or(&src).join(format!("save{n:03}")),
			None => src.clone(),
		};
		if target.exists() {
			if let Err(e) = Self::backup(self.game, &target) {
				self.status = (format!("✖ Slot backup failed — nothing written: {e}"), true);
				return;
			}
		} else if let Err(e) = std::fs::create_dir_all(&target) {
			self.status = (format!("✖ {e}"), true);
			return;
		}
		let Some(l) = self.loaded.as_mut() else { return };
		match ls::write(p, &target, l) {
			Ok(()) => {
				let mut lost: Vec<String> = Vec::new();
				if target != src {
					let main = ls::save_file(g, &target);
					match std::fs::read_dir(&src) {
						Ok(rd) => {
							for e in rd {
								let Ok(e) = e else {
									lost.push(src.display().to_string());
									continue;
								};
								let dst = target.join(e.file_name());
								if e.path().is_file() && dst != main && std::fs::copy(e.path(), &dst).is_err() {
									lost.push(e.file_name().to_string_lossy().to_string());
								}
							}
						}
						Err(_) => lost.push(src.display().to_string()),
					}
				}
				let name = target.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
				let num = name.trim_start_matches("save").parse::<u32>().unwrap_or(0);
				self.orig = l.data.clone();
				self.scan();
				if let Some(k) = self.slots.iter().position(|s| s.dir == target) {
					self.open_slot(k);
				}
				self.status = if lost.is_empty() {
					(format!("Saved: {} ({name}). The previous version is in «Backups».", slot_label(self.game, num)), false)
				} else {
					(format!("⚠ Saved: {} ({name}), but the slot picture/description were not copied: {}. The previous version is in «Backups».", slot_label(self.game, num), lost.join(", ")), true)
				};
				self.scan_sig = 0;
			}
			Err(e) => {
				let _ = std::fs::remove_dir(&target);
				self.status = (format!("✖ Could not write: {e}"), true);
			}
		}
	}

	fn top_buttons(&mut self, r: &mut egui::Ui, ctx: &egui::Context, h: f32) {
		let p = self.pal;
		if theme_button(r, &p, h).clicked() {
			self.pal = Pal::get(!self.pal.dark);
			apply_visuals(ctx, &self.pal);
			self.save_settings();
		}
		if small_button(r, &p, "About", Some("info"), h, true, p.text).clicked() {
			self.about = true;
		}
	}

	fn picker(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
		let p = self.pal;
		let full = ui.max_rect();
		let cs = cards();
		let blurs: Vec<Option<egui::TextureHandle>> = self.textures.iter().map(|t| t.as_ref().map(|t| t.1.clone())).collect();
		let (head, foot) = picker_bg(ui, &p, full, &blurs, self.hover_card.or(Some(self.sel_card)));
		ui.painter().text(Pos2::new(head.min.x + 24.0, head.center().y), Align2::LEFT_CENTER, title(), f_semi(15.0), p.text);
		{
			let mut r = ui.new_child(egui::UiBuilder::new().max_rect(head.shrink2(Vec2::new(24.0, 14.0))).layout(egui::Layout::right_to_left(egui::Align::Center)));
			r.spacing_mut().item_spacing.x = 8.0;
			self.top_buttons(&mut r, ctx, 28.0);
		}
		let n = 3.0;
		let gap = 24.0;
		let cw = ((full.width() - 68.0 - gap * (n - 1.0)) / n).min(460.0);
		let ch = cw * 215.0 / 460.0 + 116.0;
		let total = cw * n + gap * (n - 1.0);
		let x0 = full.center().x - total / 2.0;
		let y0 = head.max.y + ((foot.min.y - head.max.y - ch - 84.0) / 2.0).max(20.0) + 84.0;
		plate_text(ui, &p, Pos2::new(x0, y0 - 84.0), "Select a game", f_semi(26.0), p.text);
		plate_text(ui, &p, Pos2::new(x0, y0 - 44.0), "Then pick a save slot. The editor backs up the slot before writing.", f_body(14.0), p.muted);
		let mut hovered = None;
		let mut open = None;
		for (i, c) in cs.iter().enumerate() {
			let r = Rect::from_min_size(Pos2::new(x0 + i as f32 * (cw + gap), y0), Vec2::new(cw, ch));
			let on = c.game.is_some();
			let resp = ui.interact(r, ui.id().with(("card", i)), if on { Sense::click() } else { Sense::hover() });
			if resp.hovered() && on {
				hovered = Some(i);
			}
			let sel = self.sel_card == i;
			let resp = if on { resp.on_hover_cursor(egui::CursorIcon::PointingHand) } else { resp };
			let go = picker_card(ui, &p, r, cw * 215.0 / 460.0, &PickCard { cover: self.textures[i].as_ref().map(|t| &t.0), arc: c.arc, title: c.title, color: c.color, selected: sel, ready: on }, resp.hovered());
			if let Some(go) = go
				&& ui.interact(go, ui.id().with(("go", i)), Sense::click()).clicked()
			{
				open = Some(i);
			} else if resp.clicked() {
				self.sel_card = i;
				self.save_settings();
			}
			if resp.double_clicked() {
				open = Some(i);
			}
		}
		if hovered != self.hover_card {
			self.hover_card = hovered;
			ui.ctx().request_repaint();
		}
		ui.painter().text(Pos2::new(x0, foot.center().y), Align2::LEFT_CENTER, "Back up your save files before editing. This is an unofficial fan tool.", f_body(13.0), p.muted);
		if let Some(i) = open {
			self.open_game(i);
		}
	}

	/// The About and Tips windows.
	///
	/// Окна «О программе» и «Подсказки».
	fn windows(&mut self, ctx: &egui::Context) {
		let p = self.pal;
		if self.about {
			let backups = Some(exe_dir().join("Backups"));
			let mut open = true;
			egui::Window::new("About").open(&mut open).collapsible(false).resizable(false).anchor(Align2::CENTER_CENTER, Vec2::ZERO).show(ctx, |ui| {
				ui.label(egui::RichText::new(title()).font(f_semi(16.0)).color(p.text));
				ui.label(egui::RichText::new("Save editor for Trails in the Sky 1st Chapter and 2nd Chapter (remakes, PC).").font(f_body(13.0)).color(p.muted));
				ui.label(egui::RichText::new("Edits: mira and medals, difficulty, rank, party, items and DLC, enemy log, achievements.").font(f_body(13.0)).color(p.muted));
				ui.add_space(8.0);
				if let Some(b) = &backups {
					ui.label(egui::RichText::new("Slot backups:").font(f_body(12.5)).color(p.muted));
					ui.label(egui::RichText::new(b.display().to_string()).font(f_mono(12.0)).color(p.text));
					ui.add_space(8.0);
				}
				ui.horizontal(|ui| {
					if let Some(b) = &backups
						&& small_button(ui, &p, "Open backups folder", Some("folder-open"), 28.0, true, p.text).clicked()
					{
						let _ = std::fs::create_dir_all(b);
						open_folder(&b.display().to_string());
					}
					if small_button(ui, &p, "Program folder", Some("folder-open"), 28.0, true, p.text).clicked() {
						open_folder(&exe_dir().display().to_string());
					}
				});
				ui.add_space(10.0);
				let mut svc = self.show_service;
				if checkbox(ui, &p, &mut svc, "Show internal items (◆)", 16.0, f_body(13.0))
					.on_hover_text("Game entries marked with ◆ or «Unavailable»: books and guest weapons the game never gives. Hidden by default.")
					.changed()
				{
					self.show_service = svc;
					self.settings.set("show_service", if svc { "1" } else { "0" });
				}
				ui.add_space(4.0);
				if hidden_check(ui, &p, &mut self.show_hidden) {
					self.settings.set("show_hidden", if self.show_hidden { "1" } else { "0" });
				}
				ui.add_space(6.0);
				ui.label(egui::RichText::new("Unofficial fan tool. Keep backups of your saves.").font(f_body(12.0)).color(p.muted));
			});
			self.about = open;
		}
		if self.tips && self.game.is_some() {
			if self.settings.get("tips_seen") != Some("1") {
				self.settings.set("tips_seen", "1");
				self.settings.save();
			}
			let mut close = false;
			egui::Window::new("Tips").collapsible(false).resizable(false).anchor(Align2::CENTER_CENTER, Vec2::ZERO).show(ctx, |ui| {
				ui.set_max_width(560.0);
				for t in [
					"Save slots are on the left (numbered as in the game): search by number, Up / Down arrows — next slot. «Browse…» — the save folder or a file; you can also drop a user.dat (1st) or savedata (2nd) file onto the window.",
					"«General» — the bracer notebook: branch and rank, requests, battles, Total BP, save details (mira, medals in 2nd, difficulty, time), sepith; on the right, 1st shows the bracer history up to the slot's chapter, 2nd — the guild protocol.",
					"«Party» — drag a card onto another one, or click two cards, to swap them; click a card and then an empty «+» slot to move it. Into «Can be added» — remove from the party.",
					"«Items» — the amount of any item; untick «In inventory» to add a new one. Click a name for its description, a section title to fold it.",
					"«Enemies» — the tick logs an enemy or removes it; log achievements follow. «New Game+» — enemy levels +50 (1st) or +75 (2nd); «Difficulty» only changes the numbers on the card.",
					"«Fishing» (Sky 2nd) — the fishing book: a tick — caught once, rank A; numbers can be set by hand; Fish Caught — totals and rods. Achievements follow.",
					"«Achievements» — click the box: complete / uncheck; right-click a completed one — reward claimed. Click a section title to fold it.",
					"«Save to new slot» — pick the number; a used slot gets overwritten. The previous save is always copied to the «Backups» folder next to the program first.",
					"Ctrl+S — save to this slot, Ctrl + mouse wheel — zoom. Middle-click in a list — scroll by moving the mouse (click again or Esc to stop).",
					"Numbers: drag left/right, or click and type. «?» next to a rank — thresholds and rewards.",
					"Internal game items and some characters (◆) are hidden — you can show them in «About».",
				] {
					ui.label(egui::RichText::new(format!("•  {t}")).font(f_body(13.0)).color(p.text));
					ui.add_space(3.0);
				}
				ui.add_space(6.0);
				if primary_button_icon(ui, &p, "Got it", Some("check"), Vec2::new(120.0, 30.0), 5, f_semi(14.0), true).clicked() {
					close = true;
				}
			});
			if close {
				self.tips = false;
			}
		}
	}

	/// Hotkeys, scale, file drag and drop, slot auto-refresh, closing with unsaved changes.
	///
	/// Горячие клавиши, масштаб, перетаскивание файла, автообновление слотов, закрытие с несохранёнными изменениями.
	fn global_input(&mut self, ctx: &egui::Context) {
		let z = ctx.input(|i| i.zoom_delta());
		if z != 1.0 {
			self.zoom = (self.zoom * z).clamp(0.7, 1.6);
			ctx.set_zoom_factor(self.zoom);
			self.save_settings();
		}
		if let Some(path) = ctx.input(|i| i.raw.dropped_files.iter().find_map(|f| f.path.clone())) {
			if self.changed() {
				self.dialog = Dialog::Info("There are unsaved changes — save them first or reopen the slot.".into());
			} else {
				self.open_file(&path);
			}
		}
		if ctx.input(|i| i.viewport().close_requested()) && self.changed() && !self.allow_close {
			ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
			self.dialog = Dialog::Ask("There are unsaved changes. Close without saving?".into(), Act::Close);
		}
		let now = ctx.input(|i| i.time);
		if let Some(g) = self.game
			&& now - self.scan_at > 2.0
		{
			self.scan_at = now;
			if self.scan_dir != self.dir.trim() {
				self.scan_dir = self.dir.trim().to_string();
				self.scan_sig = 0;
			}
			let sig = dir_signature(g, Path::new(self.dir.trim()));
			if self.scan_sig != 0 && sig != self.scan_sig {
				let st = self.status.clone();
				self.scan();
				self.status = match (self.cur.and_then(|i| self.slots.get(i)), self.loaded.is_some()) {
					(Some(s), _) => (format!("Slot list updated · open: {}", slot_label(self.game, s.num)), false),
					(None, true) => ("Slot list updated · the open slot is no longer in the folder (save to a new slot)".into(), false),
					(None, false) => if st.1 { st } else { ("Slot list updated — the save folder changed".into(), false) },
				};
				self.scroll_sel = true;
			}
			self.scan_sig = sig;
		}
		ctx.request_repaint_after(std::time::Duration::from_secs(2));
		if self.game.is_none() || !matches!(self.dialog, Dialog::None) || self.slot_pick.is_some() {
			return;
		}
		let typing = ctx.memory(|m| m.focused().is_some());
		let (ctrl_s, up, down) = ctx.input(|i| (i.modifiers.command && i.key_pressed(egui::Key::S), i.key_pressed(egui::Key::ArrowUp), i.key_pressed(egui::Key::ArrowDown)));
		if ctrl_s && self.changed() {
			self.ask_save_here();
		}
		if typing {
			return;
		}
		let vis = self.vis_slots();
		if (up || down) && !vis.is_empty() {
			let k = match self.cur.and_then(|s| vis.iter().position(|&v| v == s)) {
				Some(k) if up => k.saturating_sub(1),
				Some(k) => (k + 1).min(vis.len() - 1),
				None => 0,
			};
			self.ask_open(vis[k]);
		}
	}

	/// Slots that match the number search: the slot number in the game or the number of the saveNNN file (all if the search is empty).
	///
	/// Слоты, подходящие под поиск по номеру: номер слота в игре или номер файла saveNNN (все, если поиск пуст).
	fn vis_slots(&self) -> Vec<usize> {
		(0..self.slots.len())
			.filter(|&i| {
				let n = self.slots[i].num;
				slot_matches(&(n + 2).to_string(), &self.slot_q) || slot_matches(&format!("{n:03}"), &self.slot_q)
			})
			.collect()
	}

	fn ask_save_here(&mut self) {
		let num = self.cur.and_then(|i| self.slots.get(i)).map_or(String::new(), |s| slot_label(self.game, s.num));
		self.dialog = Dialog::Ask(format!("Write changes: {num}?\n\nThe previous version is first copied to the «Backups» folder next to the program."), Act::SaveHere);
	}

	/// Window tabs: number and caption; Fishing (5) stands before Achievements and only in the game that has fishing.
	///
	/// Вкладки окна: номер и подпись; «Рыбалка» (5) — перед «Достижениями» и только у игры с рыбалкой.
	fn tabs(&self) -> Vec<(usize, &'static str)> {
		let all = [(0, "General"), (1, "Party"), (2, "Items"), (3, "Enemies"), (5, "Fishing"), (4, "Achievements")];
		all.into_iter().filter(|t| t.0 != 5 || self.has_fishing()).collect()
	}

	fn editor(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
		let p = self.pal;
		let full = ui.max_rect();
		let x0 = full.min.x + 20.0;
		let w = full.width() - 40.0;
		let mut y = full.min.y + 15.0;
		let g = self.game.unwrap_or(Sky::First);
		let card = if g == Sky::First { 0 } else { 1 };
		ui.painter().galley(Pos2::new(x0, y), ui.fonts(|f| f.layout_job(caps_job(&format!("{} · {}", "Save folder", cards()[card].title), p.muted))), p.muted);
		{
			let mut r = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_size(Pos2::new(x0, y + 20.0), Vec2::new(w, 35.0))));
			let hint = format!("C:\\Users\\…\\Saved Games\\Falcom\\{}\\savedata", cards()[card].falcom);
			let (ch, cl, _) = path_field(&mut r, &p, "dir", &mut self.dir, 35.0, &hint, "Browse…", false, true);
			let br = Rect::from_min_size(Pos2::new(x0 + w - 360.0, y - 8.0), Vec2::new(360.0, 21.0));
			let mut b = ui.new_child(egui::UiBuilder::new().max_rect(br).layout(egui::Layout::right_to_left(egui::Align::Center)));
			if small_button(&mut b, &p, "Select game", Some("switch"), 21.0, true, p.text).on_hover_text("Back to game selection").clicked() {
				if self.changed() {
					self.dialog = Dialog::Ask("There are unsaved changes. Go to game selection without saving?".into(), Act::PickGame);
				} else {
					self.back_to_game_pick();
					return;
				}
			}
			let one = if cl { pick_folder_with_files(&self.dir, "Save folder (or a file)") } else { None };
			if one.is_some() && self.changed() {
				self.dialog = Dialog::Info("There are unsaved changes — save them first or reopen the slot.".into());
				return;
			}
			let save_name = match g {
				Sky::First => "user.dat",
				Sky::Second => "savedata",
			};
			if let Some(f) = one.as_ref().map(|d| if d.is_dir() { d.join(save_name) } else { d.clone() }).filter(|f| f.is_file()) {
				self.open_file(&f);
				return;
			}
			let moved = one.is_some();
			if let Some(d) = one {
				self.dir = d.display().to_string();
			}
			if moved || ch && Path::new(self.dir.trim()).is_dir() {
				if !self.changed() {
					self.loaded = None;
				}
				self.scan();
				self.save_settings();
			}
		}
		y += 20.0 + 35.0 + 8.0;
		let buttons = {
			let mut r = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_size(Pos2::new(x0, y), Vec2::new(w, 30.0))).layout(egui::Layout::right_to_left(egui::Align::Center)));
			r.spacing_mut().item_spacing.x = 10.0;
			self.top_buttons(&mut r, ctx, 26.0);
			if small_button(&mut r, &p, "Tips", Some("help"), 26.0, true, p.text).clicked() {
				self.tips = true;
			}
			r.min_rect().min.x
		};
		let tabs = self.tabs();
		let labels: Vec<&str> = tabs.iter().map(|t| t.1).collect();
		y += if tabs_fit(ui, &labels, x0 + 300.0 + 15.0, buttons) { 7.0 } else { 37.0 };
		let bottom = full.max.y - 57.0;
		let lw = 300.0;
		let list = Rect::from_min_max(Pos2::new(x0, y), Pos2::new(x0 + lw, bottom));
		ui.painter().rect(list, 5, Color32::TRANSPARENT, Stroke::new(1.0_f32, p.div), StrokeKind::Inside);
		let mut pick = None;
		{
			const ROW: f32 = 80.0;
			let mut c = ui.new_child(egui::UiBuilder::new().max_rect(list.shrink(5.0)));
			let total = self.slots.len();
			let found = self.vis_slots().len();
			if slot_search(&mut c, &p, "slot_q", &mut self.slot_q, found, total) {
				self.scroll_sel = true;
			}
			let vis = self.vis_slots();
			let salt = ("slots", card);
			let mut area = egui::ScrollArea::vertical().id_salt(salt).auto_shrink([false, false]);
			if std::mem::take(&mut self.scroll_sel)
				&& let Some(k) = self.cur.and_then(|s| vis.iter().position(|&v| v == s))
			{
				let row = ROW + c.spacing().item_spacing.y;
				let view = c.available_height();
				let cur = egui::scroll_area::State::load(c.ctx(), c.make_persistent_id(egui::Id::new(salt))).map_or(0.0, |s| s.offset.y);
				let top = k as f32 * row;
				if top < cur || top + ROW > cur + view {
					area = area.vertical_scroll_offset(if top < cur { top } else { top + ROW - view });
				}
			}
			area.show_rows(&mut c, ROW, vis.len(), |ui, range| {
				for i in range.map(|k| vis[k]) {
					let s = &self.slots[i];
					let (r, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), ROW), Sense::click());
					if self.cur == Some(i) {
						ui.painter().rect_filled(r, 5, p.sel);
					} else if resp.hovered() {
						ui.painter().rect_filled(r, 5, p.div2.gamma_multiply(0.6));
					}
					ui.painter().rect_stroke(r, 5, Stroke::new(1.0_f32, p.div), StrokeKind::Inside);
					ui.painter().text(Pos2::new(r.min.x + 10.0, r.min.y + 13.0), Align2::LEFT_CENTER, slot_label(self.game, s.num), f_mono(12.0), p.muted);
					ui.painter().text(Pos2::new(r.max.x - 10.0, r.min.y + 10.0), Align2::RIGHT_CENTER, format!("save{:03}", s.num), f_body(10.0), p.muted);
					let tw = r.width() - 20.0;
					paint_text_clipped(ui, Rect::from_min_size(Pos2::new(r.min.x + 10.0, r.min.y + 19.0), Vec2::new(tw, 20.0)), &s.title, f_semi(14.0), p.text, Align2::LEFT_CENTER);
					paint_text_clipped(ui, Rect::from_min_size(Pos2::new(r.min.x + 10.0, r.min.y + 40.0), Vec2::new(tw, 17.0)), &s.sub, f_body(12.5), p.text, Align2::LEFT_CENTER);
					let pt = if s.time.is_empty() { String::new() } else { format!("Play time {}", s.time) };
					paint_text_clipped(ui, Rect::from_min_size(Pos2::new(r.min.x + 10.0, r.min.y + 60.0), Vec2::new(tw, 16.0)), &pt, f_body(11.5), p.muted, Align2::LEFT_CENTER);
					if resp.clicked() {
						pick = Some(i);
					}
				}
			}).middle_scroll(&c);
			if self.slots.is_empty() {
				ui.painter().text(list.center(), Align2::CENTER_CENTER, "No saves found", f_body(13.0), p.muted);
			} else if vis.is_empty() {
				ui.painter().text(list.center(), Align2::CENTER_CENTER, "No slot with this number", f_body(13.0), p.muted);
			}
		}
		if let Some(i) = pick {
			self.ask_open(i);
		}
		let right = Rect::from_min_max(Pos2::new(x0 + lw + 15.0, y), Pos2::new(x0 + w, bottom));
		if self.loaded.is_none() {
			let right = Rect::from_min_max(Pos2::new(right.min.x, right.min.y + 48.0), right.max);
			ui.painter().rect(right, 5, Color32::TRANSPARENT, Stroke::new(1.0_f32, p.div), StrokeKind::Inside);
			ui.painter().text(right.center(), Align2::CENTER_CENTER, "Select a slot on the left", f_body(14.0), p.muted);
		} else {
			let mut r = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_size(right.min, Vec2::new(right.width(), 38.0))));
			let mut k = tabs.iter().position(|t| t.0 == self.tab).unwrap_or(0);
			segmented(&mut r, &p, "tab", &labels, &mut k, None, 38.0, 5, f_body(15.0), &[]);
			self.tab = tabs[k].0;
			let body = Rect::from_min_max(Pos2::new(right.min.x, right.min.y + 48.0), right.max);
			ui.painter().rect(body, 5, Color32::TRANSPARENT, Stroke::new(1.0_f32, p.div), StrokeKind::Inside);
			let mut c = ui.new_child(egui::UiBuilder::new().max_rect(body.shrink2(Vec2::new(16.0, 10.0))));
			match self.tab {
				0 => self.general(&mut c, ctx),
				1 => self.party(&mut c, ctx),
				2 => self.inventory(&mut c, ctx),
				3 => self.monsters(&mut c, ctx),
				5 => self.fishing(&mut c, ctx),
				_ => self.achievements(&mut c, ctx),
			}
		}
		let br = Rect::from_min_max(Pos2::new(x0, bottom + 10.0), Pos2::new(x0 + w, full.max.y - 10.0));
		let mut r = ui.new_child(egui::UiBuilder::new().max_rect(br).layout(egui::Layout::right_to_left(egui::Align::Center)));
		r.spacing_mut().item_spacing.x = 10.0;
		let can = self.changed();
		if small_button(&mut r, &p, "Save to new slot", Some("file-plus"), 35.0, self.loaded.is_some(), p.text).on_hover_text("Writes the edited save to another slot (you choose the number); the open one stays as it was").clicked() {
			self.ask_slot();
		}
		if primary_button_icon(&mut r, &p, "Save to this slot", Some("save"), Vec2::new(220.0, 35.0), 5, f_semi(15.0), can).clicked() {
			self.ask_save_here();
		}
		if can && small_button(&mut r, &p, "Discard changes", Some("undo"), 35.0, true, p.muted).clicked()
			&& let Some(l) = self.loaded.as_mut()
		{
			l.data = self.orig.clone();
		}
		let sw = r.available_width();
		paint_text_clipped(&r, Rect::from_min_size(Pos2::new(br.min.x, br.center().y - 9.0), Vec2::new(sw - 10.0, 18.0)), &self.status.0, f_body(13.0), if self.status.1 { p.warn } else { p.muted }, Align2::LEFT_CENTER);
	}

	fn face(&mut self, ctx: &egui::Context, tid: u32) -> Option<egui::TextureHandle> {
		let g = self.game?;
		let key = (if g == Sky::First { 1000 } else { 2000 }) + tid;
		if let Some(t) = self.faces.get(&key) {
			return t.clone();
		}
		let t = face_image(g, tid).map(|im| {
			face_texture(ctx, format!("face{key}"), &im)
		});
		self.faces.insert(key, t.clone());
		t
	}

	fn party(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
		egui::ScrollArea::vertical().id_salt("party").auto_shrink([false, false]).show(ui, |ui| {
			self.lineup(ui, ctx);
		}).middle_scroll(ui);
	}

	/// Party: in battle (4), reserve, can be added; dragging or two clicks swap the cards.
	///
	/// Отряд: в бою (4), запас, можно добавить — перетаскивание или два щелчка меняют карточки местами.
	fn lineup(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
		if zones_touched() {
			self.lsel = None;
			self.save_settings();
		}
		let p = self.pal;
		let g = self.profile();
		let (list, have) = {
			let Some(d) = self.loaded.as_ref().map(|l| &l.data) else { return };
			let list = ls::lineup(g, d);
			let have: Vec<u32> = g.cast.iter().copied().filter(|t| !list.contains(t) && (self.show_hidden || !g.hidden.contains(t))).collect();
			(list, have)
		};
		let unjoined: Vec<(u32, usize)> = {
			let Some(d) = self.loaded.as_ref().map(|l| &l.data) else { return };
			ls::all_records(g).filter(|&(r, _)| ls::u32_at(d, ls::rec_at(g, r)) == 0).map(|(r, t)| (t, r)).collect()
		};
		let at = |pos: LPos| match pos {
			LPos::Line(i) => list.get(i).copied(),
			LPos::Avail(j) => have.get(j).copied(),
		};
		if self.lsel.is_some_and(|s| at(s).is_none()) {
			self.lsel = None;
		}
		let faces: HashMap<u32, Option<egui::TextureHandle>> = list.iter().chain(have.iter()).map(|&t| (t, self.face(ctx, t))).collect();
		let dragging = egui::DragAndDrop::has_any_payload(ctx);
		let mut act: Option<(LPos, Result<LPos, u8>)> = None;
		let mut zone_act: Option<(LPos, Result<LPos, u8>)> = None;
		let slot_click = std::cell::Cell::new(None::<u8>);
		let armed = self.lsel.is_some() || dragging;
		let mut drag_from: Option<LPos> = None;
		let zone = |ui: &mut egui::Ui, key: &str, title: &str, add: &mut dyn FnMut(&mut egui::Ui)| -> egui::Response {
			let r = egui::Frame::new().fill(p.surface).corner_radius(5).inner_margin(egui::Margin::symmetric(14, 10)).show(ui, |ui| {
				ui.set_width(ui.available_width());
				let head = ui.horizontal(|ui| {
					let open = zone_arrow(ui, &p, key);
					ui.label(egui::RichText::new(title).font(f_semi(13.5)).color(p.text));
					ui.add_space(ui.available_width().max(0.0));
					open
				});
				zone_click(ui, key, head.response.rect);
				if !head.inner {
					return;
				}
				ui.add_space(4.0);
				ui.horizontal_wrapped(|ui| {
					ui.spacing_mut().item_spacing = Vec2::new(8.0, 8.0);
					add(ui)
				});
			});
			ui.add_space(8.0);
			ui.interact(r.response.rect, ui.id().with(("zone", title)), Sense::hover())
		};
		const BIG: CardSize = CardSize { size: Vec2::new(150.0, 128.0), face: 60.0 };
		const SMALL: CardSize = CardSize { size: Vec2::new(140.0, 100.0), face: 44.0 };
		let mut card_at = |this: &Self, ui: &mut egui::Ui, pos: LPos, c: u32, big: bool, tag: &str| {
			let cs = if big { BIG } else { SMALL };
			let name = who_name(g, c);
			let selected = this.lsel == Some(pos);
			let hovered_drop = dragging && ui.rect_contains_pointer(Rect::from_min_size(ui.cursor().min, cs.size));
			let r = lineup_card(ui, &p, cs, faces.get(&c).and_then(|t| t.as_ref()), &card_name(&name, c, this.show_hidden), tag, selected, hovered_drop);
			if r.drag_started() || r.dragged() {
				drag_from = Some(pos);
			}
			if r.dnd_release_payload::<String>().is_some()
				&& let Some(from) = this.drag_src
			{
				act = Some((from, Ok(pos)));
			}
			if r.clicked() {
				act = Some((pos, Err(255)));
			}
		};
		ui.label(egui::RichText::new("Drag a card, or click two cards to swap them. Drag a card into “Can be added” to remove it from the party.").font(f_body(12.5)).color(p.muted));
		ui.add_space(6.0);
		let tag = |c: u32, zone: u8| {
			if ls::is_guest(g, c) {
				"guest"
			} else {
				["in party", "reserve", "not in party"][zone as usize]
			}
		};
		let z0 = zone(ui, "party", "In party", &mut |ui| {
			for i in 0..ls::LINEUP_ACTIVE {
				match list.get(i) {
					Some(&c) => card_at(self, ui, LPos::Line(i), c, true, tag(c, 0)),
					None => {
						let (rect, resp) = ui.allocate_exact_size(BIG.size, Sense::click());
						if resp.clicked() {
							slot_click.set(Some(0));
						}
						empty_slot(ui, &p, rect, false, armed);
					}
				}
			}
		});
		let drop_slot = |ui: &mut egui::Ui, hint: &str, zone: u8| {
			let (rect, _) = ui.allocate_exact_size(SMALL.size, Sense::hover());
			empty_slot(ui, &p, rect, true, armed);
			if ui.interact(rect, ui.id().with(("slot_tip", hint)), Sense::click()).on_hover_text(hint).clicked() {
					slot_click.set(Some(zone));
				}
		};
		let z1 = zone(ui, "reserve", "Reserve", &mut |ui| {
			for (i, &c) in list.iter().enumerate().skip(ls::LINEUP_ACTIVE) {
				card_at(self, ui, LPos::Line(i), c, false, tag(c, 1));
			}
			drop_slot(ui, "drag here, or select a card and click here", 1);
		});
		let z2 = zone(ui, "avail", "Can be added", &mut |ui| {
			for (j, &c) in have.iter().enumerate() {
				let tg = format!("{}{}", if ls::is_guest(g, c) { "⚠ guest" } else { tag(c, 2) }, if g.hidden.contains(&c) { " ◆" } else { "" });
				card_at(self, ui, LPos::Avail(j), c, false, &tg);
			}
			drop_slot(ui, "remove from party", 2);
		});
		for (k, z) in [z0, z1, z2].iter().enumerate() {
			if z.dnd_release_payload::<String>().is_some()
				&& let Some(from) = self.drag_src
			{
				zone_act = Some((from, Err(k as u8)));
			}
		}
		ui.label(egui::RichText::new("⚠ A character who isn't in the party at this point of the story may show up without a model — test on a new slot.").font(f_body(12.0)).color(p.muted));
		ui.add_space(10.0);
		if act.is_none() {
			act = zone_act;
		}
		if let (None, Some(z), Some(s)) = (act, slot_click.get(), self.lsel) {
			act = Some((s, Err(z)));
		}
		if let Some(f) = drag_from {
			self.drag_src = Some(f);
		}
		if !dragging && drag_from.is_none() && act.is_none() {
			self.drag_src = None;
		}
		if let (Some(from), Some(pos)) = (self.drag_src, ctx.pointer_interact_pos())
			&& dragging
			&& let Some(c) = at(from)
		{
			let sub = match from {
				LPos::Line(i) => tag(c, if i < ls::LINEUP_ACTIVE { 0 } else { 1 }),
				LPos::Avail(_) => tag(c, 2),
			};
			lineup_ghost(ctx, &p, SMALL, pos, faces.get(&c).and_then(|t| t.as_ref()), &card_name(&who_name(g, c), c, self.show_hidden), sub);
		}
		let Some((a, b)) = act else { return };
		let mut new = list.clone();
		match b {
			Err(255) => match self.lsel.take() {
				None => self.lsel = Some(a),
				Some(s) if s == a => {}
				Some(s) => lineup_swap(&mut new, &have, s, a),
			},
			Ok(t) => lineup_swap(&mut new, &have, a, t),
			Err(z) => lineup_move(&mut new, &have, a, z),
		}
		if b != Err(255) {
			self.lsel = None;
			self.drag_src = None;
		}
		if new != list
			&& let Some(l) = self.loaded.as_mut()
		{
			ls::set_lineup(g, &mut l.data, &new);
			if let Some(&t) = new.iter().find(|&&t| !list.contains(&t) && ls::is_guest(g, t)) {
				self.status = (format!("⚠ {} is a guest: with a guest in the party the game crashes when opening the menu — test on a new slot", who_name(g, t)), true);
			}
			let lv = ls::u32_at(&l.data, ls::rec_at(g, 0)).max(1);
			for &(t, _) in unjoined.iter().filter(|(t, _)| new.contains(t) && !list.contains(t)) {
				ls::join(g, &mut l.data, t, lv);
				self.status = (format!("{} hasn't joined yet: set to level {lv}, same as Estelle, with the EXP and stats of that level; no weapon or crafts — check in game on a new slot", who_name(g, t)), false);
			}
		}
	}

	/// DLC: sets from t_dlc; 1 = the set was received, 0 = not (if the DLC is installed in Steam, the game will give
	/// it again). The name's tooltip shows what is in the set.
	///
	/// «DLC»: наборы из t_dlc; 1 — набор получен, 0 — нет (если DLC установлен в Steam, игра выдаст
	/// его снова). Подсказка названия — что в наборе.
	fn dlc_tab(&mut self, ui: &mut egui::Ui, atlas: Option<egui::TextureHandle>) {
		let p = self.pal;
		let g = self.profile();
		let q = self.search.trim().to_lowercase();
		let owned_only = self.owned_only;
		let items = &self.items;
		let item_of = &self.item_of;
		let Some(d) = self.loaded.as_mut().map(|l| &mut l.data) else { return };
		let packs: Vec<&Dlc> = self.dlcs.iter().filter(|pk| q.is_empty() || pk.name.to_lowercase().contains(&q)).filter(|pk| !owned_only || ls::dlc_received(g, d, pk.id, &pk.items)).collect();
		ui.horizontal(|ui| {
			ui.label(egui::RichText::new("Set value:").font(f_body(13.0)).color(p.muted));
			for n in [0u32, 1] {
				if small_button(ui, &p, &format!("All “{n}”"), None, 26.0, !packs.is_empty(), p.text).clicked() {
					for pk in &packs {
						ls::set_dlc(g, d, pk.id, &pk.items, n == 1);
					}
				}
			}
		});
		ui.add_space(6.0);
		let contents = |ui: &mut egui::Ui, pack: &Dlc| {
			for &(id, n) in &pack.items {
				let it = item_of.get(&id).and_then(|&k| items.get(k));
				ui.horizontal(|ui| {
					match it.map(|it| it.icon).filter(|&c| c != 0) {
						Some(c) => atlas_cell(ui, &atlas, c, 20.0),
						None => {
							ui.add_space(20.0);
						}
					}
					ui.label(egui::RichText::new(format!("{} ×{n}", it.map_or_else(|| format!("#{id}"), |it| it.name.clone()))).font(f_body(13.5)));
				});
			}
		};
		let cols = ((ui.available_width() / 300.0).floor() as usize).max(1);
		let cell_w = ui.available_width() / cols as f32;
		egui::ScrollArea::vertical().id_salt(("dlc", self.item_tab)).auto_shrink([false, false]).show(ui, |ui| {
			for row in packs.chunks(cols) {
				ui.horizontal(|ui| {
					for pack in row {
						let (rect, _) = ui.allocate_exact_size(Vec2::new(cell_w - 8.0, 30.0), Sense::hover());
						ui.painter().rect_filled(rect, 5, if p.dark { p.surface } else { Color32::from_black_alpha(14) });
						{
							let ir = Rect::from_min_size(Pos2::new(rect.min.x + 6.0, rect.center().y - 12.0), Vec2::splat(24.0));
							if let Some(t) = &atlas {
								ui.painter().image(t.id(), ir, atlas_uv(t, CELL_GIFT), Color32::WHITE);
							}
							let field = Rect::from_min_max(Pos2::new(rect.max.x - 46.0, rect.min.y), rect.max).shrink(1.0);
							let nr = Rect::from_min_max(Pos2::new(ir.max.x + 8.0, rect.min.y), Pos2::new(field.min.x - 8.0, rect.max.y));
							let mut nc = ui.new_child(egui::UiBuilder::new().max_rect(nr).layout(egui::Layout::left_to_right(egui::Align::Center)));
							let r = nc.add(egui::Label::new(egui::RichText::new(&pack.name).font(f_body(13.5)).color(p.text)).truncate().sense(Sense::click()));
							click_tip(&nc, &r, ("pack", pack.id), |ui| contents(ui, pack));
							let mut n = u32::from(ls::dlc_received(g, d, pack.id, &pack.items));
							let mut fc = ui.new_child(egui::UiBuilder::new().max_rect(field));
							{
								fc.style_mut().visuals.selection.stroke = Stroke::NONE;
								let v = &mut fc.style_mut().visuals.widgets;
								for w in [&mut v.inactive, &mut v.hovered, &mut v.active, &mut v.open] {
									w.bg_stroke = Stroke::NONE;
									w.corner_radius = egui::CornerRadius { nw: 0, sw: 0, ne: 5, se: 5 };
									w.expansion = 0.0;
								}
							}
							if fc.add_sized(field.size(), egui::DragValue::new(&mut n).clamp_existing_to_range(false).range(0..=1).speed(0.0)).on_hover_cursor(egui::CursorIcon::Text).on_hover_text("1 — set received: its items are put into the inventory (even without the DLC); 0 — not received, its items are removed").changed() {
								ls::set_dlc(g, d, pack.id, &pack.items, n == 1);
							}
							ui.painter().line_segment([Pos2::new(field.min.x, rect.min.y), Pos2::new(field.min.x, rect.max.y)], Stroke::new(1.0_f32, p.div));
							ui.painter().rect_stroke(rect, 5, Stroke::new(1.0_f32, p.div), StrokeKind::Inside);
						}
					}
				});
			}
			if packs.is_empty() {
				ui.label(egui::RichText::new(if owned_only { "No sets received (uncheck “In inventory” to see all)" } else { "Nothing found" }).font(f_body(13.0)).color(p.muted));
			}
			ui.add_space(10.0);
			ui.label(egui::RichText::new("Without the purchased DLC, the set's costumes and items will not appear in the game.").font(f_body(13.0)).color(p.muted));
		}).middle_scroll(ui);
	}

	/// Enemies, like the game's Enemy List: region tabs at the top, the list on the left, the enemy card on the right (name, Base Lv,
	/// elements, statuses, items, Notes from the game's tables; the game recalculates HP and stats by difficulty, so they are not shown).
	/// The check mark writes the record with the level from the table (+50 in New Game+; a recorded level is never lowered), the
	/// "enemies recorded" counter and the achievements it reaches (the reward is claimed in the game).
	///
	/// «Враги» — как Enemy List игры: вкладки регионов сверху, слева список, справа карточка врага (имя, Base Lv,
	/// стихии, статусы, предметы, Notes — из таблиц игры; HP и параметры игра пересчитывает по сложности, их нет).
	/// Отметка ставит запись с уровнем из таблицы (в новой игре+ — +50; записанный не понижается), счётчик
	/// «записано врагов» и достижения, до которых дотянули (награду забирают в игре).
	fn monsters(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
		let g = self.profile();
		let p = self.pal;
		let atlas = self.atlas(ctx);
		let icons = self.enemy_atlas(ctx);
		let model_id = self.mons.get(self.mon_sel).map_or(0, |m| m.id);
		let model = self.mon_model(ctx, model_id);
		let mut open = std::mem::take(&mut self.mon_open);
		let Some(d) = self.loaded.as_ref().map(|l| &l.data) else {
			self.mon_open = open;
			return;
		};
		let mut groups: Vec<(u32, String)> = Vec::new();
		for m in &self.mons {
			if !groups.iter().any(|x| x.0 == m.group) {
				groups.push((m.group, m.group_name.clone()));
			}
		}
		if groups.is_empty() {
			return;
		}
		let auto_ng = ls::ng_plus_guess(g, d, &self.mons);
		let mut ng = match self.mon_ng {
			Some((slot, v)) if Some(slot) == self.cur => v,
			_ => auto_ng,
		};
		let mut set: Vec<(usize, bool)> = Vec::new();
		let save_diff = ls::var(d, g.difficulty);
		let mut diff = self.mon_diff.filter(|x| x.0 == self.cur).map_or(save_diff, |x| x.1);
		let total = self.mons.iter().filter(|m| m.logs).count();
		let done = ls::mons_logged_count(g, d, &self.mons) as usize;
		let title = format!("Logged {done} of {total} in total");
		let ng_text = format!("New Game+ (enemy level +{})", ls::ng_plus_levels(g));
		let names = ["Clear all", "Log all"];
		let need = text_w(ui, &title, f_semi(14.0)) + text_w(ui, &ng_text, f_body(13.0)) + 320.0 + names.iter().map(|t| small_button_w(ui, t)).sum::<f32>();
		let one = need <= ui.available_width();
		let mons = &self.mons;
		let buttons = |ui: &mut egui::Ui, set: &mut Vec<(usize, bool)>| {
			if small_button(ui, &p, names[0], None, 28.0, true, p.muted).clicked() {
				set.extend((0..mons.len()).map(|i| (i, false)));
			}
			if small_button(ui, &p, names[1], None, 28.0, true, p.text).clicked() {
				set.extend((0..mons.len()).map(|i| (i, true)));
			}
		};
		ui.horizontal(|ui| {
			ui.label(egui::RichText::new(&title).font(f_semi(14.0)).color(p.text));
			ui.add_space(12.0);
			if checkbox(ui, &p, &mut ng, &ng_text, 18.0, f_body(13.0)).on_hover_text("Detected from this slot's log: in New Game+ the game records enemies at a higher level. Newly logged ones get that level.").changed() {
				self.mon_ng = self.cur.map(|s| (s, ng));
			}
			ui.add_space(12.0);
			ui.label(egui::RichText::new("Difficulty").font(f_body(13.0)).color(p.muted));
			let name = g.difficulties.get(diff as usize).map_or_else(|| format!("? ({diff})"), |x| x.to_string());
			egui::ComboBox::from_id_salt("mon_diff")
				.width(110.0)
				.selected_text(name)
				.show_ui(ui, |ui| {
					ui.set_min_width(230.0);
					ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);
					for (k, t) in g.difficulties.iter().enumerate() {
						let t = if k as u32 == save_diff { format!("{t} — this save") } else { t.to_string() };
						ui.selectable_value(&mut diff, k as u32, t);
					}
				})
				.response
				.on_hover_text("Only changes the numbers on the card, not the save.");
			self.mon_diff = (diff != save_diff).then_some((self.cur, diff));
			if one {
				ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| buttons(ui, &mut set));
			}
		});
		if !one {
			ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| buttons(ui, &mut set));
		}
		ui.add_space(6.0);
		if self.mon_sel >= self.mons.len() {
			self.mon_sel = 0;
		}
		const ROW: f32 = 48.0;
		/// the smallest enemy card (the game's layout 1365x850 x 0.45)
		///
		/// наименьшая карточка врага (разметка игры 1365×850 × 0,45)
		const CARD: Vec2 = Vec2::new(614.0, 383.0);
		let h = ui.available_height();
		let lw = (ui.available_width() - CARD.x - 8.0).clamp(250.0, 270.0);
		let mut new_sel = None;
		ui.horizontal_top(|ui| {
			ui.allocate_ui_with_layout(Vec2::new(lw, h), egui::Layout::top_down(egui::Align::Min), |ui| {
				egui::Frame::new().fill(p.surface).corner_radius(5).inner_margin(egui::Margin::same(8)).show(ui, |ui| {
					ui.set_min_size(Vec2::new(lw - 16.0, h - 16.0));
					egui::ScrollArea::vertical().id_salt("mlist").auto_shrink([false, false]).show(ui, |ui| {
						ui.spacing_mut().item_spacing.y = 4.0;
						for (gid, gname) in &groups {
							let idx: Vec<usize> = (0..self.mons.len()).filter(|&i| self.mons[i].shown && self.mons[i].group == *gid).collect();
							if idx.is_empty() {
								continue;
							}
							let logs: Vec<usize> = idx.iter().copied().filter(|&i| self.mons[i].logs).collect();
							let done = logs.iter().filter(|&&i| ls::mon_logged(g, d, self.mons[i].id)).count();
							let is_open = open.contains(gid);
							if folder_row(ui, &p, is_open, gname, done, logs.len()).clicked() {
								if !open.remove(gid) {
									open.insert(*gid);
								}
							}
							if !is_open {
								continue;
							}
							for &i in &idx {
								let m = &self.mons[i];
								let en = self.enemies.get(&m.id);
								ui.horizontal(|ui| {
									ui.set_height(ROW);
									let on = ls::mon_logged(g, d, m.id);
									let tip = if on { "Logged — click to remove from the log" } else { "Not in the log — click to log" };
									if !m.logs {
										ui.add_space(26.0 + ui.spacing().item_spacing.x);
									} else if tick(ui, if on { 2 } else { 0 }).on_hover_text(tip).clicked() {
										set.push((i, !on));
									}
									let (r, resp) = list_row(ui, &p, ROW, self.mon_sel == i);
									if let (Some(t), Some(c)) = (&icons, en.and_then(|e| e.cell)) {
										let s = t.size();
										let (w, h) = (128.0 / s[0] as f32, 64.0 / s[1] as f32);
										let uv = Rect::from_min_size(Pos2::new((c % 16) as f32 * w, (c / 16) as f32 * h), Vec2::new(w, h));
										ui.painter().image(t.id(), Rect::from_min_size(r.min + Vec2::new(4.0, 2.0), Vec2::new((ROW - 4.0) * 2.0, ROW - 4.0)), uv, Color32::WHITE);
									}
									let x = r.min.x + 18.0 + (ROW - 4.0) * 2.0;
									let tr_ = Rect::from_min_max(Pos2::new(x, r.min.y), Pos2::new(r.max.x - 6.0, r.max.y));
									let w = ui.painter().layout_no_wrap(m.name.clone(), f_body(15.0), p.text).size().x;
									paint_text_clipped(ui, tr_, &m.name, f_body(15.0), if on || !m.logs { p.text } else { p.muted }, Align2::LEFT_CENTER);
									let resp = if w > tr_.width() { resp.on_hover_text(&m.name) } else { resp };
									if resp.clicked() {
										new_sel = Some(i);
									}
								});
							}
							ui.add_space(4.0);
						}
					}).middle_scroll(ui);
				});
			});
			if let Some(m) = self.mons.get(self.mon_sel) {
				let on = ls::mon_logged(g, d, m.id);
				let en = self.enemies.get(&m.id);
				let lv = m.level + if ng { ls::ng_plus_levels(g) } else { 0 } + en.map_or(0, |e| ls::level_add(&self.battle, &e.unit, d));
				let nums = en.and_then(|e| ls::enemy_nums(&self.battle, e, diff, lv));
				ui.vertical(|ui| {
					egui::ScrollArea::both().id_salt("mcard").auto_shrink([false, false]).show(ui, |ui| {
						let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width().max(CARD.x), h.max(CARD.y)), Sense::hover());
						self.enemy_card(ui, rect, m, on, ls::mon_level(g, d, m.id), lv, &nums, &atlas, &model);
					}).middle_scroll(ui);
				});
			}
		});
		self.mon_open = open;
		if let Some(i) = new_sel {
			self.mon_sel = i;
		}
		if set.is_empty() {
			return;
		}
		let Some(d) = self.loaded.as_mut().map(|l| &mut l.data) else { return };
		let logged_before = ls::mons_logged_count(g, d, &self.mons);
		for (i, on) in set {
			ls::set_mon_logged(g, d, &self.mons[i], on, ng);
		}
		let before: Vec<u8> = self.achs.iter().map(|a| ls::ach_state(g, d, a.id)).collect();
		ls::sync_mons_achs(g, d, &self.mons, &self.achs, logged_before);
		let got = self.achs.iter().zip(&before).filter(|(a, b)| **b == 0 && ls::ach_state(g, d, a.id) == 1).count();
		let n = ls::mons_logged_count(g, d, &self.mons);
		self.status = (if got > 0 { format!("Enemies logged: {n}; achievements completed: {got} — claim the rewards in game") } else { format!("Enemies logged: {n}") }, false);
	}

	/// Enemy card laid out like the game's Enemy List screen: coordinates taken from a screenshot (the light card is 1365x850,
	/// measured from its top left corner); at another size everything is scaled together.
	/// The model is 10% smaller than the game's place for it, corners are rounded, a 5-pixel frame in the program's frame colour.
	///
	/// Карточка врага по разметке экрана Enemy List игры: координаты сняты со скриншота (светлая карточка 1365×850,
	/// отсчёт от её левого верхнего угла); при другом размере всё масштабируется вместе.
	/// Модель на 10 % меньше места игры, углы закруглены, рамка 5 точек цветом рамок программы.
	#[allow(clippy::too_many_arguments)]
	fn enemy_card(&self, ui: &mut egui::Ui, rect: Rect, m: &ls::Mon, on: bool, _rec_lv: u16, lv: u32, nums: &Option<ls::EnemyNums>, atlas: &Option<egui::TextureHandle>, model: &Option<egui::TextureHandle>) {
		let p = self.pal;
		let s = (rect.width() / 1365.0).min(rect.height() / 850.0);
		let o = rect.min;
		let at = |x: f32, y: f32| Pos2::new(o.x + x * s, o.y + y * s);
		let pt = ui.painter_at(rect);
		self.enemy_sheet(ui, &pt, rect);
		let text = |x: f32, y: f32, a: Align2, t: &str, size: f32, col: Color32, bold: bool| {
			let z = (size * s).max(11.0);
			pt.text(at(x, y), a, t, if bold { f_semi(z) } else { f_body(z) }, col);
		};
		let hline = |x0: f32, x1: f32, y: f32| {
			pt.line_segment([at(x0, y), at(x1, y)], Stroke::new(1.0_f32, p.div));
		};
		let tinted = |cell: u32, cx: f32, cy: f32, size: f32, tint: Color32| {
			if let Some(t) = atlas {
				pt.image(t.id(), Rect::from_center_size(at(cx, cy), Vec2::splat(size * s)), atlas_uv(t, cell), tint);
			}
		};
		let icon = |cell: u32, cx: f32, cy: f32, size: f32| tinted(cell, cx, cy, size, Color32::WHITE);
		let mark = if p.dark { Color32::WHITE } else { Color32::from_gray(90) };
		text(50.0, 37.0, Align2::LEFT_CENTER, &m.name, 42.0, p.text, true);
		text(805.0, 43.0, Align2::RIGHT_CENTER, "Base Lv.", 26.0, p.muted, false);
		let hide = !on && m.logs;
		let q = |v: String| if hide { "?".to_string() } else { v };
		text(895.0, 38.0, Align2::RIGHT_CENTER, &q(lv.to_string()), 40.0, p.text, true);
		page_rule(ui, (page_start(rect.min.x, rect.max.x), at(900.0, 0.0).x), at(0.0, 70.0).y, Stroke::new(1.0_f32, p.div));
		let num = |f: fn(&ls::EnemyNums) -> u32| q(nums.as_ref().map_or("—".to_string(), |n| f(n).to_string()));
		for (lab, lx, vx, v) in [("HP :", 75.0, 300.0, num(|n| n.hp)), ("STUN :", 378.0, 620.0, num(|n| n.stun)), ("EXP :", 686.0, 890.0, num(|n| n.exp))] {
			text(lx, 98.0, Align2::LEFT_CENTER, lab, 26.0, p.muted, false);
			text(vx, 98.0, Align2::RIGHT_CENTER, &v, 30.0, p.text, true);
		}
		hline(57.0, 890.0, 118.0);
		text(64.0, 143.0, Align2::LEFT_CENTER, "Parameters", 22.0, p.muted, false);
		let (acc, eva) = m.acc_eva.map_or(("—".to_string(), "—".to_string()), |(a, e)| (q(a.to_string()), q(e.to_string())));
		for (y, row) in [(178.0, [("STR :", 86.0, 245.0, num(|n| n.str)), ("DEF :", 280.0, 410.0, num(|n| n.def)), ("SPD :", 477.0, 640.0, num(|n| n.spd)), ("ACC", 683.0, 840.0, acc)]), (220.0, [("ATS :", 86.0, 245.0, num(|n| n.ats)), ("ADF :", 280.0, 410.0, num(|n| n.adf)), ("", 0.0, 0.0, String::new()), ("EVA", 683.0, 840.0, eva)])] {
			for (lab, lx, vx, v) in row {
				if lab.is_empty() {
					continue;
				}
				text(lx, y, Align2::LEFT_CENTER, lab, 28.0, p.muted, false);
				text(vx, y, Align2::RIGHT_CENTER, &v, 30.0, if v == "—" { p.muted } else { p.text }, true);
				if lab == "ACC" || lab == "EVA" {
					text(758.0, y, Align2::LEFT_CENTER, "+", 26.0, p.muted, false);
					text(848.0, y + 4.0, Align2::LEFT_CENTER, "%", 20.0, p.muted, false);
				}
			}
			hline(57.0, 890.0, y + 20.0);
		}
		text(64.0, 266.0, Align2::LEFT_CENTER, "Weak Elements (%)", 22.0, p.muted, false);
		let elem = |n: &str| m.elems.iter().find(|e| e.0 == n).map(|e| e.1);
		for (r, y) in [(0usize, 297.0), (1, 337.0)] {
			for (c, (ix, bx0, bx1, vx)) in [(88.0, 118.0, 200.0, 270.0), (308.0, 337.0, 420.0, 490.0)].into_iter().enumerate() {
				let (name, ei) = [[("Earth", 0usize), ("Fire", 2)], [("Water", 1), ("Wind", 3)]][r][c];
				let Some(v) = elem(name) else { continue };
				icon(ELEM_CELL + ei as u32, ix, y, 34.0);
				if hide {
					text(vx, y, Align2::RIGHT_CENTER, "?", 30.0, p.text, true);
					continue;
				}
				if v < 0 {
					text(bx0, y, Align2::LEFT_CENTER, &format!("Absorb {}%", -v), 24.0, p.text, false);
					continue;
				}
				let len = (if v <= 100 { v as f32 / 200.0 } else { 0.5 + (v as f32 - 100.0) / 400.0 }).min(1.0);
				pt.rect_filled(Rect::from_min_max(at(bx0, y - 3.0), at(bx1, y + 3.0)), 0, Color32::BLACK);
				pt.rect_filled(Rect::from_min_max(at(bx0 + 1.0, y - 2.0), at(bx0 + 1.0 + (bx1 - bx0 - 2.0) * len, y + 2.0)), 0, ELEM_COLOR[ei]);
				text(vx, y, Align2::RIGHT_CENTER, &v.to_string(), 30.0, p.text, true);
			}
		}
		hline(57.0, 500.0, 358.0);
		text(64.0, 385.0, Align2::LEFT_CENTER, "Status Changes", 22.0, p.muted, false);
		for (k, (n, v)) in m.stats.iter().enumerate() {
			let y = 420.0 + (k / 2) as f32 * 40.0;
			let (ix, nx, mx) = if k % 2 == 0 { (87.0, 109.0, 230.0) } else { (305.0, 329.0, 470.0) };
			if let Some(&(_, c)) = STATUS_CELL.iter().find(|x| x.0 == n.as_str()) {
				icon(c, ix, y, 30.0);
			}
			text(nx, y, Align2::LEFT_CENTER, n, 24.0, p.text, false);
			if hide {
				text(mx, y, Align2::CENTER_CENTER, "?", 26.0, p.text, true);
			} else {
				tinted(
					match *v {
						0 => 312,
						1..=99 => 311,
						100 => 310,
						_ => 309,
					},
					mx,
					y,
					28.0,
					mark,
				);
			}
			if k % 2 == 1 {
				hline(57.0, 500.0, y + 20.0);
			}
		}
		let sepith = self.enemies.get(&m.id).map_or(&m.sepith, |e| &e.sepith);
		text(64.0, 665.0, Align2::LEFT_CENTER, "Item Drops", 22.0, p.muted, false);
		if sepith.len() == 8 {
			for (k, v) in sepith.iter().enumerate() {
				let cx = 84.0 + k as f32 * 48.0;
				icon(CELL_SEPITH + k as u32, cx, 702.0, 34.0);
				text(cx, 738.0, Align2::CENTER_CENTER, &q(v.to_string()), 26.0, p.text, true);
			}
		}
		hline(57.0, 450.0, 758.0);
		let mut x = 64.0;
		if hide && !m.drops.is_empty() {
			text(x, 778.0, Align2::LEFT_CENTER, "?", 22.0, p.text, true);
		}
		for &(id, _) in m.drops.iter().filter(|_| !hide) {
			if let Some(&k) = self.item_of.get(&id) {
				icon(self.items[k].icon, x + 14.0, 778.0, 28.0);
				text(x + 34.0, 778.0, Align2::LEFT_CENTER, &self.items[k].name, 20.0, p.text, false);
				x += 250.0;
			}
		}
		if !m.logs {
			text(64.0, 815.0, Align2::LEFT_CENTER, "the game does not log it", 20.0, p.muted, false);
		}
		text(964.0, 25.0, Align2::LEFT_CENTER, "Notes", 22.0, p.muted, false);
		let notes_right = rect.max.x - 15.0;
		pt.line_segment([at(960.0, 38.0), Pos2::new(notes_right, at(960.0, 38.0).y)], Stroke::new(1.0_f32, p.div));
		if !m.notes.is_empty() {
			let g = ui.painter().layout(m.notes.clone(), f_body(24.0 * s), p.text, (notes_right - at(970.0, 46.0).x).max(1.0));
			let step = g.rows.first().map_or(32.0 * s, |r| r.rect.height());
			for k in 1..=g.rows.len().max(4) {
				let y = (at(0.0, 46.0).y + step * k as f32).round() + 0.5;
				pt.line_segment([Pos2::new(at(960.0, 0.0).x, y), Pos2::new(notes_right, y)], Stroke::new(1.0_f32, p.div));
			}
			pt.galley(at(970.0, 46.0), g, p.text);
		}
		let place = Rect::from_min_max(at(560.0, 272.0), at(1350.0, 842.0));
		let area = Rect::from_center_size(place.center(), place.size() * 0.9);
		match model {
			Some(tex) => {
				let sz = tex.size_vec2();
				let k = (area.width() / sz.x).min(area.height() / sz.y);
				let r = Rect::from_center_size(area.center(), sz * k);
				let rad = (18.0 * s) as u8;
				if p.dark {
					egui::Image::new(tex).paint_at(ui, r);
				} else {
					if let Some(bg) = self.model_bg(ui.ctx()) {
						egui::Image::new(&bg).corner_radius(rad).paint_at(ui, r);
					}
					egui::Image::new(tex).corner_radius(rad).paint_at(ui, r);
					ui.painter().rect_stroke(r, rad, Stroke::new(5.0_f32, p.div), StrokeKind::Outside);
				}
			}
			None => {
				let rr = area.shrink(1.0);
				for w in [rr.left_top(), rr.right_top(), rr.right_bottom(), rr.left_bottom(), rr.left_top()].windows(2) {
					pt.extend(egui::Shape::dashed_line(&[w[0], w[1]], Stroke::new(1.0_f32, p.div2), 6.0, 4.0));
				}
				pt.text(area.center(), Align2::CENTER_CENTER, format!("Enemy model\n(picture: Enemies\\{}\\{}.png next to the program)", self.game.map_or("", sky_folder), m.id), f_body(14.0), p.muted);
			}
		}
	}

	/// Achievements, like the game's Reward screen: tabs "In progress / Completed / Claimed", the section bar
	/// ("Handbook ... Reward"), rows: check box, name, reward icon and name with its count, a "counter / goal" bar;
	/// the condition of the selected one at the bottom. The enemy journal is on the Enemies tab.
	///
	/// «Достижения» — как экран Reward игры: вкладки «В процессе / Выполнено / Забрано», полоса раздела
	/// («Handbook … Reward»), строки: квадрат-отметка, название, значок и название награды с числом, полоса
	/// «счётчик / цель»; внизу — условие выбранного. Журнал врагов — через «Враги».
	fn achievements(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
		let g = self.profile();
		let p = self.pal;
		let atlas = self.atlas(ctx);
		let Some(d) = self.loaded.as_ref().map(|l| &l.data) else { return };
		let state = |id: usize| match ls::ach_state(g, d, id) {
			0 => 0usize,
			3 => 2,
			_ => 1,
		};
		let cell = |c: u32| atlas.as_ref().filter(|_| c != 0).map(|t| (t.id(), atlas_uv(t, c)));
		let shown = |a: &ls::Ach| !a.cat_name.is_empty() && a.cat_name != "None";
		let counts: Vec<usize> = (0..3).map(|k| self.achs.iter().filter(|a| shown(a) && state(a.id) == k).count()).collect();
		let labels = [format!("In Progress  {}", counts[0]), format!("Completed  {}", counts[1]), format!("Claimed  {}", counts[2])];
		let lr: Vec<&str> = labels.iter().map(String::as_str).collect();
		tabs_with_hint(ui, &p, "atabs", &lr, &mut self.ach_tab, "Box: complete / uncheck (right-click a completed one — reward claimed). Slider — condition counter. Rewards for “completed” are claimed in game.");
		ui.add_space(6.0);
		let tab = self.ach_tab.min(2);
		let mut cats: Vec<(u32, String)> = Vec::new();
		for a in self.achs.iter().filter(|a| shown(a) && state(a.id) == tab) {
			if !cats.iter().any(|c| c.0 == a.cat) {
				cats.push((a.cat, a.cat_name.clone()));
			}
		}
		cats.sort_by_key(|c| c.0);
		let mut new_state: Option<(usize, u8)> = None;
		let mut new_counter: Option<(u32, u32)> = None;
		let mut fold: Option<String> = None;
		let list_h = ui.available_height().max(100.0);
		egui::ScrollArea::vertical().id_salt(("achs", tab)).max_height(list_h).auto_shrink([false, false]).show(ui, |ui| {
			if cats.is_empty() {
				ui.label(egui::RichText::new("Nothing here.").font(f_body(13.0)).color(p.muted));
			}
			for (cid, cname) in &cats {
				let key = format!("ach:{}:{cid}", if g.game == Sky::First { 1 } else { 2 });
				let open = !self.collapsed.contains(&key);
				let idx: Vec<usize> = (0..self.achs.len()).filter(|&i| self.achs[i].cat == *cid && shown(&self.achs[i]) && state(self.achs[i].id) == tab).collect();
				if ach_head(ui, &p, open, cname, idx.len()) {
					fold = Some(key);
				}
				ui.add_space(6.0);
				if !open {
					continue;
				}
				for i in idx {
					let a = &self.achs[i];
					let st = state(a.id);
					let rewards: Vec<(Option<Cell>, String, u32)> = a
						.rewards
						.iter()
						.map(|&(id, n)| {
							self.item_of.get(&id).map_or((None, format!("#{id}"), n), |&k| (cell(self.items[k].icon), self.items[k].name.clone(), n))
						})
						.collect();
					let tip = match st {
						0 if a.kind == ls::MONS_TYPE => "completed by logging enemies on the Enemies tab",
						0 => "mark completed (claim the reward in game)",
						1 => "uncheck (right click — reward claimed)",
						_ => "back to Completed",
					};
					let reward_tip = |ui: &mut egui::Ui, j: usize| {
						if let Some(&k) = a.rewards.get(j).and_then(|(id, _)| self.item_of.get(id)) {
							item_tip(ui, &p, &self.items[k], &atlas);
						}
					};
					let act = ach_row(ui, &p, &AchRow { id: egui::Id::new(("ach", a.id, tab)), done: st > 0, name: &a.name, rewards: &rewards, counter: ls::ach_counter(g, d, a.kind).map(|c| (c, a.goal)), slider: a.kind != ls::MONS_TYPE && a.kind != fish::ACH_TYPE && st == 0, tip, check: None, reward_tip: Some(&reward_tip) });
					if act.clicked && !(st == 0 && a.kind == ls::MONS_TYPE) {
						new_state = Some((i, [1u8, 0, 1][st]));
					}
					if act.secondary && st == 1 {
						new_state = Some((i, 3));
					}
					if let Some(v) = act.counter {
						new_counter = Some((a.kind, v));
					}
					ui.add_space(5.0);
				}
				ui.add_space(8.0);
			}
		}).middle_scroll(ui);
		if let Some(key) = fold {
			if !self.collapsed.remove(&key) {
				self.collapsed.insert(key);
			}
			let mut v: Vec<&str> = self.collapsed.iter().filter(|k| k.starts_with("ach:")).map(String::as_str).collect();
			v.sort_unstable();
			let v = v.join(",");
			self.settings.set("ach_folded", &v);
			self.save_settings();
		}
		let Some(d) = self.loaded.as_mut().map(|l| &mut l.data) else { return };
		if let Some((kind, c)) = new_counter {
			ls::set_ach_counter(g, d, kind, c);
			let mut got = 0;
			for a in self.achs.iter().filter(|a| a.kind == kind && c >= a.goal) {
				if ls::ach_state(g, d, a.id) == 0 {
					ls::set_ach_state(g, d, a.id, 1);
					got += 1;
				}
			}
			self.status = (if got > 0 { format!("Condition counter: {c}; achievements completed: {got} — claim the rewards in game") } else { format!("Condition counter: {c}") }, false);
		}
		if let Some((i, v)) = new_state {
			let a = &self.achs[i];
			ls::set_ach_state(g, d, a.id, v);
			if v != 0 && let Some(c) = ls::ach_counter(g, d, a.kind) && c < a.goal {
				ls::set_ach_counter(g, d, a.kind, a.goal);
			}
			self.status = (format!("“{}”: {}", a.name, ["not completed", "completed — claim the reward in game", "", "claimed"][v as usize]), false);
		}
	}

	fn inventory(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
		let p = self.pal;
		let g = self.profile();
		let atlas = self.atlas(ctx);
		let labels: Vec<&str> = ITEM_TABS.iter().map(|t| t.1).chain(["DLC"]).collect();
		let mut r = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_size(ui.max_rect().min, Vec2::new(ui.max_rect().width(), 32.0))));
		segmented(&mut r, &p, "itab", &labels, &mut self.item_tab, None, 32.0, 5, f_body(12.0), &[]);
		ui.add_space(42.0);
		ui.horizontal(|ui| {
			search_box(ui, &p, "item_search", &mut self.search, "Search by name", 260.0, 28.0, p.surface);
			extra::watch(ui.ctx(), &mut self.search);
			ui.add_space(12.0);
			checkbox(ui, &p, &mut self.owned_only, "In inventory", 16.0, f_body(13.0));
		});
		ui.add_space(6.0);
		if self.item_tab >= ITEM_TABS.len() {
			self.dlc_tab(ui, atlas);
			return;
		}
		let tab = ITEM_TABS[self.item_tab].0;
		let q = self.search.trim().to_lowercase();
		let owned_only = self.owned_only;
		let Some(d) = self.loaded.as_mut().map(|l| &mut l.data) else { return };
		let max = if tab == 9 { 1 } else { 99 };
		let show_service = self.show_service;
		let mut list: Vec<&Item> = self.items.iter().filter(|it| it.tab == tab && it.id <= g.item_max_id && (show_service || !it.service()) && (q.is_empty() || it.name.to_lowercase().contains(&q)) && (!owned_only || ls::item_count(g, d, it.id) > 0)).collect();
		let kinds = &self.kinds;
		let kind_rank = |k: u32| kinds.iter().position(|x| x.0 == k).unwrap_or(usize::MAX);
		if tab == 4 {
			list.sort_by_key(|it| (ls::class_of_icon(it.icon).unwrap_or(u32::MAX), it.id));
		} else {
			list.sort_by_key(|it| (kind_rank(it.kind), it.id));
		}
		let grouped = true;
		let mut groups: Vec<(String, String, u32, Vec<&Item>)> = Vec::new();
		for it in list {
			let (key, title, icon) = if tab == 4 {
				let class = ls::class_of_icon(it.icon).map(|c| ls::own_class_owner(c).and_then(ls::weapon_class).unwrap_or(c));
				match class {
					Some(c) => {
						let who: Vec<&str> = g.records.iter().filter(|r| ls::weapon_class(r.1) == Some(c) || ls::own_class_owner(c) == Some(r.1)).map(|r| ls::who(r.1)).collect();
						let title = if who.is_empty() { "Other weapons".to_string() } else { who.join(", ") };
						(format!("w{c}"), title, CELL_WEAPON + c)
					}
					None => ("w-".to_string(), "Other weapons".to_string(), it.icon),
				}
			} else {
				let title = kinds.iter().find(|x| x.0 == it.kind).map_or_else(|| format!("Kind {}", it.kind), |x| x.1.clone());
				let icon = if tab == 7 { it.icon } else { 0 };
				(format!("k{}", it.kind), title, icon)
			};
			match groups.iter_mut().find(|gr| gr.0 == key) {
				Some(gr) => gr.3.push(it),
				None => groups.push((key, title, icon, vec![it])),
			}
		}
		let set_all = set_all_buttons(ui, &p, if max == 1 { &[0, 1] } else { &[0, 1, ALL_MAX] }, !groups.is_empty());
		if let Some(n) = set_all {
			for gr in &groups {
				for it in &gr.3 {
					let v = set_all_value(n, max, ls::item_count(g, d, it.id));
					ls::set_item_count(g, d, it.id, v);
				}
			}
		}
		ui.add_space(6.0);
		let cols = ((ui.available_width() / 170.0).floor() as usize).clamp(1, 6);
		let cell_w = ui.available_width() / cols as f32;
		let item = |ui: &mut egui::Ui, d: &mut Vec<u8>, it: &Item| {
			let (rect, _) = ui.allocate_exact_size(Vec2::new(cell_w - 8.0, 30.0), Sense::hover());
			let fill = if p.dark { p.surface } else { Color32::from_black_alpha(14) };
			ui.painter().rect_filled(rect, 5, fill);
			let field = Rect::from_min_max(Pos2::new(rect.max.x - 46.0, rect.min.y), rect.max).shrink(1.0);
			let mut n = ls::item_count(g, d, it.id);
			let mut fc = ui.new_child(egui::UiBuilder::new().max_rect(field));
			{
				fc.style_mut().visuals.selection.stroke = Stroke::NONE;
				let v = &mut fc.style_mut().visuals.widgets;
				for w in [&mut v.inactive, &mut v.hovered, &mut v.active, &mut v.open] {
					w.bg_stroke = Stroke::NONE;
					w.corner_radius = egui::CornerRadius { nw: 0, sw: 0, ne: 5, se: 5 };
					w.expansion = 0.0;
				}
			}
			if fc.add_sized(field.size(), egui::DragValue::new(&mut n).clamp_existing_to_range(false).range(0..=max).speed(0.0)).on_hover_cursor(egui::CursorIcon::Text).changed() {
				ls::set_item_count(g, d, it.id, n);
			}
			ui.painter().line_segment([Pos2::new(field.min.x, rect.min.y), Pos2::new(field.min.x, rect.max.y)], Stroke::new(1.0_f32, p.div));
			ui.painter().rect_stroke(rect, 5, Stroke::new(1.0_f32, p.div), StrokeKind::Inside);
			let inner = rect.shrink2(Vec2::new(6.0, 0.0));
			let icon_r = Rect::from_min_size(Pos2::new(inner.min.x, inner.center().y - 12.0), Vec2::splat(24.0));
			if let Some(t) = &atlas
				&& it.icon != 0
			{
				egui::Image::new(t).uv(atlas_uv(t, it.icon)).paint_at(ui, icon_r);
			}
			let name_r = Rect::from_min_max(Pos2::new(icon_r.max.x + 8.0, inner.min.y), Pos2::new(field.min.x - 8.0, inner.max.y));
			let mut nc = ui.new_child(egui::UiBuilder::new().max_rect(name_r).layout(egui::Layout::left_to_right(egui::Align::Center)));
			let r = nc.add(egui::Label::new(egui::RichText::new(&it.name).font(f_num(13.5)).color(p.text)).truncate().sense(Sense::click()));
			click_tip(&nc, &r, ("item", it.id), |ui| item_tip(ui, &p, it, &atlas));
		};
		let headers = grouped && groups.len() > 1;
		egui::ScrollArea::vertical().id_salt(("items", self.item_tab)).auto_shrink([false, false]).show(ui, |ui| {
			for (key, title, gicon, its) in &groups {
				let open = !headers || !self.collapsed.contains(key);
				if headers {
					ui.add_space(4.0);
					ui.horizontal(|ui| {
						if *gicon != 0 {
							atlas_cell(ui, &atlas, *gicon, 22.0);
						}
						let r = section_head(ui, &p, open, title, its.len());
						if r.clicked() {
							if open {
								self.collapsed.insert(key.clone());
							} else {
								self.collapsed.remove(key);
							}
						}
					});
				}
				if open {
					let gap = ui.spacing().item_spacing;
					ui.spacing_mut().item_spacing = Vec2::new(8.0, 4.0);
					for row in its.chunks(cols) {
						ui.horizontal(|ui| {
							for it in row {
								item(ui, d, it);
							}
						});
					}
					ui.spacing_mut().item_spacing = gap;
				}
			}
		}).middle_scroll(ui);
		if groups.is_empty() {
			ui.label(egui::RichText::new(if owned_only { "Nothing in this section (uncheck “In inventory” to add items)" } else { "Nothing found" }).font(f_body(13.0)).color(p.muted));
		}
	}
}

impl eframe::App for App {
	fn update(&mut self, ctx: &egui::Context, _f: &mut eframe::Frame) {
		relive(&mut self.status.0, &mut self.status_live);
		fit_min_size(ctx, [1000.0, 620.0]);
		theme_frame(ctx, &mut self.pal);
		let p = self.pal;
		let slot = self.cur.and_then(|i| self.slots.get(i)).filter(|_| self.loaded.is_some()).map_or(String::new(), |s| format!(" — {}", slot_label(self.game, s.num)));
		let t = match self.picked {
			Some(i) if self.game.is_some() => format!("{} — {}{slot}", title(), cards()[i].title),
			_ => title().into(),
		};
		if t != self.shown_title {
			ctx.send_viewport_cmd(egui::ViewportCommand::Title(t.clone()));
			self.shown_title = t;
		}
		self.global_input(ctx);
		data_warning(ctx, &p);
		egui::CentralPanel::default().frame(egui::Frame::new().fill(p.bg)).show(ctx, |ui| {
			if self.game.is_none() {
				self.picker(ui, ctx);
			} else {
				self.editor(ui, ctx);
			}
		});
		self.windows(ctx);
		if let Some(s) = self.slot_pick.as_mut()
			&& let Some(r) = slot_pick_window(ctx, &p, s, "The previous save is first copied to the «Backups» folder next to the program.")
		{
			self.slot_pick = None;
			if let Some(n) = r {
				self.do_save(Some(n - 2));
			}
		}
		match show_dialog(ctx, &p, "Liberl Save Editor", &mut self.dialog) {
			Some(Act::SaveHere) => self.do_save(None),
			Some(Act::Open(i)) => self.open_slot(i),
			Some(Act::PickGame) => self.back_to_game_pick(),
			Some(Act::Close) => {
				self.allow_close = true;
				ctx.send_viewport_cmd(egui::ViewportCommand::Close);
			}
			None => {}
		}
	}
	fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
		self.save_settings();
	}
}

fn cli_slug(s: &str) -> String {
	let mut o = String::new();
	for c in s.to_lowercase().chars() {
		if c.is_alphanumeric() {
			o.push(c);
		} else if !o.ends_with('_') {
			o.push('_');
		}
	}
	o.trim_matches('_').to_string()
}

fn cli_title(t: &str) -> Option<Sky> {
	match t.to_lowercase().replace(['-', ' ', '_'], "").as_str() {
		"sky1" | "sky1st" | "1st" | "first" | "sky" => Some(Sky::First),
		"sky2" | "sky2nd" | "2nd" | "second" => Some(Sky::Second),
		_ => None,
	}
}

/// The game's title: the folder of its backup copies in "Backups".
///
/// Название игры — папка резервных копий в «Backups».
fn game_title(g: Option<Sky>) -> &'static str {
	match g {
		Some(Sky::First) => "Trails in the Sky 1st Chapter",
		Some(Sky::Second) => "Trails in the Sky 2nd Chapter",
		None => "Trails in the Sky",
	}
}

/// The game by the slot's file: user.dat: 1st Chapter, savedata: 2nd Chapter.
///
/// Игра по файлу слота: user.dat — 1st Chapter, savedata — 2nd Chapter.
fn cli_game_of(slot: &Path) -> Option<Sky> {
	[Sky::First, Sky::Second].into_iter().find(|&g| ls::save_file(g, slot).is_file())
}

/// The window's fields by tab: General (bracer notebook), Party, Items (with DLC), Enemies, Achievements, Fishing (2nd).
///
/// Поля окна по вкладкам: General (блокнот брейсера), Party, Items (с DLC), Enemies, Achievements, Fishing (2nd).
fn cli_fields(game: Sky) -> Vec<save_cli::Field> {
	use save_cli::{Field, hms, join, list_u32, num, parse_hms, yes, yn};
	use std::rc::Rc;
	let g = ls::profile(game);
	let items = items_of(game);
	let mons = Rc::new(ls::mons(table(game, "mons")));
	let achs = Rc::new(ls::achs(table(game, "ach")));
	let dlcs = dlcs_of(game);
	let item_name = |id: usize| items.iter().find(|x| x.id == id).map(|x| x.name.clone()).unwrap_or_else(|| format!("#{id}"));
	let mut v = Vec::new();
	const GEN: &str = "General";
	v.push(Field::ro(GEN, "requests", "Requests (completed)", move |d| ls::requests_done(g, d).to_string()));
	v.push(Field::ro(GEN, "rank", "Rank (by BP)", move |d| { let bp = ls::total_bp(g, d); g.ranks.iter().rposition(|r| bp >= r.1).map_or("-".to_string(), |i| g.ranks[i].0.to_string()) }));
	v.push(Field::rw(GEN, "bp", "Total BP (the game adds it up from completed quests; can be changed only if there are completed quests)", move |d| ls::total_bp(g, d).to_string(), move |d, s| {
		if !ls::any_quest_done(g, d) {
			return Err("no completed quests — the window doesn't let you change BP".into());
		}
		let top = g.ranks.last().map_or(99_999, |r| r.1).max(ls::total_bp(g, d));
		ls::set_total_bp(g, d, num(s, 0, top as u64)? as u32);
		Ok(())
	}));
	for (label, o) in [("Battle Victories", g.victories), ("Enemies Defeated", g.enemies)] {
		v.push(Field::rw(GEN, cli_slug(label), format!("{label} (0…999999)"), move |d| ls::var(d, o).to_string(), move |d, s| {
			ls::set_var(d, o, num(s, 0, 999_999)? as u32);
			Ok(())
		}));
	}
	let mira = g.mira();
	v.push(Field::rw(GEN, "mira", "Mira (0…99999999)", move |d| ls::u32_at(d, mira).to_string(), move |d, s| {
		ls::set_u32(d, mira, num(s, 0, 99_999_999)? as u32);
		Ok(())
	}));
	if let Some(o) = g.medals() {
		v.push(Field::rw(GEN, "medals", "Medals (0…99999999)", move |d| ls::u32_at(d, o).to_string(), move |d, s| {
			ls::set_u32(d, o, num(s, 0, 99_999_999)? as u32);
			Ok(())
		}));
	}
	let diffs: Vec<(u32, &'static str)> = g.difficulties.iter().enumerate().map(|(k, t)| (k as u32, *t)).collect();
	v.push(Field::rw(GEN, "difficulty", format!("Difficulty ({})", g.difficulties.join(", ")), move |d| g.difficulties.get(ls::var(d, g.difficulty) as usize).copied().unwrap_or("?").to_string(), move |d, s| {
		ls::set_var(d, g.difficulty, save_cli::pick(s, &diffs)?);
		Ok(())
	}));
	let at = g.playtime();
	v.push(Field::rw(GEN, "ng_plus", "New Game+ (1 / 0); doesn't change the enemies' level", move |d| yn(ls::ng_plus(g, d)), move |d, s| {
		ls::set_ng_plus(g, d, yes(s)?);
		Ok(())
	}));
	v.push(Field::rw(GEN, "playtime", "Play time, H:MM:SS (up to 9999:59:59)", move |d| hms(f64::from_le_bytes(d[at..at + 8].try_into().unwrap()).max(0.0) as u64), move |d, s| {
		let old = f64::from_le_bytes(d[at..at + 8].try_into().unwrap()).max(0.0);
		let v = parse_hms(s, 9_999)? as f64 + (old - old.trunc());
		d[at..at + 8].copy_from_slice(&v.to_le_bytes());
		Ok(())
	}));
	for (k, nm) in SEPITH.iter().enumerate() {
		let o = g.sepith() + k * 4;
		v.push(Field::rw(GEN, if k < 7 { format!("sepith.{}", cli_slug(nm)) } else { "sepith.mass".into() }, format!("{nm} (0…99999)"), move |d| ls::u32_at(d, o).to_string(), move |d, s| {
			ls::set_u32(d, o, num(s, 0, 99_999)? as u32);
			Ok(())
		}));
	}
	const PARTY: &str = "Party";
	let can: Vec<String> = g.cast.iter().map(|&t| format!("{t} {}", who_name(g, t))).collect();
	v.push(Field::rw(PARTY, "lineup", format!("party in order, comma-separated numbers (the first {} are in battle, {} at most); can be: {}", ls::LINEUP_ACTIVE, ls::LINEUP_MAX, can.join(", ")), move |d| join(&ls::lineup(g, d)), move |d, s| {
		let ids = list_u32(s)?;
		let cur = ls::lineup(g, d);
		if ids.is_empty() || ids.len() > ls::LINEUP_MAX {
			return Err(format!("from 1 to {} numbers are needed", ls::LINEUP_MAX));
		}
		for (k, &t) in ids.iter().enumerate() {
			if ids[..k].contains(&t) {
				return Err(format!("{t} is listed twice"));
			}
			if !cur.contains(&t) && !g.cast.contains(&t) {
				return Err(format!("{t} — the window doesn't let you add this character"));
			}
		}
		let unjoined: Vec<u32> = ls::all_records(g).filter(|&(r, t)| ids.contains(&t) && !cur.contains(&t) && ls::u32_at(d, ls::rec_at(g, r)) == 0).map(|r| r.1).collect();
		ls::set_lineup(g, d, &ids);
		let lv = ls::u32_at(d, ls::rec_at(g, 0)).max(1);
		for t in unjoined {
			ls::join(g, d, t, lv);
		}
		Ok(())
	}));
	for (r, t) in ls::all_records(g) {
		v.push(Field::ro(PARTY, format!("char.{t}.level"), format!("{}: LV (0 — hasn't joined yet)", who_name(g, t)), move |d| ls::u32_at(d, ls::rec_at(g, r)).to_string()));
	}
	const ITEMS: &str = "Items";
	let mut tabs: Vec<(String, Vec<(usize, u32)>)> = ITEM_TABS.iter().map(|t| (cli_slug(t.1), Vec::new())).collect();
	let mut all: Vec<(usize, u32)> = Vec::new();
	for it in items.iter().filter(|it| !it.service()) {
		let (id, max) = (it.id, if it.tab == 9 { 1 } else { 99 });
		if let Some(k) = ITEM_TABS.iter().position(|t| t.0 == it.tab) {
			tabs[k].1.push((id, max));
			all.push((id, max));
		}
		v.push(Field::rw(ITEMS, format!("item.{id}"), format!("{} (0…{max})", it.name), move |d| ls::item_count(g, d, id).to_string(), move |d, s| {
			ls::set_item_count(g, d, id, num(s, 0, max as u64)? as u32);
			Ok(())
		}));
	}
	for (t, ids) in std::iter::once(("all".to_string(), all)).chain(tabs) {
		let key = if t == "all" { "items.all".to_string() } else { format!("items.{t}.all") };
		v.push(Field::act(ITEMS, key, format!("“All N” — {} (a number or max — each item's limit)", if t == "all" { "all items".to_string() } else { format!("the {t} tab") }), move |d, s| {
			let n = all_value(s, 99)?;
			for &(id, max) in &ids {
				let v = set_all_value(n, max, ls::item_count(g, d, id));
				ls::set_item_count(g, d, id, v);
			}
			Ok(())
		}));
	}
	for pk in &dlcs {
		let (id, items, items2) = (pk.id, pk.items.clone(), pk.items.clone());
		v.push(Field::rw(ITEMS, format!("dlc.{id}"), format!("DLC: {} (1 — received, 0 — not)", pk.name), move |d| yn(ls::dlc_received(g, d, id, &items)), move |d, s| {
			ls::set_dlc(g, d, id, &items2, yes(s)?);
			Ok(())
		}));
	}
	const EN: &str = "Enemies";
	let log = {
		let (mons, achs) = (mons.clone(), achs.clone());
		Rc::new(move |d: &mut Vec<u8>, which: &[usize], on: bool| {
			let ng = ls::ng_plus_guess(g, d, &mons);
			let before = ls::mons_logged_count(g, d, &mons);
			for &i in which {
				ls::set_mon_logged(g, d, &mons[i], on, ng);
			}
			ls::sync_mons_achs(g, d, &mons, &achs, before);
		})
	};
	for (i, m) in mons.iter().enumerate() {
		let (id, f) = (m.id, log.clone());
		v.push(Field::rw(EN, format!("enemy.{id}"), format!("{} — {} (1 — logged, 0 — not){}", m.name, m.group_name, if m.logs { "" } else { "; the game doesn't count it" }), move |d| yn(ls::mon_logged(g, d, id)), move |d, s| {
			f(d, &[i], yes(s)?);
			Ok(())
		}));
	}
	{
		let (f, list) = (log.clone(), mons.iter().enumerate().filter(|(_, m)| m.logs).map(|(i, _)| i).collect::<Vec<_>>());
		v.push(Field::act(EN, "enemies.all", "“Log all” = 1 / “Clear all” = 0", move |d, s| {
			f(d, &list, yes(s)?);
			Ok(())
		}));
	}
	const ACH: &str = "Achievements";
	for a in achs.iter() {
		let (id, kind, goal) = (a.id, a.kind, a.goal);
		v.push(Field::rw(ACH, format!("ach.{id}"), format!("{} (0 — not completed, 1 — completed, 3 — claimed)", a.name), move |d| ls::ach_state(g, d, id).to_string(), move |d, s| {
			let st = num(s, 0, 3)? as u8;
			if st == 2 {
				return Err("0, 1 or 3 is needed".into());
			}
			ls::set_ach_state(g, d, id, st);
			if st != 0 && let Some(c) = ls::ach_counter(g, d, kind) && c < goal {
				ls::set_ach_counter(g, d, kind, goal);
			}
			Ok(())
		}));
	}
	let mut kinds: Vec<u32> = achs.iter().map(|a| a.kind).collect();
	kinds.sort_unstable();
	kinds.dedup();
	for kind in kinds {
		let achs = achs.clone();
		v.push(Field::rw(ACH, format!("counter.{kind}"), "the condition's counter (once it reaches the goal the achievement is completed, as in the window)", move |d| ls::ach_counter(g, d, kind).map_or("—".into(), |c| c.to_string()), move |d, s| {
			if ls::ach_counter(g, d, kind).is_none() {
				return Err("this condition has no counter".into());
			}
			let c = num(s, 0, 9_999_999)? as u32;
			ls::set_ach_counter(g, d, kind, c);
			for a in achs.iter().filter(|a| a.kind == kind && c >= a.goal) {
				if ls::ach_state(g, d, a.id) == 0 {
					ls::set_ach_state(g, d, a.id, 1);
				}
			}
			Ok(())
		}));
	}
	if fish::has_fishing(g) {
		const FISH: &str = "Fishing";
		let (fishes, rods) = fish::table(table(Sky::Second, "fish"));
		let fishes = Rc::new(fishes);
		let edit = {
			let (fishes, achs) = (fishes.clone(), achs.clone());
			Rc::new(move |d: &mut Vec<u8>, f: &dyn Fn(&mut Vec<u8>)| {
				let types = fish::types(d, &fishes);
				f(d);
				fish::sync_achs(g, d, &fishes, &achs, types);
			})
		};
		for (i, x) in fishes.iter().enumerate() {
			let nm = item_name(x.item);
			let (fi, e) = (fishes.clone(), edit.clone());
			v.push(Field::rw(FISH, format!("fish.{i}.caught"), format!("{nm} (1 — caught, 0 — not)"), move |d| yn(fish::rec(d, i).caught > 0), move |d, s| {
				let on = yes(s)?;
				e(d, &|d| fish::mark(d, i, &fi[i], on));
				Ok(())
			}));
			let (fi, e) = (fishes.clone(), edit.clone());
			v.push(Field::rw(FISH, format!("fish.{i}.rank_a"), format!("{nm}: rank A (1 — yes, 0 — no)"), move |d| yn(fish::rec(d, i).rank_a), move |d, s| {
				let on = yes(s)?;
				e(d, &|d| fish::set_rank_a(d, i, &fi[i], on));
				Ok(())
			}));
			let (fi, e) = (fishes.clone(), edit.clone());
			v.push(Field::rw(FISH, format!("fish.{i}.record"), format!("{nm}: record ({:.1}…{:.1})", x.min, x.max), move |d| format!("{:.1}", fish::rec(d, i).record), move |d, s| {
				let r0 = fish::rec(d, i);
				let r: f32 = s.trim().replace(',', ".").parse().map_err(|_| format!("“{s}” — a number is needed"))?;
				let n = r0.caught.max(u32::from(r > 0.0));
				e(d, &|d| fish::set(d, i, &fi[i], n, r));
				Ok(())
			}));
			let (fi, e) = (fishes.clone(), edit.clone());
			v.push(Field::rw(FISH, format!("fish.{i}.count"), format!("{nm}: times caught (0 — not caught)"), move |d| fish::rec(d, i).caught.to_string(), move |d, s| {
				let r0 = fish::rec(d, i);
				let n = num(s, 0, 9_999)? as u32;
				e(d, &|d| fish::set(d, i, &fi[i], n, r0.record));
				Ok(())
			}));
		}
		for r in &rods {
			let (id, e) = (r.item, edit.clone());
			v.push(Field::rw(FISH, format!("rod.{id}"), format!("rod {} (1 — yes, 0 — no)", item_name(id)), move |d| yn(fish::has_rod(g, d, id)), move |d, s| {
				let on = yes(s)?;
				e(d, &|d| fish::set_rod(g, d, id, on));
				Ok(())
			}));
		}
		let (fi, e, n) = (fishes.clone(), edit.clone(), fishes.len());
		v.push(Field::act(FISH, "fish.all", "all fish: 1 — catch, 0 — remove", move |d, s| {
			let on = yes(s)?;
			e(d, &|d| (0..n).for_each(|i| fish::mark(d, i, &fi[i], on)));
			Ok(())
		}));
	}
	v
}

fn cli_editor(args: &[String]) -> Option<i32> {
	let slot_dir = |p: &Path| if p.is_dir() { p.to_path_buf() } else { p.parent().map(Path::to_path_buf).unwrap_or_default() };
	let slot_file = |p: &Path| p.file_name().is_some_and(|n| n.eq_ignore_ascii_case("user.dat") || n.eq_ignore_ascii_case("savedata"));
	let game_for = move |p: &Path, title: Option<&str>| -> Result<Sky, String> {
		if p.is_file() && !slot_file(p) {
			return Err(format!("{} is not a slot: a saveNNN folder or its user.dat (1st Chapter) / savedata (2nd Chapter) is needed", p.display()));
		}
		match title {
			Some(t) => cli_title(t).ok_or_else(|| format!("--title {t}: sky1 or sky2 is needed")),
			None => cli_game_of(&slot_dir(p)).ok_or_else(|| "no user.dat (1st Chapter) or savedata (2nd Chapter) in the slot folder".to_string()),
		}
	};
	let open = |path: &Path, title: Option<&str>| -> Result<save_cli::Slot, String> {
		let game = game_for(path, title)?;
		let g = ls::profile(game);
		let l = ls::read(g, &slot_dir(path))?;
		let (t, sub, time) = ls::slot_info(game, &slot_dir(path)).unwrap_or_default();
		let head = vec![format!("{t} · {sub} · {time} · party {}", save_cli::join(&ls::lineup(g, &l.data)))];
		let name = match game {
			Sky::First => "Trails in the Sky 1st Chapter",
			Sky::Second => "Trails in the Sky 2nd Chapter",
		};
		Ok(save_cli::Slot { game: name.into(), data: l.data, head, fields: cli_fields(game) })
	};
	let list = |dir: Option<&Path>, title: Option<&str>| -> Result<Vec<String>, String> {
		let g = title.map(|t| cli_title(t).ok_or_else(|| format!("--title {t}: sky1 or sky2 is needed"))).transpose()?;
		let root = match (dir, g) {
			(Some(d), _) => d.to_path_buf(),
			(None, Some(g)) => PathBuf::from(default_dir(&cards()[if g == Sky::First { 0 } else { 1 }])),
			(None, None) => return Err("a save folder or --title sky1 / sky2 is needed".into()),
		};
		let mut v: Vec<(u32, String)> = Vec::new();
		for e in std::fs::read_dir(&root).map_err(|e| format!("{}: {e}", root.display()))?.flatten() {
			let name = e.file_name().to_string_lossy().to_string();
			let Some(num) = name.strip_prefix("save").and_then(|n| n.parse::<u32>().ok()) else { continue };
			let Some(game) = g.or_else(|| cli_game_of(&e.path())) else { continue };
			if !ls::save_file(game, &e.path()).is_file() {
				continue;
			}
			let (t, sub, time) = ls::slot_info(game, &e.path()).unwrap_or_default();
			v.push((num, format!("{name}\t{time}\t{t}\t{sub}")));
		}
		v.sort();
		Ok(v.into_iter().map(|x| x.1).collect())
	};
	let write = move |from: &Path, to: &Path, d: &[u8], title: Option<&str>| -> Result<String, String> {
		let game = game_for(from, title)?;
		let g = ls::profile(game);
		if !to.is_dir() && to.extension().is_some() && !slot_file(to) {
			return Err(format!("{} is not a slot: a saveNNN folder or its user.dat / savedata is needed", to.display()));
		}
		let (src, target) = (slot_dir(from), if to.is_dir() || to.extension().is_none() && !slot_file(to) { to.to_path_buf() } else { slot_dir(to) });
		let backup = if target.exists() { App::backup(Some(game), &target).map_err(|e| format!("the backup copy could not be made — nothing was written: {e}"))?.display().to_string() } else { String::new() };
		std::fs::create_dir_all(&target).map_err(|e| e.to_string())?;
		let mut l = ls::read(g, &src)?;
		l.data = d.to_vec();
		ls::write(g, &target, &mut l)?;
		if target != src {
			let main = ls::save_file(game, &target);
			for e in std::fs::read_dir(&src).map_err(|e| e.to_string())?.flatten() {
				let dst = target.join(e.file_name());
				if e.path().is_file() && dst != main {
					std::fs::copy(e.path(), &dst).map_err(|x| format!("{}: {x}", e.path().display()))?;
				}
			}
		}
		Ok(backup)
	};
	let ed = save_cli::Editor { prog: "Liberl-SaveEditor", games: "Trails in the Sky 1st Chapter and 2nd Chapter", titles: "sky1, sky2", open: &open, list: &list, write: &write };
	save_cli::run(&ed, args)
}

fn main() {
	kiseki_tool::crash::install("Liberl-SaveEditor", env!("VER_LIBERLSAVEEDITOR"));
	let args: Vec<String> = std::env::args().skip(1).collect();
	if !args.is_empty() {
		cli_common::attach_console();
		if let Some(code) = cli_editor(&args) {
			std::process::exit(code);
		}
		eprintln!("unknown command {}\n", args[0]);
		cli_editor(&["help".to_string()]);
		std::process::exit(2);
	}
	let opts = eframe::NativeOptions {
		viewport: egui::ViewportBuilder::default().with_title(TITLE).with_inner_size([1360.0, 820.0]).with_min_inner_size([1000.0, 620.0]).with_icon(liberl_icon()),
		centered: true,
		..Default::default()
	};
	let _ = eframe::run_native(TITLE, opts, Box::new(|cc| Ok(Box::new(App::new(cc)))));
}

/// Window icon (the same as the exe's: icons/liberl_save.ico).
///
/// Значок окна (тот же, что у exe: icons/liberl_save.ico).
fn liberl_icon() -> egui::IconData {
	match image::load_from_memory(include_bytes!("icons/liberl_save.png")) {
		Ok(im) => {
			let im = im.to_rgba8();
			egui::IconData { width: im.width(), height: im.height(), rgba: im.into_raw() }
		}
		Err(_) => window_icon(),
	}
}

/// Last normal slot: Sky 1st 171, Sky 2nd 161; after it the game has Backup.
///
/// Последний обычный слот: Sky 1st — 171, Sky 2nd — 161; дальше у игры Backup.
fn last_slot(g: Option<Sky>) -> u32 {
	if g == Some(Sky::Second) { 161 } else { 171 }
}

/// Caption of a saveNNN folder as in the game's Load window (checked against the game's screen, "1 / 175"):
/// save000... are the slots from the 2nd one (folder + 2); the one after the last normal slot is the autosave (first in the
/// game's list), then Backup (slots 172-175 in Sky 1st, 162-170 in Sky 2nd); Clear Data is a separate list (Sky 1st save180+,
/// Sky 2nd save170+).
///
/// Подпись папки saveNNN, как в окне «Load» игры (сверено с экраном игры, «1 / 175»):
/// save000… — слоты со 2-го (папка + 2), следующая за последним обычным — автосохранение (в игре первое в списке),
/// дальше Backup (слоты 172–175 у Sky 1st, 162–170 у Sky 2nd), Clear Data — отдельный список (Sky 1st save180+,
/// Sky 2nd save170+).
fn slot_label(g: Option<Sky>, num: u32) -> String {
	let last = last_slot(g);
	let auto = last - 1;
	let (backup_end, clear) = if g == Some(Sky::Second) { (169, 170) } else { (174, 180) };
	match num {
		n if n + 2 <= last => format!("Slot {}", n + 2),
		n if n == auto => "Autosave".to_string(),
		n if n <= backup_end => format!("Backup · slot {}", n + 1),
		n if n >= clear && n < clear + 20 => format!("Clear Data {}", n - clear + 1),
		n => format!("save{n:03}"),
	}
}
