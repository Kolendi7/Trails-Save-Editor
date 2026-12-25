#![allow(dead_code)]
//! Command line of the save editors, the same for all of them: list, info, export, import, set. There are no game titles or addresses here: the
//! program gives reading and writing of a slot and a list of fields, everything its window shows and lets you change (the tabs
//! General, Party, Items, Battle, Fishing, Achievements).
//!
//! Общая командная строка редакторов сохранений — одна у всех SE: list, info, export, import, set.
//! Названий игр и адресов здесь нет: программа даёт чтение и запись слота и список полей — всё, что показывает
//! и даёт менять её окно (вкладки General, Party, Items, Battle, Fishing, Achievements).


use std::path::{Path, PathBuf};

type Get = Box<dyn Fn(&[u8]) -> String>;
type Set = Box<dyn Fn(&mut Vec<u8>, &str) -> Result<(), String>>;

/// One value of the window: tab, key, caption; `set` if the window lets you change it; without `get` it is an action (the "Log all", "Set all to"… buttons), only for set and import.
///
/// Одно значение окна: вкладка, ключ, подпись; `set` — если окно даёт его менять; без `get` — действие (кнопки «Отметить всех», «Поставить значение»…): только для set и import.
pub struct Field {
	pub tab: &'static str,
	pub key: String,
	pub label: String,
	pub get: Option<Get>,
	pub set: Option<Set>,
}

impl Field {
	/// Only shown.
	///
	/// Только показать.
	pub fn ro(tab: &'static str, key: impl Into<String>, label: impl Into<String>, get: impl Fn(&[u8]) -> String + 'static) -> Field {
		Field { tab, key: key.into(), label: label.into(), get: Some(Box::new(get)), set: None }
	}
	/// Shown and changed.
	///
	/// Показать и менять.
	pub fn rw(tab: &'static str, key: impl Into<String>, label: impl Into<String>, get: impl Fn(&[u8]) -> String + 'static, set: impl Fn(&mut Vec<u8>, &str) -> Result<(), String> + 'static) -> Field {
		Field { tab, key: key.into(), label: label.into(), get: Some(Box::new(get)), set: Some(Box::new(set)) }
	}
	/// An action of the window (a button): only set / import.
	///
	/// Действие окна (кнопка): только set / import.
	pub fn act(tab: &'static str, key: impl Into<String>, label: impl Into<String>, set: impl Fn(&mut Vec<u8>, &str) -> Result<(), String> + 'static) -> Field {
		Field { tab, key: key.into(), label: label.into(), get: None, set: Some(Box::new(set)) }
	}
}

/// A number from a string within limits; the error is a clear text.
///
/// Число из строки в пределах; ошибка — понятным текстом.
pub fn num(v: &str, min: u64, max: u64) -> Result<u64, String> {
	let t = v.trim().replace([' ', '\u{a0}', '_'], "");
	let n: u64 = t.parse().map_err(|_| format!("“{v}” — a number from {min} to {max} is needed"))?;
	if n < min || n > max {
		return Err(format!("{n} — must be from {min} to {max}"));
	}
	Ok(n)
}

/// Yes/no: 1/0, true/false, yes/no, on/off.
///
/// Да/нет: 1/0, true/false, yes/no, on/off.
pub fn yes(v: &str) -> Result<bool, String> {
	match v.trim().to_lowercase().as_str() {
		"1" | "true" | "yes" | "\u{434}\u{430}" | "on" | "+" => Ok(true),
		"0" | "false" | "no" | "\u{43d}\u{435}\u{442}" | "off" | "-" => Ok(false),
		_ => Err(format!("“{v}” — 1 or 0 is needed (true / false)")),
	}
}

pub fn yn(b: bool) -> String {
	if b { "1".into() } else { "0".into() }
}

/// Play time "H:MM:SS" <-> seconds.
///
/// Время игры «Ч:ММ:СС» ↔ секунды.
pub fn hms(s: u64) -> String {
	format!("{}:{:02}:{:02}", s / 3600, s % 3600 / 60, s % 60)
}

