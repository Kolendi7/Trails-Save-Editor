#![cfg_attr(windows, windows_subsystem = "windows")]
//! Erebonia Save Editor: save editor for Trails of Cold Steel I–IV and Trails into Reverie. The window is like the other save editors': the
//! game selection screen with five covers, then the save folder, the slots on the left and the tabs General (a notebook spread:
//! Student Identification with AP, rank by AP and medals; Combat History; mira, difficulty, sepith, play time), Party (in battle,
//! reserve, can be added), Items (the game's menu tabs, icons, search, "Set all to"), Battle (the enemy journal Note -> Battle:
//! sections, ticks, "Log all / Clear all", the enemy card like the game's Monster Guide, with the numbers of the chosen difficulty by
//! the game's formulas, Record), Fishing (the game's Fishing Book: "caught" ticks, Angler Rank, record, count, points). The Note
//! pages use the game's textures (erebonia_note.rs). Before writing, the slot is copied to "Backups" next to the program. Tips, Ctrl+S,
//! arrows for the next slot, a save file can be dropped onto the window, the slot list updates itself.
//! Command line: `Erebonia-SaveEditor info <save file>` shows what is in the slot (see save_cli.rs).
//!
//! Erebonia Save Editor — редактор сохранений Trails of Cold Steel I–IV и Trails into Reverie. Окно — как у других редакторов: экран
//! выбора игры — пять обложек; дальше папка сохранений, слоты слева, вкладки «Общее» (разворот блокнота: Student Identification —
//! AP, ранг по AP, медали; Combat History; мира, сложность, сепит, время игры), «Отряд» (в бою, запас, можно добавить), «Предметы»
//! (вкладки меню игры, значки, поиск, «Поставить значение»), Battle (журнал врагов Note → Battle: разделы, галки, «Отметить всех /
//! Снять всех», карточка врага как Monster Guide игры — числа на выбранной сложности по формулам игры, Record), Fishing (Fishing
//! Book игры: галки «поймана», Angler Rank, рекорд, сколько поймано, очки). Страницы Note — текстурами игры (erebonia_note.rs).
//! Перед записью — копия слота в «Backups» рядом с программой. Подсказки, Ctrl+S, стрелки — соседний слот, перетаскивание файла
//! сохранения на окно, автообновление списка слотов.
//! Командная строка: `Erebonia-SaveEditor info <файл сохранения>` — что в слоте (см. save_cli.rs).


mod cli_common;
mod save_cli;
mod gui_common;
#[path = "erebonia_note.rs"]
mod note;

use eframe::egui::{self, Align2, Color32, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2};
use gui_common::*;
use kiseki_tool::erebonia::Game;
use kiseki_tool::erebonia::save as es;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};

const TITLE: &str = concat!("Erebonia Save Editor ", env!("VER_EREBONIASAVEEDITOR"), env!("VER_SUFFIX"));
const INI: &str = "EreboniaSaveEditor.ini";

fn title() -> &'static str {
	TITLE
}

/// Games on the selection screen: cover in data.dat (covers/<name>.png), arc, title, colour, game (None: not available yet).
///
/// Игры на экране выбора: обложка в data.dat (covers/<имя>.png), арка, название, цвет, игра (None — пока недоступна).
struct GameCard {
	cover: &'static str,
	arc: &'static str,
	title: &'static str,
	color: Color32,
	game: Option<Game>,
}

/// The five games of the series.
///
/// Пять игр серии.
fn cards() -> [GameCard; 5] {
	[
		GameCard { cover: "cs1", arc: "EREBONIA ARC · I", title: "Trails of Cold Steel", color: Color32::from_rgb(0xD0, 0x4A, 0x45), game: Some(Game::Cs1) },
		GameCard { cover: "cs2", arc: "EREBONIA ARC · II", title: "Trails of Cold Steel II", color: Color32::from_rgb(0x4F, 0x86, 0xD0), game: Some(Game::Cs2) },
		GameCard { cover: "cs3", arc: "EREBONIA ARC · III", title: "Trails of Cold Steel III", color: Color32::from_rgb(0x3F, 0xA6, 0x8E), game: Some(Game::Cs3) },
		GameCard { cover: "cs4", arc: "EREBONIA ARC · IV", title: "Trails of Cold Steel IV", color: Color32::from_rgb(0x95, 0x63, 0xD6), game: Some(Game::Cs4) },
		GameCard { cover: "reverie", arc: "EREBONIA ARC · EPILOGUE", title: "Trails into Reverie", color: Color32::from_rgb(0xD9, 0xA4, 0x41), game: Some(Game::Reverie) },
	]
}

fn card_of(g: Game) -> usize {
	cards().iter().position(|c| c.game == Some(g)).unwrap_or(0)
}

/// Sepith in General: caption and icon cell in the game's icons.png (CS-1, CS-2: 87…93 are the element crystals, 94 is Sepith Mass; CS-3, CS-4 start at 112: `Profile::sepith_cell` + number).
///
/// Сепит на «Общем»: подпись и клетка значка в icons.png игры (CS-1, CS-2: 87…93 — кристаллы стихий, 94 — Sepith Mass; у CS-3,
/// CS-4 — с 112: `Profile::sepith_cell` + номер).
const SEPITH: [(&str, u32); 8] = [("Earth", 0), ("Water", 1), ("Fire", 2), ("Wind", 3), ("Time", 4), ("Space", 5), ("Mirage", 6), ("Sepith Mass", 7)];

/// Cell of the game's icon atlas: 32x32, 16 in a row (CS-1, CS-2); the atlases of CS-3, CS-4 are 1024 wide: 48x48 cells, 21 in a row.
///
/// Клетка атласа значков игры: 32×32, 16 в ряд (CS-1, CS-2); у CS-3, CS-4 атласы игры шириной 1024 — клетки 48×48, 21 в ряд.
fn atlas_uv(t: &egui::TextureHandle, c: u32) -> Rect {
	let [w, h] = t.size();
	let cell = if w >= 1024 { 48 } else { 32 };
	let n = (w / cell).max(1) as u32;
	let (cw, ch) = (cell as f32 / w as f32, cell as f32 / h as f32);
	Rect::from_min_size(Pos2::new((c % n) as f32 * cw, (c / n) as f32 * ch), Vec2::new(cw, ch))
}

fn atlas_cell(ui: &mut egui::Ui, atlas: &Option<egui::TextureHandle>, cell: u32, size: f32) {
	let (r, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
	if let Some(t) = atlas
		&& cell != 0
	{
		egui::Image::new(t).uv(atlas_uv(t, cell)).paint_at(ui, r);
	}
}

/// The game's icon atlas in data.dat: "CS-1/icons.png", "CS-2/icons2.png".
///
/// Атлас значков игры из data.dat: «CS-1/icons.png», «CS-2/icons2.png».
fn load_atlas(ctx: &egui::Context, g: Game, name: &str) -> Option<egui::TextureHandle> {
	let png = kiseki_tool::pack::get(&format!("{}/{name}.png", g.short()))?;
	let img = image::load_from_memory(&png).ok()?.to_rgba8();
	Some(ctx.load_texture(format!("{name}_{}", g.short()), egui::ColorImage::from_rgba_unmultiplied([img.width() as usize, img.height() as usize], img.as_raw()), egui::TextureOptions::LINEAR))
}

/// Item icon: a cell of icons.png or (numbers from 1000) icons2.png; 0: no icon.
///
/// Значок предмета: клетка icons.png или (номер с 1000) icons2.png; 0 — без значка.
fn paint_cell(ui: &egui::Ui, atlas: &Option<egui::TextureHandle>, atlas2: &Option<egui::TextureHandle>, cell: u32, r: Rect) {
	let (t, c) = if cell >= 1000 { (atlas2, cell - 1000) } else { (atlas, cell) };
	if let Some(t) = t
		&& cell != 0
	{
		egui::Image::new(t).uv(atlas_uv(t, c)).paint_at(ui, r);
	}
}

/// Slot caption: "Slot 166", "Autosave 07".
///
/// Подпись слота: «Слот 166», «Автосохранение 07».
fn slot_label(s: &es::Slot) -> String {
	if s.backup {
		format!("Game backup {:02}", s.num - 270)
	} else if s.auto {
		format!("Autosave {:02}", if s.name.starts_with("save") { s.num - 260 } else { s.num })
	} else {
		format!("Slot {}", s.num)
	}
}

#[derive(Clone)]
enum Act {
	SaveHere,
	Open(usize),
	PickGame,
	Close,
}

/// Place of a card in the Party tab of CS-3 / CS-4 / Reverie: zone (0: battle, 1: support, 2: reserve) and number in it, a Guest/Extra seat or "Can be added".
///
/// Место карточки в «Отряде» CS-3 / CS-4 / Reverie: зона (0 — в бою, 1 — поддержка, 2 — запас) и номер в ней, место Guest/Extra или «Можно добавить».
#[derive(Clone, Copy, PartialEq, Debug)]
enum ZPos {
	Zone(usize, usize),
	Extra(usize),
	Avail(usize),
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
		(LPos::Avail(_), 0) if list.len() >= es::LINEUP_ACTIVE => {}
		(LPos::Avail(j), 0 | 1) if list.len() < es::LINEUP_MAX => list.push(have[j]),
		_ => {}
	}
}

/// Caption of a card in "Can be added": a hidden character has ◆.
///
/// Подпись карточки в «Можно добавить»: у спрятанного персонажа — ◆.
fn hidden_tag(tag: &str, hidden: bool) -> String {
	if hidden { format!("{tag} ◆") } else { tag.to_string() }
}

/// The party of CS-3 / CS-4 / Reverie as shown on the screen: zones, "Can be added", Guest/Extra seats; roster: the reserve comes from the marks.
///
/// Показанный отряд CS-3 / CS-4 / Reverie, как на экране: зоны, «Можно добавить», места Guest/Extra; roster — запас по отметкам.
struct Party34<'a> {
	zs: &'a [Vec<u32>; 3],
	have: &'a [u32],
	extra: &'a [u32],
	roster: bool,
}

/// Result of an action with the Guest/Extra seats.
///
/// Чем кончилось действие с местами Guest/Extra.
#[derive(Clone, Copy, PartialEq, Debug)]
enum GuestAct {
	Done,
	Placed(u32),
	NoRoom,
	LastOne,
	OnlyThere(u32),
}

/// A Party action that touches the Guest/Extra seats (CS-4, Reverie): anyone can be placed there, a taken seat swaps the characters. `a` is
/// what is dragged or clicked, `b` is a card or an empty place (0…2: zones, 3: "Can be added", 5: Guest/Extra, 255: click), `sel` is
/// the card selected before. None: an ordinary action, the save is not touched.
///
/// Действие «Отряда», которое касается мест Guest/Extra (CS-4, Reverie): поставить туда можно любого, занятое место меняется людьми.
/// `a` — что тащат или щёлкнули, `b` — карточка или пустое место (0…2 — зоны, 3 — «Можно добавить», 5 — Guest/Extra, 255 — щелчок),
/// `sel` — выбранная раньше карточка. None — обычное действие, сохранение не тронуто.
fn guest_act(g: &es::Profile, d: &mut [u8], l: &Party34, a: ZPos, b: Result<ZPos, u8>, sel: Option<ZPos>) -> Option<GuestAct> {
	let click = b == Err(255);
	let x = if click { sel? } else { a };
	let y = if click { Some(a) } else { b.ok() };
	let zn = if click { None } else { b.err() };
	if Some(x) == y {
		return None;
	}
	let at = |p: ZPos| match p {
		ZPos::Zone(z, i) => l.zs[z].get(i).copied(),
		ZPos::Extra(k) => l.extra.get(k).copied(),
		ZPos::Avail(j) => l.have.get(j).copied(),
	};
	let is_extra = |p: ZPos| matches!(p, ZPos::Extra(_));
	let only = |c: u32| g.extra_only.contains(&c);
	let cx = at(x)?;
	let cy = y.and_then(at);
	let mut zz = l.zs.clone();
	let write = |d: &mut [u8], z: &[Vec<u32>; 3]| g.set_lineup34(d, &z[0], &z[1], &z[2]);
	let put = |d: &mut [u8], c: u32| Some(if g.set_extra(d, c, true) { GuestAct::Placed(c) } else { GuestAct::NoRoom });
	if zn == Some(5) || y.is_some_and(is_extra) && !is_extra(x) {
		if is_extra(x) {
			return Some(GuestAct::Done);
		}
		if let ZPos::Zone(z, i) = x {
			match cy {
				Some(old) if only(old) => return Some(GuestAct::OnlyThere(old)),
				None if z == 0 && zz[0].len() < 2 => return Some(GuestAct::LastOne),
				Some(old) => {
					g.set_extra(d, old, false);
					zz[z][i] = old;
				}
				None => {
					zz[z].remove(i);
				}
			}
			write(d, &zz);
		} else if let Some(old) = cy {
			g.set_extra(d, old, false);
		}
		return put(d, cx);
	}
	if is_extra(x) {
		return match (y, cy, zn) {
			(Some(ZPos::Extra(_)), ..) => Some(GuestAct::Done),
			(Some(ZPos::Zone(..)), ..) if only(cx) => Some(GuestAct::OnlyThere(cx)),
			(Some(ZPos::Zone(z, i)), Some(old), _) => {
				g.set_extra(d, cx, false);
				zz[z][i] = cx;
				write(d, &zz);
				put(d, old)
			}
			(Some(ZPos::Avail(_)), Some(c), _) => {
				g.set_extra(d, cx, false);
				put(d, c)
			}
			(None, _, Some(3)) => {
				g.set_extra(d, cx, false);
				Some(GuestAct::Done)
			}
			(None, ..) if only(cx) => Some(GuestAct::OnlyThere(cx)),
			(None, _, Some(z @ 0..=2)) => {
				let z = z as usize;
				if zz[z].len() < g.zone_cap34(z, zz[1].len(), zz[2].len(), l.roster, l.extra.len()) {
					g.set_extra(d, cx, false);
					zz[z].push(cx);
					write(d, &zz);
				}
				Some(GuestAct::Done)
			}
			_ => Some(GuestAct::Done),
		};
	}
	let to_zone = matches!(y, Some(ZPos::Zone(..))) || zn.is_some_and(|z| z < 3);
	if matches!(x, ZPos::Avail(_)) && only(cx) && to_zone {
		return Some(GuestAct::OnlyThere(cx));
	}
	match (x, y, cy) {
		(ZPos::Zone(..), Some(ZPos::Avail(_)), Some(c)) if only(c) => Some(GuestAct::OnlyThere(c)),
		_ => None,
	}
}

struct App {
	pal: Pal,
	settings: Settings,
	game: Option<Game>,
	/// the chosen card on the selection screen and the card under the cursor
	///
	/// выбранная карточка на экране выбора и карточка под курсором
	sel_card: usize,
	hover_card: Option<usize>,
	/// covers (ordinary and blurred for the background) by card
	///
	/// обложки (обычная, размытая для фона) по карточкам
	textures: Vec<Option<(egui::TextureHandle, egui::TextureHandle)>>,
	dir: String,
	slots: Vec<es::Slot>,
	cur: Option<usize>,
	slot_q: String,
	/// scroll the list to the opened slot
	///
	/// прокрутить список к открытому слоту
	scroll_sel: bool,
	data: Option<Vec<u8>>,
	orig: Vec<u8>,
	tab: usize,
	item_tab: usize,
	search: String,
	owned_only: bool,
	show_service: bool,
	/// "Show hidden characters (◆)" in About: the hidden ones in "Can be added" and the IDs next to the names
	///
	/// «Показывать скрытых персонажей (◆)» в «О программе»: спрятанные в «Можно добавить» и ID у имён
	show_hidden: bool,
	collapsed: HashSet<String>,
	/// ends of the lines under the General page headings (left, right) in screen points, counted every frame
	///
	/// концы черт под заголовками страниц «Общего» (левая, правая) — точки экрана, считаются каждый кадр
	page_ends: [(f32, f32); 2],
	items: Vec<es::ItemInfo>,
	/// DLC sets, the DLC tab (gift boxes, as in the game)
	///
	/// наборы DLC — вкладка DLC (подарочные коробки, как в игре)
	dlcs: Vec<es::Dlc>,
	names: HashMap<usize, es::NameInfo>,
	/// Battle: enemies of the journal (the game's sections and order), the chosen one (None: the Record page), opened sections
	///
	/// Battle: враги журнала (разделы и порядок игры), выбранный (None — страница Record), открытые разделы
	mons: Vec<es::Mon>,
	mon_sel: Option<usize>,
	mon_open: HashSet<String>,
	/// Fishing: fish of the book, fishing places (number -> name), the chosen one (None: the Record page)
	///
	/// Fishing: рыбы книги, места ловли (номер → название), выбранная (None — страница Record)
	fishes: Vec<es::Fish>,
	spots: HashMap<u32, String>,
	fish_sel: Option<usize>,
	/// the game's icons (icons.png and icons2.png), loaded once per game
	///
	/// значки игры (icons.png и icons2.png набора игры) — один раз на игру
	atlas: Option<Option<egui::TextureHandle>>,
	atlas2: Option<Option<egui::TextureHandle>>,
	/// enemy portraits (enemy.dat: <game>/mons/<model>.webp) and fish pictures (fish.dat: <game>/fish/<number>.png), one at a time
	///
	/// портреты врагов (enemy.dat: <игра>/mons/<модель>.webp) и рисунки рыб (fish.dat: <игра>/fish/<номер>.png) — по одной
	pics: Pics,
	/// pages of the game's notebook (textures), one set per game; the sheet number being typed in; the enemy card's difficulty for the opened slot (its own, not the save's)
	///
	/// страницы блокнота игры (текстуры) — один набор на игру; какое число листа сейчас вводят; сложность карточки врага для открытого слота (своя, не сохранения)
	note: Option<note::Note>,
	book_edit: Option<String>,
	mon_diff: Option<(usize, u8)>,
	/// Reverie: whose notebook is shown (opened slot, notebook number); the save is not changed
	///
	/// Reverie: чья записная книжка показана (открытый слот, номер книжки); сохранение не меняется
	rv_book: Option<(usize, usize)>,
	/// height of the General fields below the card, counted in the previous frame
	///
	/// высота полей «Общего» под карточкой, посчитанная в прошлом кадре
	fields_need: f32,
	/// portraits: atlas and face -> cell
	///
	/// портреты: атлас и лицо → клетка
	portraits: Option<(image::RgbaImage, HashMap<String, u32>)>,
	faces: HashMap<usize, Option<egui::TextureHandle>>,
	/// Party: the chosen card (for swapping) and where the drag started
	///
	/// «Отряд»: выбранная карточка (для обмена), откуда тащат
	lsel: Option<LPos>,
	drag_src: Option<LPos>,
	/// Party of CS-3 / CS-4: the chosen card and where the drag started
	///
	/// «Отряд» CS-3 / CS-4: выбранная карточка и откуда тащат
	zsel: Option<ZPos>,
	zdrag: Option<ZPos>,
	status: (String, bool),
	dialog: Dialog<Act>,
	slot_pick: Option<SlotPick>,
	tips: bool,
	about: bool,
	zoom: f32,
	scan_at: f64,
	scan_sig: u64,
	scan_dir: String,
	allow_close: bool,
	shown_title: String,
}

/// Fingerprint of the save folder: names, sizes and times of the slot files; if it changed, the game has saved.
///
/// Отпечаток папки сохранений: имена, размеры и время изменения файлов слотов — изменилось, значит игра сохранила.
fn dir_signature(root: &Path) -> u64 {
	use std::hash::{Hash, Hasher};
	let mut h = std::collections::hash_map::DefaultHasher::new();
	if let Ok(rd) = std::fs::read_dir(root) {
		let mut v: Vec<(String, u64, u64)> = rd
			.flatten()
			.filter(|e| e.file_name().to_string_lossy().to_ascii_lowercase().ends_with(".dat"))
			.filter_map(|e| {
				let m = e.metadata().ok()?;
				let t = m.modified().ok()?.duration_since(std::time::UNIX_EPOCH).ok()?.as_secs();
				Some((e.file_name().to_string_lossy().into_owned(), m.len(), t))
			})
			.collect();
		v.sort();
		v.hash(&mut h);
	}
	h.finish()
}

/// A small "?" in a circle: on hover it shows a table next to it at once (without the delay of ordinary tips), as in the other editors.
///
/// Маленький значок «?» в кружке: при наведении сразу (без задержки обычных подсказок) показывает таблицу рядом — как в
/// других SE.
fn help_icon(ui: &mut egui::Ui, p: &Pal, tip: impl FnOnce(&mut egui::Ui)) {
	let (r, resp) = ui.allocate_exact_size(Vec2::splat(18.0), Sense::hover());
	let col = if resp.hovered() { p.accent } else { p.muted };
	ui.painter().circle_stroke(r.center(), 6.5, Stroke::new(1.1_f32, col));
	ui.painter().text(r.center() + Vec2::new(0.0, 0.5), Align2::CENTER_CENTER, "?", f_semi(10.5), col);
	if resp.hovered() {
		egui::Area::new(resp.id.with("help"))
			.order(egui::Order::Tooltip)
			.fixed_pos(r.right_top() + Vec2::new(8.0, 0.0))
			.constrain(true)
			.interactable(false)
			.show(ui.ctx(), |ui| egui::Frame::popup(ui.style()).show(ui, tip));
	}
}

/// "?" next to a card's caption: `x` is the caption's right edge, `y` the middle of its capitals. The circle has the height of the letters, slightly above their middle so as not to touch the line under the row.
///
/// «?» у подписи карточки: `x` — правый край подписи, `y` — середина её заглавных букв. Кружок — по высоте букв, чуть выше их середины, чтобы не касаться черты под строкой.
fn label_help(ui: &mut egui::Ui, p: &Pal, id: &str, x: f32, y: f32, tip: impl FnOnce(&mut egui::Ui)) {
	let c = Pos2::new((x + 12.0).round() + 0.5, (y - 1.5).round() + 0.5);
	let mut hu = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_center_size(c, Vec2::splat(18.0))).id_salt(id));
	help_icon(&mut hu, p, tip);
}

