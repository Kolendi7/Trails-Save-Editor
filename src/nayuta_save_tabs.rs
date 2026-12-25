//! Tabs of Nayuta-SaveEditor: General, Items, Enemies, Achievements.
//!
//! Вкладки Nayuta-SaveEditor: «Общее», «Предметы», «Враги», «Достижения».

use super::*;
use save::kind;

/// a General row and the width of a number field, as in the other editors
///
/// строка «Общего» и ширина поля числа — как у остальных редакторов
const ROW_H: f32 = 27.0;
const FIELD: f32 = 70.0;
const LABEL: f32 = 96.0;

fn label(ui: &mut egui::Ui, text: &str, p: &Pal) {
	ui.allocate_ui_with_layout(Vec2::new(LABEL, ROW_H), egui::Layout::left_to_right(egui::Align::Center), |ui| {
		ui.set_min_width(LABEL);
		ui.label(egui::RichText::new(format!("{text}:")).font(f_num(13.0)).color(p.muted));
	});
}

fn number(ui: &mut egui::Ui, v: &mut u32, min: u32, max: u32) -> bool {
	ui.add_sized(Vec2::new(FIELD, ROW_H), egui::DragValue::new(v).range(min..=max).speed(drag_speed(max as f64)).clamp_existing_to_range(false)).changed()
}

fn head(ui: &mut egui::Ui, text: &str, p: &Pal) {
	ui.label(egui::RichText::new(text).font(f_semi(16.0)).color(p.text));
}

/// Item icon: (sheet in data.dat, cell, in a row, number). Equipment and dishes are icon01 (80 points), then with the same grid icon00 (magic); the rest is icon00 by 64.
///
/// Значок предмета: (лист в data.dat, клетка, в ряду, номер). Снаряжение и блюда — icon01 (80 точек), дальше той же сеткой icon00
/// (заклинания); остальное — icon00 по 64.
fn icon_cell(it: &Item) -> Option<(&'static str, f32, u32, u32)> {
	match it.kind {
		0 | 133 | kind::RECORD | 138 => None,
		k if k == kind::ARTS || k == kind::DISH || kind::GEAR.contains(&k) => Some(if it.icon < 144 { ("Nayuta/icon01.png", 80.0, 12, it.icon) } else { ("Nayuta/icon00.png", 80.0, 12, it.icon - 144) }),
		_ => Some(("Nayuta/icon00.png", 64.0, 16, it.icon)),
	}
}

impl App {
	/// Icon sheets, loaded when first shown.
	///
	/// Листы значков — загружаются при первом показе.
	fn sheets(&mut self, ctx: &egui::Context) -> [Option<egui::TextureHandle>; 2] {
		["Nayuta/icon00.png", "Nayuta/icon01.png"].map(|n| self.art(ctx, n))
	}

	/// General, a spread: the hero, mira and difficulty on the left, what is collected on the right; one page in a narrow window.
	///
	/// «Общее» — разворот: слева герой, мира и сложность, справа — сколько собрано; в узком окне — одна страница.
	pub(super) fn general(&mut self, ui: &mut egui::Ui, frame: Rect) {
		let p = self.pal;
		ui.spacing_mut().item_spacing = Vec2::new(8.0, 6.0);
		let spread = frame.width() >= 826.0;
		let mid = frame.center().x;
		let pt = ui.painter().clone();
		pt.rect(frame, 5, p.surface, Stroke::new(1.0_f32, p.div), StrokeKind::Inside);
		if spread {
			pt.line_segment([Pos2::new(mid, frame.min.y + 1.0), Pos2::new(mid, frame.max.y - 1.0)], Stroke::new(1.0_f32, p.div));
		}
		let area = frame.shrink2(Vec2::new(15.0, 10.0));
		let left_end = if spread { mid } else { frame.max.x };
		let left = Rect::from_min_max(area.min, Pos2::new(left_end - 15.0, area.max.y));
		let mut c = ui.new_child(egui::UiBuilder::new().max_rect(left).id_salt("ny-left"));
		egui::ScrollArea::vertical().id_salt("ny-general").auto_shrink([false, false]).show(&mut c, |ui| {
			self.fields(ui, left.height(), (frame.min.x + PAGE_PAD, left_end - PAGE_PAD));
			if !spread {
				ui.add_space(16.0);
				self.collected(ui, (frame.min.x + PAGE_PAD, frame.max.x - PAGE_PAD));
			}
		}).middle_scroll(&c);
		if spread {
			let right = Rect::from_min_max(Pos2::new(mid + 15.0, area.min.y), area.max);
			let mut c = ui.new_child(egui::UiBuilder::new().max_rect(right).id_salt("ny-right"));
			egui::ScrollArea::vertical().id_salt("ny-progress").auto_shrink([false, false]).show(&mut c, |ui| self.collected(ui, (mid + PAGE_PAD, frame.max.x - PAGE_PAD))).middle_scroll(&c);
		}
	}

