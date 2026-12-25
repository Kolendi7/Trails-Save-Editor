//! Fishing tab, the game's Fishing Note: the list on the left, the fish card on the right, both pages of the game on one whole notebook
//! sheet, the fish are fish\N.webp in the game's size. In Azure the first row is the TOP page with the fishing duel medals (the
//! medals are from fishnote.png); its summary is on the General tab too.
//!
//! Вкладка «Рыбалка» — Fishing Note игры: слева список, справа карточка рыбы — обе страницы игры вместе на одном цельном листе
//! блокнота, рыбы — fish\N.webp в размере игры. У Azure первой строкой страница TOP с медалями рыбацких дуэлей (медали — из
//! fishnote.png); её сводка — и во вкладке «Общее».

use super::*;

/// list row
///
/// строка списка
const ROW: f32 = 46.0;
/// TOP page: the frame with the sheet and the sheet inside it
///
/// страница TOP: рамка с листом и лист внутри неё
const BOOK: Vec2 = Vec2::new(736.0, 502.0);
const PAGE: Vec2 = Vec2::new(19.0, 19.0);

/// What was changed on the tab in this frame.
///
/// Что изменили на вкладке за кадр.
enum Edit {
	Mark(usize, bool),
	Record(usize, u32),
	Caught(usize, u32),
	Medal(usize, bool),
}

/// Colours of the fish sheet: ink, pale ink (not recorded yet), lines, frames, number fields.
///
/// Цвета листа рыбы: чернила, бледные (ещё не записанное), линии, рамки, поля чисел.
struct Paper {
	ink: Color32,
	pale: Color32,
	rule: Color32,
	fill: Color32,
	field: Color32,
}

fn colors(dark: bool) -> Paper {
	let c = Color32::from_rgb;
	if dark {
		Paper { ink: c(222, 224, 226), pale: c(156, 159, 165), rule: c(67, 69, 74), fill: c(49, 51, 55), field: c(41, 43, 46) }
	} else {
		Paper { ink: c(42, 45, 50), pale: c(110, 114, 121), rule: c(203, 207, 212), fill: c(239, 241, 244), field: c(252, 253, 254) }
	}
}

/// A whole notebook sheet in `r`, `size` sheet points: the right half of the spread without stretching (the shadow at the spine keeps its width), the rest to the right is clean paper.
///
/// Цельный лист блокнота в `r`, размером `size` точек листа: правая половина разворота без растяжения (тень у корешка — прежней
/// ширины), поле правее неё — чистая бумага.
fn leaf(ui: &egui::Ui, pages: &egui::TextureHandle, r: Rect, size: Vec2, radius: u8) {
	let z = pages.size_vec2();
	let half = z.x / 2.0;
	let seen = size.x.min(half);
	let y = ((z.y - size.y) / 2.0).floor();
	let uv = |x0: f32, x1: f32| Rect::from_min_max(Pos2::new(x0 / z.x, y / z.y), Pos2::new(x1 / z.x, (y + size.y) / z.y));
	let part = |uv: Rect, r: Rect, c: egui::CornerRadius| egui::Image::new(pages).uv(uv).corner_radius(c).paint_at(ui, r);
	let all = egui::CornerRadius::same(radius);
	if size.x <= half {
		return part(uv(half, half + seen), r, all);
	}
	let x = ui.painter().round_to_pixel_center(r.min.x + r.width() * seen / size.x) - 0.5 / ui.pixels_per_point();
	part(uv(half, z.x), Rect::from_min_max(r.min, Pos2::new(x, r.max.y)), egui::CornerRadius { ne: 0, se: 0, ..all });
	part(uv(z.x - 1.5, z.x - 1.5), Rect::from_min_max(Pos2::new(x, r.min.y), r.max), egui::CornerRadius { nw: 0, sw: 0, ..all });
}

impl App {
	pub(super) fn fish_tex(&mut self, ctx: &egui::Context, file: &str) -> Option<egui::TextureHandle> {
		let name = format!("{}/{file}", self.g.dir);
		if let Some(t) = self.art_tex.get(&name) {
			return t.clone();
		}
		let t = image::load_from_memory(&self.table(file)).ok().map(|img| ctx.load_texture(&name, premultiplied(&img.to_rgba8()), FACE_TEX));
		self.art_tex.insert(name, t.clone());
		t
	}

