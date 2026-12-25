//! Growth of a party character: stats and EXP at the level L by the game's tables (t_status), for the save editors.
//!
//! Stat = base + integer part of (growth * L); a level's EXP threshold = 100 * L * (L + 3) * the character's factor. Checked against saves
//! (records without equipment match to the unit) and the games' code. The tables are `*_growth.tsv` in data.dat. It is needed for those
//! who haven't joined yet: their record has level and EXP 0 and stats that are the base plus the starting equipment (or is empty).
//!
//! Рост персонажа отряда: параметры и опыт на уровне L — по таблицам игры (t_status), для редакторов сохранений.
//!
//! Параметр = основа + целая часть (рост · L); порог опыта уровня = 100 · L · (L + 3) · множитель персонажа. Сверено по сохранениям (записи
//! без снаряжения совпадают до единицы) и по коду игр. Таблицы — `*_growth.tsv` в data.dat. Нужно тому, кто по сюжету ещё не
//! присоединился: в его записи уровень и опыт 0, а параметры — основа и стартовое снаряжение (или вся запись пустая).

/// A pair "base, growth per level".
///
/// Пара «основа, рост за уровень».
type Pair = (u32, f32);

pub struct Growth {
	/// character number (t_name)
	///
	/// номер персонажа (t_name)
	pub id: u32,
	/// factor of the EXP thresholds (0.98…1.02)
	///
	/// множитель порогов опыта (0,98…1,02)
	pub rate: f32,
	pub hp: Pair,
	pub ep: u32,
	pub cp: u32,
	/// STR, DEF, ATS, ADF, SPD, AGL, DEX
	///
	/// STR, DEF, ATS, ADF, SPD, AGL, DEX
	pub stats: [Pair; 7],
	/// MOV, RNG
	///
	/// MOV, RNG
	pub fixed: [u32; 2],
}

/// Where things are in the record, offsets from the level: after the level (u32) come EXP (u32), HP and max HP; then from `ep`: EP, max EP, CP,
/// max CP, STR, DEF, ATS, ADF, SPD, AGL, DEX, MOV, RNG (all u32 in a row).
///
/// Где в записи что лежит — смещения от уровня; за уровнем (u32) — опыт (u32), HP и макс. HP; дальше с `ep` — EP, макс. EP, CP,
/// макс. CP, STR, DEF, ATS, ADF, SPD, AGL, DEX, MOV, RNG (всё u32 подряд).
pub struct Fields {
	pub ep: usize,
}

pub fn parse(tsv: &str) -> Vec<Growth> {
	let pair = |s: &str| -> Option<Pair> {
		let (a, b) = s.split_once(':')?;
		Some((a.parse().ok()?, b.parse().ok()?))
	};
	tsv.lines()
		.filter(|l| !l.starts_with('#') && !l.trim().is_empty())
		.filter_map(|l| {
			let c: Vec<&str> = l.split('\t').collect();
			let mut stats = [(0, 0.0); 7];
			for (k, s) in stats.iter_mut().enumerate() {
				*s = pair(c.get(6 + k)?)?;
			}
			Some(Growth { id: c.first()?.parse().ok()?, rate: c.get(2)?.parse().ok()?, hp: pair(c.get(3)?)?, ep: c.get(4)?.parse().ok()?, cp: c.get(5)?.parse().ok()?, stats, fixed: [c.get(13)?.parse().ok()?, c.get(14)?.trim().parse().ok()?] })
		})
		.collect()
}

/// EXP at which the level `lv` starts (counted in f32, as in the game).
///
/// Опыт, с которого начинается уровень `lv` (расчёт в f32, как в игре).
pub fn exp_at(lv: u32, rate: f32) -> u32 {
	let base = 100u32.saturating_mul(lv).saturating_mul(lv + 3);
	base.saturating_add_signed((base as f32 * rate - base as f32) as i32)
}

/// What a stat adds to its base at the level `lv`.
///
/// Прибавка параметра к основе на уровне `lv`.
fn gain(p: Pair, lv: u32) -> u32 {
	(p.1 * lv as f32) as u32
}

/// Give a character with an empty level the level `lv` with the EXP and stats they would have in the game. `at` is the level's place in the
/// record. If the record is started (max HP is not 0), it already has the base and the starting equipment and the growth is added; if
/// it is empty, the base is set too. HP, EP and CP are full.
///
/// Поставить персонажу с пустым уровнем уровень `lv`, опыт и параметры, какие были бы у него в игре. `at` — место уровня в записи.
/// Запись начата (макс. HP не 0) — в ней уже основа и стартовое снаряжение, прибавляется рост; пустая — ставится и основа.
/// HP, EP и CP — полные.
pub fn set_level(d: &mut [u8], at: usize, f: &Fields, g: &Growth, lv: u32) {
	let get = |d: &[u8], o: usize| u32::from_le_bytes(d[o..o + 4].try_into().unwrap());
	let end = at + f.ep + 13 * 4;
	if end > d.len() {
		return;
	}
	let mut put = |o: usize, v: u32| d[at + o..at + o + 4].copy_from_slice(&v.to_le_bytes());
	put(0, lv);
	put(4, exp_at(lv, g.rate));
	let blank = get(d, at + 12) == 0;
	let mut put = |o: usize, base: u32, add: u32| {
		let v = if blank { base } else { get(d, at + o) } + add;
		d[at + o..at + o + 4].copy_from_slice(&v.to_le_bytes());
	};
	put(12, g.hp.0, gain(g.hp, lv));
	put(f.ep + 4, g.ep, 0);
	put(f.ep + 12, g.cp, 0);
	for (k, &p) in g.stats.iter().enumerate() {
		put(f.ep + 16 + k * 4, p.0, gain(p, lv));
	}
	for (k, &v) in g.fixed.iter().enumerate() {
		put(f.ep + 44 + k * 4, v, 0);
	}
	for (now, max) in [(8, 12), (f.ep, f.ep + 4), (f.ep + 8, f.ep + 12)] {
		let v = get(d, at + max);
		d[at + now..at + now + 4].copy_from_slice(&v.to_le_bytes());
	}
}