	/// Page heading: a large line, a small one below it and a line.
	///
	/// Заголовок страницы: крупная строка, мелкая под ней и черта.
	fn page_head(&self, ui: &mut egui::Ui, title: &str, sub: &str, page: (f32, f32)) {
		let p = self.pal;
		let width = ui.available_width();
		title_line(ui, title, 26.0, p.text, width);
		title_line(ui, sub, 14.0, p.muted, width);
		ui.add_space(8.0);
		let (r, _) = ui.allocate_exact_size(Vec2::new(width, 1.0), Sense::hover());
		page_rule(ui, page, r.min.y, Stroke::new(1.0_f32, p.div));
		ui.add_space(8.0);
	}

	fn fields(&mut self, ui: &mut egui::Ui, view_h: f32, page: (f32, f32)) {
		let p = self.pal;
		let (y0, width) = (ui.cursor().min.y, ui.available_width());
		let (title, sub) = self.sel.and_then(|i| self.slots.get(i)).map(|s| (s.title.clone(), s.sub.clone())).unwrap_or_default();
		self.page_head(ui, if title.is_empty() { "—" } else { &title }, &sub, page);
		let Some(d) = self.data.as_mut() else { return };
		head(ui, "Nayuta", &p);
		ui.horizontal(|row| {
			label(row, "Level", &p);
			let mut v = save::level(d);
			if number(row, &mut v, 1, save::MAX_LEVEL) {
				save::set_level(d, v.clamp(1, save::MAX_LEVEL));
			}
		});
		let base = save::growth(save::level(d)).map(save::shown);
		let all = save::totals(d, |id| self.item_of.get(&id).map(|&k| &self.items[k]));
		let mut line = |name: &str, v: u32, plus: u32| {
			ui.horizontal(|row| {
				label(row, name, &p);
				row.label(egui::RichText::new(v.to_string()).font(f_num_semi(14.0)).color(p.text));
				if plus > 0 {
					row.label(egui::RichText::new(format!("(+{plus})")).font(f_num(12.5)).color(p.muted));
				}
			});
		};
		line("HP", save::shown(save::f32_at(d, save::HP_MAX)), 0);
		for (i, name) in ["STR", "DEF", "INT"].into_iter().enumerate() {
			line(name, all[i], all[i].saturating_sub(base[i + 1]));
		}
		line("EXP", save::u32_at(d, save::EXP), 0);
		ui.add_space(8.0);
		head(ui, "Currency", &p);
		ui.horizontal(|row| {
			label(row, "Mira", &p);
			let mut v = save::u32_at(d, save::MIRA);
			if number(row, &mut v, 0, save::MAX_MIRA) {
				save::set_u32(d, save::MIRA, v);
			}
		});
		ui.add_space(8.0);
		head(ui, "Difficulty", &p);
		ui.horizontal(|row| {
			label(row, "Difficulty", &p);
			let was = save::difficulty(d);
			let mut v = was;
			let cur = save::DIFFICULTY.iter().find(|x| x.0 == v).map_or_else(|| format!("? ({v})"), |x| x.1.to_string());
			combo_height(row, ROW_H);
			egui::ComboBox::from_id_salt("diff").width(94.0).selected_text(cur).show_ui(row, |ui| {
				for (k, t) in save::DIFFICULTY {
					ui.selectable_value(&mut v, k, t);
				}
			});
			if v != was {
				save::set_difficulty(d, v);
			}
		});
		let was = save::ng_plus(d);
		let mut on = was;
		checkbox(ui, &p, &mut on, "New Game+", 16.0, f_body(13.0)).on_hover_text("Second playthrough: the save’s own flags set by the game when level, mira, equipment, arts, food and collectibles are carried over.");
		if on != was {
			save::set_ng_plus(d, on);
		}
		ui.add_space((view_h - (ui.cursor().min.y - y0) - PLAY_TIME_H - 8.0).max(18.0));
		let (r, _) = ui.allocate_exact_size(Vec2::new(width, PLAY_TIME_H), Sense::hover());
		let f = save::u32_at(d, save::TIME);
		let t = f / save::FPS;
		if let Some((h, m, s)) = play_time_block(ui, r, (p.text, p.muted), (t / 3600, t / 60 % 60, t % 60), 9_999) {
			save::set_u32(d, save::TIME, (h * 3600 + m * 60 + s) * save::FPS + f % save::FPS);
		}
	}

