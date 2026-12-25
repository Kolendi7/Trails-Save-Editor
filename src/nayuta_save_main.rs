#![cfg_attr(windows, windows_subsystem = "windows")]
//! Nayuta-SaveEditor: save editor for The Legend of Nayuta: Boundless Trails: level, mira, difficulty, New Game+, play time, items, the museum
//! collection, enemy journal, achievements. Before writing, the slot is backed up; the sums at the end of the data are recalculated.
//! The game's tables and pictures are in data.dat next to the program.
//!
//! Nayuta-SaveEditor — редактор сохранений The Legend of Nayuta: Boundless Trails: уровень, мира, сложность, New Game+, время игры,
//! предметы, коллекция музея, журнал врагов, достижения. Перед записью — резервная копия слота; суммы в конце данных пересчитываются.
//! Таблицы и картинки игры — в data.dat рядом с программой.


mod cli_common;
mod gui_common;
mod save_cli;

use eframe::egui::{self, Align2, Color32, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2};
use gui_common::*;
use kiseki_tool::nayuta::save::{self, Item, Mon};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

const TITLE: &str = concat!("Nayuta Save Editor ", env!("VER_NAYUTASAVEEDITOR"), env!("VER_SUFFIX"));

fn title() -> &'static str {
	TITLE
}

#[path = "nayuta_save_tabs.rs"]
mod tabs;

/// Games on the selection screen: cover key in data.dat (covers/<key>.png) and title.
///
/// Игры на экране выбора: ключ обложки в data.dat (covers/<ключ>.png) и название.
const GAMES: [(&str, &str); 1] = [("nayuta", "The Legend of Nayuta: Boundless Trails")];
/// The game's save folder in "Saved Games\\Falcom".
///
/// Папка сохранений игры в «Saved Games\\Falcom».
const FALCOM: &str = "Nayuta";
/// Folder of the copies in Backups (a folder name can't have the colon of the game's title).
///
/// Папка копий в Backups (двоеточия из названия игры в имени папки быть не может).
const BACKUP: &str = "The Legend of Nayuta";
/// Files of a slot next to savedata.dat: the description and the picture.
///
/// Файлы слота рядом с savedata.dat: описание и картинка.
const EXTRA: [&str; 2] = ["info.txt", "icon0.png"];

/// Editor table from data.dat (tables/nayuta_….tsv).
///
/// Таблица редактора из data.dat (tables/nayuta_….tsv).
fn table(name: &str) -> &'static str {
	kiseki_tool::pack::text(&format!("tables/nayuta_{name}.tsv")).unwrap_or("")
}

/// Save slot: the dataNNNN folder and the captions from info.txt (chapter, place, play time, date).
///
/// Слот сохранения: папка dataNNNN и подписи из info.txt (глава, место, время игры, дата).
struct Slot {
	name: String,
	dir: PathBuf,
	title: String,
	sub: String,
	when: String,
	playtime: String,
	difficulty: String,
}

/// A string of info.txt at an offset (cp932, up to a zero or the end of the line); the program's font has no "〜", so it becomes "~".
///
/// Строка info.txt по смещению (cp932, до нуля или конца строки); волну «〜» шрифт программы не рисует — «~».
fn info_str(b: &[u8], o: usize) -> String {
	let Some(s) = b.get(o..) else { return String::new() };
	let e = s.iter().position(|&c| c == 0 || c == b'\n').unwrap_or(s.len());
	cp932::decode_lossy(&s[..e]).replace(['\u{301C}', '\u{FF5E}'], "~").trim().to_string()
}

/// Chapter from the first line of info.txt: "～The Legend of Nayuta: Boundless Trails - Prologue - …～"; autosaves start with "(TIMED AUTOSAVE)", the second playthrough has "★" (it stays).
///
/// Глава из первой строки info.txt: «～The Legend of Nayuta: Boundless Trails - Prologue - …～», у автосохранений впереди «(TIMED AUTOSAVE)»,
/// у второго прохождения — «★» (остаётся).
fn chapter(line: &str) -> String {
	let t = line.replace("(TIMED AUTOSAVE)", "").replace("The Legend of Nayuta: Boundless Trails - ", "");
	t.replace("★~", "★").trim_matches(['~', ' ']).to_string()
}

/// Place from the second line: "Garden of Stars: ", in some translations with a quotation mark.
///
/// Место из второй: «Garden of Stars: », у части переводов — с кавычкой.
fn place(line: &str) -> String {
	line.trim_end_matches([' ', ':', '\'']).to_string()
}

fn read_slots(root: &Path) -> Vec<Slot> {
	let mut v: Vec<Slot> = std::fs::read_dir(root)
		.into_iter()
		.flatten()
		.flatten()
		.filter_map(|e| {
			let name = e.file_name().to_string_lossy().to_string();
			if !name.starts_with("data") {
				return None;
			}
			let d = save::read_head(&e.path().join("savedata.dat"))?;
			let info = std::fs::read(e.path().join("info.txt")).unwrap_or_default();
			let t = save::u32_at(&d, save::TIME) / save::FPS;
			let dif = save::difficulty_name(save::difficulty(&d)).to_string();
			Some(Slot { name, dir: e.path(), title: chapter(&info_str(&info, 0)), sub: place(&info_str(&info, 0x100)), when: info_str(&info, 0x500), playtime: format!("{}:{:02}:{:02}", t / 3600, t / 60 % 60, t % 60), difficulty: dif })
		})
		.collect();
	v.sort_by(|a, b| a.name.cmp(&b.name));
	v
}

fn default_dir() -> String {
	std::env::var_os("USERPROFILE").map(|h| PathBuf::from(h).join("Saved Games").join("Falcom").join(FALCOM)).filter(|p| p.is_dir()).map(|p| p.display().to_string()).unwrap_or_default()
}

fn copy_dir(from: &Path, to: &Path) -> std::io::Result<()> {
	std::fs::create_dir_all(to)?;
	for e in std::fs::read_dir(from)?.flatten() {
		if e.path().is_file() {
			std::fs::copy(e.path(), to.join(e.file_name()))?;
		}
	}
	Ok(())
}

#[derive(Clone)]
enum Act {
	Overwrite,
	Close,
	Open(usize),
}