pub fn parse_hms(v: &str, max_hours: u64) -> Result<u64, String> {
	let p: Vec<&str> = v.trim().split(':').collect();
	let bad = || format!("“{v}” — time as H:MM:SS is needed (up to {max_hours}:59:59)");
	if p.len() != 3 {
		return Err(bad());
	}
	let h: u64 = p[0].trim().parse().map_err(|_| bad())?;
	let m: u64 = p[1].trim().parse().map_err(|_| bad())?;
	let s: u64 = p[2].trim().parse().map_err(|_| bad())?;
	if h > max_hours || m > 59 || s > 59 {
		return Err(bad());
	}
	Ok(h * 3600 + m * 60 + s)
}

/// A choice from a list by name (case-insensitive).
///
/// Выбор из списка по имени (без учёта регистра).
pub fn pick<T: Copy>(v: &str, list: &[(T, &str)]) -> Result<T, String> {
	let t = v.trim();
	if let Some(&(k, _)) = list.iter().find(|(_, n)| n.eq_ignore_ascii_case(t)) {
		return Ok(k);
	}
	Err(format!("“{v}” — one of these is needed: {}", list.iter().map(|x| x.1).collect::<Vec<_>>().join(", ")))
}

/// A list of numbers "0,1,2" (empty: an empty list).
///
/// Список чисел «0,1,2» (пусто — пустой список).
pub fn list_u32(v: &str) -> Result<Vec<u32>, String> {
	v.split(',').map(str::trim).filter(|x| !x.is_empty()).map(|x| x.parse::<u32>().map_err(|_| format!("“{x}” — a number is needed"))).collect()
}

pub fn join<T: std::fmt::Display>(v: &[T]) -> String {
	v.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(",")
}

/// An opened slot.
///
/// Открытый слот.
pub struct Slot {
	/// the game's title, for info and export
	///
	/// название игры — в info и export
	pub game: String,
	pub data: Vec<u8>,
	/// first lines of info: what is in the slot (map, time, difficulty…), as in the slot list of the window
	///
	/// первые строки info: что в слоте (карта, время, сложность…), как в списке слотов окна
	pub head: Vec<String>,
	pub fields: Vec<Field>,
}

/// What the program provides.
///
/// Что даёт программа.
pub struct Editor<'a> {
	pub prog: &'static str,
	/// for the help: the program's games
	///
	/// для справки: игры программы
	pub games: &'static str,
	/// values of --title
	///
	/// значения --title
	pub titles: &'static str,
	/// slot file (or slot folder) -> slot
	///
	/// файл слота (или папка слота) → слот
	pub open: &'a dyn Fn(&Path, Option<&str>) -> Result<Slot, String>,
	/// save folder (none: the window's own) -> lines of the slot list
	///
	/// папка сохранений (нет — как в окне) → строки списка слотов
	pub list: &'a dyn Fn(Option<&Path>, Option<&str>) -> Result<Vec<String>, String>,
	/// write the data of the slot `from` to `to` (the same slot or a new one) with a backup copy, like the window's buttons; Ok: where the copy of the previous slot is (or empty if there was no slot)
	///
	/// записать данные слота `from` в `to` (тот же слот или новый) с резервной копией, как кнопки окна;
	/// Ok — где копия прежнего (или пусто, если слота не было)
	pub write: &'a dyn Fn(&Path, &Path, &[u8], Option<&str>) -> Result<String, String>,
}

fn say(s: &str) {
	use std::io::Write;
	let _ = writeln!(std::io::stdout(), "{s}");
}