	/// How much is collected, by the same counters the game's achievements use.
	///
	/// Сколько собрано — теми же счётчиками, что у достижений игры.
	fn collected(&mut self, ui: &mut egui::Ui, page: (f32, f32)) {
		let p = self.pal;
		self.page_head(ui, "Progress", "Records", page);
		let Some(d) = self.data.as_ref() else { return };
		let width = ui.available_width();
		let bar_w = (width - 250.0).max(60.0);
		for (name, v, n) in save::progress(d, &self.items, &self.records) {
			let (r, _) = ui.allocate_exact_size(Vec2::new(width, 32.0), Sense::hover());
			let (y, pt, full) = (r.center().y, ui.painter(), v >= n);
			pt.text(Pos2::new(r.min.x, y), Align2::LEFT_CENTER, name, f_num(14.0), p.muted);
			pt.text(Pos2::new(r.max.x, y), Align2::RIGHT_CENTER, format!("{v}/{n}"), f_num_semi(14.0), if full { p.ok_strong } else { p.text });
			let b = Rect::from_min_size(Pos2::new(r.min.x + 130.0, y - 4.0), Vec2::new(bar_w, 8.0));
			pt.rect_filled(b, 4, p.div2);
			if v > 0 {
				pt.rect_filled(Rect::from_min_size(b.min, Vec2::new(b.width() * (v as f32 / n.max(1) as f32).min(1.0), b.height())), 4, if full { p.ok_strong } else { p.accent });
			}
		}
	}

