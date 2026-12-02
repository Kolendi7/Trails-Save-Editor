use super::liberl_save::{Ach, Profile, Sky, ach_state, item_count, set_ach_counter, set_ach_state, set_item_count, set_u32};

const BASE: usize = 0x20A950;
const TOTALS: usize = 0x20AB50;
const SEEN: u16 = 3;
const CAUGHT: u16 = 1;
const RANK_A: u16 = 2;
pub const ACH_TYPE: u32 = 103;
pub const KINDS: [&str; 3] = ["Small", "Medium", "Large"];

pub struct Fish {
	pub item: usize,
	pub kind: usize,
	pub max: f32,
	pub min: f32,
	pub items: [usize; 3],
	pub counts: [u32; 3],
	pub sepith: [[u32; 8]; 3],
	pub desc: String,
}

pub struct Rod {
	pub item: usize,
	pub baits: Vec<usize>,
}

impl Fish {
	pub fn group(&self) -> usize {
		self.kind.min(2)
	}
	pub fn only_a(&self) -> bool {
		self.max <= self.min
	}
	fn step(&self) -> f32 {
		(self.max - self.min) / 3.0
	}
	pub fn a_from(&self) -> f32 {
		self.min + 2.0 * self.step()
	}
	pub fn ranks(&self) -> Vec<(&'static str, f32, Option<f32>)> {
		if self.only_a() {
			return vec![("A", self.min, None)];
		}
		let (lo, st) = (self.min, self.step());
		vec![("A", lo + 2.0 * st, None), ("B", lo + st, Some(lo + 2.0 * st - 0.1)), ("C", lo, Some(lo + st - 0.1))]
	}
}

pub fn has_fishing(g: &Profile) -> bool {
	g.game == Sky::Second
}

pub fn table(tsv: &str) -> (Vec<Fish>, Vec<Rod>) {
	fn nums<T: std::str::FromStr>(s: &str) -> Vec<T> {
		s.split(',').filter_map(|v| v.parse().ok()).collect()
	}
	let (mut fish, mut rods) = (Vec::new(), Vec::new());
	for l in tsv.lines().filter(|l| !l.starts_with('#')) {
		let c: Vec<&str> = l.split('\t').collect();
		if let ["rod", item, baits] = c[..] {
			if let Ok(item) = item.parse() {
				rods.push(Rod { item, baits: nums(baits) });
			}
			continue;
		}
		let [item, kind, max, min, items, counts, sepith, desc] = c[..] else { continue };
		let s: Vec<u32> = nums(sepith);
		let (Ok(item), Ok(kind), Ok(max), Ok(min), Ok(items), Ok(counts)) = (item.parse(), kind.parse(), max.parse(), min.parse(), nums(items).try_into(), nums(counts).try_into()) else { continue };
		if s.len() == 24 {
			fish.push(Fish { item, kind, max, min, items, counts, sepith: std::array::from_fn(|r| std::array::from_fn(|k| s[r * 8 + k])), desc: desc.replace("\\n", "\n") });
		}
	}
	(fish, rods)
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Rec {
	pub caught: u32,
	pub record: f32,
	pub rank_a: bool,
}

pub fn rec(d: &[u8], i: usize) -> Rec {
	let o = BASE + i * 8;
	let u = |k: usize| u16::from_le_bytes([d[o + k], d[o + k + 1]]);
	let on = u(0) & CAUGHT != 0;
	Rec { caught: if on { u(2) as u32 } else { 0 }, record: f32::from_le_bytes(d[o + 4..o + 8].try_into().unwrap()), rank_a: u(0) & RANK_A != 0 }
}

pub fn set(d: &mut [u8], i: usize, f: &Fish, caught: u32, record: f32) {
	let o = BASE + i * 8;
	if caught == 0 {
		d[o..o + 8].fill(0);
		return;
	}
	let old = u16::from_le_bytes([d[o], d[o + 1]]);
	let flags = old & !(CAUGHT | RANK_A) | CAUGHT | if record >= f.a_from() { RANK_A } else { 0 };
	d[o..o + 2].copy_from_slice(&flags.to_le_bytes());
	d[o + 2..o + 4].copy_from_slice(&(caught.min(u16::MAX as u32) as u16).to_le_bytes());
	d[o + 4..o + 8].copy_from_slice(&record.to_le_bytes());
}

pub fn mark(d: &mut [u8], i: usize, f: &Fish, on: bool) {
	let r = rec(d, i);
	if on { set(d, i, f, r.caught.max(1), r.record.max(up(f.a_from()))) } else { set(d, i, f, 0, 0.0) }
}

pub fn set_rank_a(d: &mut [u8], i: usize, f: &Fish, on: bool) {
	let r = rec(d, i);
	let record = match on {
		true => r.record.max(up(f.a_from())),
		false if f.only_a() => r.record,
		false => ((f.a_from() - 0.1) * 10.0).floor() / 10.0,
	};
	set(d, i, f, r.caught.max(1), record);
}

fn up(v: f32) -> f32 {
	(v * 10.0 - 0.001).ceil() / 10.0
}

pub fn counts(d: &[u8], list: &[Fish]) -> [(u32, u32, u32); 3] {
	let mut c = [(0, 0, 0); 3];
	for (i, f) in list.iter().enumerate() {
		let n = rec(d, i).caught;
		let x = &mut c[f.group()];
		*x = (x.0 + u32::from(n > 0), x.1 + n, x.2 + 1);
	}
	c
}

pub fn types(d: &[u8], list: &[Fish]) -> u32 {
	counts(d, list).iter().map(|c| c.0).sum()
}

pub fn has_rod(g: &Profile, d: &[u8], id: usize) -> bool {
	item_count(g, d, id) > 0 && d[g.items + id * 4 + 2] & 1 == 1
}

pub fn set_rod(g: &Profile, d: &mut [u8], id: usize, on: bool) {
	set_item_count(g, d, id, u32::from(on));
	let o = g.items + id * 4 + 2;
	let f = u16::from_le_bytes([d[o], d[o + 1]]);
	let f = if on { f | 1 } else { f & !SEEN };
	d[o..o + 2].copy_from_slice(&f.to_le_bytes());
}

pub fn sync_achs(g: &Profile, d: &mut [u8], list: &[Fish], achs: &[Ach], before: u32) {
	for (k, c) in counts(d, list).iter().enumerate() {
		set_u32(d, TOTALS + k * 4, c.1);
	}
	let c = types(d, list);
	set_ach_counter(g, d, ACH_TYPE, c);
	for a in achs.iter().filter(|a| a.kind == ACH_TYPE) {
		if c >= a.goal && ach_state(g, d, a.id) == 0 {
			set_ach_state(g, d, a.id, 1);
		} else if c < a.goal && before >= a.goal {
			set_ach_state(g, d, a.id, 0);
		}
	}
}