struct App {
	pal: Pal,
	st: Settings,
	dir: String,
	slots: Vec<Slot>,
	sel: Option<usize>,
	data: Option<Vec<u8>>,
	orig: Vec<u8>,
	tab: usize,
	item_tab: usize,
	pick_game: Option<usize>,
	search: String,
	owned_only: bool,
	/// show internal items (the Other section)
	///
	/// показывать служебные предметы (раздел Other)
	show_service: bool,
	collapsed: HashSet<String>,
	game: Option<usize>,
	items: Vec<Item>,
	item_of: HashMap<u32, usize>,
	/// enemy journal: rows of the table in page order; opened folders and the chosen enemy
	///
	/// журнал врагов — строками таблицы по порядку страниц; открытые папки и выбранный враг
	mons: Vec<Mon>,
	mon_open: HashSet<String>,
	mon_sel: Option<usize>,
	/// achievements in the order of the game's page; the chosen one and the one under the cursor
	///
	/// достижения в порядке страницы игры; выбранное и под курсором
	records: Vec<Item>,
	rec_sel: usize,
	rec_hover: Option<usize>,
	/// covers and icon sheets (icon00, icon01, record)
	///
	/// обложки и листы значков (icon00, icon01, record)
	art_tex: HashMap<String, Option<egui::TextureHandle>>,
	/// enemy photos, one at a time (enemy.dat)
	///
	/// фото врагов — по одному (enemy.dat)
	pics: Pics,
	/// game selection screen: the card under the cursor
	///
	/// экран выбора игры: карточка под курсором
	hover_game: Option<usize>,
	status: String,
	/// how to build the status line again after a language change (relive)
	///
	/// как собрать строку состояния заново после смены языка (relive)
	status_live: Option<(String, LangText)>,
	dialog: Dialog<Act>,
	/// the "Save to slot" window
	///
	/// окно «Записать в слот»
	slot_pick: Option<SlotPick>,
	/// interface scale (Ctrl + wheel), from the settings
	///
	/// масштаб интерфейса (Ctrl + колесо), из настроек
	zoom: f32,
	/// the About and Tips windows (tips are shown on the first run)
	///
	/// окна «О программе» и «Подсказки» (подсказки — при первом запуске)
	about: bool,
	tips: bool,
	/// close despite unsaved changes (the answer was Yes)
	///
	/// закрыть, несмотря на несохранённые изменения (ответили «Да»)
	allow_close: bool,
	/// updating the slot list: when it was checked, what was in the folder and which folder it was
	///
	/// автообновление списка слотов: когда проверяли, что было в папке и в какой
	scan_at: f64,
	scan_sig: u64,
	scan_dir: String,
	/// a slot was chosen with the arrow keys: scroll the list to it
	///
	/// слот выбран стрелками — прокрутить список к нему
	scroll_sel: bool,
	/// slot search by number (digits only; not kept between runs)
	///
	/// поиск слота по номеру (только цифры; между запусками не хранится)
	slot_q: String,
	/// the window title shown now (game and open slot)
	///
	/// заголовок окна, который сейчас показан (игра и открытый слот)
	shown_title: String,
}

/// Folder caption and (for the normal slots 1-200) the slot number as in the game: "data0003 · slot 3".
///
/// Подпись папки и (у обычных слотов 1–200) номер слота, как в игре: «data0003 · слот 3».
fn slot_label(name: &str) -> String {
	match name.strip_prefix("data").and_then(|n| n.parse::<u32>().ok()) {
		Some(n @ 1..=200) => format!("{name} · slot {n}"),
		Some(201..=249) => format!("{name} · Clear Data"),
		Some(250..=255) => format!("{name} · autosave"),
		_ => name.to_string(),
	}
}

/// What is in the save folder: slot names and savedata.dat modification times, to notice that the game has saved.
///
/// Что лежит в папке сохранений: имена слотов и время изменения savedata.dat — чтобы заметить, что игра сохранила.
fn dir_signature(root: &Path) -> u64 {
	use std::hash::{Hash, Hasher};
	let mut h = std::collections::hash_map::DefaultHasher::new();
	let mut v: Vec<(String, u64)> = std::fs::read_dir(root)
		.into_iter()
		.flatten()
		.flatten()
		.filter_map(|e| {
			let m = std::fs::metadata(e.path().join("savedata.dat")).ok()?;
			let t = m.modified().ok()?.duration_since(std::time::UNIX_EPOCH).ok()?.as_secs();
			Some((e.file_name().to_string_lossy().to_string(), t))
		})
		.collect();
	v.sort();
	v.hash(&mut h);
	h.finish()
}

impl App {
	fn new(cc: &eframe::CreationContext) -> App {
		setup_fonts(&cc.egui_ctx);
		editor_look();
		egui_extras::install_image_loaders(&cc.egui_ctx);
		let st = Settings::load("Nayuta-SaveEditor.ini", "Nayuta-SaveEditor");
		let pal = Pal::get(st.get("dark") != Some("0"));
		apply_visuals(&cc.egui_ctx, &pal);
		let hello = || "Select a slot on the left. Before writing, the program backs the slot up to the «Backups» folder next to it.".to_string();
		let mut app = App {
			pal,
			st,
			dir: String::new(),
			slots: Vec::new(),
			sel: None,
			data: None,
			orig: Vec::new(),
			tab: 0,
			item_tab: 0,
			pick_game: None,
			search: String::new(),
			owned_only: true,
			show_service: false,
			collapsed: HashSet::new(),
			game: None,
			items: Vec::new(),
			item_of: HashMap::new(),
			mons: Vec::new(),
			mon_open: HashSet::new(),
			mon_sel: None,
			records: Vec::new(),
			rec_sel: 0,
			rec_hover: None,
			art_tex: HashMap::new(),
			pics: Pics::default(),
			hover_game: None,
			status: hello(),
			status_live: Some((hello(), lang_text(hello))),
			dialog: Dialog::None,
			slot_pick: None,
			zoom: 1.0,
			about: false,
			tips: false,
			allow_close: false,
			scan_at: 0.0,
			scan_sig: 0,
			scan_dir: String::new(),
			scroll_sel: false,
			slot_q: String::new(),
			shown_title: String::new(),
		};
		app.zoom = app.st.get("zoom").and_then(|v| v.parse().ok()).unwrap_or(1.0f32).clamp(0.7, 1.6);
		cc.egui_ctx.set_zoom_factor(app.zoom);
		app.tips = app.st.get("tips_seen") != Some("1");
		app.show_service = app.st.get("show_service") == Some("1");
		app.tab = app.st.get("tab").and_then(|v| v.parse::<usize>().ok()).unwrap_or(0).min(3);
		app.pick_game = app.st.get("last_game").and_then(|v| v.parse::<usize>().ok()).filter(|&i| i < GAMES.len());
		app
	}

	/// Key of a setting that each game has of its own: dir_nayuta, slot_nayuta…
	///
	/// Ключ настройки своей для каждой игры: dir_nayuta, slot_nayuta…
	fn key(&self, k: &str) -> String {
		format!("{k}_{}", GAMES[self.game.unwrap_or(0)].0)
	}

	/// Choose the game: its tables, its save folder and the slot where you stopped.
	///
	/// Выбрать игру: таблицы, её папка сохранений и слот, где остановились.
	fn set_game(&mut self, i: usize) {
		self.save_settings();
		self.game = Some(i);
		self.st.set("last_game", &i.to_string());
		self.items = save::items(table("items"));
		self.item_of = self.items.iter().enumerate().map(|(k, it)| (it.id, k)).collect();
		self.mons = save::mons(table("mons"));
		self.records = save::records(&self.items);
		self.rec_sel = 0;
		self.mon_sel = None;
		self.mon_open.clear();
		self.data = None;
		self.sel = None;
		self.dir = self.st.get(&self.key("dir")).map(|s| s.to_string()).filter(|s| !s.is_empty()).unwrap_or_else(default_dir);
		self.item_tab = self.st.get(&self.key("item_tab")).and_then(|v| v.parse().ok()).unwrap_or(0).min(save::TABS.len() - 1);
		if self.items.is_empty() {
			self.status = "✖ No game tables in data.dat next to the program — item names can't be shown".into();
		}
		self.rescan();
		if let Some(k) = self.st.get(&self.key("slot")).and_then(|n| self.slots.iter().position(|s| s.name == n)) {
			self.open(k);
		}
	}

