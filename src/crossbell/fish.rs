//! Fishing Note of Zero and Azure. A fish record in the save is 116 bytes: 4 bytes of places (the last one first, 0 = empty),
//! 50 x u16 caught at the place with that number (the sum is Caught), 8 bytes of bait bits (bit k = item 350 + k), u16 rewards
//! received (bit q + 1), u16 record. Checked: Azure 31 kinds / 120 catches, Zero 24 / 118, the second pages of the cards.
//!
//! Fishing Note Zero и Azure. Запись рыбы в сохранении — 116 байт: 4 байта мест (последнее первым, 0 — пусто), 50 × u16 —
//! поймано в месте с этим номером (сумма — Caught), 8 байт — биты наживки (бит k — предмет 350 + k), u16 — полученные
//! награды (бит q + 1), u16 — рекорд. Сверено: Azure 31 вид / 120 раз, Zero 24 / 118, вторые страницы карточек.

use super::ed7save::{Profile, item_count, set_item_count, set_u16, u16_at};

/// size of a fish record, bytes
///
/// размер записи рыбы, байт
const SIZE: usize = 116;
/// 4 bytes of places from the start of the record (the last one first)
///
/// 4 байта мест от начала записи (последнее — первым)
const PLACES: usize = 4;
/// caught counts start here: COUNT_N x u16, one per place number
///
/// отсюда — сколько поймано: COUNT_N × u16, по номеру места
const COUNTS: usize = 4;
const COUNT_N: usize = 50;
/// 8 bytes of bait bits: bit k = item BAIT_FIRST + k
///
/// 8 байт битов наживки: бит k — предмет BAIT_FIRST + k
const BAIT: usize = 104;
const BAIT_FIRST: u32 = 350;
/// u16: rewards received (bit q + 1)
///
/// u16: полученные награды (бит q + 1)
const GAINED: usize = 112;
/// u16: record length
///
/// u16: рекорд длины
const RECORD: usize = 114;

/// Azure fishing duel medal: story flag, item, place on the TOP page.
///
/// Медаль рыбацкой дуэли Azure: флаг истории, предмет, место на странице TOP.
pub struct Medal {
	/// story flag of the duel victory
	///
	/// флаг истории — победа в дуэли
	pub flag: usize,
	pub item: u32,
	pub at: (f32, f32),
}

/// Azure story flags: bit f % 8 of the byte FLAGS + f / 8.
///
/// Флаги истории Azure: бит f % 8 байта FLAGS + f / 8.
const FLAGS: usize = 0x1B008;

/// Order of the medals as in the pictures fishnote\top; flags and places from the code of the TOP page (ao.exe), items from the duel scripts.
///
/// Порядок медалей — как рисунки fishnote\top; флаги и места — из кода страницы TOP (ao.exe), предметы — из сценариев дуэлей.
pub static MEDALS: [Medal; 5] = [
	Medal { flag: 3590, item: 40, at: (432.0, 138.0) },
	Medal { flag: 3587, item: 43, at: (591.0, 213.0) },
	Medal { flag: 3589, item: 41, at: (591.0, 138.0) },
	Medal { flag: 3588, item: 42, at: (432.0, 213.0) },
	Medal { flag: 3209, item: 44, at: (511.5, 175.5) },
];

pub fn medals(g: &Profile) -> &'static [Medal] {
	if g.master_quartz { &MEDALS } else { &[] }
}

fn base(g: &Profile) -> usize {
	if g.master_quartz { 0x19CC0 } else { 0x19C4C }
}

/// A fish (fish.tsv, in the order of the game's notebook).
///
/// Рыба (fish.tsv, в порядке блокнота игры).
pub struct Fish {
	/// record number
	///
	/// номер записи
	pub idx: usize,
	pub item: u32,
	pub min: u32,
	pub max: u32,
	/// rewards by size (0 = none)
	///
	/// награды по размеру (0 — нет)
	pub gains: [u32; 4],
	pub baits: Vec<u32>,
	pub places: Vec<(u8, String)>,
	pub desc: String,
}

impl Fish {
	/// There are no rewards in the bits above the last one.
	///
	/// Наград нет в битах выше последней.
	fn gain_bits(&self) -> u32 {
		(0..4).filter(|&q| self.gains[q] != 0).fold(0, |a, q| a | 2 << q)
	}
	pub fn place(&self, n: u8) -> &str {
		self.places.iter().find(|x| x.0 == n).map_or("?", |x| &x.1)
	}
}

pub fn fishes(tsv: &str) -> Vec<Fish> {
	let nums = |s: &str| -> Vec<u32> { s.split(',').filter_map(|v| v.parse().ok()).collect() };
	tsv.lines()
		.filter(|l| !l.starts_with('#'))
		.filter_map(|l| {
			let c: Vec<&str> = l.split('\t').collect();
			let [idx, item, min, max, gains, baits, places, desc] = c[..] else { return None };
			Some(Fish {
				idx: idx.parse().ok()?,
				item: item.parse().ok()?,
				min: min.parse().ok()?,
				max: max.parse().ok()?,
				gains: nums(gains).try_into().ok()?,
				baits: nums(baits),
				places: places.split(';').filter_map(|p| p.split_once('=').and_then(|(n, t)| Some((n.parse().ok()?, t.to_string())))).collect(),
				desc: desc.to_string(),
			})
		})
		.collect()
}

