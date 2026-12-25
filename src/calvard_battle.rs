//! Enemy card of the Battle tab: portrait, HP and EXP, parameters, elemental damage, sepith and items.
//! The icons come from the game's own notebook sheet note1 (`enemy.dat`, <game>/ui/battle.png); without it the captions are words.
//!
//! Карточка врага вкладки «Бой»: портрет, HP и EXP, параметры, урон от стихий, сепит и предметы.
//! Значки — из листа журнала note1 своей игры (`enemy.dat`, <игра>/ui/battle.png); без него — подписи словами.

use super::*;

/// top left corner of the battle.png cut-out on the note1 sheet: the icon places below are in the sheet's pixels
///
/// левый верхний угол вырезки battle.png на листе note1: места значков ниже — в точках листа
const SHEET: Vec2 = Vec2::new(592.0, 396.0);
/// narrower than this, everything goes in one column: the portrait with the parameters, below them elements, sepith and items
///
/// уже — всё одним столбцом: портрет с параметрами, под ними стихии, сепит и предметы
const STACKED: f32 = 585.0;

pub(super) struct Card<'a> {
	pub e: &'a save::Enemy,
	pub n: save::EnemyNums,
	/// logged in the journal; if not, numbers are shown as "?", as in the game
	///
	/// записан в журнал; не записан — вместо чисел «?», как в игре
	pub on: bool,
	pub p: Pal,
	pub items: &'a [save::Item],
	pub atlas: Option<&'a egui::TextureHandle>,
	pub sheet: Option<&'a egui::TextureHandle>,
	pub portrait: Option<egui::TextureHandle>,
}

/// Side of the portrait (and width of the left column) for a card this wide.
///
/// Сторона портрета (и ширина левого столбца) при такой ширине карточки.
pub(super) fn portrait_side(width: f32) -> f32 {
	if width < STACKED { width.min(284.0) } else { (width * 0.3).round().min(284.0) }
}

/// Drawing in the card's points.
///
/// Рисование в точках карточки.
struct Draw<'a> {
	pt: egui::Painter,
	o: Pos2,
	p: Pal,
	sheet: Option<&'a egui::TextureHandle>,
}

impl Draw<'_> {
	fn at(&self, x: f32, y: f32) -> Pos2 {
		self.o + Vec2::new(x, y)
	}
	fn rect(&self, x: f32, y: f32, w: f32, h: f32) -> Rect {
		Rect::from_min_size(self.at(x, y), Vec2::new(w, h))
	}
	fn panel(&self, x: f32, y: f32, w: f32, h: f32) {
		self.pt.rect_filled(self.rect(x, y, w, h), 5, self.p.bg);
	}
	fn text(&self, x: f32, y: f32, t: &str, font: egui::FontId, col: Color32, a: Align2) {
		self.pt.text(self.at(x, y), a, t, font, col);
	}
	/// caption on the left
	///
	/// подпись слева
	fn left(&self, x: f32, y: f32, t: &str, size: f32, col: Color32) {
		self.text(x, y, t, f_body(size), col, Align2::LEFT_CENTER);
	}
	/// number on the right
	///
	/// число справа
	fn right(&self, x: f32, y: f32, t: &str, size: f32, col: Color32) {
		self.text(x, y, t, f_semi(size), col, Align2::RIGHT_CENTER);
	}
	/// block with a heading
	///
	/// блок с заголовком
	fn section(&self, x: f32, y: f32, w: f32, h: f32, t: &str) {
		self.panel(x, y, w, h);
		self.text(x + 14.0, y + 22.0, t, f_semi(16.0), self.p.text, Align2::LEFT_CENTER);
	}
	/// part of the note1 sheet, `s` = [x, y, width, height], drawn into a rectangle
	///
	/// кусок листа note1 `s` = [x, y, ширина, высота] в прямоугольник
	fn sprite(&self, s: [f32; 4], r: Rect) {
		if let Some(t) = self.sheet {
			let z = t.size_vec2();
			let a = Vec2::new(s[0], s[1]) - SHEET;
			self.pt.image(t.id(), r, Rect::from_min_max((a / z).to_pos2(), ((a + Vec2::new(s[2], s[3])) / z).to_pos2()), Color32::WHITE);
		}
	}
}

