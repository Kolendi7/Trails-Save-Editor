//! Trails of Cold Steel I–IV and Trails into Reverie: the saves (save.rs).
//!
//! Trails of Cold Steel I–IV и Trails into Reverie: сохранения (save.rs).

pub mod save;

/// A game of the series: the layout of the save depends on it.
///
/// Игра серии: от неё зависит разметка сохранения.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Game {
	#[default]
	Cs1,
	Cs2,
	Cs3,
	Cs4,
	Reverie,
}

impl Game {
	pub fn title(self) -> &'static str {
		match self {
			Game::Cs1 => "Trails of Cold Steel",
			Game::Cs2 => "Trails of Cold Steel II",
			Game::Cs3 => "Trails of Cold Steel III",
			Game::Cs4 => "Trails of Cold Steel IV",
			Game::Reverie => "Trails into Reverie",
		}
	}
	/// Short name: "CS-1" … "CS-4", "Reverie".
	///
	/// Короткое имя: «CS-1» … «CS-4», «Reverie».
	pub fn short(self) -> &'static str {
		match self {
			Game::Cs1 => "CS-1",
			Game::Cs2 => "CS-2",
			Game::Cs3 => "CS-3",
			Game::Cs4 => "CS-4",
			Game::Reverie => "Reverie",
		}
	}
}