/// What is recorded about a fish.
///
/// Что записано о рыбе.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Rec {
	pub record: u32,
	pub caught: u32,
	pub places: Vec<u8>,
	pub baits: Vec<u32>,
	/// bits of the received rewards: 2, 4, 8, 16
	///
	/// биты полученных наград: 2, 4, 8, 16
	pub gained: u32,
}

fn at(g: &Profile, f: &Fish) -> usize {
	base(g) + f.idx * SIZE
}

pub fn rec(g: &Profile, d: &[u8], f: &Fish) -> Rec {
	let o = at(g, f);
	Rec {
		record: u16_at(d, o + RECORD),
		caught: (0..COUNT_N).map(|k| u16_at(d, o + COUNTS + k * 2)).sum(),
		places: d[o..o + PLACES].iter().copied().filter(|&p| p != 0).collect(),
		baits: (0..64).filter(|k| d[o + BAIT + k / 8] >> (k % 8) & 1 == 1).map(|k| BAIT_FIRST + k as u32).collect(),
		gained: u16_at(d, o + GAINED),
	}
}

/// Everything visible on the card: places (recorded ones first, at most 4), bait, rewards.
///
/// Всё, что видно на карточке: места (сначала записанные, не больше 4), наживка, награды.
fn reveal(g: &Profile, d: &mut [u8], f: &Fish) {
	let o = at(g, f);
	let mut list = rec(g, d, f).places;
	for (n, _) in &f.places {
		if !list.contains(n) {
			list.push(*n);
		}
	}
	for k in 0..PLACES {
		d[o + k] = list.get(k).copied().unwrap_or(0);
	}
	for b in &f.baits {
		let k = (b - BAIT_FIRST) as usize;
		d[o + BAIT + k / 8] |= 1 << (k % 8);
	}
	let gained = u16_at(d, o + GAINED) | f.gain_bits();
	set_u16(d, o + GAINED, gained);
}

/// Tick: caught once, the smallest length, places, bait and rewards open (what is recorded is never lowered); unticked = an empty record.
///
/// Галка: поймана — 1 раз, наименьшая длина, места, наживка и награды открыты (записанное не уменьшается); снята — запись пустая.
pub fn mark(g: &Profile, d: &mut [u8], f: &Fish, on: bool) {
	let o = at(g, f);
	if !on {
		d[o..o + SIZE].fill(0);
		return;
	}
	let r = rec(g, d, f);
	if r.record < f.min {
		set_u16(d, o + RECORD, f.min);
	}
	if r.caught == 0 {
		set_caught(g, d, f, 1);
	}
	reveal(g, d, f);
}

/// How many caught: added to the place recorded first, removed from the last ones; 0 removes the fish from the notebook.
///
/// Сколько поймано: добавляется в место, записанное первым, убавляется с последних; 0 — рыба убирается из блокнота.
pub fn set_caught(g: &Profile, d: &mut [u8], f: &Fish, n: u32) {
	if n == 0 {
		return mark(g, d, f, false);
	}
	let o = at(g, f);
	let r = rec(g, d, f);
	let Some(first) = r.places.first().copied().or(f.places.first().map(|x| x.0)) else { return };
	if r.places.is_empty() {
		d[o] = first;
	}
	let cell = |k: usize| o + COUNTS + k * 2;
	if n >= r.caught {
		let v = u16_at(d, cell(first as usize)) + n - r.caught;
		set_u16(d, cell(first as usize), v);
	} else {
		let mut cut = r.caught - n;
		let order = (0..COUNT_N).rev().filter(|&k| k != first as usize).chain([first as usize]);
		for k in order {
			let v = u16_at(d, cell(k));
			let m = v.min(cut);
			set_u16(d, cell(k), v - m);
			cut -= m;
		}
	}
	if r.caught == 0 {
		if r.record < f.min {
			set_u16(d, o + RECORD, f.min);
		}
		reveal(g, d, f);
	}
}

/// Record; for an uncaught fish it also means "caught once".
///
/// Рекорд; у непойманной — заодно «поймана 1 раз».
pub fn set_record(g: &Profile, d: &mut [u8], f: &Fish, v: u32) {
	if rec(g, d, f).caught == 0 {
		mark(g, d, f, true);
	}
	set_u16(d, at(g, f) + RECORD, v.clamp(f.min, f.max));
}

/// (kinds, catches)
///
/// (видов, раз)
pub fn counts(g: &Profile, d: &[u8], list: &[Fish]) -> (usize, u32) {
	list.iter().map(|f| rec(g, d, f).caught).fold((0, 0), |a, c| (a.0 + usize::from(c > 0), a.1 + c))
}

pub fn has_medal(d: &[u8], m: &Medal) -> bool {
	d[FLAGS + m.flag / 8] >> (m.flag % 8) & 1 == 1
}

/// Medal: the duel victory flag and the item itself (if missing); cleared = no flag and no item.
///
/// Медаль: флаг победы в дуэли и сам предмет (если его нет), снята — без флага и предмета.
pub fn set_medal(g: &Profile, d: &mut [u8], m: &Medal, on: bool) {
	let bit = 1u8 << (m.flag % 8);
	if on {
		d[FLAGS + m.flag / 8] |= bit;
		if item_count(g, d, m.item) == 0 {
			set_item_count(g, d, m.item, 1);
		}
	} else {
		d[FLAGS + m.flag / 8] &= !bit;
		set_item_count(g, d, m.item, 0);
	}
}