	fn save_settings(&mut self) {
		self.st.set("dark", if self.pal.dark { "1" } else { "0" });
		self.st.set("tab", &self.tab.to_string());
		self.st.set("zoom", &format!("{:.2}", self.zoom));
		if self.game.is_some() {
			self.st.set(&self.key("dir"), &self.dir);
			self.st.set(&self.key("item_tab"), &self.item_tab.to_string());
			let slot = self.sel.and_then(|i| self.slots.get(i)).map(|s| s.name.clone()).unwrap_or_default();
			self.st.set(&self.key("slot"), &slot);
		}
		self.st.save();
	}

	/// Slots that match the number search (all of them if the search is empty).
	///
	/// Слоты, подходящие под поиск по номеру (все, если поиск пуст).
	fn vis_slots(&self) -> Vec<usize> {
		(0..self.slots.len()).filter(|&i| slot_matches(&self.slots[i].name, &self.slot_q)).collect()
	}

	fn rescan(&mut self) {
		let keep = self.sel.and_then(|i| self.slots.get(i)).map(|s| s.name.clone());
		self.slots = read_slots(Path::new(self.dir.trim()));
		self.sel = keep.and_then(|n| self.slots.iter().position(|s| s.name == n));
	}

	/// A status line that follows the window's language.
	///
	/// Строка состояния, которая следует за языком окна.
	fn set_status_live(&mut self, f: LangText) {
		self.status = f();
		self.status_live = Some((self.status.clone(), f));
	}

	fn open(&mut self, i: usize) {
		self.sel = Some(i);
		self.scroll_sel = true;
		match save::read(&self.slots[i].dir.join("savedata.dat")) {
			Ok(d) => {
				let (n, t, u, ok) = (self.slots[i].name.clone(), self.slots[i].title.clone(), self.slots[i].sub.clone(), save::sums_ok(&d));
				self.set_status_live(lang_text(move || if ok {
					format!("Opened {}: {} — {}", n, t, u)
				} else {
					format!("Opened {}: the checksums don't match (the slot was edited by another tool) — they will be recalculated on write", n)
				}));
				self.orig = d.clone();
				self.data = Some(d);
			}
			Err(e) => {
				self.data = None;
				self.status = format!("✖ {e}");
			}
		}
	}

	/// Open savedata.dat from any folder: it becomes the save folder and its slot the selected one.
	///
	/// Открыть savedata.dat из любой папки: она становится папкой сохранений, её слот — выбранным.
	fn open_file(&mut self, file: &Path) {
		let (Some(slot), Some(root)) = (file.parent(), file.parent().and_then(|p| p.parent())) else { return };
		self.dir = root.display().to_string();
		self.rescan();
		match self.slots.iter().position(|s| s.dir == slot) {
			Some(i) => self.open(i),
			None => match save::read(file) {
				Ok(d) => {
					self.slots.push(Slot { name: slot.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default(), dir: slot.to_path_buf(), title: "(opened file)".into(), sub: file.display().to_string(), when: String::new(), playtime: String::new(), difficulty: String::new() });
					self.sel = Some(self.slots.len() - 1);
					self.orig = d.clone();
					self.data = Some(d);
					let shown = file.display().to_string();
					self.set_status_live(lang_text(move || format!("Opened {}", shown)));
				}
				Err(e) => self.status = format!("✖ {e}"),
			},
		}
		self.save_settings();
	}

	fn texture(ctx: &egui::Context, name: &str, png: &[u8]) -> Option<egui::TextureHandle> {
		image::load_from_memory(png).ok().map(|img| {
			let img = img.to_rgba8();
			ctx.load_texture(name, egui::ColorImage::from_rgba_unmultiplied([img.width() as usize, img.height() as usize], img.as_raw()), egui::TextureOptions::LINEAR)
		})
	}

	/// A picture from data.dat (cover, icon sheet), loaded when first shown.
	///
	/// Картинка из data.dat (обложка, лист значков) — загружается при первом показе.
	fn art(&mut self, ctx: &egui::Context, name: &str) -> Option<egui::TextureHandle> {
		if let Some(t) = self.art_tex.get(name) {
			return t.clone();
		}
		let t = kiseki_tool::pack::get(name).and_then(|png| Self::texture(ctx, name, &png));
		self.art_tex.insert(name.to_string(), t.clone());
		t
	}

	/// Blurred cover for the background of the game selection screen.
	///
	/// Размытая обложка для фона экрана выбора игры.
	fn cover_blur(&mut self, ctx: &egui::Context, key: &str) -> Option<egui::TextureHandle> {
		let name = format!("blur:{key}");
		if let Some(t) = self.art_tex.get(&name) {
			return t.clone();
		}
		let t = kiseki_tool::pack::get(&format!("covers/{key}.png")).and_then(|png| blurred_texture(ctx, &name, &png));
		self.art_tex.insert(name, t.clone());
		t
	}

	fn changed(&self) -> bool {
		self.data.as_ref().is_some_and(|d| *d != self.orig)
	}

	/// Open slot i; if there are unsaved changes, ask first.
	///
	/// Открыть слот i; есть несохранённые изменения — сначала спросить.
	fn ask_open(&mut self, i: usize) {
		if self.sel == Some(i) && self.data.is_some() {
			return;
		}
		if self.changed() {
			self.dialog = Dialog::Ask("There are unsaved changes. Open another slot without saving?".into(), Act::Open(i));
		} else {
			self.open(i);
		}
	}

	/// Write to the selected slot (backup first).
	///
	/// Записать в выбранный слот (сначала резервная копия).
	fn overwrite(&mut self) {
		let (Some(i), Some(mut d)) = (self.sel, self.data.clone()) else { return };
		let slot = &self.slots[i];
		let backup = kiseki_tool::backup::path(&exe_dir().join("Backups"), BACKUP, &slot.name, "");
		if let Err(e) = copy_dir(&slot.dir, &backup) {
			self.dialog = Dialog::Info(format!("Could not back up the slot — it was not changed.\n{e}"));
			return;
		}
		save::mirror(&self.orig, &mut d);
		match save::write(&slot.dir.join("savedata.dat"), &mut d) {
			Ok(()) => {
				self.orig = d.clone();
				self.data = Some(d);
				self.status = format!("Written to {}. Backup of the previous slot: {}", slot.name, backup.display());
			}
			Err(e) => self.dialog = Dialog::Info(format!("Could not write {}:\n{e}\n\nThe slot was not changed (backup: {}).", slot.name, backup.display())),
		}
	}

