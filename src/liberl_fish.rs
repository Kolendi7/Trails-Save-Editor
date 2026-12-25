//! Fishing tab of Sky 2nd, like the game's notebook: one list on the left (Fish Caught, folders Small, Medium, Large), the sheet on the right
//! (fishnote_sky2.webp, coordinates are points of the game's 1920x1080 screen), the fish are cut from screenshots (fish_sky2.webp, 630x456).
//!
//! Вкладка «Рыбалка» Sky 2nd — по книжке игры: слева один список (Fish Caught, папки Small, Medium, Large), справа лист
//! (fishnote_sky2.webp, координаты — точки экрана игры 1920×1080), рыбы — вырезки со снимков (fish_sky2.webp, 630×456).

use super::*;

const INK: Color32 = Color32::from_rgb(33, 80, 115);
const SOFT: Color32 = Color32::from_rgb(75, 105, 130);
const LINE: Color32 = Color32::from_rgb(150, 160, 168);
const ROW: f32 = 48.0;
/// the sheet with its frame; its top left corner in pixels of the game's screen
///
/// лист с рамкой; его левый верхний угол в точках экрана игры
const BOOK: Vec2 = Vec2::new(1515.0, 932.0);
const ORIGIN: Pos2 = Pos2::new(363.0, 113.0);
/// fish picture in screen pixels
///
/// снимок рыбы в точках экрана
const PIC: [f32; 4] = [466.0, 286.0, 1096.0, 742.0];
/// icons: fish by size 122..., rod, lock
///
/// значки: рыбы по размеру 122…, удочка, замок
const CELL_FISH: u32 = 122;
const CELL_ROD: u32 = 103;
const CELL_LOCK: u32 = 104;

/// Pictures of the tab: the sheet and the part of the picture taken by the fish (for the list icon). The fish themselves come one at a time (fish.dat).
///
/// Рисунки вкладки: лист и часть картинки, занятая рыбой (для значка в списке). Сами рыбы — по одной (fish.dat).
pub(super) struct FishArt {
	note: egui::TextureHandle,
	/// sheet for the dark theme (graphite): another window theme, another sheet
	///
	/// лист для тёмной темы (графитовый) — другая тема окна, другой лист
	dark: bool,
	used: std::cell::RefCell<std::collections::HashMap<usize, Rect>>,
}

fn fish_file(i: usize) -> String {
	format!("{}/fish/{i}.webp", super::sky_folder(Sky::Second))
}

impl FishArt {
	fn used(&self, i: usize) -> Rect {
		*self.used.borrow_mut().entry(i).or_insert_with(|| {
			let Some(im) = super::pack_image(&fish_file(i)) else { return UV_ALL };
			let (w, h) = im.dimensions();
			let (mut a, mut b) = ((w, h), (0u32, 0u32));
			for (x, y, _) in im.enumerate_pixels().filter(|x| x.2[3] > 60) {
				a = (a.0.min(x), a.1.min(y));
				b = (b.0.max(x + 1), b.1.max(y + 1));
			}
			Rect::from_min_max(Pos2::new(a.0 as f32 / w as f32, a.1 as f32 / h as f32), Pos2::new(b.0 as f32 / w as f32, b.1 as f32 / h as f32))
		})
	}
}

enum Edit {
	Mark(usize, bool),
	RankA(usize, bool),
	Rec(usize, u32, f32),
	Rod(usize, bool),
}

impl App {
	pub(super) fn has_fishing(&self) -> bool {
		!self.fish.is_empty()
	}

	pub(super) fn load_fish(&mut self) {
		(self.fish, self.rods) = if fish::has_fishing(self.profile()) { fish::table(super::table(Sky::Second, "fish")) } else { (Vec::new(), Vec::new()) };
		(self.fish_tab, self.fish_sel) = (0, 0);
	}

	fn fish_art(&mut self, ctx: &egui::Context) -> bool {
		let dark = self.pal.dark;
		if self.fish_art.as_ref().is_some_and(|a| a.dark != dark) {
			self.fish_art = None;
		}
		if self.fish_art.is_none()
			&& let Some(note) = super::pack_image(&format!("{}/fishing/note-{}.webp", super::sky_folder(Sky::Second), if dark { "graphite" } else { "light" })).or_else(|| super::pack_image(&format!("{}/note.webp", super::sky_folder(Sky::Second))))
		{
			self.fish_art = Some(FishArt { note: ctx.load_texture("fishnote", premultiplied(&note), FACE_TEX), dark, used: Default::default() });
		}
		self.fish_art.is_some()
	}