	/// Items: sections of the game's menu, search, "In inventory", "Set all to"; the collection has the "given to the museum" tick.
	///
	/// «Предметы»: разделы меню игры, поиск, «Наличие в инвентаре», «Всё …»; у коллекции — галка «отдано в музей».
	pub(super) fn inventory(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
		let p = self.pal;
		let sheets = self.sheets(ctx);
		let n = if self.show_service { save::TABS.len() } else { save::SERVICE_TAB };
		let names: Vec<&str> = save::TABS[..n].iter().map(|t| t.0).collect();
		if self.item_tab >= n {
			self.item_tab = 0;
		}
		let mut r = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_size(ui.max_rect().min, Vec2::new(ui.max_rect().width(), 32.0))));
		segmented(&mut r, &p, "itab", &names, &mut self.item_tab, None, 32.0, 5, f_body(12.0), &[]);
		ui.add_space(42.0);
		ui.horizontal(|ui| {
			search_box(ui, &p, "item_search", &mut self.search, "Search by name", 260.0, 28.0, p.surface);
			ui.add_space(12.0);
			checkbox(ui, &p, &mut self.owned_only, "In inventory", 16.0, f_body(13.0));
		});
		ui.add_space(6.0);
		let q = self.search.trim().to_lowercase();
		let (tab, owned) = (self.item_tab, self.owned_only);
		let Some(d) = self.data.as_mut() else { return };
		let shown = |it: &Item, d: &[u8]| (q.is_empty() || it.name.to_lowercase().contains(&q)) && (!owned || save::item_count(d, it.id) > 0 || it.kind == kind::FIND && save::find(d, it.id - save::FIND));
		let groups: Vec<(&str, i32, Vec<&Item>)> = save::TABS[tab].1.iter().map(|&(title, k)| (title, k, self.items.iter().filter(|it| it.kind == k && shown(it, d)).collect::<Vec<_>>())).filter(|g| !g.2.is_empty()).collect();
		let mut touched = false;
		if let Some(n) = set_all_buttons(ui, &p, &[0, 1, ALL_MAX], !groups.is_empty()) {
			for it in groups.iter().flat_map(|g| &g.2) {
				let v = set_all_value(n, it.all_max(), save::item_count(d, it.id));
				save::set_item_count(d, it.id, v);
			}
			touched = true;
		}
		ui.add_space(6.0);
		let cols = ((ui.available_width() / 190.0).floor() as usize).clamp(1, 6);
		let cell_w = ui.available_width() / cols as f32;
		let mut item = |ui: &mut egui::Ui, it: &Item| {
			let (rect, _) = ui.allocate_exact_size(Vec2::new(cell_w - 8.0, 30.0), Sense::hover());
			ui.painter().rect_filled(rect, 5, if p.dark { p.surface } else { Color32::from_black_alpha(14) });
			let field = Rect::from_min_max(Pos2::new(rect.max.x - 46.0, rect.min.y), rect.max).shrink(1.0);
			let mut n = save::item_count(d, it.id);
			let mut fc = ui.new_child(egui::UiBuilder::new().max_rect(field).id_salt(("count", it.id)));
			{
				fc.style_mut().visuals.selection.stroke = Stroke::NONE;
				let v = &mut fc.style_mut().visuals.widgets;
				for w in [&mut v.inactive, &mut v.hovered, &mut v.active, &mut v.open] {
					w.bg_stroke = Stroke::NONE;
					w.corner_radius = egui::CornerRadius { nw: 0, sw: 0, ne: 5, se: 5 };
					w.expansion = 0.0;
				}
			}
			if fc.add_sized(field.size(), egui::DragValue::new(&mut n).clamp_existing_to_range(false).range(0..=it.max()).speed(0.0)).on_hover_cursor(egui::CursorIcon::Text).changed() {
				save::set_item_count(d, it.id, n);
				touched = true;
			}
			ui.painter().line_segment([Pos2::new(field.min.x, rect.min.y), Pos2::new(field.min.x, rect.max.y)], Stroke::new(1.0_f32, p.div));
			ui.painter().rect_stroke(rect, 5, Stroke::new(1.0_f32, p.div), StrokeKind::Inside);
			let mut x = rect.min.x + 6.0;
			if it.kind == kind::FIND {
				let k = it.id - save::FIND;
				let on = save::find(d, k);
				let bx = Rect::from_center_size(Pos2::new(rect.min.x + 16.0, rect.center().y), Vec2::splat(18.0));
				let r = ui.interact(bx.expand(4.0), ui.id().with(("find", it.id)), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
				paint_tick(ui, bx, if on { 2 } else { 0 }, r.hovered());
				if r.on_hover_text(if on { "Donated to the museum — click to remove" } else { "Not donated — click to donate" }).clicked() {
					save::set_find(d, k, !on);
					touched = true;
				}
				x += 24.0;
			}
			let mut name_x = rect.min.x + 8.0;
			if let Some(cell) = icon_cell(it) {
				let ic = Rect::from_min_size(Pos2::new(x, rect.center().y - 12.0), Vec2::splat(24.0));
				paint_cell(ui, &sheets, cell, ic);
				name_x = ic.max.x + 8.0;
			}
			let name_r = Rect::from_min_max(Pos2::new(name_x, rect.min.y), Pos2::new(field.min.x - 8.0, rect.max.y));
			let mut nc = ui.new_child(egui::UiBuilder::new().max_rect(name_r).layout(egui::Layout::left_to_right(egui::Align::Center)).id_salt(("name", it.id)));
			let r = nc.add(egui::Label::new(egui::RichText::new(&it.name).font(f_num(13.5)).color(p.text)).truncate().sense(Sense::click()));
			click_tip(&nc, &r, ("item", it.id), |ui| item_tip(ui, &p, it));
		};
		let heads = groups.len() > 1;
		egui::ScrollArea::vertical().id_salt(("items", tab)).auto_shrink([false, false]).show(ui, |ui| {
			for (title, k, its) in &groups {
				let key = format!("k{k}");
				let open = !self.collapsed.contains(&key);
				if heads {
					ui.add_space(4.0);
					if section_head(ui, &p, open, title, its.len()).clicked() {
						if open {
							self.collapsed.insert(key);
						} else {
							self.collapsed.remove(&key);
						}
					}
				}
				if !open && heads {
					continue;
				}
				let gap = ui.spacing().item_spacing;
				ui.spacing_mut().item_spacing = Vec2::new(8.0, 4.0);
				for row in its.chunks(cols) {
					ui.horizontal(|ui| row.iter().for_each(|it| item(ui, it)));
				}
				ui.spacing_mut().item_spacing = gap;
			}
		}).middle_scroll(ui);
		if groups.is_empty() {
			ui.label(egui::RichText::new(if owned { "Nothing in this section (uncheck “In inventory” to add items)" } else { "Nothing found" }).font(f_body(13.0)).color(p.muted));
		}
		if touched {
			save::recount_goals(d, &self.records);
		}
	}

	/// Enemies, the game's Enemy Information: place -> page (season) -> enemies with ticks, the card of the chosen enemy on the right.
	///
	/// «Враги» — Enemy Information: место → страница (время года) → враги с галками, справа карточка выбранного врага.
	pub(super) fn enemies(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
		let p = self.pal;
		let sheets = self.sheets(ctx);
		let Some(d) = self.data.as_mut() else { return };
		if self.mons.is_empty() {
			ui.label(egui::RichText::new("No enemy list in data.dat next to the program.").font(f_body(13.0)).color(p.muted));
			return;
		}
		let mut all = None;
		ui.horizontal(|ui| {
			ui.label(egui::RichText::new(format!("Logged {} of {}", save::beaten_n(d), self.mons.len())).font(f_semi(14.0)).color(p.text));
			ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
				if small_button(ui, &p, "Clear all", None, 28.0, true, p.muted).clicked() {
					all = Some(false);
				}
				if small_button(ui, &p, "Log all", None, 28.0, true, p.text).clicked() {
					all = Some(true);
				}
			});
		});
		if let Some(on) = all {
			log_all(d, &self.orig, &self.mons, &self.records, on);
		}
		ui.add_space(6.0);
		let full = ui.available_rect_before_wrap();
		let left = Rect::from_min_size(full.min, Vec2::new(300.0, full.height()));
		let right = Rect::from_min_max(Pos2::new(full.min.x + 314.0, full.min.y), full.max);
		ui.painter().rect_filled(left, 5, p.surface);
		let (mut fold, mut toggle, mut select) = (None, None, None);
		{
			let mut areas: Vec<(&str, Vec<(&str, Vec<usize>)>)> = Vec::new();
			for (i, m) in self.mons.iter().enumerate() {
				if areas.last().is_none_or(|a| a.0 != m.area) {
					areas.push((&m.area, Vec::new()));
				}
				let pages = &mut areas.last_mut().unwrap().1;
				if pages.last().is_none_or(|x| x.0 != m.season) {
					pages.push((&m.season, Vec::new()));
				}
				pages.last_mut().unwrap().1.push(i);
			}
			let done = |v: &[usize]| v.iter().filter(|&&i| save::beaten(d, self.mons[i].no)).count();
			let mut c = ui.new_child(egui::UiBuilder::new().max_rect(left.shrink(8.0)));
			egui::ScrollArea::vertical().id_salt("ny-enemies").auto_shrink([false, false]).show(&mut c, |ui| {
				let mut folder = |ui: &mut egui::Ui, key: String, title: &str, list: &[usize], indent: f32| {
					ui.horizontal(|ui| {
						if indent > 0.0 {
							ui.spacing_mut().item_spacing.x = 0.0;
							ui.add_space(indent);
						}
						if folder_row(ui, &p, self.mon_open.contains(&key), title, done(list), list.len()).clicked() {
							fold = Some(key);
						}
					});
				};
				let mut foes = |ui: &mut egui::Ui, list: &[usize], indent: f32| {
					for &i in list {
						let m = &self.mons[i];
						let (on, sel) = (save::beaten(d, m.no), self.mon_sel == Some(i));
						let (row, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 36.0), Sense::click());
						let r = Rect::from_min_max(Pos2::new(row.min.x + indent + 40.0, row.min.y), row.max);
						if sel || resp.hovered() {
							ui.painter().rect_filled(r, 5, if sel { p.sel } else { p.div2 });
						}
						row_border(ui.painter(), &p, r);
						let bx = Rect::from_center_size(Pos2::new(row.min.x + indent + 20.0, r.center().y), Vec2::splat(20.0));
						let b = ui.interact(bx.expand(4.0), ui.id().with(("foe", m.no)), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
						paint_tick(ui, bx, if on { 2 } else { 0 }, b.hovered());
						if b.on_hover_text(if on { "Logged — click to remove from the log" } else { "Not in the log — click to log" }).clicked() {
							toggle = Some((i, !on));
						}
						paint_text_clipped(ui, Rect::from_min_max(Pos2::new(r.min.x + 12.0, r.min.y), Pos2::new(r.max.x - 6.0, r.max.y)), &m.name, f_body(14.0), if on { p.text } else { p.muted }, Align2::LEFT_CENTER);
						if resp.clicked() {
							select = Some(i);
						}
					}
				};
				const STEP: f32 = 24.0;
				for (area, pages) in &areas {
					let whole: Vec<usize> = pages.iter().flat_map(|x| x.1.iter().copied()).collect();
					folder(ui, area.to_string(), area, &whole, 0.0);
					if !self.mon_open.contains(*area) {
						continue;
					}
					if let [one] = &pages[..] {
						foes(ui, &one.1, 0.0);
					} else {
						for (season, list) in pages {
							let key = format!("{area}/{season}");
							let open = self.mon_open.contains(&key);
							folder(ui, key, season, list, STEP);
							if open {
								foes(ui, list, STEP);
							}
						}
					}
					ui.add_space(4.0);
				}
			}).middle_scroll(&c);
		}
		if let Some(k) = fold
			&& !self.mon_open.remove(&k)
		{
			self.mon_open.insert(k);
		}
		if let Some((i, on)) = toggle {
			save::set_beaten(d, &self.orig, &self.mons, &self.mons[i], on);
			save::recount_goals(d, &self.records);
		}
		if select.is_some() {
			self.mon_sel = select;
		}
		ui.painter().rect(right, 5, p.surface, Stroke::new(1.0_f32, p.div), StrokeKind::Inside);
		let Some(m) = self.mon_sel.and_then(|i| self.mons.get(i)) else {
			ui.painter().text(right.center(), Align2::CENTER_CENTER, "Select an enemy on the left", f_body(14.0), p.muted);
			return;
		};
		let mut c = ui.new_child(egui::UiBuilder::new().max_rect(right.shrink(16.0)).id_salt("ny-page"));
		egui::ScrollArea::vertical().id_salt("ny-card").auto_shrink([false, false]).show(&mut c, |ui| {
			const BIG: f32 = 240.0;
			let w = ui.available_width();
			let (wide, pic) = (w >= BIG + 280.0, BIG.min(w));
			const INFO_H: f32 = 40.0 + 3.0 * 38.0 + 6.0 + 28.0;
			let (r, _) = ui.allocate_exact_size(Vec2::new(w, if wide { pic.max(INFO_H) + 8.0 } else { pic + 14.0 + INFO_H }), Sense::hover());
			let pt = ui.painter().clone();
			let fr = Rect::from_min_size(r.min, Vec2::splat(pic));
			pt.rect_filled(fr, 5, fish_tile(&p, true));
			if let Some(t) = self.pics.pack_sized(ctx, &format!("Nayuta/mons/{}.webp", m.model), pic - 8.0) {
				pt.image(t.id(), fr.shrink(4.0), UV_ALL, Color32::WHITE);
			}
			pt.rect_stroke(fr, 5, Stroke::new(1.0_f32, p.div), StrokeKind::Inside);
			let (x0, y0) = if wide { (fr.max.x + 20.0, r.min.y) } else { (r.min.x, fr.max.y + 14.0) };
			let sw = ((r.max.x - x0 - 10.0) / 2.0).min(190.0);
			paint_text_clipped(ui, Rect::from_min_max(Pos2::new(x0, y0), Pos2::new(r.max.x, y0 + 30.0)), &m.name, f_semi(20.0), p.text, Align2::LEFT_CENTER);
			for (col, row, name, v) in [(0, 0, "Lv", m.level), (0, 1, "HP", m.hp), (1, 1, "Mira", m.mira), (0, 2, "STR", m.str), (1, 2, "DEF", m.def)] {
				let b = Rect::from_min_size(Pos2::new(x0 + col as f32 * (sw + 10.0), y0 + 40.0 + row as f32 * 38.0), Vec2::new(sw, 32.0));
				pt.rect_filled(b, 5, p.div2);
				pt.text(Pos2::new(b.min.x + 10.0, b.center().y), Align2::LEFT_CENTER, name, f_body(14.0), p.muted);
				pt.text(Pos2::new(b.max.x - 10.0, b.center().y), Align2::RIGHT_CENTER, v, f_semi(15.0), p.text);
			}
			if let Some(it) = m.drop.and_then(|id| self.item_of.get(&id)).map(|&k| &self.items[k]) {
				let y = y0 + 40.0 + 3.0 * 38.0 + 6.0;
				pt.text(Pos2::new(x0, y + 14.0), Align2::LEFT_CENTER, "Drop", f_body(14.0), p.muted);
				if let Some(cell) = icon_cell(it) {
					paint_cell(ui, &sheets, cell, Rect::from_min_size(Pos2::new(x0 + 48.0, y), Vec2::splat(28.0)));
				}
				pt.text(Pos2::new(x0 + 84.0, y + 14.0), Align2::LEFT_CENTER, &it.name, f_body(14.0), p.text);
			}
			ui.add_space(6.0);
			for l in m.desc.lines().filter(|l| !l.is_empty()) {
				ui.label(egui::RichText::new(l).font(f_body(15.0)).color(p.text));
			}
		}).middle_scroll(&c);
	}

	/// Achievements, the game's Achievements page: name and count at the top, a grid of 8 in a row, the description at the bottom; a click: received or not.
	///
	/// «Достижения» — страница Achievements игры: название и счёт сверху, сетка 8 в ряд, описание снизу; щелчок — получено или нет.
	pub(super) fn achievements(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
		let p = self.pal;
		let sheet = self.art(ctx, "Nayuta/record.png");
		let list = &self.records;
		let Some(d) = self.data.as_mut().filter(|_| !list.is_empty()) else { return };
		let full = ui.max_rect();
		let top = Rect::from_min_size(full.min, Vec2::new(full.width(), 60.0));
		let foot = Rect::from_min_max(Pos2::new(full.min.x, full.max.y - 96.0), full.max);
		let grid = Rect::from_min_max(Pos2::new(full.min.x, top.max.y + 12.0), Pos2::new(full.max.x, foot.min.y - 12.0));
		let pt = ui.painter().clone();
		let tw = top.width() * 0.68;
		let (tb, cb) = (Rect::from_min_size(top.min, Vec2::new(tw, 60.0)), Rect::from_min_max(Pos2::new(top.min.x + tw + 16.0, top.min.y), top.max));
		for r in [tb, cb, grid, foot] {
			pt.rect(r, 5, p.surface, Stroke::new(2.0_f32, p.div), StrokeKind::Inside);
		}
		let sel = self.rec_sel.min(list.len() - 1);
		let cur = &list[self.rec_hover.filter(|&k| k < list.len()).unwrap_or(sel)];
		pt.text(tb.center(), Align2::CENTER_CENTER, &cur.name, f_body(24.0), p.text);
		let got: Vec<&Item> = list.iter().filter(|it| save::achieved(d, it)).collect();
		pt.text(cb.center(), Align2::CENTER_CENTER, format!("{}/{}  {}pt", got.len(), list.len(), got.iter().map(|it| it.price).sum::<i32>()), f_body(24.0), p.text);
		let (mut hover, mut toggle) = (None, None);
		let mut c = ui.new_child(egui::UiBuilder::new().max_rect(grid.shrink(14.0)));
		egui::ScrollArea::vertical().id_salt("ny-rec").auto_shrink([false, false]).show(&mut c, |ui| {
			let step = ui.available_width() / 8.0;
			let size = (step - 18.0).min(120.0);
			for (r0, row) in list.chunks(8).enumerate() {
				ui.horizontal(|ui| {
					ui.spacing_mut().item_spacing.x = 0.0;
					for (j, it) in row.iter().enumerate() {
						let i = r0 * 8 + j;
						let (cell, resp) = ui.allocate_exact_size(Vec2::new(step, size + 18.0), Sense::click());
						let ir = Rect::from_center_size(cell.center(), Vec2::splat(size));
						if let Some(t) = &sheet {
							let uv = Rect::from_min_size(Pos2::new((it.icon % 8) as f32 / 8.0, (it.icon / 8) as f32 / 8.0), Vec2::splat(1.0 / 8.0));
							ui.painter().image(t.id(), ir, uv, if save::achieved(d, it) { Color32::WHITE } else { Color32::from_rgba_premultiplied(70, 70, 70, 70) });
						}
						if i == sel {
							ui.painter().rect_stroke(ir.expand(5.0), 5, Stroke::new(4.0_f32, p.accent), StrokeKind::Outside);
						} else if resp.hovered() {
							ui.painter().rect_stroke(ir.expand(4.0), 5, Stroke::new(1.5_f32, p.muted), StrokeKind::Outside);
						}
						if resp.hovered() {
							hover = Some(i);
						}
						if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
							toggle = Some(i);
						}
					}
				});
			}
		}).middle_scroll(&c);
		if hover != self.rec_hover {
			self.rec_hover = hover;
			ctx.request_repaint();
		}
		let desc = cur.desc.trim();
		let k = ((foot.width() - 44.0) / text_w(ui, desc, f_body(22.0)).max(1.0)).min(1.0);
		pt.text(Pos2::new(foot.min.x + 22.0, foot.min.y + 30.0), Align2::LEFT_CENTER, desc, f_body(22.0 * k), p.text);
		let run = if cur.goal > 1 { format!("   {} / {}", save::item_count(d, cur.id).min(cur.goal), cur.goal) } else { String::new() };
		pt.text(Pos2::new(foot.min.x + 22.0, foot.min.y + 68.0), Align2::LEFT_CENTER, format!("{}pt{run}", cur.price), f_body(20.0), p.muted);
		if let Some(i) = toggle {
			self.rec_sel = i;
			let it = &list[i];
			let on = !save::achieved(d, it);
			save::set_achieved(d, list, it, on);
			self.status = if on { format!("“{}” — obtained", it.name) } else { format!("“{}” — not obtained again", it.name) };
		}
	}
}