	/// The "Save to slot" window: taken numbers come from the folders next to it (a save or the game's own data).
	///
	/// Окно «Записать в слот»: занятые номера — по папкам рядом (сохранение или данные самой игры).
	fn ask_slot(&mut self) {
		let mut used = std::collections::BTreeMap::new();
		for e in std::fs::read_dir(self.dir.trim()).into_iter().flatten().flatten() {
			let name = e.file_name().to_string_lossy().to_string();
			let Some(n) = name.strip_prefix("data").filter(|n| n.len() == 4).and_then(|n| n.parse::<u32>().ok()) else { continue };
			let s = self.slots.iter().find(|s| s.name == name);
			used.insert(n, UsedSlot { title: s.map(|s| s.title.clone()).unwrap_or_default(), when: s.map(|s| s.when.clone()).unwrap_or_default(), locked: s.is_none() });
		}
		self.slot_pick = Some(SlotPick::new((1, 200), used));
	}

	/// Write to the slot with number `num` (picture and description from the open one). A taken slot is copied to "Backups" first.
	///
	/// Записать в слот с номером `num` (картинка и описание — от открытого). Занятый сначала копируется в «Backups».
	fn save_to(&mut self, num: u32) {
		let (Some(i), Some(mut d)) = (self.sel, self.data.clone()) else { return };
		let n = format!("data{num:04}");
		if self.slots[i].name == n {
			self.overwrite();
			return;
		}
		save::mirror(&self.orig, &mut d);
		let to = PathBuf::from(self.dir.trim()).join(&n);
		let from = self.slots[i].dir.clone();
		let backup = to.exists().then(|| kiseki_tool::backup::path(&exe_dir().join("Backups"), BACKUP, &n, ""));
		if let Some(b) = &backup
			&& let Err(e) = copy_dir(&to, b)
		{
			self.dialog = Dialog::Info(format!("Could not back up the slot — it was not changed.\n{e}"));
			return;
		}
		let res = (|| -> Result<(), String> {
			std::fs::create_dir_all(&to).map_err(|e| e.to_string())?;
			save::write(&to.join("savedata.dat"), &mut d)?;
			for f in EXTRA {
				if from.join(f).is_file() {
					std::fs::copy(from.join(f), to.join(f)).map_err(|e| e.to_string())?;
				}
			}
			Ok(())
		})();
		match res {
			Ok(()) => {
				let name = self.slots[i].name.clone();
				self.rescan();
				if let Some(k) = self.slots.iter().position(|s| s.name == n) {
					self.open(k);
				}
				self.status = match &backup {
					Some(b) => format!("Written to slot {n} (in game it looks like {name}). Backup of the previous one: {}", b.display()),
					None => format!("Written to new slot {n} (in game it looks like {name})."),
				};
			}
			Err(e) => match &backup {
				Some(b) => {
					let back = copy_dir(b, &to).is_ok();
					self.dialog = Dialog::Info(if back { format!("Could not write {n}:\n{e}\n\nThe previous slot was restored (backup: {}).", b.display()) } else { format!("Could not write {n}:\n{e}\n\nThe previous slot is in the backup: {}", b.display()) });
				}
				None => {
					let _ = std::fs::remove_dir_all(&to);
					self.dialog = Dialog::Info(format!("Could not write {n}:\n{e}"));
				}
			},
		}
	}

