//! Fishing tab (Daybreak II, Horizon), laid out like the game's notebook: the list on the left (its first row is the
//! overview page, Caught / Catch List), on the right that page or a fish card. Sheets, medal, rod, ribbons and pencil
//! portraits are the game's pictures (ui/fishnote.png), the fish are ui/fish.webp.
//!
//! Вкладка «Рыбалка» (Daybreak II, Horizon) — по блокноту игры: слева список (первой строкой общая страница — Caught /
//! Catch List), справа она же или карточка рыбы. Листы, медаль, удочка, ленты и карандашные портреты — рисунки игры
//! (ui/fishnote.png), рыбы — ui/fish.webp.

use super::*;

/// list row
///
/// строка списка
const ROW: f32 = 46.0;

/// Colours of the fishing panels on the notebook sheet: dark ink on the light sheet, light ink on the graphite one.
///
/// Цвета панелей рыбалки на листе книжки: светлый лист — тёмные чернила, графитовый — светлые.
struct FishCol {
	ink: Color32,
	muted: Color32,
	frame: Color32,
	grid: Color32,
	paper: Color32,
	field: Color32,
	sepith: Color32,
}

fn fish_col(p: &Pal) -> FishCol {
	if p.dark {
		FishCol { ink: Color32::from_rgb(240, 243, 248), muted: Color32::from_rgb(183, 193, 206), frame: Color32::from_rgb(112, 122, 136), grid: Color32::from_rgb(78, 83, 91), paper: Color32::from_rgb(49, 52, 57), field: Color32::from_rgb(50, 55, 63), sepith: Color32::from_rgb(45, 49, 55) }
	} else {
		FishCol { ink: Color32::from_rgb(32, 43, 55), muted: Color32::from_rgb(81, 91, 104), frame: Color32::from_rgb(144, 149, 159), grid: Color32::from_rgb(207, 212, 218), paper: Color32::from_rgb(245, 247, 249), field: Color32::from_rgb(250, 251, 252), sepith: Color32::from_rgb(218, 222, 227) }
	}
}

/// Lines under the headings of both pages of the spread `book` at the height `y` of the sheet `c`.
///
/// Черты под заголовками обеих страниц разворота `book` на высоте `y` листа `c`.
fn page_rules(ui: &egui::Ui, book: Rect, c: &Canvas, y: f32, col: Color32) {
	let (y, line) = (c.at(0.0, y).y, Stroke::new((1.5 * c.k).max(1.0), col));
	page_rule(ui, (book.min.x + PAGE_PAD, book.center().x - PAGE_PAD), y, line);
	page_rule(ui, (page_start(book.center().x, book.max.x), book.max.x - PAGE_PAD), y, line);
}

impl Canvas<'_> {
	/// squared paper: the sheet's fill and squares of 22 points in the theme's colours
	///
	/// бумага в клетку: заливка листа и клетки по 22 точки цветами темы
	fn grid(&self, x0: f32, y0: f32, x1: f32, y1: f32, col: &FishCol) {
		let r = self.rect(x0, y0, x1, y1);
		self.pt.rect_filled(r, 0, col.paper);
		let line = Stroke::new(self.k.max(0.65), col.grid);
		let mut x = x0 + 22.0;
		while x < x1 {
			self.pt.line_segment([self.at(x, y0), self.at(x, y1)], line);
			x += 22.0;
		}
		let mut y = y0 + 22.0;
		while y < y1 {
			self.pt.line_segment([self.at(x0, y), self.at(x1, y)], line);
			y += 22.0;
		}
		self.pt.rect_stroke(r, 0, Stroke::new((1.8 * self.k).max(1.0), col.frame), StrokeKind::Inside);
	}
	fn hline(&self, x0: f32, x1: f32, y: f32, col: Color32) {
		self.pt.line_segment([self.at(x0, y), self.at(x1, y)], Stroke::new((1.5 * self.k).max(1.0), col));
	}
	/// tackle bar: edges 1:1, the middle stretched
	///
	/// полоса снасти: края 1:1, середина растянута
	fn bar(&self, s: [f32; 4], x: f32, y: f32, w: f32, h: f32) {
		let e = if w < 200.0 { 50.0 } else { 70.0 };
		for (a, b, xa, xb) in [(s[0], s[0] + e, x, x + e), (s[0] + e, s[2] - e, x + e, x + w - e), (s[2] - e, s[2], x + w - e, x + w)] {
			self.img([a, s[1], b, s[3]], self.rect(xa, y, xb, y + h));
		}
	}
}