	fn fish_name(&self, id: usize) -> &str {
		self.item_of.get(&id).map_or("?", |&k| &self.items[k].name)
	}

	pub(super) fn fishing(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
		let (g, p) = (self.profile(), self.pal);
		let atlas = self.atlas(ctx);
		if !self.fish_art(ctx) {
			ui.label(egui::RichText::new("No fishing notebook pictures in data.dat next to the program.").font(f_body(13.0)).color(p.muted));
			return;
		}
		let Some(d) = self.loaded.as_ref().map(|l| &l.data) else { return };
		let counts = fish::counts(d, &self.fish);
		let mut edits: Vec<Edit> = Vec::new();
		let mut tab = self.fish_tab;
		let mut open = self.fish_open;
		ui.horizontal(|ui| {
			ui.set_height(32.0);
			ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
				if small_button(ui, &p, "Clear all", None, 28.0, true, p.muted).clicked() {
					edits.extend((0..self.fish.len()).map(|i| Edit::Mark(i, false)));
				}
				if small_button(ui, &p, "Catch all", None, 28.0, true, p.text).on_hover_text("Caught once, rank A. Higher existing values stay.").clicked() {
					edits.extend((0..self.fish.len()).map(|i| Edit::Mark(i, true)));
				}
			});
		});
		ui.add_space(6.0);
		let art = self.fish_art.as_ref().unwrap();
		let h = ui.available_height();
		let mut sel = self.fish_sel;
		let sheet = |ui: &egui::Ui, area: Rect| {
			ui.painter().rect_filled(area, 5, p.surface);
			let k = (area.width() / BOOK.x).min(area.height() / BOOK.y);
			let book = Rect::from_center_size(area.center(), BOOK * k);
			let c = Canvas { pt: ui.painter_at(book), tex: &art.note, o: book.min, base: ORIGIN, k };
			c.img([0.0, 0.0, BOOK.x, BOOK.y], book);
			c
		};
		if sel >= self.fish.len() {
			sel = 0;
		}
		let list_w = if ui.available_width() < 760.0 { (ui.available_width() * 0.34).clamp(200.0, 290.0) } else { 290.0 };
		ui.horizontal_top(|ui| {
			ui.allocate_ui_with_layout(Vec2::new(list_w, h), egui::Layout::top_down(egui::Align::Min), |ui| {
				egui::Frame::new().fill(p.surface).corner_radius(5).inner_margin(egui::Margin::same(8)).show(ui, |ui| {
					ui.set_min_size(Vec2::new(list_w - 16.0, h - 16.0));
					egui::ScrollArea::vertical().id_salt("flist").auto_shrink([false, false]).show(ui, |ui| {
						ui.spacing_mut().item_spacing.y = 4.0;
						let (r, resp) = list_row(ui, &p, ROW - 4.0, tab == 0);
						ui.painter().text(r.center(), Align2::CENTER_CENTER, "Fish Caught", f_semi(16.0), p.text);
						if resp.clicked() {
							tab = 0;
						}
						for (g, kind) in fish::KINDS.iter().enumerate() {
							if folder_row(ui, &p, open[g], kind, counts[g].0 as usize, counts[g].2 as usize).clicked() {
								open[g] = !open[g];
							}
							if !open[g] {
								continue;
							}
							for i in (0..self.fish.len()).filter(|&i| self.fish[i].group() == g) {
								let r0 = fish::rec(d, i);
								let on = r0.caught > 0;
								ui.horizontal(|ui| {
									ui.set_height(ROW);
									let st = if !on { 0 } else if r0.rank_a { 2 } else { 1 };
									let tip = match st {
										2 => "Caught, rank A — click to remove",
										1 => "Caught without rank A — click: rank A",
										_ => "Not caught — click: caught once, rank A",
									};
									if tick(ui, st).on_hover_text(tip).clicked() {
										edits.push(Edit::Mark(i, st != 2));
									}
									let (r, resp) = list_row(ui, &p, ROW, tab != 0 && sel == i);
									let q = Rect::from_min_size(r.min + Vec2::new(4.0, 4.0), Vec2::new(80.0, ROW - 8.0));
									ui.painter().rect_filled(q, 5, fish_tile(&p, on));
									if ui.is_rect_visible(q)
										&& let Some(t) = self.pics.pack(ctx, &fish_file(i), FACE_TEX, premultiplied)
									{
										let uv = art.used(i);
										let z = Vec2::new(uv.width() * 630.0, uv.height() * 456.0);
										let z = z * ((q.width() - 8.0) / z.x).min((q.height() - 4.0) / z.y);
										ui.painter().image(t.id(), Rect::from_center_size(q.center(), z), uv, if on { Color32::WHITE } else { Color32::from_white_alpha(150) });
									}
									let x0 = q.max.x + 10.0;
									let nm = self.fish_name(self.fish[i].item).to_string();
									let tw = ui.painter().layout_no_wrap(nm.clone(), f_body(15.0), p.text).size().x;
									let size = 15.0 * ((r.max.x - 8.0 - x0) / tw.max(1.0)).min(1.0);
									ui.painter().text(Pos2::new(x0, r.center().y), Align2::LEFT_CENTER, nm, f_body(size), if on { p.text } else { p.muted });
									if resp.clicked() {
										(sel, tab) = (i, 1);
									}
								});
							}
							ui.add_space(4.0);
						}
					}).middle_scroll(ui);
				});
			});
			let (area, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), h), Sense::hover());
			let c = sheet(ui, area);
			if tab == 0 {
				self.fish_page(ui, &c, &atlas, d, counts, &mut edits);
			} else {
				self.fish_card(ui, &c, &atlas, d, sel, &mut edits);
			}
		});
		(self.fish_tab, self.fish_open) = (tab, open);
		self.fish_sel = sel;
		if edits.is_empty() {
			return;
		}
		let Some(d) = self.loaded.as_mut().map(|l| &mut l.data) else { return };
		let types = fish::types(d, &self.fish);
		let before: Vec<u8> = self.achs.iter().map(|a| ls::ach_state(g, d, a.id)).collect();
		for e in edits {
			match e {
				Edit::Mark(i, on) => fish::mark(d, i, &self.fish[i], on),
				Edit::RankA(i, on) => fish::set_rank_a(d, i, &self.fish[i], on),
				Edit::Rec(i, n, v) => fish::set(d, i, &self.fish[i], n, v),
				Edit::Rod(id, on) => fish::set_rod(g, d, id, on),
			}
		}
		fish::sync_achs(g, d, &self.fish, &self.achs, types);
		let got = self.achs.iter().zip(&before).filter(|(a, b)| **b == 0 && ls::ach_state(g, d, a.id) == 1).count();
		let n = fish::types(d, &self.fish);
		self.status = (if got > 0 { format!("Fish types: {n}; achievements completed: {got} — claim the rewards in game") } else { format!("Fish types: {n}") }, false);
	}

	/// Fish Caught: count by size and the rods with a suitable bait.
	///
	/// Fish Caught: счёт по размерам и удочки с подходящей наживкой.
	fn fish_page(&self, ui: &mut egui::Ui, c: &Canvas, atlas: &Option<egui::TextureHandle>, d: &[u8], counts: [(u32, u32, u32); 3], edits: &mut Vec<Edit>) {
		let (ink, soft) = if self.pal.dark { (Color32::from_rgb(229, 238, 245), Color32::from_rgb(170, 190, 207)) } else { (INK, SOFT) };
		let g = self.profile();
		const E: f32 = 50.0;
		let (xs, ys) = ([(500.0, 500.0 + E, 461.0, 461.0 + E), (500.0 + E, 750.0 - E, 461.0 + E, 1782.0 - E), (750.0 - E, 750.0, 1782.0 - E, 1782.0)], [(940.0, 940.0 + E, 177.0, 177.0 + E), (940.0 + E, 1190.0 - E, 177.0 + E, 977.0 - E), (1190.0 - E, 1190.0, 977.0 - E, 977.0)]);
		for (a, b, x0, x1) in xs {
			for (e, f, y0, y1) in ys {
				c.img([a, e, b, f], c.rect(x0, y0, x1, y1));
			}
		}
		c.text(1118.0, 255.0, Align2::CENTER_CENTER, "Angler", 21.0, soft, false);
		c.text(1118.0, 295.0, Align2::CENTER_CENTER, "Estelle Bright", 37.0, ink, false);
		rule(c, 673.0, 1563.0, 316.0);
		for (n, (title, x0)) in [("Types Caught", 558.0), ("Number Caught", 1160.0)].into_iter().enumerate() {
			c.text(x0 + 8.0, 375.0, Align2::LEFT_CENTER, title, 22.0, soft, false);
			line(c, x0, x0 + 525.0, 387.0);
			for (k, (name, x)) in fish::KINDS.iter().zip(counts).enumerate() {
				let y = 409.0 + k as f32 * 40.0;
				icon(c, atlas, CELL_FISH + k as u32, x0 + 22.0, y, 36.0);
				c.text(x0 + 44.0, y, Align2::LEFT_CENTER, &if n == 0 { format!("{name} Fish") } else { format!("{name} Fish (Total)") }, 28.0, ink, false);
				if n == 0 {
					c.text(1027.0, y, Align2::RIGHT_CENTER, &format!("{}/", x.0), 29.0, ink, false);
					c.text(1078.0, y, Align2::RIGHT_CENTER, &x.2.to_string(), 24.0, ink, false);
				} else {
					c.text(1668.0, y, Align2::RIGHT_CENTER, &x.1.to_string(), 28.0, ink, false);
				}
				line(c, x0, x0 + 525.0, y + 18.0);
			}
		}
		c.text(566.0, 576.0, Align2::LEFT_CENTER, "Rod List", 22.0, soft, false);
		c.text(968.0, 576.0, Align2::LEFT_CENTER, "Usable Bait", 22.0, soft, false);
		line(c, 558.0, 1685.0, 587.0);
		let most = self.rods.iter().map(|r| r.baits.len()).max().unwrap_or(0);
		for (n, rod) in self.rods.iter().enumerate() {
			let y = 610.0 + n as f32 * 40.0;
			let on = fish::has_rod(g, d, rod.item);
			let col = if on { ink } else { LINE };
			c.check_paper(c.rect(520.0, y - 13.0, 546.0, y + 13.0), on, false);
			if let Some(t) = atlas {
				c.pt.image(t.id(), Rect::from_center_size(c.at(580.0, y - 2.0), Vec2::splat(34.0 * c.k)), atlas_uv(t, CELL_ROD), if on { Color32::WHITE } else { Color32::from_white_alpha(110) });
			}
			c.text(602.0, y - 3.0, Align2::LEFT_CENTER, self.fish_name(rod.item), 28.0, col, false);
			let t = if rod.baits.len() == most { "All bait is usable.".to_string() } else { rod.baits.iter().map(|&b| self.fish_name(b)).collect::<Vec<_>>().join(", ") };
			c.fit(979.0, y - 1.0, Align2::LEFT_CENTER, &t, 24.0, 700.0, col, false);
			line(c, 558.0, 1685.0, y + 17.0);
			let resp = ui.interact(c.rect(516.0, y - 20.0, 960.0, y + 20.0), ui.id().with(("rod", n)), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
			let tip = self.item_of.get(&rod.item).map(|&k| self.items[k].desc.clone()).unwrap_or_default();
			if resp.on_hover_text(tip).clicked() {
				edits.push(Edit::Rod(rod.item, !on));
			}
		}
	}

	/// Fish card, the game's screen: the fish and the note on the left, ranks with rewards on the right.
	///
	/// Карточка рыбы — экран игры: слева рыба и заметка, справа ранги с наградами.
	fn fish_card(&self, ui: &mut egui::Ui, c: &Canvas, atlas: &Option<egui::TextureHandle>, d: &[u8], i: usize, edits: &mut Vec<Edit>) {
		let (ink, soft) = if self.pal.dark { (Color32::from_rgb(229, 238, 245), Color32::from_rgb(170, 190, 207)) } else { (INK, SOFT) };
		let f = &self.fish[i];
		let r = fish::rec(d, i);
		let on = r.caught > 0;
		icon(c, atlas, CELL_FISH + f.kind as u32, 538.0, 206.0, 46.0);
		c.fit(572.0, 206.0, Align2::LEFT_CENTER, self.fish_name(f.item), 38.0, 500.0, ink, true);
		rule(c, 498.0, 1744.0, 231.0);
		let field = |ui: &mut egui::Ui, b: Rect, dv: egui::DragValue<'_>| {
			let mut ch = ui.new_child(egui::UiBuilder::new().max_rect(b));
			let v = ch.visuals_mut();
			v.override_text_color = Some(ink);
			let wf = if self.pal.dark { Color32::from_rgb(55, 61, 70) } else { Color32::from_rgb(252, 252, 250) };
			v.extreme_bg_color = wf;
			for w in [&mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active] {
				w.weak_bg_fill = wf;
				w.bg_fill = w.weak_bg_fill;
				w.bg_stroke = Stroke::new(1.0_f32, LINE);
			}
			ch.style_mut().override_font_id = Some(c.font(30.0, true));
			ch.spacing_mut().interact_size = Vec2::ZERO;
			ch.spacing_mut().button_padding = Vec2::new(4.0 * c.k, 0.0);
			ch.add_sized(b.size(), dv.speed(0.0)).on_hover_cursor(egui::CursorIcon::Text)
		};
		let (mut n, mut v) = (r.caught, r.record);
		c.text(1250.0, 209.0, Align2::RIGHT_CENTER, "Number Caught", 23.0, soft, false);
		field(ui, c.rect(1264.0, 181.0, 1356.0, 225.0), egui::DragValue::new(&mut n).clamp_existing_to_range(false).range(0..=9999).speed(0.0));
		c.text(1392.0, 209.0, Align2::LEFT_CENTER, "Best Record", 23.0, soft, false);
		field(ui, c.rect(1524.0, 181.0, 1654.0, 225.0), egui::DragValue::new(&mut v).clamp_existing_to_range(false).range(if on { f.min } else { 0.0 }..=f.max).speed(0.0).max_decimals(1).custom_formatter(|v, _| format!("{:.1}", (v * 10.0 + 0.001).floor() / 10.0)));
		c.text(1666.0, 209.0, Align2::LEFT_CENTER, "Rege", 25.0, soft, false);
		if (n, v) != (r.caught, r.record) {
			if n == r.caught && v > 0.0 {
				n = n.max(1);
			}
			edits.push(Edit::Rec(i, n, v.clamp(f.min, f.max.max(r.record))));
		}
		c.img([200.0, 940.0, 492.0, 1236.0], c.rect(PIC[0], PIC[1], PIC[2] + 10.0, PIC[3]));
		if let Some(t) = self.pics.pack(c.pt.ctx(), &fish_file(i), FACE_TEX, premultiplied) {
			c.pt.image(t.id(), c.rect(PIC[0], PIC[1], PIC[2], PIC[3]), UV_ALL, if on { Color32::WHITE } else { Color32::from_black_alpha(130) });
		}
		c.text(481.0, 755.0, Align2::LEFT_CENTER, "Notes", 20.0, soft, false);
		for k in 0..6 {
			line(c, 474.0, 1074.0, 767.0 + k as f32 * 40.0);
		}
		for (k, t) in f.desc.lines().enumerate() {
			c.fit(477.0, 789.0 + k as f32 * 40.0, Align2::LEFT_CENTER, t, 27.0, 594.0, ink, false);
		}
		for (k, (letter, lo, hi)) in f.ranks().into_iter().enumerate() {
			let y = [312.0, 552.0, 791.0][k];
			if k == 0 {
				c.check_paper(c.rect(1128.0, 300.0, 1152.0, 324.0), r.rank_a, false);
				let resp = ui.interact(c.rect(1124.0, 292.0, 1262.0, 328.0), ui.id().with(("rank_a", i)), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
				if resp.on_hover_text("The tick sets the record to the rank A minimum; unticked — just below it").clicked() {
					edits.push(Edit::RankA(i, !r.rank_a));
				}
			}
			c.text(1158.0, y + 3.0, Align2::LEFT_CENTER, "Size Rank", 20.0, soft, false);
			c.text(1285.0, y, Align2::CENTER_CENTER, letter, 32.0, soft, false);
			c.text(1330.0, y + 3.0, Align2::LEFT_CENTER, "Length", 21.0, soft, false);
			c.text(1488.0, y, Align2::RIGHT_CENTER, &format!("{lo:.1}"), 28.0, ink, true);
			match hi {
				None => c.text(1494.0, y + 3.0, Align2::LEFT_CENTER, "Rege or Higher", 20.0, soft, false),
				Some(hi) => {
					c.text(1504.0, y + 3.0, Align2::CENTER_CENTER, "~", 20.0, soft, false);
					c.text(1604.0, y, Align2::RIGHT_CENTER, &format!("{hi:.1}"), 28.0, ink, true);
					c.text(1612.0, y + 3.0, Align2::LEFT_CENTER, "Rege", 20.0, soft, false);
				}
			}
			line(c, 1122.0, 1757.0, y + 19.0);
			let item = self.item_of.get(&f.items[k]).map(|&x| &self.items[x]);
			let name = item.map_or("?", |x| &x.name);
			let got = match k {
				0 => r.rank_a,
				1 => on && r.record + 0.0001 >= f.min + (f.max - f.min) / 3.0,
				_ => on,
			};
			if !got {
				icon(c, atlas, CELL_LOCK, 1293.0, y + 118.0, 48.0);
				c.text(1321.0, y + 120.0, Align2::LEFT_CENTER, &format!("Catch Rank {letter} Fish"), 28.0, ink, true);
				ui.interact(c.rect(1122.0, y + 28.0, 1757.0, y + 188.0), ui.id().with(("rank_lock", i, k)), Sense::hover()).on_hover_text(format!("{name}  × {}", f.counts[k]));
				continue;
			}
			icon(c, atlas, item.map_or(0, |x| x.icon), 1271.0, y + 63.0, 36.0);
			c.text(1293.0, y + 62.0, Align2::LEFT_CENTER, name, 31.0, ink, true);
			let w = c.pt.layout_no_wrap(name.to_string(), c.font(31.0, true), ink).size().x / c.k;
			c.text(1313.0 + w, y + 66.0, Align2::LEFT_CENTER, "×", 26.0, soft, false);
			c.text(1339.0 + w, y + 64.0, Align2::LEFT_CENTER, &f.counts[k].to_string(), 30.0, ink, true);
			line(c, 1243.0, 1635.0, y + 94.0);
			line(c, 1243.0, 1635.0, y + 175.0);
			for (j, &v) in f.sepith[k].iter().enumerate() {
				let x = 1269.0 + j as f32 * 48.0;
				icon(c, atlas, CELL_SEPITH + j as u32, x, y + 124.0, 40.0);
				c.text(x, y + 158.0, Align2::CENTER_CENTER, &v.to_string(), 24.0, ink, false);
			}
		}
	}
}

/// A line with diamonds at its ends (the game's picture).
///
/// Черта с ромбами на концах (рисунок игры).
fn rule(c: &Canvas, x0: f32, x1: f32, y: f32) {
	for (a, b, x, x2) in [(0.0, 20.0, x0, x0 + 20.0), (20.0, 120.0, x0 + 20.0, x1 - 20.0), (122.0, 142.0, x1 - 20.0, x1)] {
		c.img([a, 940.0, b, 960.0], c.rect(x, y - 10.0, x2, y + 10.0));
	}
}

fn line(c: &Canvas, x0: f32, x1: f32, y: f32) {
	c.pt.line_segment([c.at(x0, y), c.at(x1, y)], Stroke::new((1.6 * c.k).max(1.0), LINE));
}

fn icon(c: &Canvas, atlas: &Option<egui::TextureHandle>, cell: u32, x: f32, y: f32, size: f32) {
	if let Some(t) = atlas.as_ref().filter(|_| cell != 0) {
		c.pt.image(t.id(), Rect::from_center_size(c.at(x, y), Vec2::splat(size * c.k)), atlas_uv(t, cell), Color32::WHITE);
	}
}