	fn picker(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
		let p = self.pal;
		let full = ui.max_rect();
		let covers: Vec<Option<egui::TextureHandle>> = GAMES.iter().map(|g| self.art(ctx, &format!("covers/{}.png", g.0))).collect();
		const ACCENT: [Color32; 1] = [Color32::from_rgb(0x4A, 0xB8, 0xC8)];
		const ARC: [&str; 1] = ["NAYUTA"];
		let mut open = None;
		let blurs: Vec<Option<egui::TextureHandle>> = GAMES.iter().map(|g| self.cover_blur(ctx, g.0)).collect();
		let (head, foot) = picker_bg(ui, &p, full, &blurs, self.hover_game.or(self.pick_game));
		let mut hovered = None;
		ui.painter().text(Pos2::new(head.min.x + 24.0, head.center().y), Align2::LEFT_CENTER, title(), f_semi(15.0), p.text);
		{
			let mut r = ui.new_child(egui::UiBuilder::new().max_rect(head.shrink2(Vec2::new(24.0, 14.0))).layout(egui::Layout::right_to_left(egui::Align::Center)));
			r.spacing_mut().item_spacing.x = 8.0;
			if theme_button(&mut r, &p, 28.0).clicked() {
				self.pal = Pal::get(!self.pal.dark);
				apply_visuals(ctx, &self.pal);
				self.save_settings();
			}
			if small_button(&mut r, &p, "About", Some("info"), 28.0, true, p.text).clicked() {
				self.about = true;
			}
		}
		let cw = (full.width() - 64.0).min(960.0);
		let gap = 24.0;
		let cols = if cw >= 2.0 * 280.0 + gap { 2 } else { 1 };
		let card_w = (cw - gap * (cols - 1) as f32) / cols as f32;
		let cols = cols.min(GAMES.len());
		let x0 = full.center().x - (cols as f32 * (card_w + gap) - gap) / 2.0;
		let mid = |ui: &egui::Ui, t: &str, f: egui::FontId| full.center().x - text_w(ui, t, f) / 2.0;
		let rows = GAMES.len().div_ceil(cols);
		let fit_h = (foot.min.y - head.max.y - 84.0 - 52.0 - (rows - 1) as f32 * gap) / rows as f32 - 116.0;
		let art_h = (card_w * 430.0 / 920.0).min(fit_h.max(120.0));
		let card_h = art_h + 116.0;
		let block_h = 84.0 + rows as f32 * card_h + (rows - 1) as f32 * gap;
		let mut y = head.max.y + ((foot.min.y - head.max.y - block_h) / 2.0).max(40.0);
		let t = "Select a game";
		plate_text(ui, &p, Pos2::new(mid(ui, t, f_semi(26.0)), y), t, f_semi(26.0), p.text);
		y += 40.0;
		let t = "Then pick a save slot. The editor backs up the slot before writing.";
		plate_text(ui, &p, Pos2::new(mid(ui, t, f_body(14.0)), y), t, f_body(14.0), p.muted);
		y += 44.0;
		let area = Rect::from_min_max(Pos2::new(full.min.x, y), Pos2::new(full.max.x, foot.min.y - 12.0));
		let mut c = ui.new_child(egui::UiBuilder::new().max_rect(area));
		egui::ScrollArea::vertical().id_salt("picker").auto_shrink([false, false]).show(&mut c, |ui| {
			let top = ui.cursor().min.y;
			ui.allocate_space(Vec2::new(area.width(), rows as f32 * (card_h + gap)));
			for (i, g) in GAMES.iter().enumerate() {
				let r = Rect::from_min_size(Pos2::new(x0 + (i % cols) as f32 * (card_w + gap), top + (i / cols) as f32 * (card_h + gap)), Vec2::new(card_w, card_h));
				let resp = ui.interact(r, ui.id().with(("game", i)), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
				let on = self.pick_game == Some(i);
				if let Some(go) = picker_card(ui, &p, r, art_h, &PickCard { cover: covers[i].as_ref(), arc: ARC[i], title: g.1, color: ACCENT[i], selected: on, ready: true }, resp.hovered())
					&& ui.interact(go, ui.id().with(("go", i)), Sense::click()).clicked()
				{
					open = Some(i);
				}
				if resp.hovered() {
					hovered = Some(i);
				}
				if resp.double_clicked() {
					open = Some(i);
				} else if resp.clicked() {
					self.pick_game = if on { None } else { Some(i) };
				}
			}
		}).middle_scroll(&c);
		if hovered != self.hover_game {
			self.hover_game = hovered;
			ctx.request_repaint();
		}
		ui.painter().text(foot.center(), Align2::CENTER_CENTER, "Back up your save files before editing. This is an unofficial fan tool.", f_body(13.0), p.muted);
		if let Some(i) = open {
			self.pick_game = Some(i);
			self.set_game(i);
			self.shown_title.clear();
		}
	}

	/// The About and Tips windows.
	///
	/// Окна «О программе» и «Подсказки».
	fn windows(&mut self, ctx: &egui::Context) {
		let p = self.pal;
		if self.about {
			let backups = exe_dir().join("Backups");
			let mut open = true;
			egui::Window::new("About").open(&mut open).collapsible(false).resizable(false).anchor(Align2::CENTER_CENTER, Vec2::ZERO).show(ctx, |ui| {
				ui.label(egui::RichText::new(title()).font(f_semi(16.0)).color(p.text));
				ui.label(egui::RichText::new("Save editor for The Legend of Nayuta: Boundless Trails (PC).").font(f_body(13.0)).color(p.muted));
				ui.label(egui::RichText::new("Edits: level, mira, difficulty, New Game+, items, collectibles, enemy guide, achievements.").font(f_body(13.0)).color(p.muted));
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
				if checkbox(ui, &p, &mut svc, "Show internal items", 16.0, f_body(13.0)).on_hover_text("Items the player never sees: menu headers, arts slots, bonuses and upgrades").changed() {
					self.show_service = svc;
					self.st.set("show_service", if svc { "1" } else { "0" });
				}
				ui.add_space(6.0);
				ui.label(egui::RichText::new("Unofficial fan tool. Keep backups of your saves.").font(f_body(12.0)).color(p.muted));
			});
			self.about = open;
		}
		if self.tips && self.game.is_some() {
			if self.st.get("tips_seen") != Some("1") {
				self.st.set("tips_seen", "1");
				self.st.save();
			}
			let mut close = false;
			egui::Window::new("Tips").collapsible(false).resizable(false).anchor(Align2::CENTER_CENTER, Vec2::ZERO).show(ctx, |ui| {
				ui.set_max_width(560.0);
				for t in [
					"Save slots are on the left: search by number, Up / Down arrows — next slot. «Browse…» — the save folder or a file; you can also drop a savedata.dat file onto the window.",
					"«General» — level, mira, difficulty, New Game+, play time. The level sets HP, STR, DEF and INT by the game's own formulas; your progress is on the right.",
					"«Items» — the amount of any item; untick «In inventory» to add a new one. Click a name for its description, a section title to fold it.",
					"Collectibles: the tick means the find is donated to the museum.",
					"«Enemies» — the log by area and season: a tick — logged. «Achievements» — click an icon: obtained / not.",
					"«Save to new slot» — pick the number; a used slot gets overwritten. The previous save is always copied to «Backups» next to the program (About opens the folder) first.",
					"Ctrl+S — save to this slot, Ctrl + mouse wheel — zoom. Middle-click in a list — scroll by moving the mouse (click again or Esc to stop).",
					"Numbers: drag left/right, or click and type.",
					"The game's internal items are hidden — you can show them in «About».",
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
				self.st.set("tips_seen", "1");
				self.st.save();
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
			match save::read(&path) {
				_ if self.changed() => self.dialog = Dialog::Info("There are unsaved changes — save them first or reopen the slot.".into()),
				Ok(_) => {
					if self.game.is_none() {
						self.pick_game = Some(0);
						self.set_game(0);
						self.shown_title.clear();
					}
					self.open_file(&path);
				}
				Err(_) => self.dialog = Dialog::Info(format!("{} is not a save of The Legend of Nayuta.", path.display())),
			}
		}
		if ctx.input(|i| i.viewport().close_requested()) && self.changed() && !self.allow_close {
			ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
			self.dialog = Dialog::Ask("There are unsaved changes. Close without saving?".into(), Act::Close);
		}
		let now = ctx.input(|i| i.time);
		if self.game.is_some() && now - self.scan_at > 2.0 {
			self.scan_at = now;
			let sig = dir_signature(Path::new(self.dir.trim()));
			if self.scan_dir != self.dir.trim() {
				self.scan_dir = self.dir.trim().to_string();
				self.scan_sig = 0;
			}
			if self.scan_sig != 0 && sig != self.scan_sig {
				self.rescan();
				self.status = match (self.sel.and_then(|i| self.slots.get(i)), self.data.is_some()) {
					(Some(s), _) => format!("Slot list updated · open: {}", s.name),
					(None, true) => "Slot list updated · the open slot is no longer in the folder (save to a new slot)".into(),
					(None, false) => "Slot list updated — the save folder changed".into(),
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
			let name = self.sel.map(|i| self.slots[i].name.clone()).unwrap_or_default();
			self.dialog = Dialog::Ask(format!("Write changes to {name}?\n\nThe previous slot is first copied to the «Backups» folder next to the program."), Act::Overwrite);
		}
		if typing {
			return;
		}
		let vis = self.vis_slots();
		if (up || down) && !vis.is_empty() {
			let k = match self.sel.and_then(|s| vis.iter().position(|&v| v == s)) {
				Some(k) if up => k.saturating_sub(1),
				Some(k) => (k + 1).min(vis.len() - 1),
				None => 0,
			};
			self.ask_open(vis[k]);
		}
	}

	/// Window tabs (there is no Party: the game has two permanent characters).
	///
	/// Вкладки окна (отряда нет: в игре два постоянных персонажа).
	fn tabs(&self) -> [&'static str; 4] {
		["General", "Items", "Enemies", "Achievements"]
	}

	fn ui(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
		let p = self.pal;
		let full = ui.max_rect();
		let x0 = full.min.x + 20.0;
		let w = full.width() - 40.0;
		let mut y = full.min.y + 15.0;
		ui.painter().galley(Pos2::new(x0, y), ui.fonts(|f| f.layout_job(caps_job("Save folder", p.muted))), p.muted);
		{
			let mut r = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_size(Pos2::new(x0, y + 20.0), Vec2::new(w, 35.0))));
			let hint = format!("C:\\Users\\…\\Saved Games\\Falcom\\{FALCOM}");
			let (ch, cl, _) = path_field(&mut r, &p, "dir", &mut self.dir, 35.0, &hint, "Browse…", false, true);
			let br = Rect::from_min_size(Pos2::new(x0 + w - 360.0, y - 8.0), Vec2::new(360.0, 21.0));
			let mut b = ui.new_child(egui::UiBuilder::new().max_rect(br).layout(egui::Layout::right_to_left(egui::Align::Center)));
			if small_button(&mut b, &p, "Select game", Some("switch"), 21.0, true, p.text).on_hover_text("Back to game selection").clicked() {
				self.save_settings();
				self.game = None;
				self.status.clear();
				self.shown_title.clear();
			}
			let one = if cl { pick_folder_with_files(&self.dir, "Save folder (or a file)") } else { None };
			if one.is_some() && self.changed() {
				self.dialog = Dialog::Info("There are unsaved changes — save them first or reopen the slot.".into());
			} else if let Some(f) = one.as_ref().map(|d| if d.is_dir() { d.join("savedata.dat") } else { d.clone() }).filter(|f| f.is_file()) {
				self.open_file(&f);
			} else if ch || one.is_some() {
				if let Some(d) = one {
					self.dir = d.display().to_string();
				}
				self.data = None;
				self.sel = None;
				self.rescan();
				self.save_settings();
			}
		}
		y += 20.0 + 35.0 + 8.0;
		let buttons = {
			let mut r = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_size(Pos2::new(x0, y), Vec2::new(w, 30.0))).layout(egui::Layout::right_to_left(egui::Align::Center)));
			r.spacing_mut().item_spacing.x = 10.0;
			if theme_button(&mut r, &p, 26.0).clicked() {
				self.pal = Pal::get(!self.pal.dark);
				apply_visuals(ctx, &self.pal);
				self.save_settings();
			}
			if small_button(&mut r, &p, "About", Some("info"), 26.0, true, p.text).clicked() {
				self.about = true;
			}
			if small_button(&mut r, &p, "Tips", Some("help"), 26.0, true, p.text).clicked() {
				self.tips = true;
			}
			r.min_rect().min.x
		};
		let labels = self.tabs();
		y += if tabs_fit(ui, &labels, x0 + 300.0 + 15.0, buttons) { 7.0 } else { 37.0 };
		let bottom = full.max.y - 57.0;
		let lw = 300.0;
		let list = Rect::from_min_max(Pos2::new(x0, y), Pos2::new(x0 + lw, bottom));
		ui.painter().rect(list, 5, Color32::TRANSPARENT, Stroke::new(1.0_f32, p.div), StrokeKind::Inside);
		let mut open = None;
		{
			let mut c = ui.new_child(egui::UiBuilder::new().max_rect(list.shrink(5.0)));
			let total = self.slots.len();
			let found = self.vis_slots().len();
			if slot_search(&mut c, &p, "slot_q", &mut self.slot_q, found, total) {
				self.scroll_sel = true;
			}
			let vis = self.vis_slots();
			let mut area = egui::ScrollArea::vertical().id_salt("slots").auto_shrink([false, false]);
			if std::mem::take(&mut self.scroll_sel)
				&& let Some(k) = self.sel.and_then(|s| vis.iter().position(|&v| v == s)) {
					let row = 80.0 + c.spacing().item_spacing.y;
					let view = c.available_height();
					let cur = egui::scroll_area::State::load(c.ctx(), c.make_persistent_id(egui::Id::new("slots"))).map_or(0.0, |s| s.offset.y);
					let top = k as f32 * row;
					if top < cur || top + 80.0 > cur + view {
						area = area.vertical_scroll_offset(if top < cur { top } else { top + 80.0 - view });
					}
				}
			area.show_rows(&mut c, 80.0, vis.len(), |ui, range| {
				for i in range.map(|k| vis[k]) {
					let s = &self.slots[i];
					let (r, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 80.0), Sense::click());
					if self.sel == Some(i) {
						ui.painter().rect_filled(r, 5, p.sel);
					} else if resp.hovered() {
						ui.painter().rect_filled(r, 5, p.div2.gamma_multiply(0.6));
					}
					ui.painter().rect_stroke(r, 5, Stroke::new(1.0_f32, p.div), StrokeKind::Inside);
					ui.painter().text(Pos2::new(r.min.x + 10.0, r.min.y + 13.0), Align2::LEFT_CENTER, slot_label(&s.name), f_mono(12.0), p.muted);
					ui.painter().text(Pos2::new(r.max.x - 10.0, r.min.y + 10.0), Align2::RIGHT_CENTER, &s.when, f_body(10.0), p.muted);
					let w = r.width() - 20.0;
					paint_text_clipped(ui, Rect::from_min_size(Pos2::new(r.min.x + 10.0, r.min.y + 19.0), Vec2::new(w, 20.0)), &s.title, f_semi(14.0), p.text, Align2::LEFT_CENTER);
					paint_text_clipped(ui, Rect::from_min_size(Pos2::new(r.min.x + 10.0, r.min.y + 40.0), Vec2::new(w, 17.0)), &s.sub, f_body(12.5), p.text, Align2::LEFT_CENTER);
					let mut pt = if s.playtime.is_empty() { String::new() } else { format!("Play time {}", s.playtime) };
					if !s.difficulty.is_empty() {
						pt += &format!("  ·  {}", s.difficulty);
					}
					paint_text_clipped(ui, Rect::from_min_size(Pos2::new(r.min.x + 10.0, r.min.y + 60.0), Vec2::new(w, 16.0)), &pt, f_body(11.5), p.muted, Align2::LEFT_CENTER);
					if resp.clicked() {
						open = Some(i);
					}
				}
			}).middle_scroll(&c);
			if self.slots.is_empty() {
				ui.painter().text(list.center(), Align2::CENTER_CENTER, "No saves found", f_body(13.0), p.muted);
			} else if vis.is_empty() {
				ui.painter().text(list.center(), Align2::CENTER_CENTER, "No slot with this number", f_body(13.0), p.muted);
			}
		}
		if let Some(i) = open {
			self.ask_open(i);
		}
		let right = Rect::from_min_max(Pos2::new(x0 + lw + 15.0, y), Pos2::new(x0 + w, bottom));
		if self.data.is_none() {
			let right = Rect::from_min_max(Pos2::new(right.min.x, right.min.y + 48.0), right.max);
			ui.painter().rect(right, 5, Color32::TRANSPARENT, Stroke::new(1.0_f32, p.div), StrokeKind::Inside);
			ui.painter().text(right.center(), Align2::CENTER_CENTER, "Select a slot on the left", f_body(14.0), p.muted);
		} else {
			let mut r = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_size(right.min, Vec2::new(right.width(), 38.0))));
			segmented(&mut r, &p, "tab", &labels, &mut self.tab, None, 38.0, 5, f_body(15.0), &[]);
			let body = Rect::from_min_max(Pos2::new(right.min.x, right.min.y + 48.0), right.max);
			ui.painter().rect(body, 5, Color32::TRANSPARENT, Stroke::new(1.0_f32, p.div), StrokeKind::Inside);
			let mut c = ui.new_child(egui::UiBuilder::new().max_rect(body.shrink2(Vec2::new(16.0, 10.0))));
			match self.tab {
				0 => self.general(&mut c, body),
				1 => self.inventory(&mut c, ctx),
				2 => self.enemies(&mut c, ctx),
				_ => self.achievements(&mut c, ctx),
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
			let name = self.sel.map(|i| self.slots[i].name.clone()).unwrap_or_default();
			self.dialog = Dialog::Ask(format!("Write changes to {name}?\n\nThe previous slot is first copied to the «Backups» folder next to the program."), Act::Overwrite);
		}
		if can && small_button(&mut r, &p, "Discard changes", Some("undo"), 35.0, true, p.muted).clicked() {
			self.data = Some(self.orig.clone());
		}
		let sw = r.available_width();
		paint_text_clipped(&r, Rect::from_min_size(Pos2::new(br.min.x, br.center().y - 9.0), Vec2::new(sw - 10.0, 18.0)), &self.status, f_body(13.0), if self.status.starts_with('✖') { p.warn } else { p.muted }, Align2::LEFT_CENTER);
	}
}