/// Page of the spread: the game's area x0…x1 (vertically centred at vc) in the middle of the left or right half of the sheet.
///
/// Страница разворота: место игры x0…x1 (по высоте — с серединой vc) по центру левой или правой половины листа.
#[allow(clippy::too_many_arguments)]
fn leaf<'a>(ui: &egui::Ui, book: Rect, tex: &'a egui::TextureHandle, right: bool, k: f32, x0: f32, x1: f32, vc: f32) -> Canvas<'a> {
	let center = book.center() + Vec2::new(if right { 1.0 } else { -1.0 } * book.width() / 4.0, 0.0);
	let o = center - Vec2::new((x0 + x1) / 2.0, vc) * k;
	Canvas { pt: ui.painter_at(book), tex, o, base: Pos2::ZERO, k }
}

/// What was changed on the tab in this frame.
///
/// Что изменили на вкладке за кадр.
enum Edit {
	Mark(usize, bool),
	RankA(usize, bool),
	Rec(usize, f32, u32, u16),
	Gear(usize, bool),
}

impl App {
	/// The tab exists only in games with a fishing notebook.
	///
	/// Вкладка есть только у игр с блокнотом рыбалки.
	pub(super) fn has_fishing(&self) -> bool {
		save::fishing(self.g).is_some() && !self.fish.is_empty()
	}