/// Rows of the rank table: the rank's threshold and rewards (t_quest QSRank) with item icons.
///
/// Строки таблицы рангов: порог и награды ранга (t_quest QSRank) со значками предметов.
fn rank_rows(list: impl Iterator<Item = (&'static str, u32, Vec<u16>)>, items: &[es::ItemInfo], atlas: &Option<egui::TextureHandle>, atlas2: &Option<egui::TextureHandle>) -> Vec<RankRow> {
	let cell = |c: u32| -> Option<Cell> {
		let (t, k) = if c >= 1000 { (atlas2, c - 1000) } else { (atlas, c) };
		t.as_ref().filter(|_| c != 0).map(|t| (t.id(), atlas_uv(t, k)))
	};
	list.map(|(nm, pts, rew)| RankRow { name: nm.into(), pts, rewards: rew.iter().filter(|&&i| i > 0).map(|&i| items.iter().find(|x| x.id == i).map_or((None, format!("#{i}")), |it| (cell(it.icon), it.name.clone()))).collect() }).collect()
}

/// Tip of a Main page medal: name and description of the game's medal item.
///
/// Подсказка медали страницы Main: название и описание — предмет-медаль этой игры.
fn medal_tip(items: &[es::ItemInfo], id: Option<&u16>, state: &str) -> String {
	match id.and_then(|&i| items.iter().find(|x| x.id == i)) {
		Some(it) => format!("{}\n{}\n{state}", it.name, it.desc),
		None => state.into(),
	}
}

/// Places where the fish is caught: equal names (Reverie Garden in Reverie) are listed once.
///
/// Места, где рыба ловится: одинаковые названия (у Reverie — Reverie Garden) — один раз.
fn fish_places(f: &es::Fish, spots: &HashMap<u32, String>) -> Vec<u32> {
	let mut names = HashSet::new();
	f.places.iter().copied().filter(|id| names.insert(spots.get(id).cloned().unwrap_or_else(|| id.to_string()))).collect()
}

/// Locations Found: where it was caught, then, pale, where else it lives; if they don't fit, the whole list is shown on hover. (name, caught there or not)
///
/// Locations Found: где поймана, потом бледно — где ещё ловится; не вошли в клетки — весь список при наведении. (название, поймана ли там)
fn spot_list(ui: &egui::Ui, f: &es::Fish, spots: &HashMap<u32, String>, found: &[u32], cells: usize, rect: Rect) -> Vec<(String, bool)> {
	let nm = |id: &u32| spots.get(id).cloned().unwrap_or_else(|| format!("#{id}"));
	let have: HashSet<String> = found.iter().map(nm).collect();
	let rest: Vec<String> = fish_places(f, spots).iter().map(nm).filter(|n| !have.contains(n)).collect();
	let mut tip = "Caught here:".to_string();
	if found.is_empty() {
		tip += "\n   —";
	}
	for id in found {
		tip += &format!("\n   {}", nm(id));
	}
	if !rest.is_empty() {
		tip += &format!("\n{}", "Also found at:");
		for n in &rest {
			tip += &format!("\n   {n}");
		}
	}
	ui.interact(rect, ui.id().with(("spots", f.id)), Sense::hover()).on_hover_text(tip);
	found.iter().map(|id| (nm(id), true)).chain(rest.into_iter().map(|n| (n, false))).take(cells).collect()
}

/// Unbalance Efficacy: stars; 65535: the attack doesn't work on the enemy, the game shows three dashes (machines and knights). Empty stars are black, in the dark theme gray ones are used.
///
/// Unbalance Efficacy: звёзды; 65535 — удар к врагу не применяется, игра ставит три чёрточки (машины и рыцари). Пустые звёзды чёрные —
/// в тёмной теме свои, серые.
fn paint_stars(b: &note::Book, p: &Pal, val: u32, x: f32, y: f32, w: f32, h: f32, wide: bool) {
	if val == es::NO_UNBALANCE {
		let (seg, gap) = (w * if wide { 0.265 } else { 0.245 }, w * 0.02);
		let col = if p.dark { Color32::from_rgb(128, 134, 142) } else { Color32::from_rgb(112, 118, 126) };
		for n in [-1.0, 0.0, 1.0] {
			let c = x + n * seg;
			b.pt.rect_filled(b.rect(c - seg / 2.0 + gap / 2.0, y - 2.0, c + seg / 2.0 - gap / 2.0, y + 2.0), 0, col);
		}
		return;
	}
	if let Some(t) = b.img(&format!("monnote/stars_{}{}", es::unbalance_stars(val), if p.dark { "_dark" } else { "" })) {
		b.image(&t, Rect::from_center_size(b.at(x, y), Vec2::new(w * b.k, h * b.k)), Color32::WHITE);
	}
}

impl App {
	fn new(cc: &eframe::CreationContext) -> App {
		setup_fonts(&cc.egui_ctx);
		editor_look();
		let settings = Settings::load(INI, "EreboniaSaveEditor");
		load_ui_lang(settings.get("lang"));
		zones_load(settings.get("zones"));
		let pal = Pal::get(settings.get("dark") != Some("0"));
		apply_visuals(&cc.egui_ctx, &pal);
		let zoom = settings.get("zoom").and_then(|v| v.parse().ok()).unwrap_or(1.0f32).clamp(0.7, 1.6);
		cc.egui_ctx.set_zoom_factor(zoom);
		let textures = cards()
			.iter()
			.enumerate()
			.map(|(i, c)| {
				let png = kiseki_tool::pack::get(&format!("covers/{}.png", c.cover))?;
				let img = image::load_from_memory(&png).ok()?.to_rgba8();
				let t = cc.egui_ctx.load_texture(format!("cover{i}"), egui::ColorImage::from_rgba_unmultiplied([img.width() as usize, img.height() as usize], img.as_raw()), egui::TextureOptions::LINEAR);
				let b = blurred_texture(&cc.egui_ctx, &format!("blur{i}"), &png)?;
				Some((t, b))
			})
			.collect();
		App {
			pal,
			sel_card: settings.get("game").and_then(|v| v.parse().ok()).filter(|&v: &usize| v < 5).unwrap_or(0),
			tab: settings.get("tab").and_then(|v| v.parse().ok()).unwrap_or(0usize).min(4),
			owned_only: settings.get("owned_only") != Some("0"),
			show_service: settings.get("show_service") == Some("1"),
			show_hidden: settings.get("show_hidden") == Some("1"),
			tips: settings.get("tips_seen") != Some("1"),
			settings,
			game: None,
			hover_card: None,
			textures,
			dir: String::new(),
			slots: Vec::new(),
			cur: None,
			slot_q: String::new(),
			scroll_sel: false,
			data: None,
			orig: Vec::new(),
			item_tab: 0,
			search: String::new(),
			collapsed: HashSet::new(),
			page_ends: [(0.0, 0.0); 2],
			items: Vec::new(),
			dlcs: Vec::new(),
			names: HashMap::new(),
			mons: Vec::new(),
			mon_sel: None,
			mon_open: HashSet::new(),
			fishes: Vec::new(),
			note: None,
			book_edit: None,
			mon_diff: None,
			rv_book: None,
			fields_need: 0.0,
			spots: HashMap::new(),
			fish_sel: None,
			atlas: None,
			atlas2: None,
			pics: Pics::default(),
			portraits: None,
			faces: HashMap::new(),
			lsel: None,
			drag_src: None,
			zsel: None,
			zdrag: None,
			status: ("Select a slot on the left. Before writing, the previous slot is copied to «Backups» next to the program.".into(), false),
			dialog: Dialog::None,
			slot_pick: None,
			about: false,
			zoom,
			scan_at: 0.0,
			scan_sig: 0,
			scan_dir: String::new(),
			allow_close: false,
			shown_title: String::new(),
		}
	}

	fn profile(&self) -> &'static es::Profile {
		es::profile(self.game.unwrap_or_default())
	}

	fn changed(&self) -> bool {
		self.data.as_ref().is_some_and(|d| *d != self.orig)
	}

	fn save_settings(&mut self) {
		let s = &mut self.settings;
		s.set("dark", if self.pal.dark { "1" } else { "0" });
		s.set("lang", ui_lang());
		s.set("zoom", &format!("{:.2}", self.zoom));
		s.set("tab", &self.tab.to_string());
		s.set("game", &self.sel_card.to_string());
		s.set("zones", &zones_text());
		s.set("owned_only", if self.owned_only { "1" } else { "0" });
		if let Some(g) = self.game {
			s.set(&format!("dir_{}", es::profile(g).key), self.dir.trim());
		}
		s.save();
	}

	/// Rufus in Reverie is "C" until he is revealed, as in the game.
	///
	/// Rufus у Reverie до раскрытия — «C», как в игре.
	fn masked(&self, i: usize) -> bool {
		self.data.as_ref().is_some_and(|d| self.profile().masked(d, i))
	}

	fn name(&self, i: usize) -> String {
		if self.masked(i) {
			return "C".into();
		}
		self.names.get(&i).map(|n| n.name.clone()).filter(|n| !n.is_empty() && n != "---").unwrap_or_else(|| format!("Character {}", i))
	}

	/// Open a game: its tables from data.dat, the save folder from the settings or the default one.
	///
	/// Открыть игру: её таблицы из data.dat, папка сохранений из настроек или по умолчанию.
	fn open_game(&mut self, card: usize) {
		let Some(g) = cards()[card].game else { return };
		self.game = Some(g);
		self.sel_card = card;
		let key = es::profile(g).key;
		self.items = kiseki_tool::pack::text(&format!("tables/{key}_items.tsv")).map(es::parse_items).unwrap_or_default();
		self.dlcs = kiseki_tool::pack::text(&format!("tables/{key}_dlc.tsv")).map(es::parse_dlc).unwrap_or_default();
		self.mons = kiseki_tool::pack::text(&format!("tables/{key}_mons.tsv")).map(es::parse_mons).unwrap_or_default();
		self.mon_sel = None;
		self.mon_open.clear();
		self.fishes = kiseki_tool::pack::text(&format!("tables/{key}_fish.tsv")).map(es::parse_fish).unwrap_or_default();
		self.spots = kiseki_tool::pack::text(&format!("tables/{key}_spots.tsv")).map(es::parse_spots).unwrap_or_default();
		self.fish_sel = None;
		self.names = kiseki_tool::pack::text(&format!("tables/{key}_names.tsv")).map(es::parse_names).unwrap_or_default();
		self.atlas = None;
		self.atlas2 = None;
		self.pics = Pics::default();
		self.note = None;
		self.book_edit = None;
		self.mon_diff = None;
		self.rv_book = None;
		self.fields_need = 0.0;
		self.portraits = None;
		self.faces.clear();
		let home = std::env::var("USERPROFILE").unwrap_or_default();
		self.dir = self.settings.get(&format!("dir_{key}")).filter(|d| !d.is_empty()).map(str::to_string).unwrap_or_else(|| format!("{home}\\{}", es::profile(g).folder));
		self.data = None;
		self.cur = None;
		self.lsel = None;
		self.drag_src = None;
		self.zsel = None;
		self.zdrag = None;
		self.item_tab = 0;
		self.scan();
		self.save_settings();
		self.shown_title.clear();
	}

	fn back_to_game_pick(&mut self) {
		self.save_settings();
		self.game = None;
		self.data = None;
		self.cur = None;
		self.shown_title.clear();
	}

	fn scan(&mut self) {
		let keep = self.cur.and_then(|i| self.slots.get(i)).map(|s| s.path.clone());
		let names = self.names.clone();
		self.slots = es::read_slots(Path::new(self.dir.trim()), self.game.unwrap_or_default(), &|i| names.get(&i).map(|n| n.name.clone()).unwrap_or_else(|| format!("#{i}")));
		self.cur = keep.and_then(|k| self.slots.iter().position(|s| s.path == k));
		if self.cur.is_none() && !self.changed() {
			self.data = None;
		}
		self.scan_dir = self.dir.trim().to_string();
		self.scan_sig = dir_signature(Path::new(self.dir.trim()));
	}

	fn ask_open(&mut self, i: usize) {
		if self.cur == Some(i) && self.data.is_some() {
			return;
		}
		if self.changed() {
			self.dialog = Dialog::Ask("There are unsaved changes. Open another slot without saving?".into(), Act::Open(i));
		} else {
			self.open_slot(i);
		}
	}

	fn open_slot(&mut self, i: usize) {
		match es::read(&self.slots[i].path) {
			Ok((g, d)) if Some(g) == self.game => {
				self.orig = d.clone();
				self.data = Some(d);
				self.cur = Some(i);
				self.rv_book = None;
				self.faces.clear();
				self.scroll_sel = true;
				self.status = (format!("Opened: {} — {}", slot_label(&self.slots[i]), self.slots[i].title), false);
			}
			Ok(_) => self.status = ("This is a save of another game".into(), true),
			Err(e) => self.status = (e, true),
		}
		self.shown_title.clear();
	}

	/// A save file (dropped onto the window or chosen with Browse…): of this game: open its folder and slot; of another one: switch to it.
	///
	/// Файл сохранения (перетащили на окно или выбрали в «Обзор…»): своя игра — открыть его папку и слот; другая — переключиться.
	fn open_file(&mut self, file: &Path) {
		let g = match es::read(file) {
			Ok((g, _)) => g,
			Err(_) => {
				self.dialog = Dialog::Info("This is not a Trails of Cold Steel I–IV or Trails into Reverie save.".into());
				return;
			}
		};
		if self.game != Some(g) {
			self.open_game(card_of(g));
		}
		if let Some(dir) = file.parent() {
			self.dir = dir.display().to_string();
		}
		self.scan();
		self.save_settings();
		if let Some(i) = self.slots.iter().position(|s| s.path == file) {
			self.open_slot(i);
		}
	}

	fn backup_root(&self) -> PathBuf {
		exe_dir().join("Backups")
	}

	fn ask_save_here(&mut self) {
		let num = self.cur.and_then(|i| self.slots.get(i)).map_or(String::new(), slot_label);
		self.dialog = Dialog::Ask(format!("Write changes: {num}?\n\nThe previous version is first copied to the «Backups» folder next to the program."), Act::SaveHere);
	}

	fn ask_slot(&mut self) {
		let used: BTreeMap<u32, UsedSlot> = self.slots.iter().filter(|s| !s.auto && !s.backup).map(|s| (s.num, UsedSlot { title: s.title.clone(), when: s.when.clone(), locked: false })).collect();
		self.slot_pick = Some(SlotPick::new(self.profile().slots, used));
	}

	/// Write: None: to the opened slot, Some(n): to saveNNN.dat (a taken one is overwritten, after a copy).
	///
	/// Записать: None — в открытый слот, Some(n) — в saveNNN.dat (занятый перезаписывается, сначала копия).
	fn do_save(&mut self, to: Option<u32>) {
		let Some(d) = self.data.clone() else { return };
		let path = match to {
			Some(n) => PathBuf::from(self.dir.trim()).join(format!("save{n:03}.dat")),
			None => match self.cur.and_then(|i| self.slots.get(i)) {
				Some(s) => s.path.clone(),
				None => return,
			},
		};
		match es::write(&path, &d, &self.backup_root()) {
			Ok(_) => {
				if to.is_none() {
					self.orig = d;
				}
				self.scan();
				if let Some(i) = self.slots.iter().position(|s| s.path == path) {
					self.cur = Some(i);
					self.orig = self.data.clone().unwrap_or_default();
					self.scroll_sel = true;
				}
				let label = self.cur.and_then(|i| self.slots.get(i)).map_or_else(|| path.display().to_string(), slot_label);
				self.status = (format!("Saved: {}. The previous version is in «Backups»", label), false);
			}
			Err(e) => self.status = (e, true),
		}
	}

	/// The game's icons: icons.png of the game's set in data.dat.
	///
	/// Значки игры: icons.png набора игры в data.dat.
	fn atlas(&mut self, ctx: &egui::Context) -> Option<egui::TextureHandle> {
		if self.atlas.is_none() {
			self.atlas = Some(self.game.and_then(|g| load_atlas(ctx, g, "icons")));
		}
		self.atlas.clone().flatten()
	}

	/// The second icon atlas (weapons, armor, items in CS-2): icons2.png; CS-1 doesn't have it.
	///
	/// Второй атлас значков (у CS-2 — оружие, броня, предметы): icons2.png; у CS-1 его нет.
	fn atlas2(&mut self, ctx: &egui::Context) -> Option<egui::TextureHandle> {
		if self.atlas2.is_none() {
			self.atlas2 = Some(self.game.and_then(|g| load_atlas(ctx, g, "icons2")));
		}
		self.atlas2.clone().flatten()
	}

	/// Character portrait: a cell of the portrait atlas (96x96, 16 in a row) by the face model from t_name.
	///
	/// Портрет персонажа: клетка атласа портретов (96×96, 16 в ряд) по его модели лица из t_name.
	fn face(&mut self, ctx: &egui::Context, i: usize) -> Option<egui::TextureHandle> {
		if let Some(t) = self.faces.get(&i) {
			return t.clone();
		}
		let g = self.game?;
		if self.portraits.is_none() {
			let img = kiseki_tool::pack::get(&format!("{}/portraits.png", g.short())).and_then(|b| image::load_from_memory(&b).ok()).map(|i| i.to_rgba8());
			let map: HashMap<String, u32> = kiseki_tool::pack::text(&format!("{}/portraits.tsv", g.short()))
				.unwrap_or("")
				.lines()
				.filter_map(|l| {
					let mut f = l.split('\t');
					Some((f.next()?.to_string(), f.next()?.parse().ok()?))
				})
				.collect();
			self.portraits = img.map(|im| (im, map));
		}
		let mut face = self.names.get(&i).map(|n| n.face.clone()).unwrap_or_default();
		if self.masked(i) {
			face.push('c');
		}
		let t = self.portraits.as_ref().and_then(|(im, map)| {
			let c = *map.get(&face)?;
			let (x, y) = ((c % 16) * 96, (c / 16) * 96);
			(x + 96 <= im.width() && y + 96 <= im.height()).then(|| face_texture(ctx, format!("face{}_{i}", g.short()), &image::imageops::crop_imm(im, x, y, 96, 96).to_image()))
		});
		self.faces.insert(i, t.clone());
		t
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

	/// Game selection screen: five cards (three in a row), the background is the cover under the cursor.
	///
	/// Экран выбора игры: пять карточек (три в ряд), фон — обложка под курсором.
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
		let n = 3usize;
		let gap = 24.0;
		let cw = ((full.width() - 68.0 - gap * (n - 1) as f32) / n as f32).min(460.0);
		let rows = cs.len().div_ceil(n);
		let art_h = (cw * 215.0 / 460.0).min(((foot.min.y - head.max.y - 84.0 - 40.0 - gap) / rows as f32 - 116.0).max(80.0));
		let ch = art_h + 116.0;
		let total = cw * n as f32 + gap * (n - 1) as f32;
		let x0 = full.center().x - total / 2.0;
		let block = ch * rows as f32 + gap * (rows - 1) as f32;
		let y0 = head.max.y + ((foot.min.y - head.max.y - block - 84.0) / 2.0).max(20.0) + 84.0;
		plate_text(ui, &p, Pos2::new(x0, y0 - 84.0), "Select a game", f_semi(26.0), p.text);
		plate_text(ui, &p, Pos2::new(x0, y0 - 44.0), "Then pick a save slot. The editor backs up the slot before writing.", f_body(14.0), p.muted);
		let mut hovered = None;
		let mut open = None;
		for (i, c) in cs.iter().enumerate() {
			let (col, row) = (i % n, i / n);
			let in_row = if row == rows - 1 { cs.len() - row * n } else { n };
			let shift = (n - in_row) as f32 * (cw + gap) / 2.0;
			let r = Rect::from_min_size(Pos2::new(x0 + shift + col as f32 * (cw + gap), y0 + row as f32 * (ch + gap)), Vec2::new(cw, ch));
			let on = c.game.is_some();
			let resp = ui.interact(r, ui.id().with(("card", i)), if on { Sense::click() } else { Sense::hover() });
			if resp.hovered() && on {
				hovered = Some(i);
			}
			let resp = if on { resp.on_hover_cursor(egui::CursorIcon::PointingHand) } else { resp };
			let go = picker_card(ui, &p, r, art_h, &PickCard { cover: self.textures[i].as_ref().map(|t| &t.0), arc: c.arc, title: c.title, color: c.color, selected: self.sel_card == i, ready: on }, resp.hovered());
			if let Some(go) = go
				&& ui.interact(go, ui.id().with(("go", i)), Sense::click()).clicked()
			{
				open = Some(i);
			} else if on && resp.clicked() {
				self.sel_card = i;
				self.save_settings();
			}
			if on && resp.double_clicked() {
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
			let backups = self.backup_root();
			let mut open = true;
			egui::Window::new("About").open(&mut open).collapsible(false).resizable(false).anchor(Align2::CENTER_CENTER, Vec2::ZERO).show(ctx, |ui| {
				ui.label(egui::RichText::new(title()).font(f_semi(16.0)).color(p.text));
				ui.label(egui::RichText::new("Save editor for Trails of Cold Steel I–IV and Trails into Reverie (PC).").font(f_body(13.0)).color(p.muted));
				ui.label(egui::RichText::new("Edits: mira, casino tokens (CS-4), sepith, difficulty, play time, student AP and rank, medals, combat records, party lineup, items, enemy log, fishing and Angler Rank.").font(f_body(13.0)).color(p.muted));
				ui.add_space(8.0);
				ui.label(egui::RichText::new("Slot backups:").font(f_body(12.5)).color(p.muted));
				ui.label(egui::RichText::new(backups.display().to_string()).font(f_mono(12.0)).color(p.text));
				ui.add_space(8.0);
				ui.horizontal(|ui| {
					if small_button(ui, &p, "Open backups folder", Some("folder-open"), 28.0, true, p.text).clicked() {
						let _ = std::fs::create_dir_all(&backups);
						open_folder(&backups.display().to_string());
					}
					if small_button(ui, &p, "Program folder", Some("folder-open"), 28.0, true, p.text).clicked() {
						open_folder(&exe_dir().display().to_string());
					}
				});
				ui.add_space(10.0);
				let mut svc = self.show_service;
				if checkbox(ui, &p, &mut svc, "Show internal items (◆)", 16.0, f_body(13.0))
					.on_hover_text("Game entries marked with ◆ and weapon stubs (Rean00 etc.) the game never gives. Hidden by default.")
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
					"Save slots are on the left: search by number, Up / Down arrows — next slot. «Browse…» — the save folder (ed8 for CS-1, ed8_2 for CS-2, ed8_psv3 for CS-3, ed8_psv4 for CS-4, ed8_psv5 for Reverie) or a saveNNN.dat file; you can also drop the file onto the window.",
						"CS-3 and CS-4: «General» — the Note → Main page (rank by AP, Requests Completed, rating and grade — linked, medals follow the grade) and Battle Records; «Party» — in battle, support, reserve; Fishing — Caught (catches per angler, fishing gear and Rod Level) and fish pages. The CS-4 and Reverie checksum is recalculated on save.",
					"«General» — a notebook spread: Student Identification (Current AP — the rank follows AP, Extracurricular Activities, Field Study Tasks, medals — click to award or remove), Combat History, mira, difficulty, sepith, play time. Hover over Rank for AP thresholds and rewards.",
					"Reverie: «General» — Overall Achievements of the three notebooks (the list next to the heading; the open one comes from the save), «Party» — the Reverie Corridor party with Guest/Extra slots.",
					"«Party» — drag a card onto another one, or click two cards, to swap them; click a card and then an empty «+» slot to move it. Into «Can be added» — remove from the party.",
					"«Items» — the amount of any item by the game's menu tabs; untick «In inventory» to add a new one. Click a name for its description, a section title to fold it.",
					"Battle — the enemy log (Note → Battle): a tick — fully logged, a dash — partial entry; click the box to log fully or remove. «Log all / Clear all» — the whole log. «Difficulty» — card numbers for another difficulty (the save does not change); hover over the numbers for all difficulties. Record — Combat History; EX sections are not counted, as in the game.",
					"Fishing — the Fishing Book (Note → Fishing): a tick — caught once at the largest size (top rank), every fishing spot the book has room for (the Angler Rank rises as in the game); untick — the page closes again. «Catch all / Clear all» — all fish. Record — Angler Rank (click to choose), Times Fished, points; on a fish page — the record and catch count.",
					"«Save to new slot» — pick the number; a used slot gets overwritten. The previous save is always copied to «Backups» next to the program first.",
					"Ctrl+S — save to this slot, Ctrl + mouse wheel — zoom. Middle-click in a list — scroll by moving the mouse (click again or Esc to stop).",
					"Numbers: drag left/right, or click and type.",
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
		if self.game.is_some() && now - self.scan_at > 2.0 {
			self.scan_at = now;
			if self.scan_dir != self.dir.trim() {
				self.scan_dir = self.dir.trim().to_string();
				self.scan_sig = 0;
			}
			let sig = dir_signature(Path::new(self.dir.trim()));
			if self.scan_sig != 0 && sig != self.scan_sig {
				let st = self.status.clone();
				self.scan();
				self.status = match (self.cur.and_then(|i| self.slots.get(i)), self.data.is_some()) {
					(Some(s), _) => (format!("Slot list updated · open: {}", slot_label(s)), false),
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

	/// Slots that match the number search (all of them if the search is empty).
	///
	/// Слоты, подходящие под поиск по номеру (все, если поиск пуст).
	fn vis_slots(&self) -> Vec<usize> {
		(0..self.slots.len()).filter(|&i| slot_matches(&self.slots[i].num.to_string(), &self.slot_q) || slot_matches(&format!("{:03}", self.slots[i].num), &self.slot_q)).collect()
	}

	fn editor(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
		let p = self.pal;
		let full = ui.max_rect();
		let x0 = full.min.x + 20.0;
		let w = full.width() - 40.0;
		let mut y = full.min.y + 15.0;
		let g = self.game.unwrap_or_default();
		let card = card_of(g);
		ui.painter().galley(Pos2::new(x0, y), ui.fonts(|f| f.layout_job(caps_job(&format!("{} · {}", "Save folder", cards()[card].title), p.muted))), p.muted);
		{
			let mut r = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_size(Pos2::new(x0, y + 20.0), Vec2::new(w, 35.0))));
			let hint = format!("C:\\Users\\…\\{}", es::profile(g).folder);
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
			if let Some(f) = one.as_ref().filter(|f| f.is_file()) {
				let f = f.clone();
				self.open_file(&f);
				return;
			}
			let moved = one.is_some();
			if let Some(d) = one {
				self.dir = d.display().to_string();
			}
			if moved || ch && Path::new(self.dir.trim()).is_dir() {
				if !self.changed() {
					self.data = None;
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
		let labels = ["General", "Party", "Items", "Battle", "Fishing"];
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
					ui.painter().text(Pos2::new(r.min.x + 10.0, r.min.y + 13.0), Align2::LEFT_CENTER, slot_label(s), f_mono(12.0), p.muted);
					ui.painter().text(Pos2::new(r.max.x - 10.0, r.min.y + 10.0), Align2::RIGHT_CENTER, if s.when.is_empty() { &s.name } else { &s.when }, f_body(10.0), p.muted);
					let tw = r.width() - 20.0;
					paint_text_clipped(ui, Rect::from_min_size(Pos2::new(r.min.x + 10.0, r.min.y + 19.0), Vec2::new(tw, 20.0)), &s.title, f_semi(14.0), p.text, Align2::LEFT_CENTER);
					paint_text_clipped(ui, Rect::from_min_size(Pos2::new(r.min.x + 10.0, r.min.y + 40.0), Vec2::new(tw, 17.0)), &s.sub, f_body(12.5), p.text, Align2::LEFT_CENTER);
					paint_text_clipped(ui, Rect::from_min_size(Pos2::new(r.min.x + 10.0, r.min.y + 60.0), Vec2::new(tw, 16.0)), &format!("Play time {}", s.playtime), f_body(11.5), p.muted, Align2::LEFT_CENTER);
					if resp.clicked() {
						pick = Some(i);
					}
				}
			})
			.middle_scroll(&c);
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
		if self.data.is_none() {
			let right = Rect::from_min_max(Pos2::new(right.min.x, right.min.y + 48.0), right.max);
			ui.painter().rect(right, 5, Color32::TRANSPARENT, Stroke::new(1.0_f32, p.div), StrokeKind::Inside);
			ui.painter().text(right.center(), Align2::CENTER_CENTER, "Select a slot on the left", f_body(14.0), p.muted);
		} else {
			let mut r = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_size(right.min, Vec2::new(right.width(), 38.0))));
			if segmented(&mut r, &p, "tab", &labels, &mut self.tab, None, 38.0, 5, f_body(15.0), &[]) {
				self.save_settings();
			}
			let body = Rect::from_min_max(Pos2::new(right.min.x, right.min.y + 48.0), right.max);
			ui.painter().rect(body, 5, Color32::TRANSPARENT, Stroke::new(1.0_f32, p.div), StrokeKind::Inside);
			let mut c = ui.new_child(egui::UiBuilder::new().max_rect(body.shrink2(Vec2::new(16.0, 10.0))));
			match self.tab {
				0 => self.general(&mut c, ctx),
				1 => self.party(&mut c, ctx),
				3 => self.battle(&mut c, ctx),
				4 => self.fishing(&mut c, ctx),
				_ => self.inventory(&mut c, ctx),
			}
		}
		let br = Rect::from_min_max(Pos2::new(x0, bottom + 10.0), Pos2::new(x0 + w, full.max.y - 10.0));
		let mut r = ui.new_child(egui::UiBuilder::new().max_rect(br).layout(egui::Layout::right_to_left(egui::Align::Center)));
		r.spacing_mut().item_spacing.x = 10.0;
		let can = self.changed();
		if small_button(&mut r, &p, "Save to new slot", Some("file-plus"), 35.0, self.data.is_some(), p.text).on_hover_text("Writes the edited save to another slot (you choose the number); the open one stays as it was").clicked() {
			self.ask_slot();
		}
		if primary_button_icon(&mut r, &p, "Save to this slot", Some("save"), Vec2::new(220.0, 35.0), 5, f_semi(15.0), can).clicked() {
			self.ask_save_here();
		}
		if can && small_button(&mut r, &p, "Discard changes", Some("undo"), 35.0, true, p.muted).clicked() {
			self.data = Some(self.orig.clone());
		}
		let sw = r.available_width();
		paint_text_clipped(&r, Rect::from_min_size(Pos2::new(br.min.x, br.center().y - 9.0), Vec2::new(sw - 10.0, 18.0)), &self.status.0, f_body(13.0), if self.status.1 { p.warn } else { p.muted }, Align2::LEFT_CENTER);
	}

	/// Textures of the game's notebook pages, loaded once per game.
	///
	/// Текстуры страниц блокнота игры — один раз на игру.
	fn ensure_note(&mut self) {
		if self.note.is_none()
			&& let Some(g) = self.game
		{
			self.note = Some(note::Note::new(g.short()));
		}
	}

	/// General, a notebook spread: Student Identification on the left with mira, difficulty, play time and sepith below it; Combat History on the right (the same page as Battle -> Record). In a narrow window everything is below each other.
	///
	/// General — разворот блокнота: слева Student Identification и под ней мира, сложность, время игры, сепит; справа Combat History (та же страница, что Battle → Record). Узкое окно — всё друг под другом.
	fn general(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
		let p = self.pal;
		let g = self.profile();
		self.ensure_note();
		let atlas = self.atlas(ctx);
		let atlas2 = self.atlas2(ctx);
		let (title, place) = self.cur.and_then(|i| self.slots.get(i)).map(|s| (s.title.clone(), s.sub.clone())).unwrap_or_default();
		let Some(d) = self.data.as_ref() else { return };
		let (logged, total) = es::mons_logged(g, d, &self.mons);
		let height = ui.available_height();
		let bounds = ui.max_rect().expand2(Vec2::new(16.0, 10.0));
		let ui = &mut ui.new_child(egui::UiBuilder::new().max_rect(bounds.shrink2(Vec2::new(15.0, 10.0))));
		let width = ui.available_width() - 7.0;
		let wide = width >= 850.0;
		const GAP: f32 = 12.0;
		let sw = if wide { ((width - GAP) * 0.55).round() } else { width };
		if let Some(n) = self.note.as_ref() {
			note::spread(ui, n, &p, bounds, 5, wide.then(|| ui.max_rect().min.x + sw + GAP / 2.0));
		}
		const RULE_Y: f32 = 84.0;
		egui::ScrollArea::vertical()
			.id_salt("general")
			.auto_shrink([false, false])
			.show(ui, |area| {
				let top = area.cursor().min.y;
				let (ink, label) = if p.dark { (p.text, p.muted) } else { (note::INK, note::LABEL) };
				title_line(area, if title.is_empty() { "—" } else { title.as_str() }, 26.0, ink, sw);
				title_line(area, &place, 14.0, label, sw);
				area.add_space(7.0);
				let head_h = area.cursor().min.y - top;
				let rw = if wide { width - sw - GAP } else { width };
				let side = sw >= 700.0;
				let fields_h = if side { 192.0f32 } else { 333.0 }.max(self.fields_need);
				let sh = if wide { (height - head_h - fields_h - GAP).round().clamp(345.0, 620.0) } else { (width * 0.72).round().clamp(320.0, 540.0) };
				let rh = if wide { (sh + 25.0).min(650.0) } else { sh };
				let fields_top = sh + 4.0;
				let rec_top = if wide { 0.0 } else { fields_top + fields_h + GAP };
				let (content, _) = area.allocate_exact_size(Vec2::new(width, (fields_top + fields_h).max(rec_top + rh).max(if wide { height - head_h } else { 0.0 })), Sense::hover());
				let at = |x: f32, y: f32, w: f32, h: f32| Rect::from_min_size(content.min + Vec2::new(x, y), Vec2::new(w, h));
				let right_end = if area.max_rect().width() < width + 6.0 { content.min.x + width } else { bounds.max.x - PAGE_PAD };
				let fold = content.min.x + sw + GAP / 2.0;
				self.page_ends = if wide {
					[(bounds.min.x + PAGE_PAD, fold - PAGE_PAD), (page_start(fold, bounds.max.x), right_end)]
				} else {
					[(page_start(bounds.min.x, bounds.max.x), right_end); 2]
				};
				let mut su = area.new_child(egui::UiBuilder::new().max_rect(at(0.0, 0.0, sw, sh)).id_salt("student"));
				if g.rv.is_some() {
					self.reverie_card(&mut su, RULE_Y * rh / sh, &atlas, &atlas2);
				} else if g.is34() {
					self.instructor_card(&mut su, RULE_Y * rh / sh, &atlas, &atlas2);
				} else {
					self.student_card(&mut su, RULE_Y * rh / sh, &atlas, &atlas2);
				}
				let mut fu = area.new_child(egui::UiBuilder::new().max_rect(at(0.0, fields_top, sw, content.height() - fields_top)).id_salt("fields"));
				let corner = if wide { content.height() - fields_top } else { fields_h };
				self.general_fields(&mut fu, side, corner, &atlas);
				let mut ru = area.new_child(egui::UiBuilder::new().max_rect(at(if wide { sw + GAP } else { 0.0 }, rec_top, rw, rh)).id_salt("record"));
				self.mons_record(&mut ru, logged, total, true);
			})
			.middle_scroll(ui);
	}

	/// Student Identification, like the student page of the game's notebook: captions are I_SYSTEM.note2; portrait, medals and stamp are note1; the
	/// emblem is I_NOTE_ICONS.note_ic_main. The game sets the rank by AP; AP, Extracurricular Activities and Field Study Tasks can be
	/// edited, medals are clicked (script flags). In CS-2, while Rean is away from the academy (flag 0x1957, Prologue / Act 1), the
	/// game doesn't show the rank, and the portrait is the one in the coat.
	///
	/// Student Identification — как страница студента записной книжки игры: подписи — I_SYSTEM.note2, портрет, медали, печать — note1,
	/// герб — I_NOTE_ICONS.note_ic_main. Ранг игра ставит по AP; AP, Extracurricular Activities, Field Study Tasks правятся, медали —
	/// щелчком (флаги сценария). У CS-2, пока Рин вне академии (флаг 0x1957, Prologue / Act 1), игра не показывает ранг; портрет
	/// тогда — в пальто.
	fn student_card(&mut self, ui: &mut egui::Ui, rule_y: f32, atlas: &Option<egui::TextureHandle>, atlas2: &Option<egui::TextureHandle>) {
		let p = self.pal;
		let g = self.profile();
		let rank_rows = rank_rows(g.ranks.iter().map(|&(nm, t, rew)| (nm, t, rew.to_vec())), &self.items, atlas, atlas2);
		let items = &self.items;
		let (Some(n), Some(d)) = (self.note.as_ref(), self.data.as_mut()) else { return };
		let mut b = note::Book::new(n, ui, ui.max_rect());
		if p.dark {
			b = b.darken(&p);
		}
		let (ink, lab) = (b.ink, b.label);
		b.place("student/crest", 525.0, 84.0, 630.0, 685.0, note::white_a(if p.dark { 64 } else { 150 }));
		b.text(73.0, 66.0, 'l', "Student Identification", 40.0, ink, 0.0);
		b.rule_px(self.page_ends[0], rule_y, 1.0);
		let away = g.rank_hidden.is_some_and(|f| g.flag(d, f));
		b.place("student/portrait", 69.0, 105.0, 410.0, 433.0, Color32::WHITE);
		let rank = g.student_rank(d);
		let mut rows = vec!["Name", "Class", "Rank", "Current AP", "Extracurricular Activities"];
		if g.field_study.is_some() {
			rows.push("Field Study Tasks");
		}
		for (i, nm) in rows.iter().enumerate() {
			let y = 145.0 + i as f32 * 57.0;
			b.text(505.0, y, 'l', nm, 34.0, lab, 640.0);
			match i {
				0 | 1 => b.text(1154.0, y, 'r', g.student[i], 37.0, ink, 405.0),
				2 => {
					let v = if away { String::new() } else { g.ranks[rank].0.replace("Rank ", "") };
					b.text(1154.0, y, 'r', &v, 37.0, ink, 405.0);
					label_help(ui, &p, "st_rank_help", b.at(505.0, y).x + b.text_width(nm, 34.0), b.at(0.0, y).y, |u| rank_table(u, &p, "Student ranks — set by the game from AP", "AP", &rank_rows, Some(rank)));
				}
				_ => {
					let at = match i {
						4 => g.extra,
						5 => g.field_study.unwrap_or(g.extra),
						_ => 0,
					};
					let (mut v, max) = if i == 3 { (g.shown_ap(d), es::AP_MAX + g.bonus_ap(d)) } else { (es::u32_at(d, at), 999) };
					let shown = v.to_string();
					let resp = note::field(ui, &b, &mut self.book_edit, &format!("st{i}"), b.rect(905.0, y - 24.0, 1158.0, y + 24.0), &mut v, 0..=max, drag_speed(max as f64), None, true, &shown, 37.0);
					if resp.changed() {
						if i == 3 { g.set_shown_ap(d, v) } else { es::set_u32(d, at, v) }
					}
					if i == 3 {
						resp.on_hover_text("Editing AP also sets the rank, as the game does. The game will not hand out the rewards of skipped ranks: add them on the Items tab.");
					}
				}
			}
			b.line(505.0, y + 29.0, 1157.0);
		}
		let flame = if p.dark { p.muted } else { Color32::WHITE };
		b.place("student/flame", 75.0, 529.0, 29.0, 39.0, flame);
		b.text(114.0, 552.0, 'l', g.student[2], 33.0, ink, 445.0);
		b.place("student/flame", 577.0, 529.0, 29.0, 39.0, flame);
		b.text(616.0, 552.0, 'l', "Our Founding Principles", 33.0, ink, 550.0);
		b.rule_px(self.page_ends[0], 580.0, 1.0);
		let mut medals: Vec<(u16, String, &str)> = g.medals.iter().enumerate().map(|(i, &f)| (f, format!("student/medal{i}"), "student/slot")).collect();
		if let Some(f) = g.medal_big {
			medals.push((f, "student/medal_big".into(), "student/medal_slot"));
		}
		let mut status = None;
		for (i, (f, img, slot)) in medals.iter().enumerate() {
			let on = g.flag(d, *f);
			let big = *slot == "student/medal_slot";
			let (cx, cy) = (if big { 497.0 } else { 125.0 + i as f32 * 120.0 }, if g.medal_big.is_some() { 684.0 } else { 658.0 });
			let h = if big { 72.0 } else { 50.0 };
			b.place(slot, cx - h, cy - h, 2.0 * h, 2.0 * h, Color32::WHITE);
			b.place(img, cx - h * 0.88, cy - h * 0.88, 2.0 * h * 0.88, 2.0 * h * 0.88, if on { Color32::WHITE } else { note::white_a(if p.dark { 40 } else { 70 }) });
			let resp = ui
				.interact(b.rect(cx - h, cy - h, cx + h, cy + h), ui.id().with(("medal", *f)), Sense::click())
				.on_hover_cursor(egui::CursorIcon::PointingHand)
				.on_hover_text(medal_tip(items, g.medal_items.get(i), if on { "Medal earned — click to remove" } else { "Not earned — click to award" }));
			if resp.clicked() {
				g.set_flag(d, *f, !on);
				status = Some(if on { "Medal removed" } else { "Medal awarded" });
			}
		}
		for (i, t) in ["Apply yourself in all you do.", "Respect others, respect yourself.", "Become the foundation of the world."].iter().enumerate() {
			b.text(577.0, 619.0 + i as f32 * 50.0, 'l', &format!("{}. {t}", i + 1), 29.0, ink, 595.0);
		}
		b.place("student/seal", 1094.0, 747.0, 80.0, 106.0, Color32::WHITE);
		b.text(1080.0, 830.0, 'r', "Issued by Thors Military Academy Principal Vandyck", 26.0, lab, 1050.0);
		if let Some(s) = status {
			self.status = (s.into(), false);
		}
	}

	/// Fields below the student card: mira, difficulty, play time, sepith (in a wide window the sepith is to the right). The grid is the same in all the editors (icon -> text 5, caption -> field 15, field -> column 5).
	///
	/// Поля под карточкой студента: мира, сложность, время игры, сепит (широко — сепит справа от них). Сетка — как во всех SE
	/// (значок → текст 5, подпись → поле 15, поле → колонка 5).
	fn general_fields(&mut self, ui: &mut egui::Ui, side: bool, corner: f32, atlas: &Option<egui::TextureHandle>) {
		let p = self.pal;
		let g = self.profile();
		let (text, muted) = if p.dark { (p.text, p.muted) } else { (note::INK, Color32::from_rgb(51, 61, 69)) };
		let Some(d) = self.data.as_mut() else { return };
		const B: f32 = 15.0;
		const C: f32 = 5.0;
		const IG: f32 = 5.0;
		const FH: f32 = 27.0;
		let tw = |s: String| ui.fonts(|f| f.layout_no_wrap(s, f_num(13.0), Color32::WHITE).size().x).ceil();
		let wmax = |list: &[&str]| list.iter().map(|t| tw(format!("{t}:"))).fold(0.0, f32::max);
		let mut l1 = wmax(if g.tokens.is_some() { &["Mira", "Tokens"] } else { &["Mira"] });
		for m in g.materials {
			l1 = l1.max(wmax(&[m.1]));
		}
		let mut l2 = wmax(&["Difficulty"]);
		for (k, (nm, _)) in SEPITH.iter().enumerate() {
			let w = 24.0 + IG + tw(format!("{nm}:"));
			if k % 2 == 0 { l1 = l1.max(w) } else { l2 = l2.max(w) }
		}
		const COLGAP: f32 = 16.0;
		let labels = l1 + B + C + l2 + B;
		let area = ui.max_rect();
		let colw = if side { ((area.width() - COLGAP) / 2.0).floor() } else { area.width() };
		let fw = ((colw - labels - 2.0) / 2.0).floor().clamp(56.0, 70.0);
		let lw = labels + 2.0 * fw;
		let head = |ui: &mut egui::Ui, t: &str| {
			ui.add_space(14.0);
			ui.label(egui::RichText::new(t).font(f_semi(15.5)).color(text));
			ui.add_space(4.0);
		};
		let label = |ui: &mut egui::Ui, w: f32, t: &str| {
			ui.allocate_ui_with_layout(Vec2::new(w, FH), egui::Layout::left_to_right(egui::Align::Center), |ui| {
				ui.set_min_width(w);
				ui.set_max_width(w);
				ui.label(egui::RichText::new(format!("{t}:")).font(f_num(13.0)).color(muted));
			});
		};
		let num = |ui: &mut egui::Ui, v: &mut u32, max: u32| ui.add_sized([fw, FH], egui::DragValue::new(v).clamp_existing_to_range(false).range(0..=max).speed(drag_speed(max as f64))).changed();
		let pane = |ui: &mut egui::Ui, x: f32, y: f32, w: f32, id: &str| ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_max(Pos2::new(area.min.x + x, area.min.y + y), Pos2::new(area.min.x + x + w, area.max.y))).id_salt(id));
		let mut err = None;
		let block = {
			let mut ui = pane(ui, 0.0, 0.0, lw + 2.0, "f1");
			let mut diff_bottom = area.min.y;
			ui.spacing_mut().item_spacing = Vec2::new(B, 5.0);
			ui.horizontal_top(|ui| {
				ui.vertical(|ui| {
					ui.set_width(l1 + B + fw);
					head(ui, "Currency");
					ui.horizontal(|ui| {
						label(ui, l1, "Mira");
						let mut mira = es::u32_at(d, g.mira);
						if num(ui, &mut mira, es::MIRA_MAX) {
							es::set_u32(d, g.mira, mira);
						}
					});
					for &(id, nm, full) in g.materials {
						ui.horizontal(|ui| {
							label(ui, l1, nm);
							let mut v = g.count(d, id);
							let r = ui.add_sized([fw, FH], egui::DragValue::new(&mut v).clamp_existing_to_range(false).range(0..=es::MATERIAL_MAX).speed(drag_speed(es::MATERIAL_MAX as f64)));
							if r.changed()
								&& let Err(e) = g.set_count_max(d, id, v, es::MATERIAL_MAX)
							{
								err = Some(e);
							}
							if full != nm {
								r.on_hover_text(full);
							}
						});
					}
					if let Some(at) = g.tokens {
						ui.horizontal(|ui| {
							label(ui, l1, "Tokens");
							let mut v = es::u32_at(d, at);
							if num(ui, &mut v, es::TOKENS_MAX) {
								es::set_u32(d, at, v);
							}
						});
					}
				});
				ui.add_space(C - B);
				ui.vertical(|ui| {
					head(ui, "Difficulty");
					let mut v = d[g.difficulty];
					let v0 = v;
					ui.horizontal(|ui| {
						label(ui, l2, "Difficulty");
						combo_height(ui, FH);
						egui::ComboBox::from_id_salt("diff").width(96.0).selected_text(g.difficulty_name(v)).show_ui(ui, |ui| {
							for &(k, t) in g.difficulties.iter() {
								ui.selectable_value(&mut v, k, t);
							}
						});
					});
					if v != v0 {
						d[g.difficulty] = v;
					}
					diff_bottom = ui.min_rect().max.y;
				});
			});
			let y = diff_bottom;
			{
				let flag = g.ng_flag;
				let x = ui.max_rect().min.x + l1 + B + fw + C;
				let line = Rect::from_min_max(Pos2::new(x, y + 8.0), Pos2::new(x + 140.0, y + 30.0));
				let mut r = ui.new_child(egui::UiBuilder::new().max_rect(line).layout(egui::Layout::left_to_right(egui::Align::Center)));
				let was = g.flag(d, flag);
				let mut on = was;
				checkbox(&mut r, &p, &mut on, "New Game+", 16.0, f_body(13.0)).on_hover_text(match g.key {
					"cs1" => "Second playthrough: Mihct has a different exchange list, tutorials are skipped. The save's own flag.",
					"cs2" => "Second playthrough: three new pickups in dungeons, the strange chill in the valley near Ymir, the Black Records with Thomas and Rosine, +15 levels for Lloyd and Rixia in the intermission. The save's own flag.",
					"cs4" => "Second playthrough: tutorials are skipped; this game has no extra content for it. The save's own flag.",
					"rv" => "Second playthrough: tutorials and Reverie Corridor tips are skipped; this game has no extra content for it. The save's own flag.",
					_ => "Second playthrough: Professor Schmidt forges Black Zemurian Ore weapons as early as Chapter 4 instead of the Final Chapter; tutorials are skipped. The save's own flag.",
				});
				if on != was {
					g.set_flag(d, flag, on);
				}
			}
			ui.min_rect().max.y - area.min.y
		};
		let low = {
			let mut ui = pane(ui, if side { colw + COLGAP } else { 0.0 }, if side { 0.0 } else { block }, lw + 2.0, "f2");
			ui.spacing_mut().item_spacing = Vec2::new(B, 5.0);
			head(&mut ui, "Sepith");
			for row in 0..SEPITH.len() / 2 {
				ui.horizontal(|ui| {
					for k in [row * 2, row * 2 + 1] {
						let w = if k % 2 == 0 { l1 } else { l2 };
						ui.allocate_ui_with_layout(Vec2::new(w, FH), egui::Layout::left_to_right(egui::Align::Center), |ui| {
							ui.set_min_width(w);
							ui.spacing_mut().item_spacing.x = IG;
							atlas_cell(ui, atlas, g.sepith_cell + SEPITH[k].1, 24.0);
							ui.label(egui::RichText::new(format!("{}:", SEPITH[k].0)).font(f_num(13.0)).color(muted));
						});
						let o = if k < 7 { g.sepith + k * 4 } else { g.mass };
						let mut v = es::u32_at(d, o);
						if num(ui, &mut v, es::SEPITH_MAX) {
							es::set_u32(d, o, v);
						}
						if k % 2 == 0 {
							ui.add_space(C - B);
						}
					}
				});
			}
			ui.min_rect().max.y - area.min.y
		};
		let natural = if side { block.max(low - 58.0) } else { low + 6.0 };
		let y = natural.max(corner - PLAY_TIME_H);
		let need = (natural + PLAY_TIME_H).ceil();
		if need != self.fields_need {
			self.fields_need = need;
			ui.ctx().request_repaint();
		}
		let at = g.playtime;
		let secs = f64::from_le_bytes(d[at..at + 8].try_into().unwrap()).max(0.0);
		let whole = secs as u64;
		let r = Rect::from_min_size(area.min + Vec2::new(0.0, y), Vec2::new(area.width(), PLAY_TIME_H));
		if let Some((h, m, s)) = play_time_block(ui, r, (text, muted), ((whole / 3600) as u32, (whole % 3600 / 60) as u32, (whole % 60) as u32), es::PLAYTIME_HOURS_MAX) {
			let v = (h as u64 * 3600 + m as u64 * 60 + s as u64) as f64 + (secs - whole as f64);
			d[at..at + 8].copy_from_slice(&v.to_le_bytes());
		}
		if let Some(e) = err {
			self.status = (e, true);
		}
	}

	fn party(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
		egui::ScrollArea::vertical().id_salt("party").auto_shrink([false, false]).show(ui, |ui| {
			self.lineup(ui, ctx);
		}).middle_scroll(ui);
	}

	/// Party, as in the other editors: in battle (4), reserve (up to 3), can be added; dragging or two clicks swap the cards.
	///
	/// Отряд, как в других редакторах: в бою (4), запас (до 3), можно добавить — перетаскивание или два щелчка меняют карточки местами.
	fn lineup(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
		if zones_touched() {
			(self.lsel, self.zsel) = (None, None);
			self.save_settings();
		}
		if self.profile().is34() {
			return self.lineup34(ui, ctx);
		}
		let p = self.pal;
		let g = self.profile();
		let (list, have) = {
			let Some(d) = self.data.as_ref() else { return };
			let list = g.lineup(d);
			let have: Vec<u32> = g.addable(d).into_iter().filter(|t| !list.contains(t) && (self.show_hidden || !g.hidden.contains(t))).collect();
			(list, have)
		};
		let at = |pos: LPos| match pos {
			LPos::Line(i) => list.get(i).copied(),
			LPos::Avail(j) => have.get(j).copied(),
		};
		if self.lsel.is_some_and(|s| at(s).is_none()) {
			self.lsel = None;
		}
		let faces: HashMap<u32, Option<egui::TextureHandle>> = list.iter().chain(have.iter()).map(|&t| (t, self.face(ctx, t as usize))).collect();
		let names: HashMap<u32, String> = list.iter().chain(have.iter()).map(|&t| (t, self.name(t as usize))).collect();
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
			let selected = this.lsel == Some(pos);
			let hovered_drop = dragging && ui.rect_contains_pointer(Rect::from_min_size(ui.cursor().min, cs.size));
			let r = lineup_card(ui, &p, cs, faces.get(&c).and_then(|t| t.as_ref()), &card_name(&names[&c], c, self.show_hidden), tag, selected, hovered_drop);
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
			if g.is_guest(c) {
				"guest"
			} else {
				["in party", "reserve", "not in party"][zone as usize]
			}
		};
		let z0 = zone(ui, "party", "In party", &mut |ui| {
			for i in 0..es::LINEUP_ACTIVE {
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
			for (i, &c) in list.iter().enumerate().skip(es::LINEUP_ACTIVE) {
				card_at(self, ui, LPos::Line(i), c, false, tag(c, 1));
			}
			if list.len() < es::LINEUP_MAX {
				drop_slot(ui, "drag here, or select a card and click here", 1);
			}
		});
		let z2 = zone(ui, "avail", "Can be added", &mut |ui| {
			for (j, &c) in have.iter().enumerate() {
				card_at(self, ui, LPos::Avail(j), c, false, &hidden_tag(tag(c, 2), g.hidden.contains(&c)));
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
				LPos::Line(i) => tag(c, if i < es::LINEUP_ACTIVE { 0 } else { 1 }),
				LPos::Avail(_) => tag(c, 2),
			};
			lineup_ghost(ctx, &p, SMALL, pos, faces.get(&c).and_then(|t| t.as_ref()), &card_name(&names[&c], c, self.show_hidden), sub);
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
			&& let Some(d) = self.data.as_mut()
		{
			g.set_lineup(d, &new);
		}
	}

	/// Battle, the enemy journal, like the game's Note -> Battle: above it "Fully logged N of M" (the EX sections are not counted, as in the
	/// game's Entries Obtained), "Clear all", "Log all" and the card's difficulty; Record and the section folders on the left, the
	/// Record page (Combat History) or the enemy card on the right.
	///
	/// Battle — журнал врагов, как Note → Battle игры: над ним «Записано полностью N из M» (разделы EX, как в Entries
	/// Obtained игры, не считаются), «Снять всех», «Отметить всех» и сложность карточки; слева Record и папки разделов, справа
	/// страница Record (Combat History) или карточка врага.
	fn battle(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
		let g = self.profile();
		let p = self.pal;
		if self.mons.is_empty() {
			ui.label(egui::RichText::new("No enemy list for this game in data.dat next to the program.").font(f_body(13.0)).color(p.muted));
			return;
		}
		self.ensure_note();
		let atlas = self.atlas(ctx);
		let atlas2 = self.atlas2(ctx);
		let Some(d) = self.data.as_ref() else { return };
		let journal: HashMap<String, u16> = g.journal(d).into_iter().collect();
		let is_full = |id: &String| journal.get(id).is_some_and(|&f| es::journal_full(f));
		let (full_n, total_n) = es::mons_logged(g, d, &self.mons);
		let save_diff = d[g.difficulty];
		let cur = self.cur.unwrap_or(usize::MAX);
		let diff = self.mon_diff.filter(|x| x.0 == cur).map_or(save_diff, |x| x.1);
		let mut set_all: Option<bool> = None;
		let mut new_diff: Option<Option<(usize, u8)>> = None;
		ui.horizontal(|ui| {
			if g.rv.is_some() {
				ui.label(egui::RichText::new(format!("Fully logged {} of {}", full_n, total_n)).font(f_semi(14.0)).color(p.text)).on_hover_text("Like Info Registered in game: Trial Door, Void Spires, Dreamland Hills, Daydreams, Other and Corridor strata 5, 6, 7 and 0 are not counted");
			} else {
				ui.label(egui::RichText::new(format!("Fully logged {} of {} (EX not counted)", full_n, total_n)).font(f_semi(14.0)).color(p.text));
			}
			ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
				if small_button(ui, &p, "Clear all", None, 28.0, true, p.muted).on_hover_text("All enemies are removed from the log").clicked() {
					set_all = Some(false);
				}
				if small_button(ui, &p, "Log all", None, 28.0, true, p.text).on_hover_text("All enemies are logged fully (CS-2…CS-4: with the level from the game table)").clicked() {
					set_all = Some(true);
				}
				ui.add_space(4.0);
				let order: Vec<u8> = g.difficulties.iter().map(|x| x.0).collect();
				let names: Vec<String> = g.difficulties.iter().map(|&(k, n)| if k == save_diff { format!("{} — this save", n) } else { n.to_string() }).collect();
				let mut sel = order.iter().position(|&k| k == diff).unwrap_or(0);
				if combo(ui, &p, "mdiff", &names, &mut sel, 210.0, 28.0, 6, f_body(13.0)) {
					let v = order[sel];
					new_diff = Some((v != save_diff).then_some((cur, v)));
				}
				if ui.available_width() > 80.0 {
					ui.label(egui::RichText::new("Difficulty").font(f_body(13.0)).color(p.muted)).on_hover_text("The card shows numbers for this difficulty; the save does not change");
				}
			});
		});
		ui.add_space(6.0);
		let full = ui.available_rect_before_wrap();
		let lw = 300.0;
		let left = Rect::from_min_size(full.min, Vec2::new(lw, full.height()));
		let right = Rect::from_min_max(Pos2::new(full.min.x + lw + 14.0, full.min.y), full.max);
		let mut toggle: Option<usize> = None;
		let mut select: Option<Option<usize>> = None;
		let mut fold: Option<String> = None;
		{
			ui.painter().rect_filled(left, 5, p.surface);
			let mut c = ui.new_child(egui::UiBuilder::new().max_rect(left.shrink(8.0)));
			egui::ScrollArea::vertical().id_salt(("mons", g.key)).auto_shrink([false, false]).show(&mut c, |ui| {
				let w = ui.available_width();
				let row = |ui: &mut egui::Ui, h: f32| ui.allocate_exact_size(Vec2::new(w, h), Sense::click());
				let (r, resp) = row(ui, 36.0);
				ui.painter().rect_filled(r, 5, if self.mon_sel.is_none() { p.sel } else if resp.hovered() { p.div2 } else { p.surface });
				row_border(ui.painter(), &p, r);
				ui.painter().text(Pos2::new(r.min.x + 12.0, r.center().y), Align2::LEFT_CENTER, "◆ Record", f_semi(14.5), p.text);
				ui.painter().text(Pos2::new(r.max.x - 10.0, r.center().y), Align2::RIGHT_CENTER, format!("{full_n}/{total_n}"), f_body(12.5), p.muted);
				if resp.clicked() {
					select = Some(None);
				}
				ui.add_space(4.0);
				for (area, list) in es::mon_areas(&self.mons) {
					let done = list.iter().filter(|&&j| is_full(&self.mons[j].id)).count();
					let known = done > 0;
					let open = self.mon_open.contains(&area);
					let (r, resp) = row(ui, 34.0);
					ui.painter().rect_filled(r, 5, if resp.hovered() { p.div2 } else { p.surface });
					row_border(ui.painter(), &p, r);
					let tc = if known { p.text } else { p.muted };
					ui.painter().text(Pos2::new(r.min.x + 10.0, r.center().y), Align2::LEFT_CENTER, if open { "▾" } else { "▸" }, f_body(13.0), tc);
					paint_icon(ui, folder_icon(done, list.len()), Rect::from_center_size(Pos2::new(r.min.x + 32.0, r.center().y), Vec2::splat(15.0)), if known { folder_gold(&p) } else { p.muted });
					paint_text_clipped(ui, Rect::from_min_max(Pos2::new(r.min.x + 46.0, r.min.y), Pos2::new(r.max.x - 52.0, r.max.y)), if known { &area } else { "????" }, f_semi(13.5), tc, Align2::LEFT_CENTER);
					ui.painter().text(Pos2::new(r.max.x - 10.0, r.center().y), Align2::RIGHT_CENTER, format!("{done}/{}", list.len()), f_body(12.0), if done == list.len() { p.ok_strong } else { p.muted });
					if resp.clicked() {
						fold = Some(area.clone());
					}
					if open {
						for &j in &list {
							let m = &self.mons[j];
							let st = journal.get(&m.id).map(|&f| if es::journal_full(f) { 2 } else { 1 }).unwrap_or(0);
							let (full, resp) = row(ui, 36.0);
							let r = Rect::from_min_max(Pos2::new(full.min.x + 40.0, full.min.y), full.max);
							if self.mon_sel == Some(j) || resp.hovered() {
								ui.painter().rect_filled(r, 5, if self.mon_sel == Some(j) { p.sel } else { p.div2 });
							}
							row_border(ui.painter(), &p, r);
							let bx = Rect::from_center_size(Pos2::new(full.min.x + 20.0, r.center().y), Vec2::splat(20.0));
							let bresp = ui.interact(bx.expand(4.0), ui.id().with(("mbox", j)), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
							paint_tick(ui, bx, st, bresp.hovered());
							let bresp = bresp.on_hover_text(match st {
								2 => "Fully logged — click to remove from the log",
								1 => "Partial entry — click to reveal everything",
								_ => "Not in the log — click to log fully",
							});
							if bresp.clicked() {
								toggle = Some(j);
							}
							paint_text_clipped(ui, Rect::from_min_max(Pos2::new(r.min.x + 12.0, r.min.y), Pos2::new(r.max.x - 6.0, r.max.y)), &m.name, f_body(14.0), if st > 0 { p.text } else { p.muted }, Align2::LEFT_CENTER);
							if resp.clicked() {
								select = Some(Some(j));
							}
						}
						ui.add_space(4.0);
					}
				}
			})
			.middle_scroll(&c);
		}
		let flags = self.mon_sel.filter(|&i| i < self.mons.len()).and_then(|i| journal.get(&self.mons[i].id).copied());
		let mut rc = ui.new_child(egui::UiBuilder::new().max_rect(right));
		match self.mon_sel.filter(|&i| i < self.mons.len()) {
			None => self.mons_record(&mut rc, full_n, total_n, false),
			Some(i) if g.is34() => self.mon_card34(&mut rc, i, flags, diff, &atlas, &atlas2),
			Some(i) => self.mon_card(&mut rc, i, flags, diff, &atlas, &atlas2),
		}
		if let Some(nd) = new_diff {
			self.mon_diff = nd;
		}
		if let Some(a) = fold
			&& !self.mon_open.remove(&a)
		{
			self.mon_open.insert(a);
		}
		if let Some(s) = select {
			self.mon_sel = s;
		}
		if let Some(on) = set_all {
			let d = self.data.as_mut().unwrap();
			let j: HashMap<String, u16> = g.journal(d).into_iter().collect();
			let mut err = false;
			for m in &self.mons {
				let full = j.get(&m.id).is_some_and(|&f| es::journal_full(f));
				if on && !full {
					err |= g.set_journal(d, &m.id, m.level, true).is_err();
				} else if !on && j.contains_key(&m.id) {
					let _ = g.set_journal(d, &m.id, m.level, false);
				}
			}
			self.status = if err {
				("The log is full".into(), true)
			} else if on {
				(format!("All enemies fully logged: {}", self.mons.len()), false)
			} else {
				("The enemy log is cleared".into(), false)
			};
		}
		if let Some(j) = toggle {
			let m = &self.mons[j];
			let d = self.data.as_mut().unwrap();
			let on = !g.journal(d).iter().any(|(id, f)| *id == m.id && es::journal_full(*f));
			self.status = match g.set_journal(d, &m.id, m.level, on) {
				Ok(()) if on => (format!("“{}” — fully logged", m.name), false),
				Ok(()) => (format!("“{}” — removed from the log", m.name), false),
				Err(_) => ("The log is full".into(), true),
			};
		}
	}

	/// Record page, like the game's Combat History: Combat Achievements, Combat History, Retries, Combat Skill (also Link in CS-2), Entries
	/// Obtained. The numbers can be edited. bare: without its own sheet (the General tab draws the spread under it).
	///
	/// Страница Record — как Combat History игры: Combat Achievements, Combat History, Retries, Combat Skill (у CS-2 ещё Link), Entries
	/// Obtained. Числа правятся. bare — без своего листа (вкладка General рисует под ней разворот).
	fn mons_record(&mut self, ui: &mut egui::Ui, logged: usize, total: usize, bare: bool) {
		if self.profile().is34() {
			return self.record34(ui, logged, total, bare);
		}
		let p = self.pal;
		let g = self.profile();
		let (Some(n), Some(d)) = (self.note.as_ref(), self.data.as_mut()) else { return };
		let r = ui.max_rect();
		if !bare {
			note::paper(ui, n, &p, r);
		}
		let b = note::Book::themed(n, ui, r, &p);
		if let Some(t) = b.img("monnote/emblem") {
			b.image(&t, Rect::from_center_size(b.at(900.0, 262.0), Vec2::splat(600.0 * b.k)), b.emblem_tint());
		}
		b.text(345.0, 50.0, 'c', "Combat History", 34.0, b.ink, 0.0);
		b.text(950.0, 59.0, 'r', "Entries Obtained :", 28.0, b.label, 0.0);
		b.text(1005.0, 57.0, 'l', &format!("{logged}/{total}"), 38.0, b.ink, 0.0);
		if bare {
			b.rule_px(self.page_ends[1], 84.0, 1.0);
		} else {
			b.sheet_rule(84.0, 1.0);
		}
		let edit = &mut self.book_edit;
		let mut rows = |names: &[&str], x0: f32, x1: f32, ys: &[f32]| {
			for (i, nm) in names.iter().enumerate() {
				let y = ys[i];
				b.text(x0 + 310.0, y, 'r', &format!("{nm} :"), 30.0, b.label, 300.0);
				match g.battle_stats.iter().position(|s| s == nm) {
					None => b.text(x1 - 50.0, y, 'r', "—", 36.0, b.label, 0.0),
					Some(k) => {
						let at = g.battle + k * 4;
						let mut v = es::u32_at(d, at);
						let shown = v.to_string();
						if note::field(ui, &b, edit, &format!("rec{k}"), b.rect(x1 - 230.0, y - 22.0, x1 - 48.0, y + 22.0), &mut v, 0..=es::BATTLE_MAX, drag_speed(es::BATTLE_MAX as f64), None, true, &shown, 40.0).changed() {
							es::set_u32(d, at, v);
						}
					}
				}
			}
		};
		let lines = |y0: f32, n: usize| (0..n - 1).map(|i| y0 + 30.0 + 60.0 * i as f32).collect::<Vec<_>>();
		b.pill("Combat Achievements", 32.0, 142.0);
		b.panel(30.0, 142.0, 585.0, 450.0, &lines(175.0, 5));
		rows(&["Battles", "Victories", "Character K.O.s", "Escapes", "Enemies Slain"], 30.0, 585.0, &[175.0, 235.0, 295.0, 355.0, 415.0]);
		b.pill("Combat History", 32.0, 502.0);
		b.panel(30.0, 502.0, 585.0, 750.0, &lines(537.0, 4));
		rows(&["Advantage", "Double Advantage", "Triple Advantage", "Enemy Advantage"], 30.0, 585.0, &[537.0, 597.0, 657.0, 717.0]);
		b.pill("Retries", 32.0, 802.0);
		b.panel(30.0, 802.0, 585.0, 870.0, &[]);
		rows(&["Retries"], 30.0, 585.0, &[837.0]);
		if g.battle_stats.contains(&"Overdrives") {
			b.pill("Combat Skill", 632.0, 262.0);
			b.panel(630.0, 262.0, 1202.0, 510.0, &lines(295.0, 4));
			rows(&["S-Breaks", "Counters", "Canceled Arts", "Lost Arts"], 630.0, 1202.0, &[295.0, 355.0, 415.0, 475.0]);
			b.pill("Link", 632.0, 562.0);
			b.panel(630.0, 562.0, 1202.0, 870.0, &lines(597.0, 5));
			rows(&["Link Attacks", "Assists", "Rushes", "Bursts", "Overdrives"], 630.0, 1202.0, &[597.0, 657.0, 717.0, 777.0, 837.0]);
		} else {
			b.pill("Combat Skill", 632.0, 442.0);
			b.panel(630.0, 442.0, 1202.0, 870.0, &lines(477.0, 7));
			rows(&["S-Breaks", "Counters", "Canceled Arts", "Link Attacks", "Assists", "Rushes", "Bursts"], 630.0, 1202.0, &[477.0, 537.0, 597.0, 657.0, 717.0, 777.0, 837.0]);
		}
	}

	/// Enemy card, like the game's Monster Guide page: portrait, LV…SPD, description, Elemental Efficacy on the left; Sepith, Items, Unbalance
	/// Efficacy, Status Efficacy on the right. In CS-2 the level comes from the save's journal (if logged), as in the game; the numbers
	/// are for the difficulty `diff` by the game's formulas; hovering over them shows all the difficulties.
	///
	/// Карточка врага — как страница Monster Guide игры: слева портрет, LV…SPD, описание, Elemental Efficacy; справа Sepith,
	/// Items, Unbalance Efficacy, Status Efficacy. Уровень у CS-2 — из журнала сохранения (если записан), как берёт игра;
	/// числа — на сложности `diff` по формулам игры; при наведении на числа — все сложности.
	fn mon_card(&mut self, ui: &mut egui::Ui, i: usize, flags: Option<u16>, diff: u8, atlas: &Option<egui::TextureHandle>, atlas2: &Option<egui::TextureHandle>) {
		let p = self.pal;
		let g = self.profile();
		let (Some(n), Some(d)) = (self.note.as_ref(), self.data.as_ref()) else { return };
		let m = &self.mons[i];
		let r = ui.max_rect();
		note::paper(ui, n, &p, r);
		let b = note::Book::themed(n, ui, r, &p);
		b.text(48.0, 50.0, 'l', &m.name, 42.0, note::INK, 560.0);
		b.text(1200.0, 17.0, 'r', &m.area, 24.0, note::LABEL, 560.0);
		b.panel(12.0, 84.0, 617.0, 624.0, &[]);
		let side = 256.0 * 1.43 * b.k;
		if let Some(t) = self.game.and_then(|gm| self.pics.pack_sized(ui.ctx(), &format!("{}/mons/{}.webp", gm.short(), m.id), side)) {
			b.image(&t, b.fix(25.0 - 26.0 * 1.43, 92.0 - 22.0 * 1.43, 256.0 * 1.43, 256.0 * 1.43), Color32::WHITE);
		}
		let level = match g.journal_level(d, &m.id) {
			0 => m.level,
			x => x,
		};
		let base = m.base(level);
		let nums = base.map(|x| g.mon_nums(x, diff));
		let v = |k: usize| nums.map_or("—".to_string(), |x| x[k].to_string());
		for (k, (lab, val)) in [("L V", level.to_string()), ("HP", v(0)), ("EXP", v(1)), ("STR", v(2)), ("DEF", v(3)), ("ATS", v(4)), ("ADF", v(5)), ("SPD", v(6))].iter().enumerate() {
			let y = 115.0 + 36.5 * k as f32;
			b.text(330.0, y, 'l', lab, 30.0, if k < 3 { note::LABEL } else { note::STAT_BLUE }, 0.0);
			b.text(577.0, y - 2.0, 'r', val, 34.0, note::INK, 0.0);
			b.pt.line_segment([b.at(328.0, y + 17.0), b.at(600.0, y + 17.0)], Stroke::new(1.0_f32, b.dark.unwrap_or(note::RULE)));
		}
		if let Some(base) = base {
			ui.interact(b.rect(320.0, 95.0, 610.0, 395.0), ui.id().with(("mon_diff", i)), Sense::hover()).on_hover_ui(|u| {
				u.label(egui::RichText::new("Numbers per difficulty (EXP does not change)").font(f_semi(13.0)).color(p.text));
				for &(dk, dn) in es::DIFFICULTY.iter() {
					let q = g.mon_nums(base, dk);
					let mark = if dk == diff { "◆ " } else { "   " };
					u.label(egui::RichText::new(format!("{mark}{dn}:  HP {} · STR {} · DEF {} · ATS {} · ADF {} · SPD {}", q[0], q[2], q[3], q[4], q[5], q[6])).font(f_num(12.5)).color(if dk == diff { p.text } else { p.muted }));
				}
			});
		}
		b.ruled(26.0, 603.0, 460.25, 52.5, 3);
		for (k, l) in m.desc.lines().take(4).enumerate() {
			b.text(38.0, 434.0 + 52.5 * k as f32, 'l', l, 38.0, note::INK, 565.0);
		}
		b.pill("Elemental Efficacy", 20.0, 682.0);
		b.panel(12.0, 682.0, 617.0, 882.0, &[]);
		const BAR: [[u8; 3]; 7] = [[217, 128, 74], [100, 140, 210], [192, 104, 112], [122, 182, 104], [140, 145, 155], [230, 218, 150], [232, 232, 232]];
		for (k, &val) in m.elems.iter().enumerate() {
			let (rgt, row) = (k >= 4, if k >= 4 { k - 4 } else { k });
			let (y, x) = (710.0 + 47.7 * row as f32, if rgt { 300.0 } else { 0.0 });
			if let Some(t) = b.img(&format!("monnote/elem_{k}")) {
				b.image(&t, Rect::from_center_size(b.at(37.0 + x, y), Vec2::splat(36.0 * b.k)), Color32::WHITE);
			}
			b.text(112.0 + x, y, 'r', &val.to_string(), 34.0, note::INK, 0.0);
			let bar = b.rect(128.0 + x, y - 7.0, 306.0 + x, y + 7.0);
			let cr = (2.0 * b.k).round().clamp(1.0, 6.0) as u8;
			b.pt.rect_filled(bar, cr, Color32::from_rgb(40, 40, 46));
			let c = BAR[k];
			b.pt.rect_filled(Rect::from_min_size(bar.min, Vec2::new(bar.width() * val.min(200) as f32 / 200.0, bar.height())), cr, Color32::from_rgb(c[0], c[1], c[2]));
		}
		b.pill("Sepith", 633.0, 80.0);
		b.panel(630.0, 80.0, 1228.0, 202.0, &[]);
		let sep = m.sepith_at(level);
		for (k, (_, cell)) in SEPITH.iter().enumerate() {
			let (y, x) = (112.0 + 48.0 * (k / 4) as f32, 660.0 + 141.5 * (k % 4) as f32);
			paint_cell(ui, atlas, atlas2, g.sepith_cell + *cell, Rect::from_center_size(b.at(x, y), Vec2::splat(34.0 * b.k)));
			b.text(x + 88.0, y, 'r', &sep[k].to_string(), 34.0, note::INK, 0.0);
		}
		b.pill("Items", 633.0, 257.0);
		b.panel(630.0, 257.0, 1228.0, 382.0, &[]);
		for (k, &(id, chance)) in m.items.iter().filter(|x| x.0 != 0 && x.0 != es::EMPTY).take(2).enumerate() {
			let y = 292.0 + 57.0 * k as f32;
			let it = self.items.iter().find(|x| x.id == id);
			if let Some(it) = it {
				paint_cell(ui, atlas, atlas2, it.icon, Rect::from_center_size(b.at(685.0, y), Vec2::splat(34.0 * b.k)));
			}
			b.text(712.0, y, 'l', &it.map_or(format!("#{id}"), |it| it.name.clone()), 38.0, note::INK, 420.0);
			b.text(1205.0, y, 'r', &format!("{chance}%"), 24.0, note::LABEL, 0.0);
		}
		b.pill("Unbalance Efficacy", 633.0, 440.0);
		b.panel(630.0, 440.0, 1228.0, 520.0, &[]);
		for (k, &val) in m.unbalance.iter().enumerate() {
			let x = 708.0 + 148.5 * k as f32;
			if let Some(t) = b.img(&format!("monnote/unbal_{k}{}", if p.dark { "" } else { "_light" })) {
				b.image(&t, Rect::from_center_size(b.at(x, 465.0), Vec2::splat(46.0 * b.k)), Color32::WHITE);
			}
			paint_stars(&b, &p, val, x, 497.0, 102.0, 30.0, false);
		}
		b.pill("Status Efficacy", 633.0, 580.0);
		b.panel(630.0, 580.0, 1228.0, 882.0, &[]);
		for (k, &val) in m.status.iter().take(15).enumerate() {
			let (y, x) = (632.0 + 51.75 * (k % 5) as f32, 665.0 + 195.0 * (k / 5) as f32);
			if let Some(t) = b.img(&format!("monnote/status_{k}")) {
				b.image(&t, Rect::from_center_size(b.at(x, y), Vec2::splat(38.0 * b.k)), Color32::WHITE);
			}
			b.text(x + 28.0, y, 'l', es::STATUS_NAMES[k], 30.0, note::LABEL, 80.0);
			b.text(x + 168.0, y, 'r', &val.to_string(), 30.0, note::INK, 0.0);
		}
		if !flags.is_some_and(es::journal_full) {
			let msg = if flags.is_some() { "Partial entry — some data is hidden in game; the tick in the list logs it fully" } else { "Not in the log — hidden in game; the tick in the list logs it" };
			b.text(620.0, 72.0, 'c', msg, 16.0, Color32::from_rgb(176, 96, 20), 0.0);
		}
	}

	/// Item icon: for sepith (internal items without an icon in the game's table) the crystals, as in General.
	///
	/// Значок предмета: сепит (в таблице игры служебные, без значка) — кристаллы, как на «Общем».
	fn item_icon(&self, id: u16) -> u32 {
		match self.profile().sepith_k(id) {
			Some(k) => self.profile().sepith_cell + k as u32,
			None => self.items.iter().find(|x| x.id == id).map_or(0, |it| it.icon),
		}
	}

	/// Fishing, like the game's Fishing Book: above the book "Varieties caught N of M", "Clear all", "Log all"; on the left Record and the fish
	/// with pictures (one that isn't caught is a gray "? ? ? ?" plate, as in the game), on the right the notebook sheet: Records (Angler
	/// Rank is chosen with a click, Times Fished, points, rods) or the fish page (rarity, points, description, record and count, Effect,
	/// rewards, places). A tick means caught once in the largest size (the highest rank), all the places; Angler Rank grows as in the game.
	///
	/// Fishing — как Fishing Book игры: над книгой «Поймано видов N из M», «Снять всех», «Отметить всех»; слева Record и рыбы
	/// с рисунком (непойманная — серая плашка «? ? ? ?», как в игре), справа лист блокнота: Records (Angler Rank — щелчок
	/// выбирает, Times Fished, очки, удочки) или страница рыбы (редкость, очки, описание, рекорд и сколько поймана, Effect,
	/// награды, места ловли). Галка — поймана 1 раз в самом крупном размере (высший ранг), все места ловли; Angler Rank растёт, как в игре.
	fn fishing(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
		let g = self.profile();
		let p = self.pal;
		if self.fishes.is_empty() {
			ui.label(egui::RichText::new("No fish list for this game in data.dat next to the program.").font(f_body(13.0)).color(p.muted));
			return;
		}
		self.ensure_note();
		let atlas = self.atlas(ctx);
		let atlas2 = self.atlas2(ctx);
		let short = self.game.unwrap_or_default().short();
		let Some(d) = self.data.as_ref() else { return };
		let caught_n = self.fishes.iter().filter(|f| g.fish_known(d, f.id)).count();
		let mut catch_all: Option<bool> = None;
		ui.horizontal(|ui| {
			ui.label(egui::RichText::new(format!("Kinds caught {} of {}", caught_n, self.fishes.len())).font(f_semi(14.0)).color(p.text));
			ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
				if small_button(ui, &p, "Clear all", None, 28.0, true, p.muted).on_hover_text(if g.is34() { "All fish become uncaught: their pages close again, the anglers’ catches go down." } else { "All fish become uncaught: their pages close again. The Angler Rank stays (the game never lowers it)." }).clicked() {
					catch_all = Some(false);
				}
				if small_button(ui, &p, "Catch all", None, 28.0, true, p.text).on_hover_text(if g.is34() { "Uncaught fish: caught once at the largest size, every fishing spot the book has room for, angler — Rean. Caught fish stay as they are." } else { "Uncaught fish: caught once at the largest size (top rank), every fishing spot the book has room for. Caught fish stay as they are." }).clicked() {
					catch_all = Some(true);
				}
			});
		});
		ui.add_space(6.0);
		let full = ui.available_rect_before_wrap();
		let lw = 300.0;
		let left = Rect::from_min_size(full.min, Vec2::new(lw, full.height()));
		let right = Rect::from_min_max(Pos2::new(full.min.x + lw + 14.0, full.min.y), full.max);
		let mut select: Option<Option<usize>> = None;
		let mut toggle: Option<usize> = None;
		{
			ui.painter().rect_filled(left, 5, p.surface);
			let mut c = ui.new_child(egui::UiBuilder::new().max_rect(left.shrink(8.0)));
			egui::ScrollArea::vertical().id_salt(("fish", g.key)).auto_shrink([false, false]).show(&mut c, |ui| {
				ui.spacing_mut().item_spacing.y = 4.0;
				let (r, resp) = list_row(ui, &p, 40.0, self.fish_sel.is_none());
				ui.painter().text(r.center(), Align2::CENTER_CENTER, if g.is34() { "Caught" } else { "Record" }, f_semi(15.0), p.text);
				if resp.clicked() {
					select = Some(None);
				}
				const ROW: f32 = 46.0;
				for (j, f) in self.fishes.iter().enumerate() {
					let known = g.fish_known(d, f.id);
					ui.horizontal(|ui| {
						ui.set_height(ROW);
						let tip = if known { "Caught — click to remove" } else { "Not caught — click: caught once at the largest size (top rank), every fishing spot the book has room for" };
						if tick(ui, if known { 2 } else { 0 }).on_hover_text(tip).clicked() {
							toggle = Some(j);
						}
						let (rr, mut resp) = list_row(ui, &p, ROW, self.fish_sel == Some(j));
						if known {
							let fr = Rect::from_min_size(rr.min + Vec2::new(4.0, 1.0), Vec2::new(70.0, ROW - 2.0));
							ui.painter().rect_filled(fr, 5, fish_tile(&p, true));
							if let Some(t) = self.pics.pack_sized(ui.ctx(), &format!("{short}/fish/{}.png", f.id), 70.0) {
								let q = fr.shrink(2.0);
								let [tw, th] = t.size();
								let z = (q.width() / tw as f32).min(q.height() / th as f32);
								ui.painter().image(t.id(), Rect::from_center_size(q.center(), Vec2::new(tw as f32 * z, th as f32 * z)), Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE);
							}
							paint_text_clipped(ui, Rect::from_min_max(Pos2::new(fr.max.x + 10.0, rr.min.y), Pos2::new(rr.max.x - 6.0, rr.max.y)), &f.name, f_body(14.5), p.text, Align2::LEFT_CENTER);
						} else {
							ui.painter().rect_filled(rr.shrink(2.0), 5, p.muted.gamma_multiply(0.35));
							ui.painter().text(rr.center(), Align2::CENTER_CENTER, "? ? ? ?", f_semi(15.0), p.muted);
							resp = resp.on_hover_text(format!("{} — not caught yet", f.name));
						}
						if resp.clicked() {
							select = Some(Some(j));
						}
					});
				}
			})
			.middle_scroll(&c);
		}
		if let Some(s) = select {
			self.fish_sel = s;
		}
		let fishes = &self.fishes;
		let d = self.data.as_mut().unwrap();
		let spots = &self.spots;
		let known_n = |d: &[u8]| fishes.iter().filter(|x| g.fish_known(d, x.id)).count();
		if let Some(all) = catch_all {
			let was = g.angler_rank(d);
			for f in fishes {
				let on = g.fish_known(d, f.id);
				if all && !on {
					let (sz, tier) = f.top();
					g.set_fish_caught(d, f.id, true, sz, tier, &fish_places(f, spots));
					let n = known_n(d);
					g.angler_rank_after_catch(d, n);
				} else if !all && on {
					g.set_fish_caught(d, f.id, false, 0.0, 0, &[]);
				}
			}
			let now = g.angler_rank(d);
			self.status = (
				if !all {
					"All fish removed from the book".into()
				} else if now != was {
					format!("All fish caught; rank rose to {}", g.anglers[now])
				} else {
					"All fish caught".into()
				},
				false,
			);
		}
		if let Some(j) = toggle {
			let f = &fishes[j];
			let on = !g.fish_known(d, f.id);
			let was = g.angler_rank(d);
			let (sz, tier) = f.top();
			g.set_fish_caught(d, f.id, on, sz, tier, &fish_places(f, spots));
			if on {
				let n = known_n(d);
				g.angler_rank_after_catch(d, n);
			}
			let now = g.angler_rank(d);
			self.status = (
				if !on {
					format!("“{}” — removed from the notebook", f.name)
				} else if now != was {
					format!("“{}” — caught; rank rose to {}", f.name, g.anglers[now])
				} else {
					format!("“{}” — caught", f.name)
				},
				false,
			);
		}
		let mut rc = ui.new_child(egui::UiBuilder::new().max_rect(right));
		if g.is34() {
			self.fish_page34(&mut rc, &atlas, &atlas2);
		} else {
			self.fish_page(&mut rc, &atlas, &atlas2);
		}
	}

	/// The right page of the Fishing tab: Records or the fish page (an empty sheet for one that isn't caught, as in the game).
	///
	/// Страница справа во вкладке Fishing: Records или страница рыбы (непойманная — пустой лист, как в игре).
	fn fish_page(&mut self, ui: &mut egui::Ui, atlas: &Option<egui::TextureHandle>, atlas2: &Option<egui::TextureHandle>) {
		let p = self.pal;
		let g = self.profile();
		let icon_of: HashMap<u16, u32> = self.fishes.iter().flat_map(|f| f.rewards.iter().map(|r| r.0)).map(|id| (id, self.item_icon(id))).collect();
		let (Some(n), Some(d)) = (self.note.as_ref(), self.data.as_mut()) else { return };
		let r = ui.max_rect();
		note::paper(ui, n, &p, r);
		let b = note::Book::themed(n, ui, r, &p);
		let edit = &mut self.book_edit;
		let caught_n = self.fishes.iter().filter(|f| g.fish_known(d, f.id)).count();
		let sel = self.fish_sel.filter(|&i| i < self.fishes.len());
		let Some(sel) = sel else {
			b.text(343.0, 50.0, 'c', "Records", 36.0, note::INK, 0.0);
			b.text(1005.0, 60.0, 'r', "Varieties Caught :", 30.0, note::LABEL, 0.0);
			b.text(1040.0, 57.0, 'l', &format!("{caught_n}/{}", self.fishes.len()), 38.0, note::INK, 0.0);
			b.sheet_rule(84.0, 1.0);
			if let Some(t) = b.img("fishnote/emblem") {
				b.image(&t, Rect::from_center_size(b.at(325.0, 572.0), Vec2::splat(520.0 * b.k)), b.emblem_tint());
			}
			b.pill("Angler Rank", 32.0, 138.0);
			b.panel(30.0, 138.0, 585.0, 230.0, &[]);
			let rr = b.rect(30.0, 138.0, 585.0, 230.0);
			let rank = g.angler_rank(d);
			let pid = ui.id().with(("angler_rank", g.key));
			let open = ui.memory(|m| m.is_popup_open(pid));
			let mut resp = ui.interact(rr, pid.with("panel"), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
			if !open {
				resp = resp.on_hover_text("Click to choose the rank");
			}
			if resp.hovered() || open {
				b.pt.rect_filled(rr.shrink(2.0), 5, note::white_a(60));
			}
			b.text(58.0, 185.0, 'l', g.anglers[rank], 36.0, note::INK, 520.0);
			if resp.clicked() {
				ui.memory_mut(|m| m.toggle_popup(pid));
			}
			let how: [String; 4] = [
				"from the start".into(),
				format!("{} kinds of fish", g.rank_up.0),
				format!("{} kinds of fish", g.rank_up.1),
				if g.game == Game::Cs1 { "event: Trista's Guardian (Kenneth's challenge)" } else { "event: the legendary glowing fish (scene r0500)" }.into(),
			];
			let mut pick = None;
			egui::popup_below_widget(ui, pid, &resp, egui::PopupCloseBehavior::CloseOnClickOutside, |u| {
				u.set_min_width(rr.width() - 12.0);
				for (i, nm) in g.anglers.iter().enumerate() {
					let (row, r2) = u.allocate_exact_size(Vec2::new(u.available_width(), 46.0), Sense::click());
					if r2.hovered() || i == rank {
						u.painter().rect_filled(row, 5, if r2.hovered() { p.sel } else { p.div2 });
					}
					u.painter().text(Pos2::new(row.min.x + 12.0, row.min.y + 15.0), Align2::LEFT_CENTER, *nm, f_semi(15.0), p.text);
					u.painter().text(Pos2::new(row.min.x + 12.0, row.min.y + 33.0), Align2::LEFT_CENTER, &how[i], f_body(12.5), p.muted);
					if r2.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
						pick = Some(i);
					}
				}
			});
			if let Some(i) = pick {
				if i != rank {
					g.set_angler_rank(d, i);
					self.status = (format!("Angler Rank — {}", g.anglers[i]), false);
				}
				ui.memory_mut(|m| m.close_popup());
			}
			b.pill("Achievements", 630.0, 138.0);
			b.panel(630.0, 138.0, 1205.0, 330.0, &[202.0, 262.0]);
			for (i, (nm, at)) in [("Times Fished", g.times_fished), ("Current Angler Points", g.angler), ("Cumulative Total Points", g.angler + 4)].into_iter().enumerate() {
				let y = 175.0 + 60.0 * i as f32;
				b.text(645.0, y, 'l', nm, 30.0, note::LABEL, 270.0);
				b.text(921.0, y, 'c', ":", 30.0, note::LABEL, 0.0);
				let mut v = es::u32_at(d, at);
				let shown = v.to_string();
				if note::field(ui, &b, edit, &format!("fr{i}"), b.rect(1010.0, y - 22.0, 1188.0, y + 22.0), &mut v, 0..=9_999_999, drag_speed(9_999_999.0), None, true, &shown, 38.0).changed() {
					es::set_u32(d, at, v);
				}
			}
			b.pill("Rods Owned", 630.0, 500.0);
			b.panel(630.0, 500.0, 1205.0, 690.0, &[567.0, 627.0]);
			let inv = g.inventory(d);
			let rods: Vec<&es::ItemInfo> = self.items.iter().filter(|it| (it.group == "rod" || (201..=203).contains(&it.id)) && inv.iter().any(|x| x.0 == it.id)).collect();
			if rods.is_empty() {
				b.text(645.0, 537.0, 'l', "—", 34.0, note::LABEL, 0.0);
			}
			for (i, it) in rods.iter().take(3).enumerate() {
				b.text(645.0, 537.0 + 60.0 * i as f32, 'l', &it.name, 36.0, note::INK, 540.0);
			}
			return;
		};
		let f = &self.fishes[sel];
		if !g.fish_known(d, f.id) {
			return;
		}
		if let Some(t) = b.img(&format!("fishnote/head/{}", f.id)) {
			let [tw, th] = t.size();
			let h = 113.0;
			b.image(&t, b.fix(40.0, 20.0, tw as f32 * h / th as f32, h), Color32::WHITE);
		}
		b.text(1045.0, 74.0, 'r', "Rarity :", 30.0, note::LABEL, 0.0);
		let ss = f.rarity == "SS" && b.img("fishnote/rank_SS").is_none();
		let letters: Vec<&str> = if ss { vec!["S", "S"] } else { vec![f.rarity.as_str()] };
		for (i, l) in letters.iter().enumerate() {
			if let Some(t) = b.img(&format!("fishnote/rank_{l}")) {
				let x = 1080.0 + if letters.len() > 1 { if i > 0 { 22.0 } else { -22.0 } } else { 0.0 };
				b.image(&t, b.fix(x, 12.0, 80.0, 80.0), Color32::WHITE);
			}
		}
		b.text(1045.0, 120.0, 'r', "Cumulative Total Points :", 26.0, note::LABEL, 0.0);
		b.text(1085.0, 118.0, 'l', &f.points.replace('~', "~ "), 34.0, note::BLUE, 0.0);
		b.panel(32.0, 142.0, 1205.0, 387.0, &[200.0, 262.0, 324.0]);
		for (i, l) in f.desc.lines().take(4).enumerate() {
			b.text(62.0, 170.0 + 62.0 * i as f32, 'l', l, 36.0, note::INK, 1120.0);
		}
		b.pill("Achievements", 32.0, 440.0);
		b.panel(32.0, 440.0, 558.0, 627.0, &[507.0, 567.0]);
		for (nm, y) in [("Record", 477.0), ("Times Caught", 537.0), ("Effect", 597.0)] {
			b.text(268.0, y, 'r', &format!("{nm} :"), 30.0, note::LABEL, 220.0);
		}
		let mut rec = g.fish_record(d, f.id);
		let shown = format!("{rec:.1}");
		if note::field(ui, &b, edit, "frec", b.rect(320.0, 455.0, 440.0, 499.0), &mut rec, 0.0..=999.9, 0.1, Some(1), true, &shown, 40.0).changed() {
			g.edit_fish_record(d, f, rec);
		}
		b.text(450.0, 480.0, 'l', "rege", 28.0, note::LABEL, 0.0);
		let mut cnt = g.fish_count(d, f.id);
		let shown = cnt.to_string();
		if note::field(ui, &b, edit, "fcnt", b.rect(320.0, 515.0, 440.0, 559.0), &mut cnt, 1..=9999, drag_speed(9999.0), None, true, &shown, 40.0).changed() {
			g.set_fish_count(d, f.id, cnt);
		}
		b.text(450.0, 540.0, 'l', "times", 28.0, note::LABEL, 0.0);
		b.text(380.0, 597.0, 'l', &format!("CP+  {}pt", f.cp), 32.0, note::BLUE, 0.0);
		b.pill("Items", 585.0, 440.0);
		b.panel(585.0, 440.0, 1205.0, 627.0, &[507.0, 567.0]);
		for (i, &(id, cnt)) in f.rewards.iter().enumerate() {
			if id == es::EMPTY || cnt == 0 {
				continue;
			}
			let y = 477.0 + 60.0 * i as f32;
			paint_cell(ui, atlas, atlas2, icon_of.get(&id).copied().unwrap_or(0), Rect::from_center_size(b.at(620.0, y), Vec2::splat(30.0 * b.k)));
			let name = self.items.iter().find(|x| x.id == id).map_or(format!("#{id}"), |it| it.name.clone());
			b.text(645.0, y, 'l', &name, 36.0, note::INK, 420.0);
			b.text(1180.0, y, 'r', &format!("x {cnt}"), 30.0, note::INK, 0.0);
		}
		b.pill("Locations Found", 32.0, 680.0);
		b.panel(32.0, 680.0, 1205.0, 867.0, &[747.0, 807.0]);
		let list = spot_list(ui, f, &self.spots, &g.fish_spots(d, f.id), 6, b.rect(32.0, 680.0, 1205.0, 867.0));
		if list.is_empty() {
			b.text(52.0, 714.0, 'l', "—", 34.0, note::LABEL, 0.0);
		}
		for (i, (name, on)) in list.iter().enumerate() {
			b.text(if i < 3 { 52.0 } else { 650.0 }, 714.0 + 60.0 * (i % 3) as f32, 'l', name, 36.0, if *on { note::INK } else { note::pale(&p) }, 540.0);
		}
	}

	fn inventory(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
		let p = self.pal;
		let g = self.profile();
		let atlas = self.atlas(ctx);
		let atlas2 = self.atlas2(ctx);
		let shown: Vec<usize> = (0..g.tabs.len()).filter(|&i| i == 0 || self.items.iter().any(|it| it.tab == g.tabs[i].0) || g.tabs[i].0 == "dlc" && !self.dlcs.is_empty()).collect();
		let labels: Vec<&str> = shown.iter().map(|&i| g.tabs[i].1).collect();
		let mut at = shown.iter().position(|&i| i == self.item_tab).unwrap_or(0);
		let mut r = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_size(ui.max_rect().min, Vec2::new(ui.max_rect().width(), 32.0))));
		segmented(&mut r, &p, "itab", &labels, &mut at, None, 32.0, 5, f_body(12.0), &[]);
		self.item_tab = shown[at.min(shown.len() - 1)];
		ui.add_space(42.0);
		ui.horizontal(|ui| {
			search_box(ui, &p, "item_search", &mut self.search, "Search by name", 260.0, 28.0, p.surface);
			ui.add_space(12.0);
			if checkbox(ui, &p, &mut self.owned_only, "In inventory", 16.0, f_body(13.0)).changed() {
				self.settings.set("owned_only", if self.owned_only { "1" } else { "0" });
			}
		});
		ui.add_space(6.0);
		if self.items.is_empty() {
			ui.label(egui::RichText::new("No item table (data.dat next to the program)").font(f_body(13.0)).color(p.muted));
			return;
		}
		let tab = g.tabs[self.item_tab.min(g.tabs.len() - 1)].0;
		if tab == "dlc" {
			self.dlc_packs(ui, &atlas, &atlas2);
			return;
		}
		let q = self.search.trim().to_lowercase();
		let owned_only = self.owned_only;
		let show_service = self.show_service;
		let names = self.names.clone();
		let Some(d) = self.data.as_mut() else { return };
		let have: HashMap<u16, u32> = g.inventory(d).into_iter().collect();
		let list: Vec<&es::ItemInfo> = self.items.iter().filter(|it| (it.tab == tab || show_service && it.service() && tab == "items") && (q.is_empty() || it.name.to_lowercase().contains(&q)) && (!owned_only || have.contains_key(&it.id))).collect();
		let group_title = |k: &str| -> String {
			if let Some(e) = k.strip_prefix("q:").and_then(|e| e.parse::<usize>().ok()) {
				return es::QUARTZ_TYPES[(e - 1).min(7)].to_string();
			}
			if let Some(n) = k.strip_prefix('w').and_then(|n| n.parse::<usize>().ok()) {
				return names.get(&n).map(|x| x.name.clone()).filter(|x| !x.is_empty() && x != "---").unwrap_or_else(|| format!("Character {}", n));
			}
			if k == "w-" && g.rv.is_some() {
				return "Shared weapons".into();
			}
			es::GROUPS.iter().find(|x| x.0 == k).map_or_else(|| k.to_string(), |x| x.1.to_string())
		};
		let rank = |k: &str| -> (usize, usize, usize) {
			if let Some(e) = k.strip_prefix("q:").and_then(|e| e.parse::<usize>().ok()) {
				return (1, es::GROUPS.iter().position(|x| x.0 == "quartz").unwrap_or(usize::MAX), e);
			}
			match k.strip_prefix('w').and_then(|n| n.parse::<usize>().ok()) {
				Some(n) => (0, n, 0),
				None => (1, es::GROUPS.iter().position(|x| x.0 == k).unwrap_or(usize::MAX), 0),
			}
		};
		let mut groups: Vec<(String, String, u32, Vec<&es::ItemInfo>)> = Vec::new();
		for it in list {
			let key = if it.service() {
				"service".to_string()
			} else if it.group == "quartz"
				&& let Some((e, _)) = if g.is34() { es::quartz_kind34(it.icon) } else { es::quartz_kind(it.icon) }
			{
				format!("q:{e}")
			} else {
				it.group.clone()
			};
			match groups.iter_mut().find(|gr| gr.0 == key) {
				Some(gr) => gr.3.push(it),
				None => groups.push((key.clone(), if key == "service" { "Internal (◆)".into() } else { group_title(&key) }, it.icon, vec![it])),
			}
		}
		groups.sort_by_key(|gr| rank(&gr.0));
		for gr in &mut groups {
			if gr.0.starts_with("q:") {
				gr.3.sort_by_key(|it| if g.is34() { es::quartz_kind34(it.icon) } else { es::quartz_kind(it.icon) }.map_or(0, |k| k.1));
			} else if gr.0 == "mq" {
				gr.3.sort_by_key(|it| if g.is34() { es::master_quartz_element34(it.icon) } else { es::master_quartz_element(it.icon) });
			}
		}
		let set_all = set_all_buttons(ui, &p, &[0, 1, ALL_MAX], !groups.is_empty());
		let mut err = None;
		if let Some(n) = set_all {
			for gr in &groups {
				for it in &gr.3 {
					let v = set_all_value(n, it.max(), g.count(d, it.id));
					if let Err(e) = g.set_count_max(d, it.id, v, v) {
						err = Some(e);
					}
				}
			}
		}
		ui.add_space(6.0);
		let cols = ((ui.available_width() / 170.0).floor() as usize).clamp(1, 6);
		let cell_w = ui.available_width() / cols as f32;
		let mut item = |ui: &mut egui::Ui, d: &mut Vec<u8>, it: &es::ItemInfo| {
			let (rect, _) = ui.allocate_exact_size(Vec2::new(cell_w - 8.0, 30.0), Sense::hover());
			let fill = if p.dark { p.surface } else { Color32::from_black_alpha(14) };
			ui.painter().rect_filled(rect, 5, fill);
			let field = Rect::from_min_max(Pos2::new(rect.max.x - 46.0, rect.min.y), rect.max).shrink(1.0);
			let old = g.count(d, it.id);
			let mut n = old;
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
			if fc.add_sized(field.size(), egui::DragValue::new(&mut n).clamp_existing_to_range(false).range(0..=it.max()).speed(0.0)).on_hover_cursor(egui::CursorIcon::Text).changed()
				&& n != old
				&& let Err(e) = g.set_count_max(d, it.id, n, it.max())
			{
				err = Some(e);
			}
			ui.painter().line_segment([Pos2::new(field.min.x, rect.min.y), Pos2::new(field.min.x, rect.max.y)], Stroke::new(1.0_f32, p.div));
			ui.painter().rect_stroke(rect, 5, Stroke::new(1.0_f32, p.div), StrokeKind::Inside);
			let inner = rect.shrink2(Vec2::new(6.0, 0.0));
			let icon_r = Rect::from_min_size(Pos2::new(inner.min.x, inner.center().y - 12.0), Vec2::splat(24.0));
			paint_cell(ui, &atlas, &atlas2, it.icon, icon_r);
			let name_r = Rect::from_min_max(Pos2::new(icon_r.max.x + 8.0, inner.min.y), Pos2::new(field.min.x - 8.0, inner.max.y));
			let mut nc = ui.new_child(egui::UiBuilder::new().max_rect(name_r).layout(egui::Layout::left_to_right(egui::Align::Center)));
			let r = nc.add(egui::Label::new(egui::RichText::new(&it.name).font(f_num(13.5)).color(p.text)).truncate().sense(Sense::click()));
			click_tip(&nc, &r, ("item", it.id), |ui| {
				ui.set_max_width(360.0);
				ui.label(egui::RichText::new(&it.name).font(f_semi(14.0)).color(p.text));
				if !it.desc.is_empty() {
					ui.label(egui::RichText::new(&it.desc).font(f_body(12.5)).color(p.muted));
				}
			});
		};
		let headers = groups.len() > 1;
		egui::ScrollArea::vertical()
			.id_salt(("items", self.item_tab))
			.auto_shrink([false, false])
			.show(ui, |ui| {
				for (key, title, gicon, its) in &groups {
					let open = !headers || !self.collapsed.contains(key);
					if headers {
						ui.add_space(4.0);
						ui.horizontal(|ui| {
							if *gicon != 0 {
								let (r, _) = ui.allocate_exact_size(Vec2::splat(22.0), Sense::hover());
								paint_cell(ui, &atlas, &atlas2, *gicon, r);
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
			})
			.middle_scroll(ui);
		if groups.is_empty() {
			ui.label(egui::RichText::new(if owned_only { "Nothing in this section (uncheck “In inventory” to add items)" } else { "Nothing found" }).font(f_body(13.0)).color(p.muted));
		}
		if let Some(e) = err {
			self.status = (e, true);
		}
	}

	/// DLC tab: gift sets, as in the DLC tab of the game's Item menu (and as in Calvard): 1: the set is received (all its contents are in the
	/// inventory), 0: not. The boxes themselves are not in the save (the game shows them by the DLC owned); the editor adds or removes
	/// only the contents. If the contents are not found, the set is visible but not given.
	///
	/// Вкладка DLC — наборы-подарки, как во вкладке DLC меню Item игры (и как у Calvard): 1 — набор получен (весь его состав в
	/// инвентаре), 0 — нет. Самих коробок в сохранении нет (игра показывает их по купленным DLC) — редактор кладёт или убирает
	/// только состав. Состав не найден — набор виден, но не выдаётся.
	fn dlc_packs(&mut self, ui: &mut egui::Ui, atlas: &Option<egui::TextureHandle>, atlas2: &Option<egui::TextureHandle>) {
		let p = self.pal;
		let g = self.profile();
		let gift = match g.key {
			"cs1" => 20,
			"cs3" => 1085,
			"cs4" | "rv" => 1076,
			_ => 1065,
		};
		let q = self.search.trim().to_lowercase();
		let owned_only = self.owned_only;
		let item_of: HashMap<u16, (u32, String)> = self.items.iter().map(|it| (it.id, (it.icon, it.name.clone()))).collect();
		let thing = |id: u16| -> (u32, String) {
			match g.sepith_k(id) {
				Some(k) => (g.sepith_cell + k as u32, if k == 7 { SEPITH[k].0.into() } else { format!("{} Sepith", SEPITH[k].0) }),
				None => item_of.get(&id).cloned().unwrap_or((0, format!("#{id}"))),
			}
		};
		let dlcs = &self.dlcs;
		let Some(d) = self.data.as_mut() else { return };
		let packs: Vec<&es::Dlc> = dlcs.iter().filter(|pk| (q.is_empty() || pk.name.to_lowercase().contains(&q)) && (!owned_only || g.dlc_received(d, &pk.items))).collect();
		let mut err = None;
		ui.horizontal(|ui| {
			ui.label(egui::RichText::new("Set value:").font(f_body(13.0)).color(p.muted));
			for n in [0u32, 1] {
				if small_button(ui, &p, &format!("All “{n}”"), None, 26.0, !packs.is_empty(), p.text).clicked() {
					for pk in &packs {
						if let Err(e) = g.set_dlc(d, &pk.items, n == 1) {
							err = Some(e);
						}
					}
				}
			}
		});
		ui.add_space(6.0);
		let cols = ((ui.available_width() / 300.0).floor() as usize).max(1);
		let cell_w = ui.available_width() / cols as f32;
		egui::ScrollArea::vertical()
			.id_salt(("dlc", g.key))
			.auto_shrink([false, false])
			.show(ui, |ui| {
				let gap = ui.spacing().item_spacing;
				ui.spacing_mut().item_spacing = Vec2::new(8.0, 4.0);
				for row in packs.chunks(cols) {
					ui.horizontal(|ui| {
						for pk in row {
							let known = !pk.items.is_empty();
							let (rect, _) = ui.allocate_exact_size(Vec2::new(cell_w - 8.0, 30.0), Sense::hover());
							ui.painter().rect_filled(rect, 5, if p.dark { p.surface } else { Color32::from_black_alpha(14) });
							let field = Rect::from_min_max(Pos2::new(rect.max.x - 46.0, rect.min.y), rect.max).shrink(1.0);
							let mut n = u32::from(g.dlc_received(d, &pk.items));
							let mut fc = ui.new_child(egui::UiBuilder::new().max_rect(field).id_salt(("dlc_n", pk.id)));
							if !known {
								fc.disable();
							}
							{
								fc.style_mut().visuals.selection.stroke = Stroke::NONE;
								let v = &mut fc.style_mut().visuals.widgets;
								for w in [&mut v.inactive, &mut v.hovered, &mut v.active, &mut v.open] {
									w.bg_stroke = Stroke::NONE;
									w.corner_radius = egui::CornerRadius { nw: 0, sw: 0, ne: 5, se: 5 };
									w.expansion = 0.0;
								}
							}
							let hint = if known { "1 — set received: its items are put into the inventory (even without the DLC); 0 — not received, its items are removed" } else { "The set's contents aren't in the game data — the editor can't give it" };
							if fc.add_sized(field.size(), egui::DragValue::new(&mut n).clamp_existing_to_range(false).range(0..=1).speed(0.0)).on_hover_cursor(egui::CursorIcon::Text).on_hover_text(hint).changed()
								&& let Err(e) = g.set_dlc(d, &pk.items, n == 1)
							{
								err = Some(e);
							}
							ui.painter().line_segment([Pos2::new(field.min.x, rect.min.y), Pos2::new(field.min.x, rect.max.y)], Stroke::new(1.0_f32, p.div));
							ui.painter().rect_stroke(rect, 5, Stroke::new(1.0_f32, p.div), StrokeKind::Inside);
							let inner = rect.shrink2(Vec2::new(6.0, 0.0));
							let icon_r = Rect::from_min_size(Pos2::new(inner.min.x, inner.center().y - 12.0), Vec2::splat(24.0));
							paint_cell(ui, atlas, atlas2, gift, icon_r);
							let name_r = Rect::from_min_max(Pos2::new(icon_r.max.x + 8.0, inner.min.y), Pos2::new(field.min.x - 8.0, inner.max.y));
							let mut nc = ui.new_child(egui::UiBuilder::new().max_rect(name_r).layout(egui::Layout::left_to_right(egui::Align::Center)));
							let r = nc.add(egui::Label::new(egui::RichText::new(&pk.name).font(f_num(13.5)).color(if known { p.text } else { p.muted })).truncate().sense(Sense::click()));
							click_tip(&nc, &r, ("dlc", pk.id), |ui| {
								ui.set_max_width(520.0);
								ui.label(egui::RichText::new(&pk.name).font(f_semi(14.0)).color(p.text));
								if !pk.desc.is_empty() {
									ui.label(egui::RichText::new(&pk.desc).font(f_body(12.5)).color(p.muted));
								}
								if !known {
									ui.label(egui::RichText::new("Contents not found in the game data.").font(f_body(12.5)).color(p.muted));
									return;
								}
								let cols = if pk.items.len() > 7 { 2 } else { 1 };
								let rows = pk.items.len().div_ceil(cols);
								egui::Grid::new(("dlc_tip", pk.id)).num_columns(cols).spacing([18.0, 2.0]).show(ui, |ui| {
									for r in 0..rows {
										for c in 0..cols {
											let Some(&(id, cnt)) = pk.items.get(c * rows + r) else { continue };
											let (icon, name) = thing(id);
											ui.horizontal(|ui| {
												let (ir, _) = ui.allocate_exact_size(Vec2::splat(20.0), Sense::hover());
												paint_cell(ui, atlas, atlas2, icon, ir);
												ui.label(egui::RichText::new(format!("{name} ×{cnt}")).font(f_body(13.5)).color(p.text));
											});
										}
										ui.end_row();
									}
								});
							});
						}
					});
				}
				ui.spacing_mut().item_spacing = gap;
				ui.add_space(10.0);
				ui.label(egui::RichText::new("«1» on a set puts its items into the inventory, «0» removes them. The DLC doesn't need to be owned.").font(f_body(13.0)).color(p.muted));
			})
			.middle_scroll(ui);
		if let Some(e) = err {
			self.status = (e, true);
		}
	}
}

/// Branch Campus Charter, the motto on Rean's card.
///
/// Branch Campus Charter — девиз на карточке Rean.
const CHARTER: [&str; 3] = ["1. Be ever vigilant, as though the world is a battlefield.", "2. Keep a clear mind, no matter the situation.", "3. Become the foundation of the world."];

impl App {
	/// Party of CS-3 / CS-4: in battle (4), support (a list of its own, up to 3 in CS-3, up to 4 in CS-4), reserve, can be added; dragging or two
	/// clicks swap the cards, a click on a card and on an empty "+" place moves it. The second party is shown (CS-4, split by the story) if it
	/// isn't empty, as in the game's menu.
	///
	/// «Отряд» CS-3 / CS-4: в бою (4), поддержка (свой список, CS-3 до 3, CS-4 до 4), запас, можно добавить — перетаскивание или два
	/// щелчка меняют карточки местами, щелчок по карточке и по пустому месту «+» переносит. Показан второй отряд (CS-4, сюжетно
	/// разделённый), если он не пуст — как меню игры.
	fn lineup34(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
		let p = self.pal;
		let g = self.profile();
		let extra_only = g.extra_only;
		let (zs, have, two, roster, extra) = {
			let Some(d) = self.data.as_ref() else { return };
			let l = g.lineup34(d);
			let extra = g.extras(d);
			let all: Vec<u32> = l.battle.iter().chain(&l.support).chain(&l.reserve).chain(&extra).copied().collect();
			let mut seen = HashSet::new();
			let have: Vec<u32> = g.addable(d).into_iter().filter(|t| !all.contains(t) && seen.insert(*t) && (self.show_hidden || !g.hidden.contains(t))).collect();
			([l.battle, l.support, l.reserve], have, l.two, l.roster, extra)
		};
		let at = |pos: ZPos| match pos {
			ZPos::Zone(z, i) => zs[z].get(i).copied(),
			ZPos::Extra(k) => extra.get(k).copied(),
			ZPos::Avail(j) => have.get(j).copied(),
		};
		if self.zsel.is_some_and(|s| at(s).is_none()) {
			self.zsel = None;
		}
		let ids: Vec<u32> = zs.iter().flatten().chain(have.iter()).chain(extra.iter()).copied().collect();
		let faces: HashMap<u32, Option<egui::TextureHandle>> = ids.iter().map(|&t| (t, self.face(ctx, t as usize))).collect();
		let names: HashMap<u32, String> = ids.iter().map(|&t| (t, self.name(t as usize))).collect();
		let named = |c: u32| self.names.get(&(c as usize)).is_some_and(|n| !n.name.is_empty() && n.name != "---");
		let dragging = egui::DragAndDrop::has_any_payload(ctx);
		let mut act: Option<(ZPos, Result<ZPos, u8>)> = None;
		let mut zone_act: Option<(ZPos, Result<ZPos, u8>)> = None;
		let slot_click = std::cell::Cell::new(None::<u8>);
		let armed = self.zsel.is_some() || dragging;
		let mut drag_from: Option<ZPos> = None;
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
			ui.interact(r.response.rect, ui.id().with(("zone34", title)), Sense::hover())
		};
		const BIG: CardSize = CardSize { size: Vec2::new(150.0, 128.0), face: 60.0 };
		const SMALL: CardSize = CardSize { size: Vec2::new(140.0, 100.0), face: 44.0 };
		let tag = |c: u32, z: usize| -> String {
			if g.is_guest(c) {
				if named(c) { "guest".into() } else { "unknown".into() }
			} else {
				["in party", "support", "reserve", "not in party"][z].into()
			}
		};
		let mut card_at = |this: &Self, ui: &mut egui::Ui, pos: ZPos, c: u32, big: bool, tg: &str| {
			let cs = if big { BIG } else { SMALL };
			let hovered_drop = dragging && ui.rect_contains_pointer(Rect::from_min_size(ui.cursor().min, cs.size));
			let r = lineup_card(ui, &p, cs, faces.get(&c).and_then(|t| t.as_ref()), &card_name(&names[&c], c, self.show_hidden), tg, this.zsel == Some(pos), hovered_drop);
			if r.drag_started() || r.dragged() {
				drag_from = Some(pos);
			}
			if r.dnd_release_payload::<String>().is_some()
				&& let Some(from) = this.zdrag
			{
				act = Some((from, Ok(pos)));
			}
			if r.clicked() {
				act = Some((pos, Err(255)));
			}
		};
		let drop_slot = |ui: &mut egui::Ui, hint: &str, zone: u8, cs: CardSize| {
			let (rect, _) = ui.allocate_exact_size(cs.size, Sense::hover());
			empty_slot(ui, &p, rect, true, armed);
			if ui.interact(rect, ui.id().with(("slot34", zone, hint)), Sense::click()).on_hover_text(hint).clicked() {
				slot_click.set(Some(zone));
			}
		};
		ui.label(egui::RichText::new("Drag a card, or click two cards to swap them. Drag a card into “Can be added” to remove it from the party.").font(f_body(12.5)).color(p.muted));
		if two && g.rv.is_some() {
			ui.label(egui::RichText::new("This is the Reverie Corridor party: only the leader (first in “In party”) walks around the garden, the game menu shows the whole team.").font(f_body(12.5)).color(p.muted));
		} else if two {
			ui.label(egui::RichText::new("This is the second party (split by the story); the game menu shows it too.").font(f_body(12.5)).color(p.muted));
		}
		ui.add_space(6.0);
		let extra_drop = std::cell::Cell::new(false);
		let here = "drag here, or select a card and click here";
		let cap = |z: usize, zz: &[Vec<u32>; 3]| g.zone_cap34(z, zz[1].len(), zz[2].len(), roster, extra.len());
		let z0 = zone(ui, "party", "In party", &mut |ui| {
			for i in 0..es::LINEUP_ACTIVE {
				match zs[0].get(i) {
					Some(&c) => card_at(self, ui, ZPos::Zone(0, i), c, true, &tag(c, 0)),
					None => drop_slot(ui, here, 0, BIG),
				}
			}
			if g.guest_slots > 0 {
				let n = g.guest_slots.max(extra.len());
				let w = n as f32 * (BIG.size.x + 8.0) - 8.0 + 1.0;
				let left = ui.available_size_before_wrap().x;
				if left < w {
					ui.end_row();
				}
				let gap = ui.available_size_before_wrap().x - w;
				if gap > 0.5 {
					ui.add_space(gap);
				}
				for k in 0..n {
					if let Some(&c) = extra.get(k) {
						card_at(self, ui, ZPos::Extra(k), c, true, "guest / Extra");
						continue;
					}
					let (rect, _) = ui.allocate_exact_size(BIG.size, Sense::hover());
					let on = armed || dragging && ui.rect_contains_pointer(rect);
					ui.painter().rect_stroke(rect, 5, Stroke::new(if on { 2.0_f32 } else { 1.0 }, if on { p.accent } else { p.div }), StrokeKind::Inside);
					ui.painter().text(rect.center(), Align2::CENTER_CENTER, "Guest/Extra", f_body(12.0), p.muted);
					let resp = ui.interact(rect, ui.id().with(("extra", k)), Sense::click()).on_hover_text("Guest/Extra slot — for any character: drag a card here, or select one and click here");
					if resp.dnd_release_payload::<String>().is_some() {
						extra_drop.set(true);
					}
					if resp.clicked() {
						slot_click.set(Some(5));
					}
				}
			}
		});
		let z1 = zone(ui, "support", "Support", &mut |ui| {
			for (i, &c) in zs[1].iter().enumerate() {
				card_at(self, ui, ZPos::Zone(1, i), c, false, &tag(c, 1));
			}
			if zs[1].len() < cap(1, &zs) {
				drop_slot(ui, here, 1, SMALL);
			}
		});
		let z2 = zone(ui, "reserve", "Reserve", &mut |ui| {
			for (i, &c) in zs[2].iter().enumerate() {
				card_at(self, ui, ZPos::Zone(2, i), c, false, &tag(c, 2));
			}
			if zs[2].len() < cap(2, &zs) {
				drop_slot(ui, here, 2, SMALL);
			}
		});
		let z3 = zone(ui, "avail", "Can be added", &mut |ui| {
			for (j, &c) in have.iter().enumerate() {
				let tg = if extra_only.contains(&c) { "Guest/Extra only".to_string() } else { tag(c, 3) };
				card_at(self, ui, ZPos::Avail(j), c, false, &hidden_tag(&tg, g.hidden.contains(&c)));
			}
			drop_slot(ui, "remove from party", 3, SMALL);
		});
		for (k, z) in [z0, z1, z2, z3].iter().enumerate() {
			if z.dnd_release_payload::<String>().is_some()
				&& let Some(from) = self.zdrag
			{
				zone_act = Some((from, Err(k as u8)));
			}
		}
		ui.label(egui::RichText::new("⚠ A character who isn't in the party at this point of the story may show up without a model — test on a new slot.").font(f_body(12.0)).color(p.muted));
		ui.add_space(10.0);
		if extra_drop.get()
			&& act.is_none()
			&& let Some(from) = self.zdrag
		{
			act = Some((from, Err(5)));
		}
		if act.is_none() {
			act = zone_act;
		}
		if let (None, Some(z), Some(s)) = (act, slot_click.get(), self.zsel) {
			act = Some((s, Err(z)));
		}
		if let Some(f) = drag_from {
			self.zdrag = Some(f);
		}
		if !dragging && drag_from.is_none() && act.is_none() {
			self.zdrag = None;
		}
		if let (Some(from), Some(pos)) = (self.zdrag, ctx.pointer_interact_pos())
			&& dragging
			&& let Some(c) = at(from)
		{
			let sub = match from {
				ZPos::Zone(z, _) => tag(c, z),
				ZPos::Extra(_) => "guest / Extra".into(),
				ZPos::Avail(_) => tag(c, 3),
			};
			lineup_ghost(ctx, &p, SMALL, pos, faces.get(&c).and_then(|t| t.as_ref()), &card_name(&names[&c], c, self.show_hidden), &sub);
		}
		let Some((a, b)) = act else { return };
		if g.guest_slots > 0 {
			let Some(d) = self.data.as_mut() else { return };
			let l = Party34 { zs: &zs, have: &have, extra: &extra, roster };
			let only = |c: u32| format!("{} goes to Guest/Extra slots only (right side of “In party”)", names[&c]);
			let said = match guest_act(g, d, &l, a, b, self.zsel) {
				None => None,
				Some(GuestAct::Done) => Some(None),
				Some(GuestAct::Placed(c)) => Some(Some((format!("{} is in a Guest/Extra slot: goes with the party as a guest", names[&c]), false))),
				Some(GuestAct::NoRoom) => Some(Some(("No room in the party list".into(), true))),
				Some(GuestAct::LastOne) => Some(Some(("At least one must stay in the party".into(), true))),
				Some(GuestAct::OnlyThere(c)) => Some(Some((only(c), true))),
			};
			if let Some(s) = said {
				self.zsel = None;
				self.zdrag = None;
				ctx.request_repaint();
				if let Some(s) = s {
					self.status = s;
				}
				return;
			}
		}
		let mut nz = zs.clone();
		let swap = |nz: &mut [Vec<u32>; 3], x: ZPos, y: ZPos| match (x, y) {
			(ZPos::Zone(za, ia), ZPos::Zone(zb, ib)) => {
				let t = nz[za][ia];
				nz[za][ia] = nz[zb][ib];
				nz[zb][ib] = t;
			}
			(ZPos::Zone(z, i), ZPos::Avail(j)) | (ZPos::Avail(j), ZPos::Zone(z, i)) => nz[z][i] = have[j],
			_ => {}
		};
		match b {
			Err(255) => match self.zsel.take() {
				None => self.zsel = Some(a),
				Some(s) if s == a => {}
				Some(s) => swap(&mut nz, s, a),
			},
			Ok(t) => swap(&mut nz, a, t),
			Err(zn) => {
				let zn = zn as usize;
				match a {
					ZPos::Zone(z, i) if zn == 3 => {
						if z != 0 || nz[0].len() > 1 {
							nz[z].remove(i);
						}
					}
					ZPos::Zone(z, i) if zn != z && nz[zn].len() < cap(zn, &nz) && (z != 0 || nz[0].len() > 1) => {
						let c = nz[z].remove(i);
						nz[zn].push(c);
					}
					ZPos::Avail(j) if zn < 3 && nz[zn].len() < cap(zn, &nz) => nz[zn].push(have[j]),
					_ => {}
				}
			}
		}
		if b != Err(255) {
			self.zsel = None;
			self.zdrag = None;
		}
		if nz != zs
			&& let Some(d) = self.data.as_mut()
		{
			g.set_lineup34(d, &nz[0], &nz[1], &nz[2]);
		}
	}

	/// Note -> Main of CS-3 (Teacher's License) and CS-4: the card of the game's page: the I_NOTE_MAIN paper without captions, photo and stamp,
	/// medals are I_NOTE_MEDAL; the captions use the window's font, as on the other sheets. The game sets the rank by AP; the class
	/// (Academy / Unity Grade) follows the rating's threshold and there are as many medals as the class: editing the rating sets the
	/// class, choosing a class sets the rating.
	///
	/// Note → Main CS-3 (Teacher's License) и CS-4 — карточка страницы игры: бумага I_NOTE_MAIN без надписей, фото и печать, медали —
	/// I_NOTE_MEDAL; надписи — шрифтом окна, как на остальных листах. Ранг игра ставит по AP; ступень (Academy / Unity Grade) — по
	/// порогу рейтинга, медалей столько, какова ступень: правка рейтинга ставит ступень, выбор ступени — рейтинг.
	fn instructor_card(&mut self, ui: &mut egui::Ui, rule_y: f32, atlas: &Option<egui::TextureHandle>, atlas2: &Option<egui::TextureHandle>) {
		let p = self.pal;
		let g = self.profile();
		let Some(mp) = g.main_page else { return };
		let four = g.key == "cs4";
		let rows = rank_rows(g.ranks.iter().map(|&(nm, t, rew)| (nm, t, rew.to_vec())), &self.items, atlas, atlas2);
		let grade_rows = rank_rows(mp.grades.iter().enumerate().map(|(i, &(nm, t))| (nm, t, if i > 0 { vec![g.medal_items[i - 1]] } else { Vec::new() })), &self.items, atlas, atlas2);
		let items = &self.items;
		let (Some(n), Some(d)) = (self.note.as_ref(), self.data.as_mut()) else { return };
		let edit = &mut self.book_edit;
		let s = note::Sheet::new(n, ui, &p, rule_y, self.page_ends[0], if four { 968.0 } else { 974.0 }, if four { 725.0 } else { 731.0 });
		let (k, w, lab, ink) = (s.k, s.w, s.lab, s.ink);
		s.slab(if p.dark { "note34/card_dark" } else { "note34/card_light" }, 0.0, s.ch, 200.0);
		let (l0, r0, a) = (if four { 316.0 } else { 343.0 } * k, w - if four { 49.0 } else { 53.0 } * k, if four { 40.0 } else { 44.0 });
		let low = |x: f32| a * k + (x - a) / (921.0 - a) * (w - (a + 53.0) * k);
		let mid = (l0 + r0) / 2.0 - 15.0 * k;
		if let Some(t) = s.b.img("note34/emblem_main") {
			s.b.image(&t, Rect::from_center_size(Pos2::new(s.x0 + mid, s.y(if four { 350.0 } else { 351.0 })), Vec2::splat(497.0 * k)), note::white_a(if p.dark { 50 } else { 130 }));
		}
		if four {
			let pale = if p.dark { Color32::from_rgb(128, 134, 142) } else { Color32::from_rgb(158, 166, 176) };
			let tw = s.width(mp.title, 30.0, true);
			s.bold(w / 2.0 + 18.0 * k, 36.0, 'c', mp.title, 30.0, pale, w - 360.0 * k);
			if let Some(t) = s.b.img("note34/vii") {
				s.pic("note34/vii", w / 2.0 - tw / 2.0 - 24.0 * k, 36.0 - t.size()[1] as f32 / 2.0, pale);
			}
		} else {
			s.text(28.0 * k, 42.0, 'l', mp.title, 32.0, lab, l0 - 40.0 * k);
			if let Some(t) = s.b.img("note34/license") {
				s.pic("note34/license", mid - t.size()[0] as f32 * k / 2.0, 22.0, if p.dark { Color32::from_rgb(84, 88, 95) } else { Color32::from_rgb(206, 211, 217) });
			}
		}
		let old = mp.photo_flag.is_some_and(|f| !g.flag(d, f));
		s.pic(if old { "note34/photo_old" } else { "note34/photo" }, if four { 5.0 } else { 7.0 } * k, if four { 61.0 } else { 63.0 }, Color32::WHITE);
		let rank = g.rank34(d);
		let grade = g.grade34(d);
		let rank_text = if mp.rank_blank.is_some_and(|f| g.flag(d, f)) { "" } else { g.ranks[rank].0 };
		let help = |ui: &mut egui::Ui, id: &str, x: f32, y: f32, label: &str, size: f32, tip: &dyn Fn(&mut egui::Ui)| label_help(ui, &p, id, s.x0 + x + s.width(label, size, false), s.y(y), |u| tip(u));
		let ranks_tip = |u: &mut egui::Ui| rank_table(u, &p, "Ranks — set by the game from AP", "AP", &rows, Some(rank));
		let grades_tip = |u: &mut egui::Ui| rank_table(u, &p, "Grades — set by the game from the rating", "Rating", &grade_rows, Some(grade));
		let l = l0 + 6.0 * k;
		let e = r0 - 8.0 * k;
		let after = |t: &str, size: f32, x: f32, icon: bool| (l0 + x * k).max(l + s.width(t, size, false) + if icon { 34.0 } else { 12.0 * k });
		let fs = s.field_size(36.0);
		let mut ap = g.shown_ap(d);
		let ap_max = es::AP_MAX + g.bonus_ap(d);
		let ap_shown = ap.to_string();
		let ap_rect;
		if four {
			for (i, (nm, v, x)) in [("Class", mp.class, 135.0), ("Instructor", mp.name, 135.0), (mp.rank_label, rank_text, 244.0)].into_iter().enumerate() {
				let y = [96.0, 146.0, 195.0][i];
				s.text(l, y - 17.0, 'l', nm, 30.0, lab, 0.0);
				let vx = if i == 2 { after(nm, 30.0, x, true) } else { after("Instructor", 30.0, x, false) };
				s.text(vx, y - 19.0, 'l', v, 34.0, ink, e - vx);
				s.line(l0, r0, y);
			}
			help(ui, "st34_rank_help", l, 178.0, mp.rank_label, 30.0, &ranks_tip);
			let (m0, m1) = (l0 + (r0 - l0) * 283.0 / 603.0, l0 + (r0 - l0) * 319.0 / 603.0);
			let two = |x: f32, y: f32, a1: &str, b1: &str| {
				s.text(x, y - 40.0, 'l', a1, 25.0, lab, 0.0);
				s.text(x, y - 13.0, 'l', b1, 25.0, lab, 0.0);
			};
			s.text(l, 258.0, 'l', "Current AP", 30.0, lab, 0.0);
			s.line(l0, m0, 274.0);
			ap_rect = s.rect(m0 - 136.0 * k, 231.0, m0 - 4.0 * k, 272.0);
			two(m1 + 5.0 * k, 274.0, "Requests", "Completed");
			s.line(m1, r0, 274.0);
			s.text(e, 254.0, 'r', &g.requests34(d).to_string(), 36.0, ink, 0.0);
			let (trial, chests) = g.chests4(d);
			two(l, 340.0, "Trial Chests", "Opened");
			s.line(l0, m0, 340.0);
			s.text(m0 - 8.0 * k, 320.0, 'r', &trial.to_string(), 36.0, ink, 0.0);
			two(m1 + 5.0 * k, 340.0, "Chests", "Opened");
			s.line(m1, r0, 340.0);
			s.text(e, 320.0, 'r', &format!("{chests}/358"), 36.0, ink, 0.0);
		} else {
			for (i, (nm, v, x)) in [("Name", mp.name, 111.0), ("Class", mp.class, 111.0), ("", mp.class2, 111.0), (mp.rank_label, rank_text, 219.0), ("Current AP", "", 0.0), ("Requests Completed", "", 0.0)].into_iter().enumerate() {
				let y = 98.0 + 48.0 * i as f32;
				if !nm.is_empty() {
					s.text(l, y - 13.0, 'l', nm, 32.0, lab, 0.0);
				}
				if !v.is_empty() {
					let vx = if i == 3 { after(nm, 32.0, x, true) } else { after("Class", 32.0, x, false) };
					s.text(vx, y - 17.0, 'l', v, 34.0, ink, e - vx);
				}
				s.line(l0, r0, y);
			}
			help(ui, "st34_rank_help", l, 230.0, mp.rank_label, 32.0, &ranks_tip);
			ap_rect = s.rect(e - 128.0 * k, 250.0, e + 4.0 * k, 288.0);
			if let Some(at) = mp.requests {
				let mut v = es::u32_at(d, at);
				let shown = v.to_string();
				if note::field(ui, &s.b, edit, "st34_req", s.rect(e - 128.0 * k, 298.0, e + 4.0 * k, 336.0), &mut v, 0..=999, drag_speed(999.0), None, true, &shown, fs).changed() {
					es::set_u32(d, at, v);
				}
			}
		}
		let resp = note::field(ui, &s.b, edit, "st34_ap", ap_rect, &mut ap, 0..=ap_max, drag_speed(ap_max as f64), None, true, &ap_shown, fs);
		if resp.changed() {
			g.set_shown_ap(d, ap);
		}
		resp.on_hover_text("Editing AP also sets the rank, as the game does. The game will not hand out the rewards of skipped ranks: add them on the Items tab.");
		let mut status = None;
		let (e0, y1, y2) = (low(if four { 489.0 } else { 443.0 }), if four { 409.0 } else { 410.0 }, if four { 466.0 } else { 467.0 });
		let la = low(a);
		s.text(la + 6.0 * k, y1 - 14.0, 'l', mp.rating_label, 30.0, lab, e0 - la - 150.0 * k);
		s.line(la, e0, y1);
		let mut v = es::u32_at(d, mp.rating);
		let shown = v.to_string();
		let resp = note::field(ui, &s.b, edit, "st34_rating", s.rect(e0 - 136.0 * k, y1 - 40.0, e0 - 4.0 * k, y1 - 2.0), &mut v, 0..=es::RATING_MAX, drag_speed(es::RATING_MAX as f64), None, true, &shown, fs);
		if resp.changed() {
			g.set_rating(d, v);
		}
		resp.on_hover_text("Editing the rating also sets the grade, as the game does; the medals on this page follow the grade. The medal items themselves can be added on the Items tab.");
		let list_x = e0 - (190.0 * k).max(118.0);
		let room = (list_x - la - 6.0 * k - 26.0).max(20.0);
		s.text(la + 6.0 * k, y2 - 14.0, 'l', mp.grade_label, 30.0, lab, room);
		s.line(la, e0, y2);
		label_help(ui, &p, "st34_grade_help", s.x0 + la + 6.0 * k + s.width(mp.grade_label, 30.0, false).min(room), s.y(y2 - 14.0), grades_tip);
		{
			let fr = s.rect(list_x, y2 - 46.0, e0, y2 - 3.0);
			let mut cu = ui.new_child(egui::UiBuilder::new().max_rect(fr).id_salt("grade34"));
			combo_height(&mut cu, fr.height());
			let mut v = grade;
			egui::ComboBox::from_id_salt("grade34").width(fr.width()).selected_text(mp.grades[grade].0).show_ui(&mut cu, |ui| {
				for (k, &(nm, th)) in mp.grades.iter().enumerate() {
					ui.selectable_value(&mut v, k, format!("{nm} ({th})"));
				}
			});
			if v != grade {
				g.set_grade(d, v);
				status = Some(format!("Grade: {}, rating: {}", mp.grades[v].0, es::u32_at(d, mp.rating)));
			}
		}
		if four {
			let cr = s.rect(la, 494.0, e0, 690.0);
			let round = (12.0 * k).round().clamp(1.0, 24.0) as u8;
			s.b.pt.rect(cr, round, note::white_a(if p.dark { 8 } else { 90 }), Stroke::new(1.0_f32, s.b.rule), StrokeKind::Inside);
			for y in [520.0, 533.0] {
				s.b.pt.line_segment([Pos2::new(cr.min.x, s.y(y)), Pos2::new(cr.max.x, s.y(y))], Stroke::new(1.0_f32, s.b.rule));
			}
		}
		let xs: &[f32] = if four { &[87.0, 159.0, 239.0, 327.0, 427.0] } else { &[97.0, 187.0, 276.0, 366.0] };
		for (i, &x) in xs.iter().enumerate() {
			let Some(t) = s.b.img(&format!("note34/medal{i}")) else { continue };
			let on = i < grade;
			let top = if four { 508.0 } else if i == 3 { 485.0 } else { 491.0 };
			let size = Vec2::new(t.size()[0] as f32, t.size()[1] as f32) * k;
			let mr = Rect::from_min_size(Pos2::new(s.x0 + low(x) - size.x / 2.0, s.y(top)), size);
			s.b.image(&t, mr, if on { Color32::WHITE } else { note::white_a(if p.dark { 40 } else { 70 }) });
			let (gn, gt) = mp.grades[i + 1];
			let state = if on { format!("Medal earned — grade “{}”", gn) } else { format!("Not earned — given at grade “{}” ({})", gn, gt) };
			ui.interact(mr, ui.id().with(("medal34", i)), Sense::hover()).on_hover_text(medal_tip(items, g.medal_items.get(i), &state));
		}
		let c0 = low(if four { 523.0 } else { 521.0 });
		s.text(c0 + 6.0 * k, y1 - 14.0, 'l', "Branch Campus Charter", 30.0, lab, r0 - c0 - 12.0 * k);
		s.line(c0, r0, y1);
		let mx = c0 + if four { 22.0 } else { 6.0 } * k;
		let ms = 26.0 * ((r0 - mx) / s.width(CHARTER[0], 26.0, false)).min(1.0);
		for (i, t) in CHARTER.iter().enumerate() {
			s.text(mx, if four { 447.0 } else { 448.0 } + 45.5 * i as f32, 'l', t, ms, ink, 0.0);
		}
		s.pic("note34/seal", w - if four { 180.0 } else { 219.0 } * k, if four { 530.0 } else { 520.0 }, Color32::WHITE);
		if four {
			s.text(c0, 605.0, 'l', "Acting Issuer", 24.0, lab, 0.0);
			s.text(c0 + 19.0 * k, 626.0, 'l', "Thors Branch Campus,", 21.0, lab, 0.0);
			s.text(c0 + 19.0 * k, 646.0, 'l', "Former Principal", 21.0, lab, 0.0);
			s.line(c0, w - 176.0 * k, 690.0);
			s.text((c0 + w - 176.0 * k) / 2.0, 678.0, 'c', "Aurelia Le Guin", 27.0, lab, w - 190.0 * k - c0);
		} else {
			let (s0, s1) = (low(169.0), w - 212.0 * k);
			s.line(s0, s1, 696.0);
			s.text(s1 - 6.0 * k, 681.0, 'r', "Issued by Principal Aurelia Le Guin of Thors Military Academy's branch campus", 25.0, lab, s1 - s0 - 8.0 * k);
		}
		if let Some(t) = status {
			self.status = (t, false);
		}
	}

	/// Main of Reverie, like the game's page Note -> Main -> Overall Achievements: two cards: photo, Name and motto; Rank, Total RP | Daydreams
	/// Viewed, Trial Doors Cleared | Treasures Earned. The cards are the game's paper (I_NOTE_MAIN_RUFUS) without captions. The list to the
	/// right of the heading chooses the notebook; the one recorded in the save is opened, looking at another doesn't change the save.
	/// Places are points of the game's 976x735 card.
	///
	/// Main Reverie — как страница игры Note → Main → Overall Achievements: две карточки — фото, Name и девиз; Rank, Total RP | Daydreams
	/// Viewed, Trial Doors Cleared | Treasures Earned. Карточки — бумага игры (I_NOTE_MAIN_RUFUS) без надписей. Чья книжка — список
	/// справа от заголовка; открыта та, что записана в сохранении; просмотр другой сохранение не меняет. Места — точки карточки игры
	/// 976 × 735.
	fn reverie_card(&mut self, ui: &mut egui::Ui, rule_y: f32, atlas: &Option<egui::TextureHandle>, atlas2: &Option<egui::TextureHandle>) {
		struct Nb {
			title: &'static str,
			photo: &'static str,
			name: &'static str,
			head: &'static str,
			motto: &'static [&'static str],
			emblem: &'static str,
			short: f32,
		}
		let p = self.pal;
		let g = self.profile();
		let Some(rv) = g.rv else { return };
		let hidden = self.masked(es::RUFUS);
		let rows = rank_rows(g.ranks.iter().map(|&(nm, t, rew)| (nm, t, rew.to_vec())), &self.items, atlas, atlas2);
		let (Some(n), Some(d)) = (self.note.as_ref(), self.data.as_mut()) else { return };
		let edit = &mut self.book_edit;
		let right = self.page_ends[0].1.min(ui.max_rect().max.x);
		let s = note::Sheet::new(n, ui, &p, rule_y, self.page_ends[0], 976.0, 735.0);
		let (k, w, lab, ink) = (s.k, s.w, s.lab, s.ink);
		let books = [
			Nb { title: "CLASS VII - SPECIAL DEPARTMENT", photo: "rean", name: "Rean Schwarzer", head: "Branch Campus Charter", motto: &CHARTER, emblem: "rean", short: 396.0 },
			Nb { title: "CROSSBELL STATE POLICE DEPARTMENT", photo: "lloyd", name: "Lloyd Bannings", head: "The Police Officer's Motto", motto: &["1. Fulfill all responsibilities, acting proudly as a defender of the law.", "2. Never misuse or misrepresent justice.", "3. Remember that the truth can only be found by those who seek it."], emblem: "lloyd", short: 602.0 },
			Nb { title: "BLACK NOTEBOOK", photo: if hidden { "c" } else { "rufus" }, name: if hidden { "C" } else { "Rufus Albarea" }, head: "", motto: &["Those without the light of truth still have eyes to see."], emblem: "", short: 602.0 },
		];
		let cur = self.cur.unwrap_or(usize::MAX);
		let mut sel = self.rv_book.filter(|x| x.0 == cur).map_or((es::u32_at(d, rv.notebook) as usize).min(2), |x| x.1);
		{
			let r = Rect::from_min_max(Pos2::new(right - 140.0, s.rule - 33.0), Pos2::new(right, s.rule - 5.0));
			let mut cu = ui.new_child(egui::UiBuilder::new().max_rect(r).id_salt("rv_books"));
			combo_height(&mut cu, 27.0);
			egui::ComboBox::from_id_salt("rv_book").width(140.0).selected_text(books[sel].name).show_ui(&mut cu, |ui| {
				for (i, x) in books.iter().enumerate() {
					ui.selectable_value(&mut sel, i, x.name);
				}
			});
			self.rv_book = Some((cur, sel));
		}
		let c = &books[sel];
		let theme = if p.dark { "dark" } else { "light" };
		s.slab(&format!("note34/card_top_{theme}"), 0.0, 434.0, 200.0);
		s.slab(&format!("note34/card_low_{theme}"), 442.0, 293.0, 200.0);
		let (l0, r0) = (320.0 * k, w - 54.0 * k);
		let low = |x: f32| 62.0 * k + (x - 62.0) / 860.0 * (w - 116.0 * k);
		if !c.emblem.is_empty() {
			let own = p.dark && c.emblem == "lloyd";
			if let Some(t) = s.b.img(&format!("note34/emblem_{}{}", c.emblem, if own { "_dark" } else { "" })) {
				let rean = c.emblem == "rean";
				let [tw, th] = t.size();
				let z = if rean { 505.0 } else { 450.0 } * k / th as f32;
				let er = Rect::from_center_size(Pos2::new(s.x0 + l0 + (r0 - l0) * 0.5, s.y(if rean { 353.0 } else { 340.0 })), Vec2::new(tw as f32 * z, th as f32 * z));
				let tint = if own { Color32::WHITE } else { note::white_a(if p.dark { 60 } else { 235 }) };
				for (a, b) in [(4.0, 430.0), (446.0, 731.0)] {
					let clip = s.rect(0.0, a, w, b).intersect(s.b.pt.clip_rect());
					s.b.pt.with_clip_rect(clip).image(t.id(), er, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), tint);
				}
			}
		}
		let pale = if p.dark { Color32::from_rgb(128, 134, 142) } else { Color32::from_rgb(158, 166, 176) };
		s.bold(w / 2.0, 38.0, 'c', c.title, 30.0, pale, w - 420.0 * k);
		if c.photo == "rean"
			&& let Some(t) = s.b.img("note34/vii")
		{
			let [tw, th] = t.size();
			let x = w / 2.0 - s.width(c.title, 30.0, true) / 2.0 - 20.0 * k;
			s.b.image(&t, Rect::from_center_size(Pos2::new(s.x0 + x, s.y(38.0)), Vec2::new(tw as f32, th as f32) * k), pale);
		}
		if let Some(t) = s.b.img(&format!("note34/photo_{}", c.photo)) {
			s.b.image(&t, s.rect(46.0 * k, 73.0, 294.0 * k, 375.0), Color32::WHITE);
		}
		s.text(l0 + 7.0 * k, 132.0, 'l', "Name", 32.0, lab, 0.0);
		s.text(l0 + 190.0 * k, 130.0, 'l', c.name, 34.0, ink, r0 - l0 - 200.0 * k);
		s.line(l0, r0, 150.0);
		if !c.head.is_empty() {
			s.text(l0 + 7.0 * k, 194.0, 'l', c.head, 29.0, lab, r0 - l0 - 14.0 * k);
		}
		s.line(l0, l0 + (r0 - l0) * c.short / 602.0, 210.0);
		for (i, t) in c.motto.iter().enumerate() {
			s.text(l0 + 29.0 * k, 244.0 + 45.5 * i as f32, 'l', t, 27.0, ink, r0 - l0 - 32.0 * k);
		}
		let rank = g.rank34(d);
		let (day, doors, treasures) = g.main_rv(d);
		let two = |x: f32, y: f32, a: &str, b: &str| {
			s.text(low(x), y - 27.0, 'l', a, 24.0, lab, 0.0);
			s.text(low(x), y - 4.0, 'l', b, 24.0, lab, 0.0);
		};
		s.text(low(89.0), 497.0, 'l', "Rank", 32.0, lab, 0.0);
		s.line(low(62.0), low(541.0), 515.0);
		s.text(low(532.0), 495.0, 'r', g.ranks[rank].0, 36.0, ink, 0.0);
		label_help(ui, &p, "rv_rank_help", s.x0 + low(89.0) + s.width("Rank", 32.0, false), s.y(497.0), |u| rank_table(u, &p, "Ranks — set by the game from RP", "RP", &rows, Some(rank)));
		s.text(low(210.0), 569.0, 'l', "Total RP", 32.0, lab, 0.0);
		s.line(low(207.0), low(541.0), 587.0);
		let max = es::AP_MAX + g.bonus_ap(d);
		let mut v = g.shown_ap(d);
		let shown = v.to_string();
		let resp = note::field(ui, &s.b, edit, "rv_rp", s.rect(low(400.0), 545.0, low(536.0), 586.0), &mut v, 0..=max, drag_speed(max as f64), None, true, &shown, s.field_size(36.0));
		if resp.changed() {
			g.set_shown_ap(d, v);
		}
		resp.on_hover_text("Editing RP also sets the rank, as the game does. The game will not hand out the rewards of skipped ranks: add them on the Items tab.");
		two(588.0, 577.0, "Daydreams", "Viewed");
		s.line(low(589.0), low(922.0), 587.0);
		s.text(low(913.0), 567.0, 'r', &day.to_string(), 36.0, ink, 0.0);
		two(210.0, 660.0, "Trial Doors", "Cleared");
		s.line(low(207.0), low(541.0), 670.0);
		s.text(low(532.0), 650.0, 'r', &doors.to_string(), 36.0, ink, 0.0);
		two(588.0, 660.0, "Treasures", "Earned");
		s.line(low(589.0), low(922.0), 670.0);
		s.text(low(913.0), 650.0, 'r', &format!("{treasures}/203"), 36.0, ink, 0.0);
	}

	/// Battle Records of CS-3, CS-4, like the game's page: Achievements and Skills on the left, History and Retries on the right; Info Registered doesn't count the entries with the t_notemons flag (EXTRA, Trial Chests). The numbers can be edited.
	///
	/// Battle Records CS-3, CS-4 — как страница игры: Achievements и Skills слева, History и Retries справа; Info Registered — без
	/// записей с флагом t_notemons (EXTRA, Trial Chests). Числа правятся.
	fn record34(&mut self, ui: &mut egui::Ui, logged: usize, total: usize, bare: bool) {
		let p = self.pal;
		let g = self.profile();
		let (Some(n), Some(d)) = (self.note.as_ref(), self.data.as_mut()) else { return };
		let r = ui.max_rect();
		if !bare {
			note::paper(ui, n, &p, r);
		}
		let b = note::Book::themed(n, ui, r, &p);
		if let Some(t) = b.img("note34/emblem_btl") {
			b.image(&t, Rect::from_center_size(b.at(900.0, 262.0), Vec2::splat(600.0 * b.k)), b.emblem_tint());
		}
		b.text(40.0, 50.0, 'l', "Battle Records", 40.0, b.ink, 0.0);
		b.text(1000.0, 55.0, 'r', "Info Registered:", 28.0, b.label, 0.0);
		b.text(1020.0, 53.0, 'l', &format!("{logged}/{total}"), 38.0, b.ink, 0.0);
		if bare {
			b.rule_px(self.page_ends[1], 84.0, 1.0);
		} else {
			b.sheet_rule(84.0, 1.0);
		}
		let head = |x: f32, y: f32, t: &str, small: &str| {
			b.place("note34/flame", x, y - 17.0, 22.0, 33.0, Color32::WHITE);
			b.text(x + 30.0, y, 'l', t, 34.0, b.label, 0.0);
			b.text(x + 520.0, y + 4.0, 'r', small, 20.0, b.label, 0.0);
		};
		let edit = &mut self.book_edit;
		let mut rows = |names: &[&str], x0: f32, x1: f32, y0: f32| {
			for (i, nm) in names.iter().enumerate() {
				let y = y0 + 60.0 * i as f32;
				b.text(x0 + 20.0, y, 'l', nm, 30.0, b.label, if g.rv.is_some() { 316.0 } else { 330.0 });
				b.text(x0 + 360.0, y, 'c', ":", 30.0, b.label, 0.0);
				if let Some(k) = g.battle_stats.iter().position(|s| s == nm) {
					let at = g.battle + k * 4;
					let mut v = es::u32_at(d, at);
					let shown = v.to_string();
					if note::field(ui, &b, edit, &format!("rec34_{k}"), b.rect(x1 - 230.0, y - 22.0, x1 - 30.0, y + 22.0), &mut v, 0..=es::BATTLE_MAX, drag_speed(es::BATTLE_MAX as f64), None, true, &shown, 40.0).changed() {
						es::set_u32(d, at, v);
					}
				}
			}
		};
		let lines = |y0: f32, n: usize| (0..n - 1).map(|i| y0 + 30.0 + 60.0 * i as f32).collect::<Vec<_>>();
		if g.rv.is_some() {
			head(36.0, 116.0, "Achievements", "RESULTS");
			b.panel(30.0, 140.0, 585.0, 510.0, &lines(170.0, 6));
			rows(&["Battles", "Victories", "Character K.O.s", "Escapes", "Retries", "Enemies Slain"], 30.0, 585.0, 170.0);
			head(36.0, 546.0, "History", "SITUATION");
			b.panel(30.0, 570.0, 585.0, 820.0, &lines(600.0, 4));
			rows(&["Single Advantages", "Double Advantages", "Triple Advantages", "Enemy Advantages"], 30.0, 585.0, 600.0);
			head(636.0, 116.0, "Skills", "TACTICS");
			b.panel(630.0, 140.0, 1202.0, 570.0, &lines(170.0, 7));
			rows(&["Assists", "Rushes", "Bursts", "Breaks", "Brave Orders", "S-Crafts", "Arts Exploiting Weaknesses"], 630.0, 1202.0, 170.0);
			head(636.0, 606.0, "United Fronts", "");
			b.panel(630.0, 630.0, 1202.0, 820.0, &lines(660.0, 3));
			rows(&["United Attacks", "United Arts", "United Heals"], 630.0, 1202.0, 660.0);
			return;
		}
		head(36.0, 116.0, "Achievements", "RESULTS");
		b.panel(30.0, 140.0, 585.0, 450.0, &lines(170.0, 5));
		rows(&["Battles", "Victories", "Character K.O.s", "Escapes", "Enemies Slain"], 30.0, 585.0, 170.0);
		head(36.0, 486.0, "Skills", "TACTICS");
		b.panel(30.0, 510.0, 585.0, 880.0, &lines(540.0, 6));
		rows(&["S-Crafts", "Breaks", "Assists", "Rushes", "Bursts", "Brave Orders"], 30.0, 585.0, 540.0);
		head(636.0, 486.0, "History", "SITUATION");
		b.panel(630.0, 510.0, 1202.0, 760.0, &lines(540.0, 4));
		rows(&["Single Advantage", "Double Advantage", "Triple Advantage", "Enemy Advantage"], 630.0, 1202.0, 540.0);
		head(636.0, 796.0, "Retries", "RETRY");
		b.panel(630.0, 820.0, 1202.0, 880.0, &[]);
		rows(&["Retries"], 630.0, 1202.0, 850.0);
	}

	/// Enemy card of CS-3, CS-4, like the game's Monster Guide page: on the left the portrait and Lv, HP…SPD (and BRK), description, Sepith Gained,
	/// Items Gained; on the right Unbalance Efficacy (icons and stars from I_NOTETEX1), Elemental Efficacy (4 or 7 elements), Status
	/// Efficacy (2 x 8). The numbers are for the difficulty `diff`; the level comes from the save's journal, as in the game.
	///
	/// Карточка врага CS-3, CS-4 — как страница Monster Guide игры: слева портрет и Lv, HP…SPD (и BRK), описание, Sepith Gained,
	/// Items Gained; справа Unbalance Efficacy (значки и звёзды из I_NOTETEX1), Elemental Efficacy (4 или 7 стихий), Status Efficacy (2 × 8).
	/// Числа — на сложности `diff`; уровень — из журнала сохранения, как берёт игра.
	fn mon_card34(&mut self, ui: &mut egui::Ui, i: usize, flags: Option<u16>, diff: u8, atlas: &Option<egui::TextureHandle>, atlas2: &Option<egui::TextureHandle>) {
		let p = self.pal;
		let g = self.profile();
		let (Some(n), Some(d)) = (self.note.as_ref(), self.data.as_ref()) else { return };
		let m = &self.mons[i];
		let r = ui.max_rect();
		note::paper(ui, n, &p, r);
		let b = note::Book::themed(n, ui, r, &p);
		let head = |x: f32, y: f32, t: &str| {
			b.place("note34/flame", x, y - 15.0, 20.0, 30.0, Color32::WHITE);
			b.text(x + 27.0, y, 'l', t, 30.0, b.label, 0.0);
		};
		b.text(40.0, 46.0, 'l', &m.name, 42.0, note::INK, 560.0);
		b.text(1210.0, 46.0, 'r', &m.area, 24.0, note::LABEL, 240.0);
		b.panel(20.0, 80.0, 610.0, 470.0, &[]);
		let side = 290.0 * b.k;
		if let Some(t) = self.game.and_then(|gm| self.pics.pack_sized(ui.ctx(), &format!("{}/mons/{}.webp", gm.short(), m.id), side)) {
			b.image(&t, b.fix(36.0, 96.0, 290.0, 290.0), Color32::WHITE);
		}
		let level = match g.journal_level(d, &m.id) {
			0 => m.level,
			x => x,
		};
		let nums = g.mon_nums34(m, level, diff);
		b.text(60.0, 420.0, 'l', "Lv.", 28.0, note::LABEL, 0.0);
		b.text(200.0, 418.0, 'r', &level.to_string(), 36.0, note::INK, 0.0);
		let v = |k: usize| nums.map_or("?".to_string(), |x| x[k].to_string());
		for (row, (lab, k)) in [("HP", 0), ("BRK", 7), ("EXP", 1), ("STR", 2), ("DEF", 3), ("ATS", 4), ("ADF", 5), ("SPD", 6)].iter().enumerate() {
			let y = 112.0 + 41.0 * row as f32;
			b.text(350.0, y, 'l', lab, 30.0, note::STAT_BLUE, 0.0);
			b.text(592.0, y - 2.0, 'r', &v(*k), 34.0, note::INK, 0.0);
			b.pt.line_segment([b.at(346.0, y + 19.0), b.at(598.0, y + 19.0)], Stroke::new(1.0_f32, b.dark.unwrap_or(note::RULE)));
		}
		ui.interact(b.rect(340.0, 90.0, 605.0, 445.0), ui.id().with(("mon34_diff", i)), Sense::hover()).on_hover_ui(|u| {
			u.label(egui::RichText::new("Numbers per difficulty (EXP does not change)").font(f_semi(13.0)).color(p.text));
			for &(dk, dn) in g.difficulties.iter() {
				let mark = if dk == diff { "◆ " } else { "   " };
				let txt = match g.mon_nums34(m, level, dk) {
					Some(q) => format!("{mark}{dn}:  HP {} · BRK {} · STR {} · DEF {} · ATS {} · ADF {} · SPD {}", q[0], q[7], q[2], q[3], q[4], q[5], q[6]),
					None => format!("{mark}{dn}:  ?"),
				};
				u.label(egui::RichText::new(txt).font(f_num(12.5)).color(if dk == diff { p.text } else { p.muted }));
			}
		});
		b.ruled(36.0, 598.0, 532.0, 44.0, 4);
		for (k, l) in m.desc.lines().take(4).enumerate() {
			b.text(48.0, 510.0 + 44.0 * k as f32, 'l', l, 34.0, note::INK, 550.0);
		}
		head(30.0, 700.0, "Sepith Gained");
		b.panel(20.0, 722.0, 610.0, 800.0, &[]);
		let sep = m.sepith_at(level);
		for (k, (_, cell)) in SEPITH.iter().enumerate() {
			let x = 62.0 + 71.0 * k as f32;
			paint_cell(ui, atlas, atlas2, g.sepith_cell + *cell, Rect::from_center_size(b.at(x, 746.0), Vec2::splat(32.0 * b.k)));
			b.text(x, 781.0, 'c', &sep[k].to_string(), 28.0, note::INK, 0.0);
		}
		head(30.0, 826.0, "Items Gained");
		b.panel(20.0, 846.0, 610.0, 886.0, &[]);
		for (k, (&(id, chance), &(lo, hi))) in m.items.iter().zip(&m.item_range).filter(|(x, _)| x.0 != 0 && x.0 != es::EMPTY).enumerate() {
			let (x, y) = (36.0 + 290.0 * k as f32, 866.0);
			let it = self.items.iter().find(|x| x.id == id);
			if let Some(it) = it {
				paint_cell(ui, atlas, atlas2, it.icon, Rect::from_center_size(b.at(x + 14.0, y), Vec2::splat(28.0 * b.k)));
			}
			let many = if hi <= 1 { String::new() } else if lo == hi { format!("x{lo}") } else { format!("x{lo} - {hi}") };
			let room = if many.is_empty() { 185.0 } else { 182.0 - b.text_width(&many, 24.0) / b.kx };
			b.text(x + 34.0, y, 'l', &it.map_or(format!("#{id}"), |it| it.name.clone()), 28.0, note::INK, room);
			if !many.is_empty() {
				b.text(x + 226.0, y, 'r', &many, 24.0, note::INK, 0.0);
			}
			b.text(x + 278.0, y, 'r', &format!("{chance}%"), 20.0, note::LABEL, 0.0);
		}
		head(640.0, 46.0, "Unbalance Efficacy");
		b.panel(630.0, 70.0, 1225.0, 200.0, &[]);
		for (k, &val) in m.unbalance.iter().enumerate() {
			let x = 704.0 + 148.0 * k as f32;
			if let Some(t) = b.img(&format!("monnote/unbal_{k}")) {
				b.image(&t, Rect::from_center_size(b.at(x, 116.0), Vec2::new(95.0 * b.k, 60.0 * b.k)), Color32::WHITE);
			}
			paint_stars(&b, &p, val, x, 170.0, 112.0, 28.0, true);
		}
		head(640.0, 236.0, "Elemental Efficacy");
		b.panel(630.0, 258.0, 1225.0, 470.0, &[]);
		const BAR: [[u8; 3]; 7] = [[178, 120, 70], [60, 150, 230], [220, 90, 80], [100, 180, 90], [134, 134, 140], [206, 172, 92], [168, 196, 204]];
		let two = m.elems_shown > 4;
		for (k, &val) in m.elems.iter().take(m.elems_shown).enumerate() {
			let (x, len, num) = if two { (660.0 + 296.0 * (k / 4) as f32, 140.0, 250.0) } else { (680.0, 228.0, 320.0) };
			let y = 292.0 + 50.0 * (k % 4) as f32;
			paint_cell(ui, atlas, atlas2, 42 + k as u32, Rect::from_center_size(b.at(x, y), Vec2::splat(34.0 * b.k)));
			let bar = b.rect(x + 32.0, y - 8.0, x + 32.0 + len, y + 8.0);
			let cr = (6.0 * b.k).round().clamp(1.0, 8.0) as u8;
			b.pt.rect_filled(bar, cr, Color32::from_rgb(250, 250, 250));
			b.pt.rect_stroke(bar, cr, Stroke::new(1.0_f32, Color32::from_rgb(150, 150, 150)), StrokeKind::Inside);
			let c = BAR[k];
			b.pt.rect_filled(Rect::from_min_size(bar.min, Vec2::new(bar.width() * val.min(200) as f32 / 200.0, bar.height())), cr, Color32::from_rgb(c[0], c[1], c[2]));
			b.text(x + num, y, 'r', &val.to_string(), 34.0, note::INK, 0.0);
		}
		head(640.0, 506.0, "Status Efficacy");
		b.panel(630.0, 528.0, 1225.0, 886.0, &[]);
		for (k, &val) in m.status.iter().enumerate() {
			let (col, y) = (k / 8, 552.0 + 42.5 * (k % 8) as f32);
			let x = 660.0 + 296.0 * col as f32;
			paint_cell(ui, atlas, atlas2, es::STATUS_CELL34[k], Rect::from_center_size(b.at(x, y), Vec2::splat(32.0 * b.k)));
			b.text(x + 26.0, y, 'l', es::STATUS_NAMES34[k], 30.0, note::INK, 120.0);
			b.text(x + 250.0, y, 'r', &val.to_string(), 30.0, note::INK, 0.0);
		}
		if !flags.is_some_and(es::journal_full) {
			let msg = if flags.is_some() { "Partial entry — some data is hidden in game; the tick in the list logs it fully" } else { "Not in the log — hidden in game; the tick in the list logs it" };
			b.text(620.0, 72.0, 'c', msg, 16.0, Color32::from_rgb(176, 96, 20), 0.0);
		}
	}

	/// Fishing of CS-3, CS-4, the right side: Caught: Fishing Records, Fish Types Caught, Catches (rows by angler in CS-3: Rean and the new Class
	/// VII, one after another in CS-4), Fishing Gear (12 pieces, a click gives or removes one) and Rod Level = their number; the fish page:
	/// Fishing Difficulty Lv., picture, description, Times Caught, Record, Record Holder, Items, Locations Found.
	///
	/// Fishing CS-3, CS-4 справа: Caught — Fishing Records, Fish Types Caught, Catches (у CS-3 строки по рыбакам: Rean и новый Класс VII, у
	/// CS-4 подряд), Fishing Gear (12 снастей — щелчок выдаёт или убирает) и Rod Level = их число; страница рыбы — Fishing Difficulty
	/// Lv., рисунок, описание, Times Caught, Record, Record Holder, Items, Locations Found.
	fn fish_page34(&mut self, ui: &mut egui::Ui, atlas: &Option<egui::TextureHandle>, atlas2: &Option<egui::TextureHandle>) {
		let p = self.pal;
		let g = self.profile();
		let Some(f34) = g.fish34 else { return };
		let icon_of: HashMap<u16, u32> = self.fishes.iter().flat_map(|f| f.rewards.iter().map(|r| r.0)).map(|id| (id, self.item_icon(id))).collect();
		let names: HashMap<u16, String> = (0..64u16).map(|i| (i, self.name(i as usize))).collect();
		let gear: Vec<(u16, String)> = (f34.gear..f34.gear + 12).map(|id| (id, self.items.iter().find(|x| x.id == id).map_or(format!("#{id}"), |it| it.name.clone()))).collect();
		let short = self.game.unwrap_or_default().short();
		let (Some(n), Some(d)) = (self.note.as_ref(), self.data.as_mut()) else { return };
		let r = ui.max_rect();
		note::paper(ui, n, &p, r);
		let b = note::Book::themed(n, ui, r, &p);
		let edit = &mut self.book_edit;
		let head = |x: f32, y: f32, t: &str, small: &str| {
			b.place("note34/flame", x, y - 15.0, 20.0, 30.0, Color32::WHITE);
			b.text(x + 27.0, y, 'l', t, 30.0, b.label, 0.0);
			if !small.is_empty() {
				b.text(x + 560.0, y + 4.0, 'r', small, 20.0, b.label, 0.0);
			}
		};
		let Some(sel) = self.fish_sel.filter(|&i| i < self.fishes.len()) else {
			if let Some(t) = b.img("note34/emblem_fish") {
				b.image(&t, Rect::from_center_size(b.at(325.0, 330.0), Vec2::splat(480.0 * b.k)), b.emblem_tint());
			}
			b.text(40.0, 50.0, 'l', "Fishing Records", 40.0, note::INK, 0.0);
			b.text(1040.0, 55.0, 'r', "Fish Types Caught:", 28.0, note::LABEL, 0.0);
			b.text(1060.0, 53.0, 'l', &format!("{}/{}", es::u32_at(d, f34.types), self.fishes.len()), 38.0, note::INK, 0.0);
			b.sheet_rule(84.0, 1.0);
			head(636.0, 116.0, "Catches", "COUNT");
			let list = g.catches(d);
			let two = f34.met;
			let rows: Vec<(u16, u16)> = if two {
				f34.rows.iter().filter(|&&c| g.met(d, c as u32)).map(|&c| list.iter().find(|x| x.0 == c).copied().unwrap_or((c, 0))).collect()
			} else if f34.rows.is_empty() {
				list.into_iter().filter(|x| x.0 != 0xFFFF).collect()
			} else {
				f34.rows.iter().map(|&c| list.iter().find(|x| x.0 == c && x.1 > 0).copied().unwrap_or((0xFFFF, 0))).collect()
			};
			let n = if two { 7 } else { f34.catch_n };
			let nrow = n as f32;
			b.panel(630.0, 140.0, 1205.0, 150.0 + 60.0 * nrow, &(0..n - 1).map(|i| 200.0 + 60.0 * i as f32).collect::<Vec<_>>());
			if two {
				b.pt.line_segment([b.at(917.0, 150.0), b.at(917.0, 140.0 + 60.0 * nrow)], Stroke::new(1.0_f32, b.rule));
			}
			for (i, &(who, cnt)) in rows.iter().enumerate() {
				if who == 0xFFFF {
					continue;
				}
				let y = 170.0 + 60.0 * (i % n) as f32;
				if two {
					let x = 650.0 + 287.0 * (i / n) as f32;
					b.text(x, y, 'l', names.get(&who).map_or("?", |s| s.as_str()), 32.0, note::STAT_BLUE, 170.0);
					b.text(x + 176.0, y, 'c', ":", 30.0, note::LABEL, 0.0);
					b.text(x + 247.0, y, 'r', &cnt.to_string(), 34.0, note::INK, 0.0);
					continue;
				}
				b.text(650.0, y, 'l', names.get(&who).map_or("?", |s| s.as_str()), 34.0, note::STAT_BLUE, 300.0);
				b.text(960.0, y, 'c', ":", 30.0, note::LABEL, 0.0);
				b.text(1180.0, y, 'r', &cnt.to_string(), 36.0, note::INK, 0.0);
			}
			let gy = 170.0 + 60.0 * nrow + 40.0;
			head(300.0, gy, "Fishing Gear", "");
			let have: Vec<u16> = gear.iter().filter(|(id, _)| g.count(d, *id) > 0).map(|x| x.0).collect();
			b.panel(290.0, gy + 24.0, 1205.0, gy + 24.0 + 4.0 * 46.0 + 12.0, &[]);
			let mut flip = None;
			for (k, (id, nm)) in gear.iter().enumerate() {
				let (x0, y) = (300.0 + 300.0 * (k % 3) as f32, gy + 52.0 + 46.0 * (k / 3) as f32);
				let on = have.contains(id);
				let rr = b.rect(x0, y - 18.0, x0 + 290.0, y + 18.0);
				b.pt.rect_filled(rr, 3, if on { note::white_a(if p.dark { 20 } else { 120 }) } else { Color32::from_black_alpha(if p.dark { 30 } else { 12 }) });
				b.text(x0 + 10.0, y, 'l', nm, 30.0, if on { note::INK } else { note::LABEL }, 270.0);
				if ui.interact(rr, ui.id().with(("gear", *id)), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(if on { "Owned — click to remove" } else { "Not owned — click to add" }).clicked() {
					flip = Some((*id, on));
				}
			}
			b.place("note34/rodlevel", 30.0, gy + 70.0, 160.0, 40.0, Color32::WHITE);
			let digits = have.len().to_string();
			for (k, ch) in digits.chars().enumerate() {
				b.place(&format!("note34/digit_{ch}"), 180.0 + 52.0 * k as f32, gy + 30.0, 64.0, 76.0, Color32::WHITE);
			}
			if have.len() >= 12 {
				b.place("note34/max", 200.0, gy + 106.0, 66.0, 38.0, Color32::WHITE);
			}
			if let Some((id, on)) = flip {
				self.status = match g.set_count(d, id, if on { 0 } else { 1 }) {
					Ok(()) => (format!("Rod Level: {}", have.len() as i64 + if on { -1 } else { 1 }), false),
					Err(e) => (e, true),
				};
			}
			return;
		};
		let f = &self.fishes[sel];
		if !g.fish_known(d, f.id) {
			b.text(620.0, 446.0, 'c', "Not caught yet — its page is hidden in game.", 22.0, Color32::from_rgb(176, 96, 20), 0.0);
			return;
		}
		b.text(40.0, 60.0, 'l', &f.name, 56.0, note::INK, 700.0);
		b.text(1080.0, 80.0, 'r', "Fishing Difficulty Lv.", 26.0, note::LABEL, 0.0);
		b.text(1180.0, 66.0, 'r', &f.cp.to_string(), 70.0, note::BLUE, 0.0);
		b.sheet_rule(112.0, 2.0);
		if let Some(t) = self.pics.pack_sized(ui.ctx(), &format!("{short}/fish/{}.png", f.id), 420.0 * b.k) {
			let [tw, th] = t.size();
			let w = 420.0;
			let h = (th as f32 * w / tw as f32).min(240.0);
			b.image(&t, b.fix(80.0, 130.0, w, h), Color32::WHITE);
		}
		b.panel(20.0, 380.0, 590.0, 880.0, &(0..7).map(|i| 432.0 + 60.0 * i as f32).collect::<Vec<_>>());
		for (i, l) in f.desc.lines().take(8).enumerate() {
			b.text(44.0, 410.0 + 60.0 * i as f32, 'l', l, 32.0, note::INK, 530.0);
		}
		head(636.0, 150.0, "Achievements", "");
		b.panel(630.0, 172.0, 1205.0, 352.0, &[232.0, 292.0]);
		b.text(650.0, 202.0, 'l', "Times Caught:", 30.0, note::STAT_BLUE, 0.0);
		let mut cnt = g.fish_count(d, f.id);
		let shown = cnt.to_string();
		let resp = note::field(ui, &b, edit, "f34c", b.rect(880.0, 180.0, 1040.0, 224.0), &mut cnt, 1..=9999, drag_speed(9999.0), None, true, &shown, 36.0);
		if resp.changed() {
			g.set_fish_count(d, f.id, cnt);
		}
		resp.on_hover_text("The difference goes to the record holder’s catches, as in the game’s saves");
		b.text(1060.0, 202.0, 'l', "times", 28.0, note::STAT_BLUE, 0.0);
		b.text(650.0, 262.0, 'l', "Record:", 30.0, note::STAT_BLUE, 0.0);
		let mut rec = g.fish_record(d, f.id);
		let shown = format!("{rec:.1}");
		if note::field(ui, &b, edit, "f34r", b.rect(880.0, 240.0, 1040.0, 284.0), &mut rec, 0.0..=999.9, 0.1, Some(1), true, &shown, 36.0).changed() {
			g.edit_fish_record(d, f, rec);
		}
		b.text(1060.0, 262.0, 'l', "rege", 28.0, note::STAT_BLUE, 0.0);
		b.text(650.0, 322.0, 'l', "Record Holder:", 30.0, note::STAT_BLUE, 0.0);
		let h = g.fish_holder(d, f.id);
		b.text(880.0, 322.0, 'l', if h == 0xFFFF { "—" } else { names.get(&h).map_or("?", |s| s.as_str()) }, 34.0, note::INK, 300.0);
		head(636.0, 386.0, "Items", "");
		b.panel(630.0, 408.0, 1205.0, 588.0, &[468.0, 528.0]);
		for (i, &(id, c)) in f.rewards.iter().enumerate() {
			if id == es::EMPTY || c == 0 {
				continue;
			}
			let y = 438.0 + 60.0 * i as f32;
			paint_cell(ui, atlas, atlas2, icon_of.get(&id).copied().unwrap_or(0), Rect::from_center_size(b.at(660.0, y), Vec2::splat(30.0 * b.k)));
			let name = self.items.iter().find(|x| x.id == id).map_or(format!("#{id}"), |it| it.name.clone());
			b.text(684.0, y, 'l', &name, 34.0, note::INK, 380.0);
			b.text(1180.0, y, 'r', &format!("x {c}"), 30.0, note::INK, 0.0);
		}
		head(636.0, 622.0, "Locations Found", "");
		b.panel(630.0, 644.0, 1205.0, 824.0, &[704.0, 764.0]);
		let list = spot_list(ui, f, &self.spots, &g.fish_spots(d, f.id), 3, b.rect(630.0, 644.0, 1205.0, 824.0));
		if list.is_empty() {
			b.text(650.0, 674.0, 'l', "—", 34.0, note::LABEL, 0.0);
		}
		for (i, (name, on)) in list.iter().enumerate() {
			b.text(650.0, 674.0 + 60.0 * i as f32, 'l', name, 32.0, if *on { note::INK } else { note::pale(&p) }, 540.0);
		}
	}
}

impl eframe::App for App {
	fn update(&mut self, ctx: &egui::Context, _f: &mut eframe::Frame) {
		fit_min_size(ctx, [1000.0, 620.0]);
		theme_frame(ctx, &mut self.pal);
		let p = self.pal;
		let slot = self.cur.and_then(|i| self.slots.get(i)).filter(|_| self.data.is_some()).map_or(String::new(), |s| format!(" — {}", slot_label(s)));
		let t = match self.game {
			Some(g) => format!("{} — {}{slot}", title(), g.title()),
			None => title().into(),
		};
		if t != self.shown_title {
			ctx.send_viewport_cmd(egui::ViewportCommand::Title(t.clone()));
			self.shown_title = t;
		}
		self.global_input(ctx);
		egui::CentralPanel::default().frame(egui::Frame::new().fill(p.bg)).show(ctx, |ui| if self.game.is_some() { self.editor(ui, ctx) } else { self.picker(ui, ctx) });
		self.windows(ctx);
		if let Some(s) = self.slot_pick.as_mut()
			&& let Some(r) = slot_pick_window(ctx, &p, s, "The previous save is first copied to the «Backups» folder next to the program.")
		{
			self.slot_pick = None;
			if let Some(n) = r {
				self.do_save(Some(n));
			}
		}
		match show_dialog(ctx, &p, "Save Editor", &mut self.dialog) {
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

/// The game's tables from data.dat next to the program, the same ones the window takes (open_game).
///
/// Таблицы игры из data.dat рядом с программой — те же, что берёт окно (open_game).
struct CliTables {
	items: Vec<es::ItemInfo>,
	dlcs: Vec<es::Dlc>,
	mons: Vec<es::Mon>,
	fishes: Vec<es::Fish>,
	spots: HashMap<u32, String>,
	names: HashMap<usize, es::NameInfo>,
}

fn cli_tables(g: Game) -> CliTables {
	let key = es::profile(g).key;
	let t = |n: &str| kiseki_tool::pack::text(&format!("tables/{key}_{n}.tsv"));
	CliTables {
		items: t("items").map(es::parse_items).unwrap_or_default(),
		dlcs: t("dlc").map(es::parse_dlc).unwrap_or_default(),
		mons: t("mons").map(es::parse_mons).unwrap_or_default(),
		fishes: t("fish").map(es::parse_fish).unwrap_or_default(),
		spots: t("spots").map(es::parse_spots).unwrap_or_default(),
		names: t("names").map(es::parse_names).unwrap_or_default(),
	}
}

/// Key made of the game's caption: "Character K.O.s" -> character_k_o_s.
///
/// Ключ из подписи игры: «Character K.O.s» → character_k_o_s.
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

/// The window's fields by tab: General (with the student card), Party, Items (with DLC), Battle, Fishing.
///
/// Поля окна по вкладкам: General (с карточкой студента), Party, Items (с DLC), Battle, Fishing.
fn cli_fields(g: Game, t: &CliTables, d0: &[u8]) -> Vec<save_cli::Field> {
	use save_cli::{Field, hms, join, list_u32, num, parse_hms, pick, yes, yn};
	let p = es::profile(g);
	let mut v = Vec::new();
	let name = |i: usize| t.names.get(&i).map(|n| n.name.clone()).filter(|n| !n.is_empty() && n != "---").unwrap_or_else(|| format!("#{i}"));
	const GEN: &str = "General";
	v.push(Field::ro(GEN, "chapter", "Chapter", move |d| p.chapter_name(d).to_string()));
	v.push(Field::ro(GEN, "map", "Map", move |d| p.map_name(d)));
	v.push(Field::ro(GEN, "description", "Slot description", move |d| p.place(d)));
	v.push(Field::rw(GEN, "mira", format!("Mira (0…{})", es::MIRA_MAX), move |d| es::u32_at(d, p.mira).to_string(), move |d, s| {
		es::set_u32(d, p.mira, num(s, 0, es::MIRA_MAX as u64)? as u32);
		Ok(())
	}));
	if let Some(at) = p.tokens {
		v.push(Field::rw(GEN, "tokens", format!("Tokens — casino tokens (0…{})", es::TOKENS_MAX), move |d| es::u32_at(d, at).to_string(), move |d, s| {
			es::set_u32(d, at, num(s, 0, es::TOKENS_MAX as u64)? as u32);
			Ok(())
		}));
	}
	for &(id, _, nm) in p.materials {
		v.push(Field::rw(GEN, cli_slug(nm), format!("{nm} (0…{})", es::MATERIAL_MAX), move |d| p.count(d, id).to_string(), move |d, s| p.set_count_max(d, id, num(s, 0, es::MATERIAL_MAX as u64)? as u32, es::MATERIAL_MAX)));
	}
	let diff_names = p.difficulties.iter().map(|x| x.1).collect::<Vec<_>>().join(", ");
	v.push(Field::rw(GEN, "difficulty", format!("Difficulty ({diff_names})"), move |d| p.difficulty_name(d[p.difficulty]).to_string(), move |d, s| {
		d[p.difficulty] = pick(s, p.difficulties)?;
		Ok(())
	}));
	{
		let flag = p.ng_flag;
		v.push(Field::rw(GEN, "ng_plus", "New Game+ (1 / 0)", move |d| yn(p.flag(d, flag)), move |d, s| {
			p.set_flag(d, flag, yes(s)?);
			Ok(())
		}));
	}
	v.push(Field::rw(GEN, "playtime", format!("Playtime, H:MM:SS (up to {}:59:59)", es::PLAYTIME_HOURS_MAX), move |d| {
		let at = p.playtime;
		hms(f64::from_le_bytes(d[at..at + 8].try_into().unwrap()).max(0.0) as u64)
	}, move |d, s| {
		let at = p.playtime;
		let old = f64::from_le_bytes(d[at..at + 8].try_into().unwrap()).max(0.0);
		let v = parse_hms(s, es::PLAYTIME_HOURS_MAX as u64)? as f64 + (old - old.trunc());
		d[at..at + 8].copy_from_slice(&v.to_le_bytes());
		Ok(())
	}));
	for (k, (nm, _)) in SEPITH.iter().enumerate() {
		let o = if k < 7 { p.sepith + k * 4 } else { p.mass };
		v.push(Field::rw(GEN, if k < 7 { format!("sepith.{}", cli_slug(nm)) } else { "sepith.mass".to_string() }, format!("{nm} (0…{})", es::SEPITH_MAX), move |d| es::u32_at(d, o).to_string(), move |d, s| {
			es::set_u32(d, o, num(s, 0, es::SEPITH_MAX as u64)? as u32);
			Ok(())
		}));
	}
	v.push(Field::ro(GEN, "rank", if p.rv.is_some() { "Rank (the game sets it by RP)" } else { "Rank (the game sets it by AP)" }, move |d| if p.is34() { p.ranks[p.rank34(d)].0.to_string() } else if p.rank_hidden.is_some_and(|f| p.flag(d, f)) { "—".into() } else { p.ranks[p.student_rank(d)].0.to_string() }));
	v.push(Field::rw(GEN, "ap", format!("{} (0…{} + bonus); sets the rank as well, like the game", if p.rv.is_some() { "Total RP" } else { "Current AP" }, es::AP_MAX), move |d| p.shown_ap(d).to_string(), move |d, s| {
		let max = es::AP_MAX + p.bonus_ap(d);
		p.set_shown_ap(d, num(s, 0, max as u64)? as u32);
		Ok(())
	}));
	if p.rv.is_some() {
		v.push(Field::ro(GEN, "daydreams", "Daydreams Viewed", move |d| p.main_rv(d).0.to_string()));
		v.push(Field::ro(GEN, "trial_doors", "Trial Doors Cleared", move |d| p.main_rv(d).1.to_string()));
		v.push(Field::ro(GEN, "treasures", "Treasures Earned (of 203)", move |d| format!("{}/203", p.main_rv(d).2)));
	} else if let Some(mp) = p.main_page {
		match mp.requests {
			Some(at) => v.push(Field::rw(GEN, "requests", "Requests Completed (0…999)", move |d| es::u32_at(d, at).to_string(), move |d, s| {
				es::set_u32(d, at, num(s, 0, 999)? as u32);
				Ok(())
			})),
			None => v.push(Field::ro(GEN, "requests", "Requests Completed (quests marked as completed)", move |d| p.requests34(d).to_string())),
		}
		v.push(Field::rw(GEN, "rating", format!("{} (0…{}); sets the class as well, like the game", mp.rating_label, es::RATING_MAX), move |d| es::u32_at(d, mp.rating).to_string(), move |d, s| {
			p.set_rating(d, num(s, 0, es::RATING_MAX as u64)? as u32);
			Ok(())
		}));
		let grades: Vec<(usize, &'static str)> = mp.grades.iter().map(|x| x.0).enumerate().collect();
		v.push(Field::rw(GEN, "grade", format!("{} ({})", mp.grade_label, mp.grades.iter().map(|x| x.0).collect::<Vec<_>>().join(", ")), move |d| mp.grades[p.grade34(d)].0.to_string(), move |d, s| {
			p.set_grade(d, pick(s, &grades)?);
			Ok(())
		}));
		if mp.quests.is_some() {
			v.push(Field::ro(GEN, "trial_chests", "Trial Chests Opened", move |d| p.chests4(d).0.to_string()));
			v.push(Field::ro(GEN, "chests", "Chests Opened (of 358)", move |d| format!("{}/358", p.chests4(d).1)));
		}
	}
	let extra = p.extra;
	if !p.is34() {
	v.push(Field::rw(GEN, "extracurricular", "Extracurricular Activities (0…999)", move |d| es::u32_at(d, extra).to_string(), move |d, s| {
		es::set_u32(d, extra, num(s, 0, 999)? as u32);
		Ok(())
	}));
	}
	if let Some(at) = p.field_study {
		v.push(Field::rw(GEN, "field_study", "Field Study Tasks (0…999)", move |d| es::u32_at(d, at).to_string(), move |d, s| {
			es::set_u32(d, at, num(s, 0, 999)? as u32);
			Ok(())
		}));
	}
	let medals: Vec<(String, u16)> = p.medals.iter().enumerate().map(|(i, &f)| (format!("medal.{i}"), f)).chain(p.medal_big.map(|f| ("medal.big".to_string(), f))).collect();
	for (k, f) in medals {
		v.push(Field::rw(GEN, k, "medal (1 — yes, 0 — no)", move |d| yn(p.flag(d, f)), move |d, s| {
			p.set_flag(d, f, yes(s)?);
			Ok(())
		}));
	}
	const PARTY: &str = "Party";
	if p.is34() {
		for (z, key, what) in [(0usize, "lineup.battle", "in battle"), (1, "lineup.support", "support"), (2, "lineup.reserve", "reserve")] {
			v.push(Field::rw(PARTY, key, format!("{what}: comma-separated numbers"), move |d| {
				let l = p.lineup34(d);
				join(&[l.battle, l.support, l.reserve][z])
			}, move |d, s| {
				let ids = list_u32(s)?;
				let l = p.lineup34(d);
				let mut zs = [l.battle, l.support, l.reserve];
				let all: Vec<u32> = zs.iter().flatten().copied().collect();
				let (can_add, guests) = (p.addable(d), p.extras(d));
				for (k, &t) in ids.iter().enumerate() {
					if ids[..k].contains(&t) {
						return Err(format!("{t} is listed twice"));
					}
					if !all.contains(&t) && !can_add.contains(&t) {
						return Err(format!("{t} can't be put in the party (can be: {})", join(&can_add)));
					}
					if p.extra_only.contains(&t) {
						return Err(format!("{t} — only for the Guest/Extra seats (lineup.extra)"));
					}
				}
				for (k, zz) in zs.iter_mut().enumerate() {
					if k != z {
						zz.retain(|t| !ids.contains(t));
					}
				}
				zs[z] = ids;
				let stay = guests.iter().filter(|t| !zs[z].contains(t)).count();
				let cap = p.zone_cap34(z, zs[1].len(), zs[2].len(), l.roster, stay);
				if zs[z].len() > cap {
					return Err(format!("there are {cap} places"));
				}
				if zs[0].is_empty() {
					return Err("at least one character must be in battle".into());
				}
				for &t in guests.iter().filter(|t| zs[z].contains(t)) {
					p.set_extra(d, t, false);
				}
				p.set_lineup34(d, &zs[0], &zs[1], &zs[2]);
				Ok(())
			}));
		}
		if p.guest_slots > 0 {
			v.push(Field::rw(PARTY, "lineup.extra", "Guest/Extra seats: comma-separated numbers (any character; empty — “-”)", move |d| join(&p.extras(d)), move |d, s| {
				let ids = if s.trim() == "-" || s.trim().is_empty() { Vec::new() } else { list_u32(s)? };
				let (now, l, can_add) = (p.extras(d), p.lineup34(d), p.addable(d));
				let mut zs = [l.battle, l.support, l.reserve];
				for (k, t) in ids.iter().enumerate() {
					if ids[..k].contains(t) {
						return Err(format!("{t} is listed twice"));
					}
					if !now.contains(t) && !can_add.contains(t) && !zs.iter().flatten().any(|x| x == t) {
						return Err(format!("{t} can't be put in the Guest/Extra seats (can be: {})", join(&can_add)));
					}
				}
				zs.iter_mut().for_each(|z| z.retain(|t| !ids.contains(t)));
				if zs[0].is_empty() {
					return Err("at least one character must stay in battle".into());
				}
				for &t in now.iter().filter(|t| !ids.contains(t)) {
					p.set_extra(d, t, false);
				}
				p.set_lineup34(d, &zs[0], &zs[1], &zs[2]);
				for &t in ids.iter().filter(|t| !now.contains(t)) {
					if !p.set_extra(d, t, true) {
						return Err(format!("{t} — no place left in the party list"));
					}
				}
				Ok(())
			}));
		}
	} else {
	v.push(Field::rw(PARTY, "lineup", format!("party in order, comma-separated numbers (the first {} are in battle, {} at most)", es::LINEUP_ACTIVE, es::LINEUP_MAX), move |d| join(&p.lineup(d)), move |d, s| {
		let ids = list_u32(s)?;
		let cur = p.lineup(d);
		let can_add = p.addable(d);
		let ok = |t: u32| cur.contains(&t) || can_add.contains(&t);
		if ids.is_empty() || ids.len() > es::LINEUP_MAX {
			return Err(format!("from 1 to {} numbers are needed", es::LINEUP_MAX));
		}
		for (k, &t) in ids.iter().enumerate() {
			if ids[..k].contains(&t) {
				return Err(format!("{t} is listed twice"));
			}
			if !ok(t) {
				let mut can: Vec<u32> = cur.clone();
				can.extend(can_add.iter().copied().filter(|x| !cur.contains(x)));
				return Err(format!("{t} is not in the party (can be: {})", join(&can)));
			}
		}
		p.set_lineup(d, &ids);
		Ok(())
	}));
	}
	for i in p.party(d0) {
		let nm = name(i);
		v.push(Field::ro(PARTY, format!("char.{i}.level"), format!("{nm}: LV"), move |d| p.level(d, i).to_string()));
		v.push(Field::ro(PARTY, format!("char.{i}.exp"), format!("{nm}: EXP"), move |d| p.exp(d, i).to_string()));
		for f in p.char_fields.iter() {
			v.push(Field::ro(PARTY, format!("char.{i}.{}", cli_slug(f.name)), format!("{nm}: {}", f.name), move |d| p.field(d, i, f).to_string()));
		}
		v.push(Field::ro(PARTY, format!("char.{i}.equipment"), format!("{nm}: equipment (item numbers)"), move |d| join(&p.equipment(d, i))));
		v.push(Field::ro(PARTY, format!("char.{i}.orbment"), format!("{nm}: quartz (item numbers)"), move |d| join(&p.orbment(d, i))));
	}
	const ITEMS: &str = "Items";
	for it in &t.items {
		let id = it.id;
		let max = it.max();
		v.push(Field::rw(ITEMS, format!("item.{id}"), format!("{} [{}] (0…{max})", it.name, it.tab), move |d| p.count(d, id).to_string(), move |d, s| p.set_count_max(d, id, num(s, 0, max as u64)? as u32, max)));
	}
	let tabs: Vec<(String, Vec<(u16, u32)>)> = std::iter::once(("all".to_string(), t.items.iter().filter(|x| !x.service()).map(|x| (x.id, x.max())).collect()))
		.chain(p.tabs.iter().filter(|x| x.0 != "dlc").map(|x| (x.0.to_string(), t.items.iter().filter(|it| it.tab == x.0 && !it.service()).map(|it| (it.id, it.max())).collect())))
		.collect();
	for (tab, ids) in tabs {
		let key = if tab == "all" { "items.all".to_string() } else { format!("items.{tab}.all") };
		v.push(Field::act(ITEMS, key, format!("“All N” — all items{} (a number or max — each item's limit)", if tab == "all" { String::new() } else { format!(" of the {tab} tab") }), move |d, s| {
			let n = all_value(s, 9_999)?;
			ids.iter().try_for_each(|&(id, max)| {
				let v = set_all_value(n, max, p.count(d, id));
				p.set_count_max(d, id, v, v)
			})
		}));
	}
	for pk in &t.dlcs {
		let items = pk.items.clone();
		let items2 = pk.items.clone();
		v.push(Field::rw(ITEMS, format!("dlc.{}", pk.id), format!("DLC: {} (1 — received, 0 — not)", pk.name), move |d| yn(p.dlc_received(d, &items)), move |d, s| p.set_dlc(d, &items2, yes(s)?)));
	}
	const BATTLE: &str = "Battle";
	for (k, nm) in p.battle_stats.iter().enumerate().filter(|x| !x.1.is_empty()) {
		let at = p.battle + k * 4;
		v.push(Field::rw(BATTLE, format!("record.{}", cli_slug(nm)), format!("{nm} (0…{})", es::BATTLE_MAX), move |d| es::u32_at(d, at).to_string(), move |d, s| {
			es::set_u32(d, at, num(s, 0, es::BATTLE_MAX as u64)? as u32);
			Ok(())
		}));
	}
	let journal_state = move |d: &[u8], id: &str| match p.journal(d).into_iter().find(|(x, _)| x == id) {
		Some((_, f)) if es::journal_full(f) => "1".to_string(),
		Some(_) => "partial".to_string(),
		None => "0".to_string(),
	};
	for m in &t.mons {
		let (id, id2, lv) = (m.id.clone(), m.id.clone(), m.level);
		v.push(Field::rw(BATTLE, format!("enemy.{}", m.id), format!("{} — {} (1 — fully logged, 0 — not; partial — partly)", m.name, m.area), move |d| journal_state(d, &id), move |d, s| p.set_journal(d, &id2, lv, yes(s)?).map_err(|e| e.to_string())));
	}
	let all_mons: Vec<(String, u32)> = t.mons.iter().map(|m| (m.id.clone(), m.level)).collect();
	v.push(Field::act(BATTLE, "enemies.all", "“Log all” = 1 / “Clear all” = 0", move |d, s| {
		let on = yes(s)?;
		let j: HashMap<String, u16> = p.journal(d).into_iter().collect();
		for (id, lv) in &all_mons {
			let full = j.get(id).is_some_and(|&f| es::journal_full(f));
			if on && !full {
				p.set_journal(d, id, *lv, true).map_err(|e| format!("{id}: {e}"))?;
			} else if !on && j.contains_key(id) {
				let _ = p.set_journal(d, id, *lv, false);
			}
		}
		Ok(())
	}));
	const FISH: &str = "Fishing";
	let ranks: Vec<(usize, &'static str)> = p.anglers.iter().copied().enumerate().collect();
	if let Some(f34) = p.fish34 {
		v.push(Field::ro(FISH, "fish_types", "Fish Types Caught", move |d| es::u32_at(d, f34.types).to_string()));
		let nm = t.names.iter().map(|(&k, n)| (k, n.name.clone())).collect::<HashMap<usize, String>>();
		v.push(Field::ro(FISH, "catches", "Catches: angler — count", move |d| p.catches(d).into_iter().filter(|x| x.0 != 0xFFFF).map(|(w, n)| format!("{} {n}", nm.get(&(w as usize)).cloned().unwrap_or_else(|| format!("#{w}")))).collect::<Vec<_>>().join(", ")));
		v.push(Field::ro(FISH, "rod_level", format!("Rod Level (fishing gear {}…{} in the inventory)", f34.gear, f34.gear + 11), move |d| (f34.gear..f34.gear + 12).filter(|&id| p.count(d, id) > 0).count().to_string()));
	} else {
	v.push(Field::rw(FISH, "angler_rank", format!("Angler Rank ({})", p.anglers.join(", ")), move |d| p.anglers[p.angler_rank(d)].to_string(), move |d, s| {
		p.set_angler_rank(d, pick(s, &ranks)?);
		Ok(())
	}));
	for (k, nm, at) in [("times_fished", "Times Fished", p.times_fished), ("angler_points", "Current Angler Points", p.angler), ("angler_points_total", "Cumulative Total Points", p.angler + 4)] {
		v.push(Field::rw(FISH, k, format!("{nm} (0…9999999)"), move |d| es::u32_at(d, at).to_string(), move |d, s| {
			es::set_u32(d, at, num(s, 0, 9_999_999)? as u32);
			Ok(())
		}));
	}
	}
	let fish_ids: std::rc::Rc<Vec<usize>> = std::rc::Rc::new(t.fishes.iter().map(|f| f.id).collect());
	let mut catches: Vec<(usize, f32, usize, std::rc::Rc<Vec<u32>>)> = Vec::new();
	for f in &t.fishes {
		let (id, (sz, tier), pl) = (f.id, f.top(), std::rc::Rc::new(fish_places(f, &t.spots)));
		catches.push((id, sz, tier, pl.clone()));
		let sizes = es::Fish { id, name: String::new(), desc: String::new(), cp: 0, rewards: f.rewards, rarity: String::new(), points: String::new(), sizes: f.sizes.clone(), places: Vec::new() };
		let ids = fish_ids.clone();
		v.push(Field::rw(FISH, format!("fish.{id}.caught"), format!("{} (1 — caught, 0 — not)", f.name), move |d| yn(p.fish_known(d, id)), move |d, s| {
			let on = yes(s)?;
			p.set_fish_caught(d, id, on, sz, tier, &pl);
			if on {
				let n = ids.iter().filter(|&&x| p.fish_known(d, x)).count();
				p.angler_rank_after_catch(d, n);
			}
			Ok(())
		}));
		v.push(Field::rw(FISH, format!("fish.{id}.record"), format!("{}: record, rege (0…999.9)", f.name), move |d| format!("{:.1}", p.fish_record(d, id)), move |d, s| {
			if !p.fish_known(d, id) {
				return Err(format!("the fish is not caught — set fish.{id}.caught=1 first"));
			}
			let r: f32 = s.trim().replace(',', ".").parse().map_err(|_| format!("“{s}” — a number from 0 to 999.9 is needed"))?;
			if !(0.0..=999.9).contains(&r) {
				return Err(format!("{r} — must be from 0 to 999.9"));
			}
			p.edit_fish_record(d, &sizes, (r * 10.0).round() / 10.0);
			Ok(())
		}));
		v.push(Field::rw(FISH, format!("fish.{id}.count"), format!("{}: times caught (1…9999)", f.name), move |d| p.fish_count(d, id).to_string(), move |d, s| {
			if !p.fish_known(d, id) {
				return Err(format!("the fish is not caught — set fish.{id}.caught=1 first"));
			}
			p.set_fish_count(d, id, num(s, 1, 9999)? as u16);
			Ok(())
		}));
	}
	v.push(Field::act(FISH, "fish.all", "“Catch all” = 1 / “Remove all” = 0", move |d, s| {
		let on = yes(s)?;
		for (id, sz, tier, pl) in &catches {
			let id = *id;
			let known = p.fish_known(d, id);
			if on && !known {
				p.set_fish_caught(d, id, true, *sz, *tier, pl);
				let n = catches.iter().filter(|x| p.fish_known(d, x.0)).count();
				p.angler_rank_after_catch(d, n);
			} else if !on && known {
				p.set_fish_caught(d, id, false, 0.0, 0, &[]);
			}
		}
		Ok(())
	}));
	v
}

/// The game by --title: cs1 … cs4 (or CS-1, 1), reverie.
///
/// Игра по --title: cs1 … cs4 (или CS-1, 1), reverie.
fn cli_game(t: &str) -> Option<Game> {
	match t.to_lowercase().replace(['-', ' ', '_'], "").as_str() {
		"cs1" | "1" | "coldsteel" | "coldsteel1" => Some(Game::Cs1),
		"cs2" | "2" | "coldsteel2" => Some(Game::Cs2),
		"cs3" | "3" | "coldsteel3" => Some(Game::Cs3),
		"cs4" | "4" | "coldsteel4" => Some(Game::Cs4),
		"reverie" | "rv" | "5" => Some(Game::Reverie),
		_ => None,
	}
}

fn cli_editor(args: &[String]) -> Option<i32> {
	let open = |path: &Path, _: Option<&str>| -> Result<save_cli::Slot, String> {
		let (g, d) = es::read(path)?;
		let t = cli_tables(g);
		let pr = es::profile(g);
		let head = vec![format!("{} · {} · map {} · time {} · difficulty {}", pr.title(&d), pr.place(&d), pr.map_name(&d), es::playtime_text(pr.playtime_s(&d)), pr.difficulty_name(d[pr.difficulty]))];
		let fields = cli_fields(g, &t, &d);
		Ok(save_cli::Slot { game: g.title().to_string(), data: d, head, fields })
	};
	let list = |dir: Option<&Path>, title: Option<&str>| -> Result<Vec<String>, String> {
		let g = match title {
			Some(t) => Some(cli_game(t).ok_or_else(|| format!("--title {t}: cs1, cs2, cs3, cs4 or reverie is needed"))?),
			None => None,
		};
		let home = std::env::var("USERPROFILE").unwrap_or_default();
		let (dir, g) = match (dir, g) {
			(Some(d), Some(g)) => (d.to_path_buf(), g),
			(None, Some(g)) => (PathBuf::from(format!("{home}\\{}", es::profile(g).folder)), g),
			(None, None) => return Err("a save folder or --title cs1 … cs4, reverie is needed".into()),
			(Some(d), None) => {
				let g = std::fs::read_dir(d).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x.eq_ignore_ascii_case("dat"))).find_map(|p| es::read(&p).ok().map(|x| x.0)).ok_or("no Cold Steel or Reverie saves in the folder (or give --title)")?;
				(d.to_path_buf(), g)
			}
		};
		let t = cli_tables(g);
		let slots = es::read_slots(&dir, g, &|i| t.names.get(&i).map(|n| n.name.clone()).unwrap_or_else(|| format!("#{i}")));
		Ok(slots.iter().map(|s| format!("{}\t{}\t{}\t{}\t{}\t{}", s.name, s.playtime, s.title, s.sub, s.lead, s.when)).collect())
	};
	let write = |_from: &Path, to: &Path, d: &[u8], _: Option<&str>| -> Result<String, String> {
		let existed = to.is_file();
		es::write(to, d, &exe_dir().join("Backups")).map(|b| if existed { b.display().to_string() } else { String::new() })
	};
	let ed = save_cli::Editor { prog: "Erebonia-SaveEditor", games: "Trails of Cold Steel I–IV, Trails into Reverie", titles: "cs1, cs2, cs3, cs4, reverie", open: &open, list: &list, write: &write };
	save_cli::run(&ed, args)
}

fn main() {
	kiseki_tool::crash::install("Erebonia-SaveEditor", env!("VER_EREBONIASAVEEDITOR"));
	let args: Vec<String> = std::env::args().skip(1).collect();
	if !args.is_empty() {
		#[cfg(windows)]
		unsafe {
			windows_sys::Win32::System::Console::AttachConsole(windows_sys::Win32::System::Console::ATTACH_PARENT_PROCESS);
		}
		if let Some(code) = cli_editor(&args) {
			std::process::exit(code);
		}
		eprintln!("unknown command {}\n", args[0]);
		cli_editor(&["help".to_string()]);
		std::process::exit(2);
	}
	let opts = eframe::NativeOptions {
		viewport: egui::ViewportBuilder::default().with_title(TITLE).with_inner_size([1360.0, 820.0]).with_min_inner_size([1000.0, 620.0]).with_drag_and_drop(true).with_icon(icon_from(include_bytes!("icons/erebonia_save.png"))),
		centered: true,
		..Default::default()
	};
	let _ = eframe::run_native(TITLE, opts, Box::new(|cc| Ok(Box::new(App::new(cc)))));
}