impl eframe::App for App {
	fn update(&mut self, ctx: &egui::Context, _f: &mut eframe::Frame) {
		relive(&mut self.status, &mut self.status_live);
		fit_min_size(ctx, [960.0, 560.0]);
		theme_frame(ctx, &mut self.pal);
		let p = self.pal;
		let slot = self.sel.and_then(|i| self.slots.get(i)).filter(|_| self.data.is_some()).map_or(String::new(), |s| format!(" — {}", s.name));
		let t = match self.game {
			Some(i) => format!("{} — {}{slot}", title(), GAMES[i].1),
			None => title().into(),
		};
		if t != self.shown_title {
			ctx.send_viewport_cmd(egui::ViewportCommand::Title(t.clone()));
			self.shown_title = t;
		}
		self.global_input(ctx);
		data_warning(ctx, &p);
		egui::CentralPanel::default().frame(egui::Frame::new().fill(p.bg)).show(ctx, |ui| if self.game.is_some() { self.ui(ui, ctx) } else { self.picker(ui, ctx) });
		self.windows(ctx);
		if let Some(s) = self.slot_pick.as_mut()
			&& let Some(r) = slot_pick_window(ctx, &p, s, "The previous save is first copied to the «Backups» folder next to the program.")
		{
			self.slot_pick = None;
			if let Some(n) = r {
				self.save_to(n);
			}
		}
		match show_dialog(ctx, &p, "Save Editor", &mut self.dialog) {
			Some(Act::Overwrite) => self.overwrite(),
			Some(Act::Close) => {
				self.allow_close = true;
				ctx.send_viewport_cmd(egui::ViewportCommand::Close);
			}
			Some(Act::Open(i)) => self.open(i),
			None => {}
		}
	}
	fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
		self.save_settings();
	}
}