pub(super) fn show(c: &Card, ui: &mut egui::Ui, h: f32) {
	let (e, n, p, on) = (c.e, &c.n, c.p, c.on);
	let q = |v: u32| if on { v.to_string() } else { "?".to_string() };
	const GAP: f32 = 16.0;
	let width = ui.available_width();
	let stacked = width < STACKED;
	let side = portrait_side(width);
	let rx = if stacked { 0.0 } else { side + GAP };
	let rw = width - rx;
	let elements = [
		("Earth", [201, 138, 46]),
		("Water", [58, 127, 208]),
		("Fire", [208, 74, 58]),
		("Wind", [58, 163, 90]),
		("Time", [120, 110, 150]),
		("Space", [201, 169, 46]),
		("Mirage", [150, 150, 170]),
	];
	let shown = if e.tsm { 7 } else { 4 };
	let item_min = 60.0 + e.items.len().max(2) as f32 * 36.0;
	let min_height = (side + 276.0).max(50.0 + shown as f32 * 33.0 + 156.0 + item_min);
	let height = if stacked { min_height } else { min_height.max(h - 96.0) };
	let top = if stacked { height + GAP } else { 0.0 };
	let extra = ((height - min_height) * 0.22).round();
	let item_h = item_min + extra;
	let sep_h = 128.0 + extra;
	let item_y = top + height - item_h;
	let sep_y = item_y - GAP - sep_h;
	let bar_h = sep_y - top - GAP;
	let (area, _) = ui.allocate_exact_size(Vec2::new(width, top + height), Sense::hover());
	let d = Draw { pt: ui.painter().clone(), o: area.min, p, sheet: c.sheet };
	let art = c.sheet.is_some();

	let px = if stacked { (width - side) / 2.0 } else { 0.0 };
	let pr = d.rect(px, 0.0, side, side);
	match &c.portrait {
		Some(t) => {
			d.pt.image(t.id(), Rect::from_center_size(pr.center(), t.size_vec2() / ui.pixels_per_point()), UV_ALL, Color32::WHITE);
		}
		None => {
			d.pt.rect_filled(pr, 5, p.div);
		}
	}
	let half = (side - 10.0) / 2.0;
	let exp_col = if p.dark { Color32::from_rgb(214, 164, 219) } else { Color32::from_rgb(129, 71, 138) };
	for (i, (key, v, col, s)) in [("HP", n.hp, p.gold, [928.0, 439.0, 31.0, 20.0]), ("EXP", e.exp, exp_col, [962.0, 439.0, 42.0, 20.0])].into_iter().enumerate() {
		let x = px + i as f32 * (half + 10.0);
		d.panel(x, side + 12.0, half, 76.0);
		if art {
			d.sprite(s, d.rect(x + 10.0, side + 20.0, s[2], s[3]));
		} else {
			d.left(x + 12.0, side + 31.0, key, 14.0, col);
		}
		let t = q(v);
		let size = if text_w(ui, &t, f_semi(25.0)) > half - 20.0 { 16.0 } else { 25.0 };
		d.text(x + 12.0, side + 61.0, &t, f_semi(size), p.text, Align2::LEFT_CENTER);
	}
	let stat_y = side + 102.0;
	d.panel(px, stat_y, side, height - stat_y);
	let step = (height - stat_y - 12.0) / 5.0;
	for (i, (key, v)) in [("STR", n.str), ("DEF", n.def), ("ATS", n.ats), ("ADF", n.adf), ("SPD", n.spd)].into_iter().enumerate() {
		let y = stat_y + 6.0 + i as f32 * step;
		if i > 0 {
			d.pt.rect_filled(d.rect(px + 14.0, y, side - 28.0, 1.0), 0, p.div);
		}
		let mid = y + step / 2.0;
		d.sprite([927.0 + 32.0 * i as f32, 400.0, 32.0, 32.0], d.rect(px + 11.0, mid - 14.0, 28.0, 28.0));
		d.left(px + if art { 46.0 } else { 15.0 }, mid, key, 14.0, p.muted);
		d.right(px + side - 15.0, mid, &q(v), 18.0, p.text);
	}

	d.section(rx, top, rw, bar_h, "Elemental damage");
	if rw >= 380.0 {
		d.text(width - 14.0, top + 22.0, "100% = normal damage", f_body(13.0), p.muted, Align2::RIGHT_CENTER);
	}
	let bar_x = rx + if rw >= 400.0 { 162.0 } else if art { 56.0 } else { 107.0 };
	let bar_w = (width - bar_x - 80.0).max(1.0);
	let bar_step = (bar_h - 52.0) / shown as f32;
	for (i, ((name, [r, g, b]), &v)) in elements.iter().zip(&e.elems).take(shown).enumerate() {
		let y = top + 42.0 + (i as f32 + 0.5) * bar_step;
		d.sprite([672.0 + 32.0 * (i % 2) as f32, 400.0 + 32.0 * (i / 2) as f32, 32.0, 32.0], d.rect(rx + 12.0, y - 16.0, 32.0, 32.0));
		if !art || rw >= 400.0 {
			d.left(rx + if art { 50.0 } else { 14.0 }, y, name, if rw >= 370.0 { 14.0 } else { 12.0 }, p.text);
		}
		let bar = d.rect(bar_x, y - 4.0, bar_w, 8.0);
		let filled = d.rect(bar_x, y - 4.0, bar_w * v.clamp(0, 200) as f32 / 200.0, 8.0);
		if art {
			d.sprite([594.0, 406.0, 68.0, 4.0], bar);
		} else {
			d.pt.rect_filled(bar, 4, p.div);
		}
		if on && v > 0 {
			if art {
				d.sprite([594.0, [422.0, 439.0, 454.0, 471.0, 487.0, 503.0, 519.0][i], 68.0, 4.0], filled);
			} else {
				d.pt.rect_filled(filled, 4, Color32::from_rgb(*r, *g, *b));
			}
		}
		d.pt.rect_filled(d.rect(bar_x + bar_w / 2.0 - 1.0, y - 9.0, 2.0, 18.0), 1, p.muted);
		let col = match v {
			_ if !on || v == 100 => p.text,
			101.. => p.ok_strong,
			_ => p.warn,
		};
		d.right(width - 14.0, y, &if on { format!("{v}%") } else { "?".into() }, 17.0, col);
	}

	d.section(rx, sep_y, rw, sep_h, "Sepith gained");
	let cell = (rw - 28.0) / 4.0;
	let sep_step = (sep_h - 48.0) / 2.0;
	for (i, &v) in e.sepith.iter().enumerate() {
		let (x, y) = (rx + 14.0 + (i % 4) as f32 * cell, sep_y + 39.0 + ((i / 4) as f32 + 0.5) * sep_step);
		let name = elements.get(i).map_or("Sepith Mass", |x| x.0);
		if art {
			d.sprite([751.0 + 32.0 * (i % 4) as f32, 400.0 + 32.0 * (i / 4) as f32, 32.0, 32.0], d.rect(x, y - 16.0, 32.0, 32.0));
		} else if let Some(t) = c.atlas {
			d.pt.image(t.id(), d.rect(x, y - 15.0, 30.0, 30.0), atlas_uv(t, save::cells::SEPITH + i as u32), Color32::WHITE);
		}
		if cell >= 165.0 {
			d.left(x + 32.0, y, name, 13.0, p.muted);
		}
		d.right(x + cell - 12.0, y, &q(v), 17.0, if on && v == 0 { p.muted } else { p.text });
		ui.interact(d.rect(x, y - 16.0, cell, 32.0), ui.id().with(("crystal", i)), Sense::hover()).on_hover_text(name);
	}

	d.section(rx, item_y, rw, item_h, "Item drops");
	d.text(width - 14.0, item_y + 22.0, "Drop rate", f_body(13.0), p.muted, Align2::RIGHT_CENTER);
	if !on || e.items.is_empty() {
		d.left(rx + 14.0, item_y + 60.0, if on { "—" } else { "?" }, 16.0, p.text);
		return;
	}
	let item_step = (item_h - 48.0) / e.items.len().max(2) as f32;
	for (i, &(id, rate)) in e.items.iter().enumerate() {
		let y = item_y + 39.0 + (i as f32 + 0.5) * item_step;
		let item = c.items.iter().find(|it| it.id == id);
		if let (Some(t), Some(cell)) = (c.atlas, item.and_then(|it| it.icon)) {
			d.pt.image(t.id(), d.rect(rx + 10.0, y - 15.0, 30.0, 30.0), atlas_uv(t, cell), Color32::WHITE);
		}
		let name = item.map_or(format!("#{id}"), |it| it.en.clone());
		let r = d.rect(rx + 44.0, y - 15.0, rw - 104.0, 30.0);
		paint_text_clipped(ui, r, &name, f_body(15.0), p.text, Align2::LEFT_CENTER);
		if text_w(ui, &name, f_body(15.0)) > r.width() {
			ui.interact(r, ui.id().with(("loot", i)), Sense::hover()).on_hover_text(name);
		}
		d.right(width - 14.0, y, &format!("{rate}%"), 15.0, p.text);
	}
}