/// "Log all / Clear all" of the enemy journal.
///
/// «Отметить всех / Снять всех» журнала врагов.
pub(super) fn log_all(d: &mut [u8], was: &[u8], mons: &[Mon], records: &[Item], on: bool) {
	for m in mons {
		if save::beaten(d, m.no) != on {
			save::set_beaten(d, was, mons, m, on);
		}
	}
	save::recount_goals(d, records);
}

fn paint_cell(ui: &egui::Ui, sheets: &[Option<egui::TextureHandle>; 2], (name, size, per, k): (&str, f32, u32, u32), r: Rect) {
	let Some(t) = &sheets[usize::from(name.ends_with("1.png"))] else { return };
	let s = t.size_vec2();
	let uv = Rect::from_min_size(Pos2::new((k % per) as f32 * size / s.x, (k / per) as f32 * size / s.y), Vec2::new(size / s.x, size / s.y));
	ui.painter().image(t.id(), r, uv, Color32::WHITE);
}

/// Item tip: name, what the equipment adds, the game's description.
///
/// Подсказка предмета: название, прибавки снаряжения, описание игры.
fn item_tip(ui: &mut egui::Ui, p: &Pal, it: &Item) {
	ui.set_max_width(360.0);
	ui.label(egui::RichText::new(&it.name).font(f_semi(13.5)).color(p.text));
	if kind::GEAR.contains(&it.kind) || it.kind == kind::ARTS {
		let parts: Vec<String> = ["STR", "INT", "DEF"].iter().zip(it.stats).filter(|(_, v)| *v > 0).map(|(n, v)| format!("{n} +{v}")).collect();
		if !parts.is_empty() {
			ui.label(egui::RichText::new(parts.join("  ")).font(f_semi(12.5)).color(p.text));
		}
	}
	if !it.desc.trim().is_empty() {
		ui.label(egui::RichText::new(it.desc.trim()).font(f_body(12.5)).color(p.text));
	}
}