/// Window icon.
///
/// Значок окна.
fn editor_icon() -> egui::IconData {
	match image::load_from_memory(include_bytes!("icons/nayuta_save.png")) {
		Ok(im) => {
			let im = im.to_rgba8();
			egui::IconData { width: im.width(), height: im.height(), rgba: im.into_raw() }
		}
		Err(_) => window_icon(),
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

/// The window's fields by tab: General, Items, Enemies, Achievements.
///
/// Поля окна по вкладкам: General, Items, Enemies, Achievements.
fn cli_fields() -> Vec<save_cli::Field> {
	use save_cli::{Field, hms, num, parse_hms, pick, yes, yn};
	use std::rc::Rc;
	let items = Rc::new(save::items(table("items")));
	let mons = Rc::new(save::mons(table("mons")));
	let records = Rc::new(save::records(&items));
	let mut v = Vec::new();
	const GEN: &str = "General";
	v.push(Field::rw(GEN, "level", "Nayuta's Level (1…99): HP, STR, DEF, INT and EXP follow the game's formulas", |d| save::level(d).to_string(), |d, s| {
		save::set_level(d, num(s, 1, save::MAX_LEVEL as u64)? as u32);
		Ok(())
	}));
	v.push(Field::ro(GEN, "hp", "HP (by level)", |d| save::shown(save::f32_at(d, save::HP_MAX)).to_string()));
	for (i, name) in ["STR", "DEF", "INT"].into_iter().enumerate() {
		let it = items.clone();
		v.push(Field::ro(GEN, cli_slug(name), format!("{name} with equipment"), move |d| save::totals(d, |id| it.iter().find(|x| x.id == id))[i].to_string()));
	}
	v.push(Field::ro(GEN, "exp", "EXP", |d| save::u32_at(d, save::EXP).to_string()));
	v.push(Field::rw(GEN, "mira", format!("Mira (0…{})", save::MAX_MIRA), |d| save::u32_at(d, save::MIRA).to_string(), |d, s| {
		save::set_u32(d, save::MIRA, num(s, 0, save::MAX_MIRA as u64)? as u32);
		Ok(())
	}));
	v.push(Field::rw(GEN, "difficulty", "Difficulty (Beginner, Normal, Hard, Infinite)", |d| { let x = save::difficulty(d); save::DIFFICULTY.iter().find(|y| y.0 == x).map_or_else(|| format!("? ({x})"), |y| y.1.to_string()) }, |d, s| {
		save::set_difficulty(d, pick(s, &save::DIFFICULTY)?);
		Ok(())
	}));
	v.push(Field::rw(GEN, "ng_plus", "New Game+ (1 / 0)", |d| yn(save::ng_plus(d)), |d, s| {
		save::set_ng_plus(d, yes(s)?);
		Ok(())
	}));
	v.push(Field::rw(GEN, "playtime", "Playtime, H:MM:SS (up to 9999:59:59)", |d| hms((save::u32_at(d, save::TIME) / save::FPS) as u64), |d, s| {
		let f = save::u32_at(d, save::TIME) % save::FPS;
		save::set_u32(d, save::TIME, parse_hms(s, 9_999)? as u32 * save::FPS + f);
		Ok(())
	}));
	for (i, (name, _, _)) in save::progress(&vec![0; save::BLOCK], &[], &[]).into_iter().enumerate() {
		let (it, rec) = (items.clone(), records.clone());
		v.push(Field::ro(GEN, format!("progress.{}", cli_slug(name)), format!("{name}: collected / total"), move |d| {
			let x = save::progress(d, &it, &rec)[i];
			format!("{}/{}", x.1, x.2)
		}));
	}
	const ITEMS: &str = "Items";
	for (t, groups) in save::TABS {
		let mut ids = Vec::new();
		for it in items.iter().filter(|it| groups.iter().any(|g| g.1 == it.kind)) {
			let (id, max, rec) = (it.id, it.max(), records.clone());
			ids.push((id, it.all_max()));
			v.push(Field::rw(ITEMS, format!("item.{id}"), format!("{} (0…{max})", it.name), move |d| save::item_count(d, id).to_string(), move |d, s| {
				save::set_item_count(d, id, num(s, 0, max as u64)? as u32);
				save::recount_goals(d, &rec);
				Ok(())
			}));
		}
		let rec = records.clone();
		v.push(Field::act(ITEMS, format!("items.{}.all", cli_slug(t)), format!("“All N” — the {t} section (a number or max — each item's limit)"), move |d, s| {
			let n = all_value(s, 9_999)?;
			for &(id, max) in &ids {
				let v = set_all_value(n, max, save::item_count(d, id));
				save::set_item_count(d, id, v);
			}
			save::recount_goals(d, &rec);
			Ok(())
		}));
	}
	for it in items.iter().filter(|it| it.kind == save::kind::FIND) {
		let (k, rec) = (it.id - save::FIND, records.clone());
		v.push(Field::rw(ITEMS, format!("museum.{}", it.id), format!("{}: given to the museum (1 / 0)", it.name), move |d| yn(save::find(d, k)), move |d, s| {
			save::set_find(d, k, yes(s)?);
			save::recount_goals(d, &rec);
			Ok(())
		}));
	}
	{
		let rec = records.clone();
		v.push(Field::act(ITEMS, "museum.all", "the whole collection: 1 — give to the museum, 0 — take back", move |d, s| {
			let on = yes(s)?;
			(0..save::FIND_N).for_each(|k| save::set_find(d, k, on));
			save::recount_goals(d, &rec);
			Ok(())
		}));
	}
	const FOES: &str = "Enemies";
	for (i, m) in mons.iter().enumerate() {
		let (no, all, rec) = (m.no, mons.clone(), records.clone());
		let place = if m.season.is_empty() { m.area.clone() } else { format!("{}, {}", m.area, m.season) };
		v.push(Field::rw(FOES, format!("enemy.{no}"), format!("{} — {place} (1 — logged, 0 — not)", m.name), move |d| yn(save::beaten(d, no)), move |d, s| {
			let on = yes(s)?;
			if save::beaten(d, no) != on {
				let was = d.clone();
				save::set_beaten(d, &was, &all, &all[i], on);
				save::recount_goals(d, &rec);
			}
			Ok(())
		}));
	}
	{
		let (all, rec) = (mons.clone(), records.clone());
		v.push(Field::act(FOES, "enemies.all", "all enemies: 1 — log, 0 — remove", move |d, s| {
			let was = d.clone();
			tabs::log_all(d, &was, &all, &rec, yes(s)?);
			Ok(())
		}));
	}
	const ACH: &str = "Achievements";
	for i in 0..records.len() {
		let (r1, r2) = (records.clone(), records.clone());
		v.push(Field::rw(ACH, format!("ach.{}", records[i].id), format!("{} (1 — obtained, 0 — not)", records[i].name), move |d| yn(save::achieved(d, &r1[i])), move |d, s| {
			save::set_achieved(d, &r2, &r2[i], yes(s)?);
			Ok(())
		}));
	}
	v
}

fn cli_editor(args: &[String]) -> Option<i32> {
	let file = |p: &Path| if p.is_dir() { p.join("savedata.dat") } else { p.to_path_buf() };
	let open = |path: &Path, _: Option<&str>| -> Result<save_cli::Slot, String> {
		let d = save::read(&file(path))?;
		let head = vec![format!("time {} · difficulty {} · level {}", save_cli::hms((save::u32_at(&d, save::TIME) / save::FPS) as u64), save::difficulty_name(save::difficulty(&d)), save::level(&d))];
		Ok(save_cli::Slot { game: GAMES[0].1.into(), data: d, head, fields: cli_fields() })
	};
	let list = |dir: Option<&Path>, _: Option<&str>| -> Result<Vec<String>, String> {
		let root = dir.map_or_else(|| PathBuf::from(default_dir()), Path::to_path_buf);
		if root.as_os_str().is_empty() {
			return Err("a save folder is needed: the game was not found in Saved Games".into());
		}
		Ok(read_slots(&root).iter().map(|s| format!("{}\t{}\t{}\t{}\t{}\t{}", s.name, s.playtime, s.title, s.difficulty, s.sub, s.when)).collect())
	};
	let write = |from: &Path, to: &Path, d: &[u8], _: Option<&str>| -> Result<String, String> {
		let mut d = d.to_vec();
		save::mirror(&save::read(&file(from))?, &mut d);
		let backups = exe_dir().join("Backups");
		if !to.is_dir() && to.extension().is_some() && to.file_name().is_none_or(|n| !n.eq_ignore_ascii_case("savedata.dat")) {
			let backup = if to.is_file() {
				let b = kiseki_tool::backup::path(&backups, BACKUP, &to.file_stem().unwrap_or_default().to_string_lossy(), ".dat");
				b.parent().map_or(Ok(()), std::fs::create_dir_all).and_then(|()| std::fs::copy(to, &b)).map_err(|e| format!("the backup copy could not be made — nothing was written: {e}"))?;
				b.display().to_string()
			} else {
				String::new()
			};
			save::write(to, &mut d)?;
			return Ok(backup);
		}
		let dir_of = |p: &Path| if p.is_dir() || p.extension().is_none() { p.to_path_buf() } else { p.parent().map(Path::to_path_buf).unwrap_or_default() };
		let (from_dir, to_dir) = (dir_of(from), dir_of(to));
		let name = to_dir.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
		let backup = if to_dir.join("savedata.dat").is_file() {
			let b = kiseki_tool::backup::path(&backups, BACKUP, &name, "");
			copy_dir(&to_dir, &b).map_err(|e| format!("the backup copy could not be made — nothing was written: {e}"))?;
			b.display().to_string()
		} else {
			String::new()
		};
		std::fs::create_dir_all(&to_dir).map_err(|e| e.to_string())?;
		save::write(&to_dir.join("savedata.dat"), &mut d)?;
		if to_dir != from_dir {
			for f in EXTRA {
				if from_dir.join(f).is_file() {
					std::fs::copy(from_dir.join(f), to_dir.join(f)).map_err(|e| e.to_string())?;
				}
			}
		}
		Ok(backup)
	};
	let ed = save_cli::Editor { prog: "Nayuta-SaveEditor", games: GAMES[0].1, titles: "nayuta", open: &open, list: &list, write: &write };
	save_cli::run(&ed, args)
}

fn main() {
	kiseki_tool::crash::install("Nayuta-SaveEditor", env!("VER_NAYUTASAVEEDITOR"));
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
		viewport: egui::ViewportBuilder::default().with_title(TITLE).with_inner_size([1360.0, 780.0]).with_min_inner_size([960.0, 560.0]).with_icon(editor_icon()),
		centered: true,
		..Default::default()
	};
	let _ = eframe::run_native(TITLE, opts, Box::new(|cc| Ok(Box::new(App::new(cc)))));
}