	pub(super) fn fishing(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
		let Some(f) = save::fishing(self.g) else { return };
		let (g, p) = (self.g, self.pal);
		let icons = self.icons(ctx);
		let note = self.art(ctx, "ui:fishnote.png");
		let theme = if self.pal.dark { "graphite" } else { "light" };
		let sheet = self.art(ctx, &format!("fsh:sheet-{theme}.webp"));
		let book_tex = self.nb(ctx, &format!("book-{theme}"));
		let pic = |i: usize| self.pics.pack(ctx, &format!("{}/ui/fish/{i}.webp", g.dir), FACE_TEX, premultiplied);
		let Some(d) = self.data.as_ref() else { return };
		let n = self.fish.len();
		self.fish_sel = self.fish_sel.min(n);
		let counts = save::fish_counts(g, f, d, &self.fish);
		let mut edits: Vec<Edit> = Vec::new();
		let mut sel = self.fish_sel;
		ui.horizontal(|ui| {
			ui.label(egui::RichText::new(format!("Types of Fish Caught  {} / {n}", counts[0])).font(f_semi(14.0)).color(p.text));
			ui.add_space(16.0);
			ui.label(egui::RichText::new(format!("Rank A  {} / {n}", counts[1])).font(f_semi(14.0)).color(p.text));
			ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
				if small_button(ui, &p, "Clear all", None, 28.0, true, p.muted).clicked() {
					edits.extend((0..n).map(|i| Edit::Mark(i, false)));
				}
				if small_button(ui, &p, "Catch all", None, 28.0, true, p.text).on_hover_text("Caught once, rank A. Higher existing values stay.").clicked() {
					edits.extend((0..n).map(|i| Edit::Mark(i, true)));
				}
			});
		});
		ui.add_space(6.0);
		let h = ui.available_height();
		let name = |id: usize| self.items.iter().find(|it| it.id == id).map_or(format!("#{id}"), |it| it.en.clone());
		ui.horizontal_top(|ui| {
			ui.allocate_ui_with_layout(Vec2::new(290.0, h), egui::Layout::top_down(egui::Align::Min), |ui| {
				egui::Frame::new().fill(p.surface).corner_radius(5).inner_margin(egui::Margin::same(8)).show(ui, |ui| {
					ui.set_min_size(Vec2::new(274.0, h - 16.0));
					egui::ScrollArea::vertical().id_salt("flist").auto_shrink([false, false]).show(ui, |ui| {
						ui.spacing_mut().item_spacing.y = 4.0;
						let (r, resp) = list_row(ui, &p, ROW - 4.0, sel == 0);
						ui.painter().text(r.center(), Align2::CENTER_CENTER, f.first, f_semi(16.0), p.text);
						if resp.clicked() {
							sel = 0;
						}
						for (i, x) in self.fish.iter().enumerate() {
							let (rec, cnt, _) = save::fish_rec(f, d, i);
							ui.horizontal(|ui| {
								ui.set_height(ROW);
								let st = if cnt == 0 { 0 } else if x.is_a(rec, cnt) { 2 } else { 1 };
								let tip = match st {
									2 => "Caught, rank A — click to remove",
									1 => "Caught without rank A — click: rank A",
									_ => "Not caught — click: caught once, rank A",
								};
								if tick(ui, st).on_hover_text(tip).clicked() {
									edits.push(Edit::Mark(i, st != 2));
								}
								let (r, resp) = list_row(ui, &p, ROW, sel == i + 1);
								let fr = Rect::from_min_size(r.min + Vec2::new(4.0, 4.0), Vec2::new(84.0, ROW - 8.0));
								ui.painter().rect_filled(fr, 5, fish_tile(&p, cnt > 0));
								if ui.is_rect_visible(fr)
									&& let Some(t) = pic(i)
								{
									let q = fr.shrink2(Vec2::new(4.0, 2.0));
									let z = Vec2::new(512.0, 288.0);
									let z = z * (q.width() / z.x).min(q.height() / z.y);
									ui.painter().image(t.id(), Rect::from_center_size(q.center(), z), UV_ALL, if cnt > 0 { Color32::WHITE } else { Color32::from_white_alpha(150) });
								}
								let x0 = fr.max.x + 10.0;
								let nm = name(x.item);
								let w = ui.painter().layout_no_wrap(nm.clone(), f_body(15.0), p.text).size().x;
								let size = 15.0 * ((r.max.x - 8.0 - x0) / w.max(1.0)).min(1.0);
								ui.painter().text(Pos2::new(x0, r.center().y), Align2::LEFT_CENTER, nm, f_body(size), if cnt > 0 { p.text } else { p.muted });
								if resp.clicked() {
									sel = i + 1;
								}
							});
						}
					}).middle_scroll(ui);
				});
			});
			let (area, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), h), Sense::hover());
			ui.painter().rect_filled(area, 5, p.surface);
			let Some(tex) = &note else {
				ui.painter().text(area.center(), Align2::CENTER_CENTER, "No notebook pictures (data.dat)", f_body(14.0), p.muted);
				return;
			};
			let sheet = sheet.as_ref().unwrap_or(tex);
			if sel == 0 {
				self.fish_page(ui, area, sheet, &book_tex, f, d, counts, &mut sel, &mut edits);
			} else {
				let i = sel - 1;
				self.fish_card(ui, area, sheet, tex, &book_tex, pic(i).as_ref(), &icons, f, d, i, &mut edits);
			}
		});
		self.fish_sel = sel;
		if edits.is_empty() {
			return;
		}
		let d = self.data.as_mut().unwrap();
		let before: Vec<u8> = self.achs.iter().map(|a| save::ach_state(g, d, a.id)).collect();
		for e in edits {
			match e {
				Edit::Mark(i, on) => save::mark_fish(f, d, i, &self.fish[i], on),
				Edit::RankA(i, on) => save::set_rank_a(f, d, i, &self.fish[i], on),
				Edit::Rec(i, rec, cnt, who) => save::set_fish(f, d, i, rec, cnt, who),
				Edit::Gear(id, on) => save::set_item_count(g, d, id, u32::from(on)),
			}
		}
		save::sync_fish(g, f, d, &self.fish, &self.achs, counts);
		let c = save::fish_counts(g, f, d, &self.fish);
		let got = self.achs.iter().zip(&before).filter(|(a, b)| **b == 0 && save::ach_state(g, d, a.id) == 1).count();
		self.status = if got > 0 { format!("Fish types: {}, rank A: {}; achievements completed: {got} — claim the rewards in game", c[0], c[1]) } else { format!("Fish types: {}, rank A: {}", c[0], c[1]) };
	}

	/// Overview page: Fishing Data and the list of fish with rank A on the notebook spread: data and gear on the left, squared paper
	/// with the list on the right. `tex` is the theme's panel sheet (laid out like the game's sheet).
	///
	/// Общая страница: Fishing Data и список рыб с рангом A — на развороте записной книжки: слева данные и
	/// снасти, справа клетчатый лист со списком. `tex` — лист панелей темы (раскладка — как у листа игры).
	#[allow(clippy::too_many_arguments)]
	fn fish_page(&self, ui: &mut egui::Ui, area: Rect, tex: &egui::TextureHandle, book_tex: &Option<egui::TextureHandle>, f: &save::Fishing, d: &[u8], counts: [u32; 3], sel: &mut usize, edits: &mut Vec<Edit>) {
		let g = self.g;
		let col = fish_col(&self.pal);
		let book = area.shrink(4.0);
		notebook::book_paper(ui, book, book_tex, &self.pal);
		let k = ((book.width() / 2.0 - 28.0) / 595.0).min((book.height() - 32.0) / 792.0).max(0.01);
		let vc = (171.0 + 963.0) / 2.0;
		let left = leaf(ui, book, tex, false, k, 541.0, 1136.0, vc);
		let right = leaf(ui, book, tex, true, k, 1172.0, 1767.0, vc);
		let name = |id: usize| self.items.iter().find(|it| it.id == id).map_or(format!("#{id}"), |it| it.en.clone());
		left.piece([322.0, 4.0, 480.0, 32.0], 557.0, 171.0);
		page_rules(ui, book, &left, 201.0, col.frame);
		left.piece([8.0, 124.0, 572.0, 292.0], 543.0, 213.0);
		let n = self.fish.len();
		for (y, v) in [(275.0, counts[0]), (325.0, counts[1])] {
			left.text(968.0, y, Align2::CENTER_CENTER, &if f.of_total && v as usize == n { format!("{v} / {n}") } else { v.to_string() }, 24.0, col.ink, true);
		}
		left.piece([12.0, 326.0, 516.0, 588.0], 583.0, 389.0);
		let owned = |id: usize| save::item_count(g, d, id) > 0;
		let gear: Vec<usize> = f.gear.iter().flat_map(|x| x.1.iter().copied()).collect();
		let lv = if f.by_level { gear.iter().rposition(|&id| owned(id)).map_or(0, |x| x + 1) } else { gear.iter().filter(|&&id| owned(id)).count() };
		let blue = if self.pal.dark { Color32::from_rgb(159, 205, 255) } else { Color32::from_rgb(0, 74, 170) };
		left.text(1042.0, 421.0, Align2::CENTER_CENTER, &if lv == gear.len() { "MAX".to_string() } else { lv.to_string() }, 32.0, blue, true);
		let mut slot = |ui: &egui::Ui, id: usize, x: f32, y: f32, w: f32, dark: bool, label: &str| {
			let on = owned(id);
			let src = if !on { 6.0 } else if dark { 102.0 } else { 54.0 };
			left.bar([598.0, src, 844.0, src + 36.0], x, y, w, 33.0);
			let r = left.rect(x, y, x + w, y + 33.0);
			left.check(left.rect(x + 10.0, y + 8.0, x + 27.0, y + 25.0), on);
			let mut inset = 34.0;
			if !label.is_empty() {
				left.text(x + 36.0, y + 17.0, Align2::LEFT_CENTER, label, 14.0, Color32::WHITE, true);
				inset = 84.0;
			}
			left.fit(x + (w + inset) / 2.0 - 4.0, y + 16.5, Align2::CENTER_CENTER, &name(id), 20.0, w - inset - 14.0, Color32::WHITE, false);
			let resp = ui.interact(r, ui.id().with(("gear", id)), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
			let tip = self.items.iter().find(|it| it.id == id).map(|it| it.desc_en.replace("\\n", "\n")).unwrap_or_default();
			if resp.on_hover_text(tip).clicked() {
				edits.push(Edit::Gear(id, !on));
			}
		};
		if f.by_level {
			left.piece([597.0, 152.0, 620.0, 170.0], 583.0, 656.0);
			left.text(606.0, 666.0, Align2::LEFT_CENTER, f.gear[0].0, 15.0, col.muted, true);
			left.hline(668.0, 1086.0, 667.0, col.frame);
			for (n, &id) in f.gear[0].1.iter().enumerate() {
				slot(ui, id, 584.0, 697.0 + n as f32 * 41.0, 495.0, true, &format!("Lv. {}", n + 1));
			}
		} else {
			for (n, (title, ids)) in f.gear.iter().enumerate() {
				let y = 666.0 + n as f32 * 62.0;
				left.piece([597.0, 152.0, 620.0, 170.0], 583.0, y - 9.0);
				left.text(606.0, y, Align2::LEFT_CENTER, title, 15.0, col.muted, true);
				left.hline(668.0, 1086.0, y, col.frame);
				let w = (495.0 - 9.0 * (ids.len() - 1) as f32) / ids.len() as f32;
				for (k, &id) in ids.iter().enumerate() {
					slot(ui, id, 584.0 + k as f32 * (w + 9.0), y + 12.0, w, n + 1 < f.gear.len() && k + 1 < ids.len(), "");
				}
			}
		}
		right.piece([322.0, 66.0, 480.0, 94.0], 1186.0, 215.0);
		right.grid(1186.0, 249.0, 1749.0, 963.0, &col);
		right.piece([325.0, 98.0, 480.0, 124.0], 1294.0, 254.0);
		right.piece([325.0, 98.0, 480.0, 124.0], 1562.0, 254.0);
		let caught: Vec<usize> = (0..n).filter(|&i| save::fish_rec(f, d, i).1 > 0).collect();
		for (pos, &i) in caught.iter().enumerate() {
			let x = &self.fish[i];
			let (rec, cnt, _) = save::fish_rec(f, d, i);
			let (a, b) = (1199.0 + (pos % 2) as f32 * 268.0, 285.0 + (pos / 2) as f32 * 48.0);
			right.piece([695.0, 227.0, 953.0, 269.0], a, b);
			right.fit(a + 30.0, b + 21.0, Align2::LEFT_CENTER, &name(x.item), 20.0, 182.0, col.ink, false);
			let is_a = x.is_a(rec, cnt);
			right.check(right.rect(a + 220.0, b + 13.0, a + 238.0, b + 31.0), is_a);
			let resp = ui.interact(right.rect(a, b, a + 212.0, b + 42.0), ui.id().with(("ribbon", i)), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
			if resp.clicked() {
				*sel = i + 1;
			}
			let resp = ui.interact(right.rect(a + 212.0, b, a + 246.0, b + 42.0), ui.id().with(("ribbon_a", i)), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
			let tip = if is_a { "Rank A — click: record just below rank A" } else { "Click — record at the rank A minimum" };
			if resp.on_hover_text(tip).clicked() {
				edits.push(Edit::RankA(i, !is_a));
			}
		}
	}

	/// Fish card on the notebook spread: squared paper with the fish, record, record holder and details on the left, ranks with rewards
	/// on the right. `tex` is the theme's panel sheet, `portraits` is the game's sheet with the pencil portraits of the record holders.
	///
	/// Карточка рыбы на развороте книжки: слева клетчатый лист с рыбой, рекордом и рекордсменом и сведения,
	/// справа ранги с наградами. `tex` — лист панелей темы, `portraits` — лист игры с карандашными портретами рекордсменов.
	#[allow(clippy::too_many_arguments)]
	fn fish_card(&self, ui: &mut egui::Ui, area: Rect, tex: &egui::TextureHandle, portraits: &egui::TextureHandle, book_tex: &Option<egui::TextureHandle>, pic: Option<&egui::TextureHandle>, icons: &Option<egui::TextureHandle>, f: &save::Fishing, d: &[u8], i: usize, edits: &mut Vec<Edit>) {
		let p = self.pal;
		let col = fish_col(&p);
		let book = area.shrink(4.0);
		notebook::book_paper(ui, book, book_tex, &p);
		let x = &self.fish[i];
		let (rec, cnt, who) = save::fish_rec(f, d, i);
		let k = ((book.width() / 2.0 - 28.0) / 630.0).min((book.height() - 32.0) / 874.0).max(0.01);
		let vc = (-32.0 + 837.0) / 2.0;
		let c = leaf(ui, book, tex, false, k, 36.0, 655.0, vc);
		let rewards = leaf(ui, book, tex, true, k, 700.0, 1330.0, vc);
		c.piece([322.0, 34.0, 480.0, 61.0], 36.0, -32.0);
		page_rules(ui, book, &c, 4.0, col.frame);
		let item = |id: usize| self.items.iter().find(|it| it.id == id);
		let name = item(x.item).map_or(format!("#{}", x.item), |it| it.en.clone());
		let q = Canvas { pt: ui.painter_at(book), tex, o: c.at(36.0, 28.0), base: Pos2::ZERO, k: k * 1.1 };
		q.grid(0.0, 0.0, 563.0, 502.0, &col);
		q.piece([1285.0, 533.0, 1816.0, 986.0], 9.0, 22.0);
		q.fit(46.0, 52.0, Align2::LEFT_CENTER, &name, 34.0, 400.0, Color32::WHITE, true);
		if let Some(t) = pic {
			let z = Vec2::new(512.0, 288.0) * (460.0 / 512.0) * q.k;
			q.pt.image(t.id(), Rect::from_center_size(q.at(285.0, 208.0), z), UV_ALL, if cnt > 0 { Color32::WHITE } else { Color32::from_black_alpha(150) });
		}
		let (mut new_rec, mut new_cnt, mut new_who) = (rec, cnt, who);
		let field = |ui: &mut egui::Ui, r: Rect, dv: egui::DragValue<'_>| {
			let mut ch = ui.new_child(egui::UiBuilder::new().max_rect(r));
			let v = ch.visuals_mut();
			v.override_text_color = Some(col.ink);
			v.extreme_bg_color = col.field;
			for w in [&mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active] {
				w.weak_bg_fill = col.field;
				w.bg_fill = col.field;
				w.bg_stroke = Stroke::new(1.0_f32, col.frame);
			}
			ch.style_mut().override_font_id = Some(f_semi(20.0 * k * 1.1));
			ch.spacing_mut().interact_size = Vec2::ZERO;
			ch.spacing_mut().button_padding = Vec2::new(4.0 * k, 0.0);
			ch.add_sized(r.size(), dv.speed(0.0)).on_hover_cursor(egui::CursorIcon::Text)
		};
		q.text(46.0, 407.0, Align2::LEFT_CENTER, "Caught:", 23.0, col.ink, false);
		field(ui, q.rect(142.0, 391.0, 232.0, 423.0), egui::DragValue::new(&mut new_cnt).range(0..=9999).speed(0.0));
		q.text(46.0, 446.0, Align2::LEFT_CENTER, "Record:", 23.0, col.ink, false);
		field(ui, q.rect(142.0, 430.0, 232.0, 462.0), egui::DragValue::new(&mut new_rec).clamp_existing_to_range(false).range(if cnt > 0 { x.min } else { 0.0 }..=x.max).speed(0.0).fixed_decimals(1));
		if !f.of_total {
			q.text(242.0, 407.0, Align2::LEFT_CENTER, "x", 21.0, col.ink, false);
		}
		q.text(242.0, 446.0, Align2::LEFT_CENTER, "rege", 21.0, col.ink, false);
		let pz = portraits.size_vec2();
		let stamp = |pt: &egui::Painter, r: Rect, s: u32| {
			let (u, v) = (22.0 + (s % 9) as f32 * 112.0, 1028.0 + (s / 9) as f32 * 112.0);
			pt.rect_filled(r, 1, Color32::from_rgb(236, 233, 223));
			pt.image(portraits.id(), r, Rect::from_min_max(Pos2::new(u / pz.x, v / pz.y), Pos2::new((u + 102.0) / pz.x, (v + 100.0) / pz.y)), Color32::WHITE);
		};
		q.img([529.0, 631.0, 650.0, 645.0], q.rect(291.0, 436.0, 412.0, 450.0));
		let fr = q.rect(420.0, 356.0, 516.0, 450.0);
		if cnt > 0 {
			match f.faces.iter().find(|x| x.0 == who) {
				Some(x) => stamp(&q.pt, fr, x.1),
				None => q.text(468.0, 403.0, Align2::CENTER_CENTER, &format!("#{who}"), 22.0, col.muted, true),
			}
			let pop = ui.id().with("holder");
			let resp = ui.interact(fr.expand2(Vec2::new(14.0 * k, 0.0)), ui.id().with(("holder_btn", i)), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
			let a = q.at(522.0, 403.0);
			q.pt.add(egui::Shape::convex_polygon(vec![a, a + Vec2::new(14.0, 0.0) * k, a + Vec2::new(7.0, 10.0) * k], col.muted, Stroke::NONE));
			let who_name = f.faces.iter().find(|x| x.0 == who).map_or(format!("#{who}"), |x| x.2.to_string());
			let resp = resp.on_hover_text(format!("{who_name}. Click to pick the record holder"));
			if resp.clicked() {
				ui.memory_mut(|m| m.toggle_popup(pop));
			}
			egui::popup_below_widget(ui, pop, &resp, egui::PopupCloseBehavior::CloseOnClick, |ui| {
				ui.set_min_width(6.0 * 62.0);
				for row in f.faces.chunks(6) {
					ui.horizontal(|ui| {
						for x in row {
							let (r, b) = ui.allocate_exact_size(Vec2::splat(56.0), Sense::click());
							ui.painter().rect(r, 5, col.field, Stroke::new(2.0_f32, if x.0 == who { p.accent } else { col.muted }), StrokeKind::Inside);
							stamp(ui.painter(), r.shrink(3.0), x.1);
							if b.on_hover_text(x.2).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
								new_who = x.0;
							}
						}
					});
				}
			});
		}
		if (new_rec, new_cnt, new_who) != (rec, cnt, who) {
			if new_cnt == cnt && new_rec > 0.0 {
				new_cnt = new_cnt.max(1);
			}
			if new_cnt > 0 {
				new_rec = new_rec.clamp(x.min, x.max.max(rec));
			}
			edits.push(Edit::Rec(i, new_rec, new_cnt, new_who));
		}
		let y = 606.0;
		c.img([17.0, 770.0, 579.0, 983.0], c.rect(36.0, y + 7.0, 655.0, y + 220.0));
		let wrap = |size: f32| -> Vec<String> { c.pt.layout(x.desc.clone(), f_body(size * k), col.ink, 615.0 * k).rows.iter().map(|r| r.glyphs.iter().map(|g| g.chr).collect()).collect() };
		let mut size = 22.0;
		let mut rows = wrap(size);
		while rows.len() > 6 && size > 12.0 {
			size -= 1.0;
			rows = wrap(size);
		}
		for (n, line) in rows.iter().enumerate() {
			c.text(38.0, y + 41.0 + 32.0 * n as f32, Align2::LEFT_CENTER, line, size, col.ink, false);
		}
		for (n, (letter, lo, hi)) in x.ranks().into_iter().enumerate() {
			let z = 1.12;
			let (x3, y3) = (700.0, 20.0 + n as f32 * 278.0);
			let (w, h) = (563.0 * z, 233.0 * z);
			let src = [290.0, 530.0, 770.0][n];
			rewards.img([695.0, src, 1258.0, src + 233.0], rewards.rect(x3, y3, x3 + w, y3 + h));
			if n == 0 {
				let on = x.is_a(rec, cnt);
				let r = rewards.rect(x3 + 18.0, y3 + 22.0, x3 + 40.0, y3 + 44.0);
				rewards.check(r, on);
				let resp = ui.interact(r.expand(6.0 * k), ui.id().with(("rank_a", i)), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
				if resp.on_hover_text("The game derives rank A from the record: the tick sets the record to the minimum").clicked() {
					edits.push(Edit::RankA(i, !on));
				}
			}
			rewards.img([7.0, 681.0, 84.0, 698.0], rewards.rect(x3 + 56.0, y3 + 31.0, x3 + 130.0, y3 + 47.0));
			let lx = [111.0, 161.0, 211.0][n];
			rewards.img([lx, 606.0, lx + 45.0, 658.0], rewards.rect(x3 + 135.0, y3 + 5.0, x3 + 180.0, y3 + 57.0));
			let len = hi.map_or(format!("Length: {lo:.1} rege and up"), |hi| format!("Length: {lo:.1} ~ {hi:.1} rege"));
			rewards.text(x3 + 206.0, y3 + 38.0, Align2::LEFT_CENTER, &len, 22.0, Color32::WHITE, true);
			let it = item(x.items[n]);
			if !x.has_rank(n, rec, cnt) {
				rewards.img([546.0, 656.0, 622.0, 734.0], rewards.rect(x3 + 66.0, y3 + 116.0, x3 + 151.0, y3 + 203.0));
				rewards.text(x3 + 152.0, y3 + 159.0, Align2::LEFT_CENTER, &format!("Catch a Rank {letter} Fish"), 25.0, col.ink, true);
				let tip = format!("{}  x {}", it.map_or(format!("#{}", x.items[n]), |it| it.en.clone()), x.counts[n]);
				ui.interact(rewards.rect(x3, y3 + 70.0, x3 + w, y3 + h), ui.id().with(("rank_lock", i, n)), Sense::hover()).on_hover_text(tip);
				continue;
			}
			rewards.img([8.0, 730.0, 116.0, 744.0], rewards.rect(x3 + 24.0, y3 + 107.0, x3 + 152.0, y3 + 123.0));
			if let (Some(t), Some(cell)) = (icons, it.and_then(|it| it.icon)) {
				rewards.pt.image(t.id(), Rect::from_center_size(rewards.at(x3 + 176.0, y3 + 94.0), Vec2::splat(38.0 * k)), atlas_uv(t, cell), Color32::WHITE);
			}
			rewards.fit(x3 + 202.0, y3 + 94.0, Align2::LEFT_CENTER, &it.map_or(format!("#{}", x.items[n]), |it| it.en.clone()), 25.0, 330.0, col.ink, true);
			rewards.text(x3 + w - 40.0, y3 + 94.0, Align2::RIGHT_CENTER, &format!("x  {}", x.counts[n]), 25.0, col.ink, true);
			rewards.img([7.0, 745.0, 531.0, 749.0], rewards.rect(x3 + 20.0, y3 + 126.0, x3 + w - 24.0, y3 + 130.0));
			rewards.pt.rect_filled(rewards.rect(x3 + 20.0, y3 + 138.0, x3 + w - 22.0, y3 + 248.0), 6.0 * k, col.sepith);
			for (j, &v) in x.sepith[n].iter().enumerate() {
				let (a, b) = (x3 + 52.0 + (j % 4) as f32 * 146.0, y3 + 166.0 + (j / 4) as f32 * 52.0);
				let c2 = if v > 0 { col.ink } else { col.muted };
				if let Some(t) = icons {
					rewards.pt.image(t.id(), Rect::from_center_size(rewards.at(a, b), Vec2::splat(36.0 * k)), atlas_uv(t, save::cells::SEPITH + j as u32), if v > 0 { Color32::WHITE } else { Color32::from_white_alpha(140) });
				}
				rewards.text(a + 24.0, b, Align2::LEFT_CENTER, "×", 20.0, c2, false);
				rewards.text(a + 96.0, b, Align2::RIGHT_CENTER, &v.to_string(), 22.0, c2, true);
			}
		}
	}
}