	fn fish_item(&self, id: u32) -> String {
		match id {
			990..=996 => format!("{} Sepith", SEPITH[id as usize - 990]),
			997 => "All Types of Sepith".into(),
			_ => self.item_of.get(&id).map_or(format!("#{id}"), |&k| self.items[k].name.clone()),
		}
	}

	pub(super) fn fishing(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
		let (g, p) = (self.g, self.pal);
		if self.fish.is_empty() {
			ui.label(egui::RichText::new("No fish list for this game in data.dat next to the program.").font(f_body(13.0)).color(p.muted));
			return;
		}
		let note = self.fish_tex(ctx, "fishnote.png");
		let pages = self.pages_tex(ctx);
		let stamp = self.nb_tex(ctx, "fishing-stamp");
		let icons = self.icons(ctx);
		let pic = |i: usize| self.pics.pack(ctx, &format!("{}/fish/{i}.webp", g.dir), FACE_TEX, premultiplied);
		let Some(d) = self.data.as_ref() else { return };
		let n = self.fish.len();
		let top = usize::from(!fish::medals(g).is_empty());
		let (types, times) = fish::counts(g, d, &self.fish);
		let mut edits: Vec<Edit> = Vec::new();
		let mut sel = self.fish_sel.min(n + top - 1);
		ui.horizontal(|ui| {
			ui.label(egui::RichText::new(format!("{}  {types} / {n}", "Types Caught")).font(f_semi(14.0)).color(p.text));
			ui.add_space(16.0);
			ui.label(egui::RichText::new(format!("{}  {times}", "Times Caught")).font(f_semi(14.0)).color(p.text));
			ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
				if small_button(ui, &p, "Clear all", None, 28.0, true, p.muted).clicked() {
					edits.extend((0..n).map(|i| Edit::Mark(i, false)));
				}
				if small_button(ui, &p, "Catch all", None, 28.0, true, p.text).on_hover_text("Caught once at the smallest size; locations, bait and items revealed. Higher existing values stay.").clicked() {
					edits.extend((0..n).map(|i| Edit::Mark(i, true)));
				}
			});
		});
		ui.add_space(6.0);
		let h = ui.available_height();
		ui.horizontal_top(|ui| {
			ui.allocate_ui_with_layout(Vec2::new(290.0, h), egui::Layout::top_down(egui::Align::Min), |ui| {
				egui::Frame::new().fill(p.surface).corner_radius(5).inner_margin(egui::Margin::same(8)).show(ui, |ui| {
					ui.set_min_size(Vec2::new(274.0, h - 16.0));
					egui::ScrollArea::vertical().id_salt(("flist", g.dir)).auto_shrink([false, false]).show(ui, |ui| {
						ui.spacing_mut().item_spacing.y = 4.0;
						if top == 1 {
							let (r, resp) = list_row(ui, &p, ROW - 4.0, sel == 0);
							ui.painter().text(r.center(), Align2::CENTER_CENTER, "TOP", f_semi(16.0), p.text);
							if resp.clicked() {
								sel = 0;
							}
						}
						for (i, x) in self.fish.iter().enumerate() {
							let on = fish::rec(g, d, x).caught > 0;
							ui.horizontal(|ui| {
								ui.set_height(ROW);
								let tip = if on { "Caught — click to remove" } else { "Not caught — click: caught once, everything revealed" };
								if tick(ui, if on { 2 } else { 0 }).on_hover_text(tip).clicked() {
									edits.push(Edit::Mark(i, !on));
								}
								let (r, resp) = list_row(ui, &p, ROW, sel == i + top);
								let fr = Rect::from_min_size(r.min + Vec2::new(4.0, 4.0), Vec2::new(84.0, ROW - 8.0));
								ui.painter().rect_filled(fr, 5, fish_tile(&p, on));
								if ui.is_rect_visible(fr)
									&& let Some(t) = pic(x.idx)
								{
									let q = fr.shrink2(Vec2::new(4.0, 2.0));
									let z = t.size_vec2();
									let z = z * (q.width() / z.x).min(q.height() / z.y);
									ui.painter().image(t.id(), Rect::from_center_size(q.center(), z), UV_ALL, if on { Color32::WHITE } else { Color32::from_white_alpha(150) });
								}
								let x0 = fr.max.x + 10.0;
								let nm = self.fish_item(x.item);
								let w = ui.painter().layout_no_wrap(nm.clone(), f_body(15.0), p.text).size().x;
								let size = 15.0 * ((r.max.x - 8.0 - x0) / w.max(1.0)).min(1.0);
								ui.painter().text(Pos2::new(x0, r.center().y), Align2::LEFT_CENTER, nm, f_body(size), if on { p.text } else { p.muted });
								if resp.clicked() {
									sel = i + top;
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
			if sel >= top {
				let k = (area.width() / 1100.0).min(area.height() / 680.0);
				let size = Vec2::new((area.width() / k).min(1260.0), (area.height() / k).min(750.0));
				let page = Rect::from_center_size(area.center(), size * k);
				if let Some(t) = &pages {
					leaf(ui, t, page, size.round(), 0);
				}
				let i = sel - top;
				let c = Canvas { pt: ui.painter_at(page), tex, o: page.min, base: Pos2::ZERO, k };
				self.fish_card(ui, &c, size, icons.as_ref(), pic(self.fish[i].idx).as_ref(), d, i, &mut edits);
				return;
			}
			let k = (area.width() / BOOK.x).min(area.height() / BOOK.y);
			let book = Rect::from_center_size(area.center(), BOOK * k);
			let sheet = book.shrink(8.0 * k);
			ui.painter().rect_filled(sheet, 5, p.bg);
			if let Some(t) = &pages {
				leaf(ui, t, sheet, BOOK - Vec2::splat(16.0), 5);
			}
			ui.painter().rect_stroke(sheet, 5, Stroke::new(1.0_f32, p.div), StrokeKind::Inside);
			let c = Canvas { pt: ui.painter_at(book), tex, o: book.min + PAGE * k, base: Pos2::ZERO, k: k * 699.0 / 692.0 };
			for (n, on) in summary(ui, &c, &p, g, d, (types, times), stamp.as_ref(), &self.items, &self.item_of) {
				edits.push(Edit::Medal(n, on));
			}
		});
		self.fish_sel = sel;
		if edits.is_empty() {
			return;
		}
		let d = self.data.as_mut().unwrap();
		for e in edits {
			match e {
				Edit::Mark(i, on) => fish::mark(g, d, &self.fish[i], on),
				Edit::Record(i, v) => fish::set_record(g, d, &self.fish[i], v),
				Edit::Caught(i, v) => fish::set_caught(g, d, &self.fish[i], v),
				Edit::Medal(m, on) => fish::set_medal(g, d, &fish::medals(g)[m], on),
			}
		}
		let (types, times) = fish::counts(g, d, &self.fish);
		self.status = format!("Fish types: {types}, times caught: {times}");
	}

	/// Fish card on a sheet of `size` points: name, picture, record and count, places; below them the description, bait, items.
	///
	/// Карточка рыбы на листе `size` точек: название, рисунок, рекорд и число, места; ниже — описание, наживка, предметы.
	#[allow(clippy::too_many_arguments)]
	fn fish_card(&self, ui: &mut egui::Ui, c: &Canvas, size: Vec2, icons: Option<&egui::TextureHandle>, pic: Option<&egui::TextureHandle>, d: &[u8], i: usize, edits: &mut Vec<Edit>) {
		let (g, x) = (self.g, &self.fish[i]);
		let Paper { ink, pale, rule, fill, field: field_bg } = colors(self.pal.dark);
		let r = fish::rec(g, d, x);
		let on = r.caught > 0;
		let line = Stroke::new(1.0_f32, rule);
		let title = |a: f32, b: f32, t: &str, w: f32| c.fit(a, b, Align2::LEFT_CENTER, &format!("[{t}]"), 22.0, w, ink, true);
		let frame = |x0: f32, y0: f32, x1: f32, y1: f32| {
			c.pt.rect(c.rect(x0, y0, x1, y1), 5, fill, line, StrokeKind::Inside);
		};
		let vline = |x: f32, y0: f32, y1: f32| {
			c.pt.line_segment([c.at(x, y0), c.at(x, y1)], line);
		};
		const MARGIN: f32 = 54.0;
		const TOP: f32 = 124.0;
		let (end, middle, bottom) = (size.x - MARGIN, (size.y * 0.535).round(), size.y - 58.0);
		let info = (size.x * 0.36).round();
		let places = info + 208.0;
		let (bait, rewards) = ((size.x * 0.455).round(), (size.x * 0.69).round());

		let name = self.fish_item(x.item);
		let w = c.pt.layout_no_wrap(name.clone(), c.font(30.0, true), ink).size().x / c.k;
		for cx in [MARGIN + 14.0, MARGIN + w + 54.0] {
			let q = [(0.0, -13.0), (13.0, 0.0), (0.0, 13.0), (-13.0, 0.0)].map(|(a, b)| c.at(cx + a, 78.0 + b));
			c.pt.add(egui::Shape::convex_polygon(q.to_vec(), ink, Stroke::NONE));
		}
		c.text(MARGIN + 34.0, 77.0, Align2::LEFT_CENTER, &name, 30.0, ink, true);
		page_rule(ui, (c.at(9.5, 0.0).x + PAGE_PAD, c.at(size.x, 0.0).x - PAGE_PAD), c.at(0.0, 103.0).y, line);
		if let Some(t) = pic {
			let room = c.rect(MARGIN + 20.0, TOP + 12.0, info - 20.0, middle - 14.0);
			let z = t.size_vec2();
			let z = z * (room.width() / z.x).min(room.height() / z.y);
			c.pt.image(t.id(), Rect::from_center_size(room.center(), z), UV_ALL, if on { Color32::WHITE } else { Color32::from_white_alpha(145) });
		}

		frame(info, TOP, end, middle);
		vline(places, TOP + 18.0, middle - 18.0);
		let field = |ui: &mut egui::Ui, y: f32, t: &str, unit: &str, dv: egui::DragValue<'_>| {
			title(info + 23.0, y, t, 155.0);
			let b = c.rect(info + 24.0, y + 21.0, info + 99.0, y + 59.0);
			let mut ch = ui.new_child(egui::UiBuilder::new().max_rect(b));
			let v = ch.visuals_mut();
			v.override_text_color = Some(ink);
			v.extreme_bg_color = field_bg;
			for w in [&mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active] {
				w.weak_bg_fill = field_bg;
				w.bg_fill = field_bg;
				w.bg_stroke = line;
			}
			ch.style_mut().override_font_id = Some(c.font(22.0, true));
			ch.spacing_mut().interact_size = Vec2::ZERO;
			ch.spacing_mut().button_padding = Vec2::new(4.0 * c.k, 0.0);
			c.text(info + 105.0, y + 40.0, Align2::LEFT_CENTER, unit, 18.0, ink, false);
			ch.add_sized(b.size(), dv.speed(0.0)).on_hover_cursor(egui::CursorIcon::Text).changed()
		};
		let mut v = r.record;
		if field(ui, TOP + 32.0, "Record", "rege", egui::DragValue::new(&mut v).clamp_existing_to_range(false).range(if on { x.min } else { 0 }..=x.max)) && v != r.record {
			edits.push(Edit::Record(i, v));
		}
		c.text(info + 26.0, TOP + 109.0, Align2::LEFT_CENTER, &format!("{} – {} rege", x.min, x.max), 15.0, pale, false);
		let mut v = r.caught;
		if field(ui, middle - 86.0, "Caught", "times", egui::DragValue::new(&mut v).clamp_existing_to_range(false).range(0..=9999)) && v != r.caught {
			edits.push(Edit::Caught(i, v));
		}

		let mut lines: Vec<(&str, bool)> = Vec::new();
		for (t, known) in r.places.iter().map(|&p| (x.place(p), true)).chain(x.places.iter().map(|(_, t)| (t.as_str(), false))) {
			if !lines.iter().any(|l| l.0 == t) {
				lines.push((t, known));
			}
		}
		title(places + 24.0, TOP + 32.0, "Locations Found", end - places - 48.0);
		let step = ((middle - TOP - 70.0) / lines.len().max(1) as f32).min(34.0);
		for (n, (t, known)) in lines.iter().enumerate() {
			c.fit(places + 39.0, TOP + 51.0 + (n as f32 + 0.5) * step, Align2::LEFT_CENTER, t, (step * 0.85).min(20.0), end - places - 62.0, if *known { ink } else { pale }, false);
		}

		let lower = middle + 18.0;
		frame(MARGIN, lower, end, bottom);
		vline(bait, lower + 17.0, bottom - 17.0);
		vline(rewards, lower + 17.0, bottom - 17.0);
		let text = |size: f32| {
			let mut job = egui::text::LayoutJob::simple(x.desc.clone(), c.font(size, false), ink, (bait - MARGIN - 65.0) * c.k);
			job.sections.iter_mut().for_each(|s| s.format.line_height = Some(size * 1.42 * c.k));
			c.pt.layout_job(job)
		};
		let mut size = 21.0;
		let mut galley = text(size);
		while galley.size().y > (bottom - lower - 44.0) * c.k && size > 11.0 {
			size -= 1.0;
			galley = text(size);
		}
		let step = size * 1.42;
		let mut y = lower + 28.0 + step;
		while y < bottom - 12.0 {
			c.pt.line_segment([c.at(MARGIN + 24.0, y), c.at(bait - 21.0, y)], line);
			y += step;
		}
		c.pt.galley(c.at(MARGIN + 34.0, lower + 28.0), galley, ink);
		title(bait + 22.0, lower + 35.0, "Bait Used", rewards - bait - 44.0);
		title(rewards + 22.0, lower + 35.0, "Items Gained", end - rewards - 44.0);
		let row = |ui: &egui::Ui, (a, b): (f32, f32), y: f32, id: u32, known: bool, hidden: bool| {
			let t = self.fish_item(id);
			let cell = match id {
				990..=996 => Some(save::CELL_SEPITH + id - 990),
				_ => self.item_of.get(&id).and_then(|&k| self.items[k].icon()),
			};
			if let (Some(atlas), Some(cell), false) = (icons, cell, hidden) {
				c.pt.image(atlas.id(), c.rect(a + 20.0, y - 15.0, a + 50.0, y + 15.0), atlas_uv(atlas, cell), if known { Color32::WHITE } else { Color32::from_white_alpha(150) });
			}
			c.fit(a + 55.0, y, Align2::LEFT_CENTER, if hidden { "?????" } else { &t }, 19.0, b - a - 73.0, if known { ink } else { pale }, false);
			if hidden {
				ui.interact(c.rect(a + 8.0, y - 17.0, b - 8.0, y + 17.0), ui.id().with(("gain", i, id)), Sense::hover()).on_hover_text(t);
			}
		};
		let mut baits: Vec<u32> = x.baits.iter().chain(&r.baits).copied().collect();
		baits.sort_unstable();
		baits.dedup();
		let mut gains: Vec<(u32, bool)> = Vec::new();
		for q in (0..4).filter(|&q| x.gains[q] != 0) {
			let got = r.gained >> (q + 1) & 1 == 1;
			match gains.iter_mut().find(|e| e.0 == x.gains[q]) {
				Some(e) => e.1 |= got,
				None => gains.push((x.gains[q], got)),
			}
		}
		let step = ((bottom - lower - 74.0) / baits.len().max(4) as f32).min(40.0);
		for (n, &b) in baits.iter().enumerate() {
			row(ui, (bait, rewards), lower + 76.0 + n as f32 * step, b, r.baits.contains(&b), false);
		}
		for (n, &(id, got)) in gains.iter().enumerate() {
			row(ui, (rewards, end), lower + 76.0 + n as f32 * step, id, got, !got);
		}
		for (empty, x) in [(baits.is_empty(), bait), (gains.is_empty(), rewards)] {
			if empty {
				c.text(x + 30.0, lower + 76.0, Align2::LEFT_CENTER, "—", 18.0, pale, false);
			}
		}
	}
}

/// Summary of the fishing notebook (the game's TOP page) in points of the 692x461 sheet: score, name and guild, the angler's rules, the
/// stamp (from Azure's TOP page, in Zero too) and the fishing duel medals: a click on a medal's place sets or removes it. Returns the
/// clicks: (medal number, set or not). Drawn on the TOP page of the Fishing tab and in General.
///
/// Сводка рыболовного блокнота (страница TOP игры) в точках листа 692×461: счёт, имя и гильдия, правила рыбака, печать (со страницы
/// TOP Azure — и у Zero) и медали рыбацких дуэлей — щелчок по месту медали ставит её или убирает. Возвращает щелчки: (номер
/// медали, ставить ли). Рисуется на странице TOP вкладки «Рыбалка» и в «Общем».
#[allow(clippy::too_many_arguments)]
pub(super) fn summary(ui: &mut egui::Ui, c: &Canvas, p: &Pal, g: &'static save::Profile, d: &[u8], (types, times): (usize, u32), stamp: Option<&egui::TextureHandle>, items: &[save::Item], item_of: &HashMap<u32, usize>) -> Vec<(usize, bool)> {
	let k = c.k;
	let ink = p.text;
	let medals = fish::medals(g);
	if let Some(s) = stamp {
		c.pt.image(s.id(), c.rect(6.0, 36.0, 336.0, 332.0), UV_ALL, notebook::ink(p));
	}
	let t = |x: f32, y: f32, a: Align2, s: &str, size: f32| c.text(x, y, a, s, size, ink, false);
	t(344.5, 46.5, Align2::LEFT_CENTER, "Types Caught", 19.0);
	t(631.0, 46.5, Align2::RIGHT_CENTER, &format!("{types} types"), 19.0);
	t(344.5, 85.5, Align2::LEFT_CENTER, "Times Caught", 19.0);
	t(631.0, 85.5, Align2::RIGHT_CENTER, &format!("{times} times"), 19.0);
	t(42.5, 326.0, Align2::LEFT_CENTER, "[Name]", 13.5);
	t(42.5, 352.0, Align2::LEFT_CENTER, "Lloyd Bannings", 16.5);
	t(42.5, 385.0, Align2::LEFT_CENTER, "[Affiliation]", 13.5);
	t(42.5, 411.0, Align2::LEFT_CENTER, "Fisherman's Guild, Crossbell Branch", 16.5);
	let rules_top = if medals.is_empty() { 140.0 } else { 265.0 };
	t(352.0, rules_top, Align2::LEFT_CENTER, "[Fisherman's Guidelines]", 16.0);
	for (n, (a, b)) in [("Be still as water.", "Let nothing move you."), ("Be dauntless.", "Cast away your regrets."), ("Be transcendent.", "Allow your heart to be free.")].into_iter().enumerate() {
		let y = rules_top + 32.0 + n as f32 * 53.0;
		c.pt.circle_stroke(c.at(361.0, y + 0.5), 7.5 * k, Stroke::new((0.9 * k).max(1.0), ink));
		t(361.0, y + 0.5, Align2::CENTER_CENTER, &(n + 1).to_string(), 11.5);
		t(370.5, y, Align2::LEFT_CENTER, a, 16.0);
		t(370.5, y + 25.5, Align2::LEFT_CENTER, b, 16.0);
	}
	let cell = |n: usize| {
		let (x, y) = (740.0 + (n % 4) as f32 * 64.0, 264.0 + (n / 4) as f32 * 64.0);
		[x, y, x + 64.0, y + 64.0]
	};
	let mut out = Vec::new();
	for (n, m) in medals.iter().enumerate() {
		let (x, y) = m.at;
		let r = c.rect(x - 30.5, y - 30.5, x + 30.5, y + 30.5);
		c.pt.rect(r, 5, p.surface, Stroke::new(1.0_f32, p.div), StrokeKind::Inside);
		let on = fish::has_medal(d, m);
		let resp = ui.interact(r, ui.id().with(("medal", n)), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
		if on || resp.hovered() {
			c.pt.image(c.tex.id(), c.rect(x - 27.0, y - 27.0, x + 27.0, y + 27.0), c.uv(cell(n)), if on { Color32::WHITE } else { Color32::from_white_alpha(70) });
		}
		let name = item_of.get(&m.item).map_or(format!("#{}", m.item), |&k| items[k].name.clone());
		let tip = if on {
			format!("{name} — click to remove the medal: the duel victory flag and the item")
		} else {
			format!("{name} — click to get the medal: the game treats this duel as won and the item is added")
		};
		if resp.on_hover_text(tip).clicked() {
			out.push((n, !on));
		}
	}
	out
}

