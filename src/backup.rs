//! Backup copy of a slot before writing: one place and one kind of name for all the save editors,
//! `Backups\\<game>\\<slot>_<date>_<time>` next to the program, local time.
//!
//! Резервная копия слота перед записью — у всех редакторов сохранений одно место и один вид имени:
//! `Backups\\<игра>\\<слот>_<дата>_<время>` рядом с программой, время местное.

use std::path::{Path, PathBuf};

/// Path of the new copy (it is not created here). `ext` is the extension if the slot is a file (".dat"), empty if it is a folder.
/// If such a copy exists (several writes within a second), a number is added: the earlier copy is never overwritten.
///
/// Путь новой копии (сама не создаётся). `ext` — расширение, если слот — файл («.dat»), пусто — если папка. Такая уже
/// есть (несколько записей за одну секунду) — с номером: прежняя копия не затирается.
pub fn path(root: &Path, game: &str, slot: &str, ext: &str) -> PathBuf {
	let (day, time) = now();
	let name = format!("{slot}_{day}_{time}");
	let dir = root.join(game);
	let first = dir.join(format!("{name}{ext}"));
	if !first.exists() {
		return first;
	}
	(2..).map(|k| dir.join(format!("{name}_{k}{ext}"))).find(|p| !p.exists()).unwrap_or(first)
}

fn now() -> (String, String) {
	#[cfg(windows)]
	{
		let mut t: windows_sys::Win32::Foundation::SYSTEMTIME = unsafe { std::mem::zeroed() };
		unsafe { windows_sys::Win32::System::SystemInformation::GetLocalTime(&mut t) };
		(format!("{:04}-{:02}-{:02}", t.wYear, t.wMonth, t.wDay), format!("{:02}-{:02}-{:02}", t.wHour, t.wMinute, t.wSecond))
	}
	#[cfg(not(windows))]
	{
		let s = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
		let (d, r) = (s / 86400, s % 86400);
		(format!("day-{d}"), format!("{:02}-{:02}-{:02}", r / 3600, r % 3600 / 60, r % 60))
	}
}