fn usage(e: &Editor) -> String {
	let p = e.prog;
	format!("\
{p} — save editor for {g}.

Without parameters the program's window opens. <slot> is the slot's file (or the slot's folder), as in the window.

  {p} list [<save folder>] [--title <game>]   — the slots, as on the slot screen (no folder — the game's own)
  {p} info <slot> [--tab <tab>] [--key <mask>] — everything the window shows: values by tab and their keys
  {p} export <slot> <file.json> [--tab <tab>]   — the window's values to JSON (by tab)
  {p} import <slot> <file.json> [--to <slot>] [--check]   — write what was changed in the JSON
  {p} set <slot> <key>=<value>… [--to <slot>] [--check]   — changes in one line (the keys are shown by info)
  {p} help                                           — this help

Before writing, the slot is backed up, as with “Save to this slot”; --to is “Save to new slot” (another file or
slot folder). --check only shows what would change and writes nothing.
The window's actions (“Log all”, “All N”…) are the keys without a value in info; they are set the same way: <key>=<value>.
--title <game> — if the game can't be told from the file: {t}.
Exit codes: 0 — done, 1 — error (nothing was written), 2 — wrong parameters.", g = e.games, t = e.titles)
}

/// Value for JSON: a number or a string.
///
/// Значение для JSON: число или строка.
fn to_json(v: &str) -> serde_json::Value {
	if let Ok(n) = v.parse::<i64>()
		&& n.to_string() == v
	{
		return serde_json::Value::from(n);
	}
	serde_json::Value::from(v)
}

fn from_json(v: &serde_json::Value) -> String {
	match v {
		serde_json::Value::String(s) => s.clone(),
		serde_json::Value::Bool(b) => yn(*b),
		serde_json::Value::Null => String::new(),
		x => x.to_string(),
	}
}

/// Command line of a save editor. None: the first word is not a command (the window opens).
///
/// Командная строка редактора. None — первое слово не команда (открывается окно).
pub fn run(e: &Editor, args: &[String]) -> Option<i32> {
	let cmd = args.first()?.as_str();
	let cmd = if matches!(cmd, "--help" | "-h" | "/?") { "help" } else { cmd };
	if !matches!(cmd, "help" | "list" | "info" | "export" | "import" | "set") {
		return None;
	}
	let mut v = args.to_vec();
	v[0] = cmd.to_string();
	Some(run_cmd(e, &v))
}

fn run_cmd(e: &Editor, args: &[String]) -> i32 {
	let a = match crate::cli_common::parse(args, &["--tab", "--key", "--to"], &["--check"]) {
		Ok(a) => a,
		Err(x) => {
			eprintln!("{x}\n\n{}", usage(e));
			return 2;
		}
	};
	let title = a.title.as_deref();
	match a.cmd.as_str() {
		"help" => {
			say(&usage(e));
			return 0;
		}
		"list" => {
			return match (e.list)(a.free.first().map(Path::new), title) {
				Ok(v) => {
					for l in &v {
						say(l);
					}
					say(&format!("slots: {}", v.len()));
					0
				}
				Err(x) => {
					eprintln!("{x}");
					1
				}
			};
		}
		_ => {}
	}
	let Some(file) = a.free.first().map(PathBuf::from) else {
		eprintln!("a slot is needed — a save file (or folder)\n\n{}", usage(e));
		return 2;
	};
	let mut slot = match (e.open)(&file, title) {
		Ok(s) => s,
		Err(x) => {
			eprintln!("{}: {x}", file.display());
			return 1;
		}
	};
	let tab_ok = |f: &Field| a.extra_val("--tab").is_none_or(|t| t.eq_ignore_ascii_case(f.tab));
	let key_ok = |f: &Field| a.extra_val("--key").is_none_or(|m| m.split(',').any(|m| crate::cli_common::wild(m.trim(), &f.key)));
	match a.cmd.as_str() {
		"info" => {
			say(&format!("{} — {}", slot.game, file.display()));
			for h in &slot.head {
				say(h);
			}
			let mut tab = "";
			for f in slot.fields.iter().filter(|f| tab_ok(f) && key_ok(f)) {
				if f.tab != tab {
					tab = f.tab;
					say(&format!("\n[{tab}]"));
				}
				let mark = if f.set.is_some() { "" } else { "  (read-only)" };
				match &f.get {
					Some(g) => say(&format!("  {} = {}    {}{mark}", f.key, g(&slot.data), f.label)),
					None => say(&format!("  {}=…    {} (action)", f.key, f.label)),
				}
			}
			0
		}
		"export" => {
			let Some(out) = a.free.get(1) else {
				eprintln!("a .json file is needed\n\n{}", usage(e));
				return 2;
			};
			let mut root = serde_json::Map::new();
			root.insert("program".into(), e.prog.into());
			root.insert("game".into(), slot.game.clone().into());
			root.insert("file".into(), file.display().to_string().into());
			for f in slot.fields.iter().filter(|f| tab_ok(f) && f.get.is_some()) {
				let t = root.entry(f.tab).or_insert_with(|| serde_json::Value::Object(Default::default()));
				if let (serde_json::Value::Object(m), Some(g)) = (t, &f.get) {
					m.insert(f.key.clone(), to_json(&g(&slot.data)));
				}
			}
			let text = serde_json::to_string_pretty(&serde_json::Value::Object(root)).unwrap_or_default();
			match std::fs::write(out, text) {
				Ok(()) => {
					say(&format!("values written: {} → {out}", slot.fields.iter().filter(|f| tab_ok(f) && f.get.is_some()).count()));
					0
				}
				Err(x) => {
					eprintln!("{out}: {x}");
					1
				}
			}
		}
		_ => {
			let mut edits: Vec<(String, String)> = Vec::new();
			if a.cmd == "import" {
				let Some(inp) = a.free.get(1) else {
					eprintln!("a .json file is needed\n\n{}", usage(e));
					return 2;
				};
				let text = match std::fs::read_to_string(inp) {
					Ok(t) => t,
					Err(x) => {
						eprintln!("{inp}: {x}");
						return 1;
					}
				};
				let j: serde_json::Value = match serde_json::from_str(text.trim_start_matches('\u{feff}')) {
					Ok(j) => j,
					Err(x) => {
						eprintln!("{inp}: not JSON: {x}");
						return 1;
					}
				};
				let Some(obj) = j.as_object() else {
					eprintln!("{inp}: an object {{\"tab\": {{\"key\": value}}}} is needed");
					return 1;
				};
				if let Some(g) = obj.get("game").and_then(|g| g.as_str()).filter(|g| *g != slot.game) {
					eprintln!("{inp}: the values are from {g}, but the slot is {} — nothing was written", slot.game);
					return 1;
				}
				for (k, v) in obj {
					match v {
						serde_json::Value::Object(m) => {
							for (kk, vv) in m {
								edits.push((kk.clone(), from_json(vv)));
							}
						}
						_ if matches!(k.as_str(), "program" | "game" | "file") => {}
						_ => edits.push((k.clone(), from_json(v))),
					}
				}
			} else {
				for w in &a.free[1..] {
					let Some((k, v)) = w.split_once('=') else {
						eprintln!("“{w}” — <key>=<value> is needed\n\n{}", usage(e));
						return 2;
					};
					edits.push((k.trim().to_string(), v.to_string()));
				}
				if edits.is_empty() {
					eprintln!("changes <key>=<value> are needed (the keys are shown by info)\n\n{}", usage(e));
					return 2;
				}
			}
			let mut errors = Vec::new();
			let mut changes = Vec::new();
			let before = slot.data.clone();
			for (k, v) in &edits {
				let Some(f) = slot.fields.iter().find(|f| f.key.eq_ignore_ascii_case(k)) else {
					errors.push(format!("{k}: no such key (info shows all keys)"));
					continue;
				};
				let Some(set) = &f.set else {
					if f.get.as_ref().is_some_and(|g| g(&before) == *v || g(&slot.data) == *v) {
						continue;
					}
					errors.push(format!("{k}: the window doesn't let you change this"));
					continue;
				};
				let old = f.get.as_ref().map(|g| g(&slot.data));
				if old.as_deref() == Some(v.as_str()) || f.get.as_ref().is_some_and(|g| g(&before) == *v) {
					continue;
				}
				match set(&mut slot.data, v) {
					Ok(()) => {
						let new = f.get.as_ref().map(|g| g(&slot.data)).unwrap_or_else(|| v.clone());
						changes.push(match old {
							Some(o) => format!("  {k}: {o} → {new}"),
							None => format!("  {k}={v}"),
						});
					}
					Err(x) => errors.push(format!("{k}: {x}")),
				}
			}
			for c in &changes {
				say(c);
			}
			if !errors.is_empty() {
				for x in &errors {
					eprintln!("✖ {x}");
				}
				eprintln!("nothing was written: fix the errors");
				return 1;
			}
			if slot.data == before {
				say("no changes — nothing was written");
				return 0;
			}
			say(&format!("changes: {}", changes.len()));
			if a.extra_flag("--check") {
				say("--check: nothing was written");
				return 0;
			}
			let to = a.extra_val("--to").map(PathBuf::from).unwrap_or_else(|| file.clone());
			match (e.write)(&file, &to, &slot.data, title) {
				Ok(b) => {
					say(&format!("written: {}{}", to.display(), if b.is_empty() { String::new() } else { format!(" (copy of the previous one: {b})") }));
					0
				}
				Err(x) => {
					eprintln!("{}: {x}", to.display());
					1
				}
			}
		}
	}
}

