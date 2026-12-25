#![allow(dead_code)]
//! Parsing of the save editors' command line: the command is the first word, then the parameters (--title <game> and the ones
//! each command names itself). The commands are in save_cli.rs.
//!
//! Разбор командной строки редакторов сохранений: команда — первым словом, дальше параметры (--title <игра> и те, которые
//! называет сама команда). Команды — в save_cli.rs.


/// The parsed command line.
///
/// Разобранная командная строка.
#[derive(Default, Debug)]
pub struct Args {
	pub cmd: String,
	pub title: Option<String>,
	/// words without "--" after the command (the slot, the .json file…)
	///
	/// слова без «--» после команды (слот, файл .json…)
	pub free: Vec<String>,
	/// parameters named by the command: (name, value)
	///
	/// параметры, которые назвала команда: (имя, значение)
	pub extra: Vec<(String, Option<String>)>,
}

impl Args {
	pub fn extra_flag(&self, name: &str) -> bool {
		self.extra.iter().any(|(n, _)| n == name)
	}
	pub fn extra_val(&self, name: &str) -> Option<&str> {
		self.extra.iter().rev().find(|(n, _)| n == name).and_then(|(_, v)| v.as_deref())
	}
}

/// Parsing: `vals` and `flags` are the parameters with and without a value.
///
/// Разбор: `vals` и `flags` — параметры со значением и без.
pub fn parse(args: &[String], vals: &[&str], flags: &[&str]) -> Result<Args, String> {
	let mut a = Args { cmd: args.first().cloned().unwrap_or_default(), ..Default::default() };
	let mut i = 1;
	while i < args.len() {
		let k = args[i].as_str();
		let mut val = || -> Result<String, String> {
			i += 1;
			args.get(i).cloned().ok_or_else(|| format!("{k} needs a value"))
		};
		match k {
			"--title" => a.title = Some(val()?),
			x if vals.contains(&x) => {
				let v = val()?;
				a.extra.push((x.to_string(), Some(v)));
			}
			x if flags.contains(&x) => a.extra.push((x.to_string(), None)),
			x if x.starts_with("--") => return Err(format!("unknown parameter {x}")),
			x => a.free.push(x.to_string()),
		}
		i += 1;
	}
	Ok(a)
}

/// Name mask with * and ?, case-insensitive (fish.*, enemy.10?); without * and ? it is the whole name.
///
/// Маска имени с * и ? без учёта регистра (fish.*, enemy.10?); без * и ? — имя целиком.
pub fn wild(pat: &str, s: &str) -> bool {
	fn m(p: &[char], s: &[char]) -> bool {
		match p.first() {
			None => s.is_empty(),
			Some('*') => (0..=s.len()).any(|i| m(&p[1..], &s[i..])),
			Some('?') => !s.is_empty() && m(&p[1..], &s[1..]),
			Some(c) => s.first() == Some(c) && m(&p[1..], &s[1..]),
		}
	}
	let p: Vec<char> = pat.to_lowercase().chars().collect();
	let s: Vec<char> = s.to_lowercase().chars().collect();
	m(&p, &s)
}

/// The program is built as a windowed one: without this its output is not visible in the console.
///
/// Программа собрана как оконная: без этого вывод в командной строке не виден.
pub fn attach_console() {
	#[cfg(windows)]
	unsafe {
		windows_sys::Win32::System::Console::AttachConsole(windows_sys::Win32::System::Console::ATTACH_PARENT_PROCESS);
	}
}

