//! General tab of Crossbell-SaveEditor: Lloyd's notebook as a spread. On the left the Detective Notebook: the police emblem with the
//! stamp and the mayor's signature (Zero and Azure have their own), detective rank and DP, currency, difficulty, the detective's
//! rules, sepith, play time; on the right the Combat Notebook (battle counters) and the summary of the fishing notebook (the stamp is
//! from Azure's TOP page, in Zero too; Azure also has the duel medals). A narrow window has one page, everything below each
//! other. The notebook's text is the game's. The pictures are `<game>/general/*` in data.dat.
//!
//! Вкладка «Общее» Crossbell-SaveEditor — блокнот Ллойда разворотом. Слева — детективный блокнот: эмблема полиции с печатью и
//! подписью мэра (своя у Zero и Azure), ранг детектива и DP, валюта, сложность, правила детектива, сепит, время игры; справа —
//! боевой блокнот (счётчики боёв) и сводка рыболовного блокнота (печать — со страницы TOP Azure, и у Zero; у Azure — медали
//! дуэлей). Узкое окно — одна страница, всё друг под другом. Текст блокнота — как в игре. Картинки — `<игра>/general/*` в data.dat.

use super::*;

/// The detective's rules, the game's text.
///
/// Правила детектива — текст игры.
const GUIDELINES: [&str; 3] = ["Fulfill your mission as a noble defender of the law.", "Never turn your back on justice.", "Only those who seek the truth can grasp it."];

/// Width of the number fields (70 everywhere) and the height of a row.
///
/// Ширина полей цифр (везде 70) и высота строки.
const FIELD: f32 = 70.0;
const ROW_H: f32 = 27.0;

/// Ink of the emblem and stamps (white pictures with transparency are painted with this colour).
///
/// Чернила эмблемы и печатей (белые картинки с прозрачностью красятся этим цветом).
pub(super) fn ink(p: &Pal) -> Color32 {
	if p.dark { Color32::from_rgb(158, 176, 195) } else { Color32::from_rgb(92, 107, 126) }
}

/// Paper of the spread in `r`: `fold` is the fold (the left half of the sheet before it, the right half after it); None: only the right sheet, starting at the share `leaf` of the picture's width (0.53: without the fold, 0.5: the whole right sheet).
///
/// Бумага разворота в `r`: `fold` — сгиб (левая половина листа до него, правая — после); None — только правый лист,
/// с доли `leaf` ширины картинки (0.53 — без сгиба, 0.5 — весь правый лист).
pub(super) fn paper(ui: &egui::Ui, pages: &Option<egui::TextureHandle>, p: &Pal, r: Rect, radius: u8, fold: Option<f32>, leaf: f32) {
	ui.painter().rect_filled(r, radius, p.surface);
	if let Some(t) = pages {
		let part = |uv: Rect, rr: Rect, c: egui::CornerRadius| egui::Image::new(t).uv(uv).corner_radius(c).paint_at(ui, rr);
		match fold {
			None => part(Rect::from_min_max(Pos2::new(leaf, 0.0), Pos2::new(1.0, 1.0)), r, egui::CornerRadius::same(radius)),
			Some(f) => {
				let f = f.clamp(r.min.x + 1.0, r.max.x - 1.0);
				part(Rect::from_min_max(Pos2::ZERO, Pos2::new(0.5, 1.0)), Rect::from_min_max(r.min, Pos2::new(f, r.max.y)), egui::CornerRadius { nw: radius, sw: radius, ne: 0, se: 0 });
				part(Rect::from_min_max(Pos2::new(0.5, 0.0), Pos2::new(1.0, 1.0)), Rect::from_min_max(Pos2::new(f, r.min.y), r.max), egui::CornerRadius { nw: 0, sw: 0, ne: radius, se: radius });
			}
		}
	}
	ui.painter().rect_stroke(r, radius, Stroke::new(1.0_f32, p.div), StrokeKind::Inside);
}

/// Height of the first line's baseline above the top of the text.
///
/// Высота базовой линии первой строки над верхом надписи.
fn baseline(g: &egui::Galley) -> f32 {
	g.rows.first().and_then(|r| r.glyphs.first()).map_or(0.0, |x| x.pos.y)
}

fn layout(ui: &egui::Ui, text: &str, font: egui::FontId, col: Color32) -> std::sync::Arc<egui::Galley> {
	ui.fonts(|f| f.layout_no_wrap(text.to_string(), font, col))
}

/// Sepith crystal of the Sepith block, about 20 points high: the same 37x40 cut-out of the 64 cell as in `sepith_icon`, at the scale of a 32 cell; the icon's place (`room`) is unchanged, the caption doesn't move.
///
/// Кристалл сепита блока «Сепит» — ≈20 точек в высоту: та же вырезка 37 × 40 из клетки 64, что в `sepith_icon`, но в масштабе клетки 32; место под значок прежнее (`room`), подпись не сдвигается.
fn sepith_big(ui: &mut egui::Ui, atlas: &Option<egui::TextureHandle>, k: usize, room: Vec2) {
	let (b, _) = ui.allocate_exact_size(room, Sense::hover());
	if let Some(t) = atlas {
		let r = atlas_uv(t, save::CELL_SEPITH + k as u32);
		let (w, h) = (r.width() / 64.0, r.height() / 64.0);
		let uv = Rect::from_min_size(r.min + Vec2::new(0.0, 12.0 * h), Vec2::new(37.0 * w, 40.0 * h));
		let s = 32.0 / 64.0;
		ui.painter().image(t.id(), Rect::from_center_size(b.center(), Vec2::new(37.0 * s, 40.0 * s)), uv, Color32::WHITE);
	}
}

/// A line of text with wrapping.
///
/// Строка текста с переносом.
fn line(ui: &mut egui::Ui, text: &str, font: egui::FontId, col: Color32) {
	ui.add(egui::Label::new(egui::RichText::new(text).font(font).color(col)).wrap());
}

/// Field caption "text:" `w` wide, on one line with the field's number (the "num" font of the fields).
///
/// Подпись поля «текст:» шириной `w` — на одной линии с числом поля (шрифт полей «num»).
fn label(ui: &mut egui::Ui, w: f32, text: &str, p: &Pal) {
	ui.allocate_ui_with_layout(Vec2::new(w, ROW_H), egui::Layout::left_to_right(egui::Align::Center), |ui| {
		ui.set_min_width(w);
		ui.label(egui::RichText::new(format!("{text}:")).font(f_num(13.0)).color(p.muted));
	});
}

fn number(ui: &mut egui::Ui, v: &mut u32, max: u32, w: f32, suffix: &str) -> bool {
	ui.add_sized([w, ROW_H], egui::DragValue::new(v).range(0..=max).speed(drag_speed(max as f64)).clamp_existing_to_range(false).suffix(suffix)).changed()
}

/// Page heading: in a wide window on the baseline of a heading of the size `reference` (the headings of two columns of one row are on one line even with different fonts); in a narrow window an ordinary line.
///
/// Заголовок страницы: в широком окне — на базовой линии заголовка размера `reference` (заголовки двух колонок одного
/// ряда стоят на одной линии, даже если шрифт разный); в узком — обычной строкой.
fn aligned_head(ui: &mut egui::Ui, wide: bool, text: &str, size: f32, reference: f32, p: &Pal) {
	if !wide {
		line(ui, text, f_semi(size), p.text);
		return;
	}
	let head = layout(ui, text, f_semi(size), p.text);
	let refg = layout(ui, text, f_semi(reference), p.text);
	let (row, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), refg.size().y), Sense::hover());
	let y = row.min.y + baseline(&refg) - baseline(&head);
	ui.painter().galley(Pos2::new(row.min.x, y), head, p.text);
}

/// Two columns of a page row: in a wide window side by side (the first one `first_w` wide, the row `row_h` high), in a narrow one below each other.
///
/// Две колонки ряда страницы: в широком окне — рядом (первая шириной `first_w`, ряд высотой `row_h`), в узком — друг под другом.
fn columns(ui: &mut egui::Ui, wide: bool, id: &str, first_w: f32, row_h: f32, mut first: impl FnMut(&mut egui::Ui), mut second: impl FnMut(&mut egui::Ui)) {
	if !wide {
		first(ui);
		ui.add_space(12.0);
		second(ui);
		return;
	}
	let width = ui.available_width();
	let (rect, _) = ui.allocate_exact_size(Vec2::new(width, row_h), Sense::hover());
	let mut at = |name: &str, x: f32, w: f32| ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_size(rect.min + Vec2::new(x, 0.0), Vec2::new(w, row_h))).id_salt((id, name.to_string())));
	first(&mut at("left", 0.0, first_w));
	second(&mut at("right", first_w + 16.0, width - first_w - 16.0));
}

impl App {
	/// Picture of the game's notebook: `<game>/general/<name>.png`. Transparency as in the game (`premultiplied`): with `plain` the half-transparent ink of the emblem and stamp was almost white in the light theme.
	///
	/// Картинка книжки игры: `<игра>/general/<name>.png`. Прозрачность — как в игре (`premultiplied`): у полупрозрачных
	/// чернил эмблемы и печати при `plain` светлая тема выходила почти белой.
	pub(super) fn nb_tex(&self, ctx: &egui::Context, name: &str) -> Option<egui::TextureHandle> {
		self.pics.pack(ctx, &format!("{}/general/{name}.png", self.g.dir), egui::TextureOptions::LINEAR, premultiplied)
	}

	/// Paper of the spread by the window's theme.
	///
	/// Бумага разворота по теме окна.
	pub(super) fn pages_tex(&self, ctx: &egui::Context) -> Option<egui::TextureHandle> {
		self.nb_tex(ctx, if self.pal.dark { "pages-graphite" } else { "pages-light" })
	}

	pub(super) fn general(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
		let p = self.pal;
		let area = ui.max_rect();
		let spread = area.width() >= 826.0;
		let frame = area.expand2(Vec2::new(16.0, 10.0));
		let area = frame.shrink2(Vec2::new(15.0, 10.0));
		let pages = self.pages_tex(ctx);
		paper(ui, &pages, &p, frame, 5, spread.then(|| frame.center().x), 0.53);
		let center = frame.center().x;
		let gutter = (frame.width() * 0.025).round().min(30.0);
		let left = if spread { Rect::from_min_max(area.min, Pos2::new(center - gutter, area.max.y)) } else { area };
		let right = Rect::from_min_max(Pos2::new(center + gutter, area.min.y), Pos2::new(frame.max.x - 15.0, area.max.y));
		let mut nb = ui.new_child(egui::UiBuilder::new().max_rect(left).id_salt("crossbell-notebook"));
		let view_h = left.height();
		egui::ScrollArea::vertical().id_salt("notebook").auto_shrink([false, false]).show(&mut nb, |ui| {
			let end = if spread && ui.available_width() > left.width() - 1.0 { center - PAGE_PAD } else { ui.max_rect().max.x };
			let start = if spread { frame.min.x + PAGE_PAD } else { page_start(frame.min.x, frame.max.x) };
			self.save_fields(ui, ctx, view_h, (start, end));
			if !spread {
				ui.add_space(16.0);
				self.general_records(ui, ctx, (start, end));
			}
		}).middle_scroll(&nb);
		if spread {
			let mut cu = ui.new_child(egui::UiBuilder::new().max_rect(right).id_salt("crossbell-combat"));
			egui::ScrollArea::vertical().id_salt("combat").auto_shrink([false, false]).show(&mut cu, |ui| {
				let end = ui.max_rect().max.x;
				self.general_records(ui, ctx, (page_start(center, frame.max.x), end));
			}).middle_scroll(&cu);
		}
	}

	/// Left page: Detective Notebook, currency and difficulty, the detective's rules and sepith, play time (at the bottom of a page `view_h` high, if there is room).
	///
	/// Левая страница: детективный блокнот, валюта и сложность, правила детектива и сепит, время игры (внизу страницы
	/// высотой `view_h`, если место есть).
	fn save_fields(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, view_h: f32, page: (f32, f32)) {
		let p = self.pal;
		let atlas = self.icons(ctx);
		let insignia = self.nb_tex(ctx, "insignia");
		let g = self.g;
		let (title, sub) = self.sel.and_then(|i| self.slots.get(i)).map(|s| (s.title.clone(), s.sub.clone())).unwrap_or_default();
		let cell = |c: u32| atlas.as_ref().map(|t| (t.id(), atlas_uv(t, c)));
		let rank_rows: Vec<RankRow> = g.ranks.iter().zip(g.rank_rewards).map(|(&(r, t), id)| RankRow { name: r.into(), pts: t, rewards: if id == 0 { Vec::new() } else { vec![self.item_of.get(&id).map(|&k| &self.items[k]).map_or((None, format!("#{id}")), |it| (it.icon().and_then(cell), it.name.clone()))] } }).collect();
		let Some(d) = self.data.as_mut() else { return };
		let top = ui.cursor().min.y;
		let width = ui.available_width();
		let wide = width >= 660.0;
		ui.spacing_mut().item_spacing = Vec2::new(8.0, 6.0);
		title_line(ui, if title.is_empty() { "—" } else { title.as_str() }, 26.0, p.text, width);
		title_line(ui, &sub, 14.0, p.muted, width);
		ui.add_space(12.0);

		let d = std::cell::RefCell::new(d);
		columns(ui, wide, "crossbell-profile", (width * 0.655).round(), 220.0, |col| {
			let d = &mut **d.borrow_mut();
			let art_w = (if wide { 218.0 } else { 162.0f32 }).min(col.available_width() * 0.46).round();
			let (rect, _) = col.allocate_exact_size(Vec2::new(col.available_width(), 193.0), Sense::hover());
			let art = Rect::from_min_size(rect.min, Vec2::new(art_w, (art_w * 315.0 / 364.0).round()));
			if let Some(t) = &insignia {
				col.painter_at(rect).image(t.id(), art, UV_ALL, ink(&p));
			}
			let mut details = col.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_max(Pos2::new(art.max.x + 14.0, rect.min.y), rect.max)).id_salt("detective-profile"));
			details.spacing_mut().item_spacing = Vec2::new(8.0, 6.0);
			aligned_head(&mut details, wide, "Detective Notebook", if wide { 21.0 } else { 18.0 }, 21.0, &p);
			details.add_space(4.0);
			line(&mut details, "Lloyd Bannings", f_semi(22.0), p.text);
			line(&mut details, "Special Support Section", f_body(13.0), p.muted);
			let dp = save::u32_at(d, g.dp);
			let cur = g.ranks.iter().rposition(|&(_, t)| dp >= t);
			details.horizontal(|row| {
				label(row, 94.0, "Detective Rank", &p);
				row.label(egui::RichText::new(cur.map_or("—", |i| g.ranks[i].0)).font(f_num_semi(14.0)).color(p.text));
			});
			details.horizontal(|row| {
				label(row, 94.0, "DP", &p);
				let mut v = dp;
				let top = g.ranks.last().map_or(99_999, |r| r.1).max(dp);
				if number(row, &mut v, top, FIELD, "") {
					save::set_dp(g, d, v);
				}
				if !g.ranks.is_empty() {
					help_icon(row, &p, |ui| rank_table(ui, &p, "Detective ranks", "DP", &rank_rows, cur));
				}
			});
			if let Some(next) = g.ranks.get(cur.map_or(0, |i| i + 1)) {
				line(&mut details, &format!("{1} more to {0}", next.0, next.1 - dp), f_body(12.5), p.muted);
			}
		}, |col| {
			let d = &mut **d.borrow_mut();
			col.spacing_mut().item_spacing = Vec2::new(8.0, 6.0);
			aligned_head(col, wide, "Currency", 16.0, 21.0, &p);
			for (text, at) in [("Mira", g.mira), ("Tokens", g.tokens)] {
				col.horizontal(|row| {
					label(row, 74.0, text, &p);
					let mut v = save::u32_at(d, at);
					if number(row, &mut v, 9_999_999, FIELD, "") {
						save::set_u32(d, at, v);
					}
				});
			}
			col.add_space(10.0);
			line(col, "Difficulty", f_semi(16.0), p.text);
			col.horizontal(|row| {
				label(row, 74.0, "Difficulty", &p);
				let mut v = save::difficulty(g, d);
				let v0 = v;
				let cur = save::DIFFICULTY.iter().find(|x| x.0 == v).map_or_else(|| format!("? ({v})"), |x| x.1.to_string());
				combo_height(row, ROW_H);
				egui::ComboBox::from_id_salt("diff").width(94.0).selected_text(cur).show_ui(row, |ui| {
					for (k, t) in save::DIFFICULTY {
						ui.selectable_value(&mut v, k, t);
					}
				});
				if v != v0 {
					save::set_difficulty(g, d, v);
				}
			});
			let was = save::ng_plus(g, d);
			let mut on = was;
			checkbox(col, &p, &mut on, "New Game+", 16.0, f_body(13.0)).on_hover_text(if g.ng_flag == 724 {
				"Second playthrough: the request Strange Phenomenon in the Geofront appears (Geofront B Sector, frozen halls and a boss), the battle tutorial is skipped. The save's own flag."
			} else {
				"Second playthrough: the Scarlet Wetlands and locked passages open (Geofront C and D, Ursula Road, Wetlands, Old Mine), different fights in Knox Forest and the Castle of Mirrors, new Mariabell lines. The save's own flag."
			});
			if on != was {
				save::set_ng_plus(g, d, on);
			}
		});

		ui.add_space(if wide { 22.0 } else { 16.0 });
		let (rule, _) = ui.allocate_exact_size(Vec2::new(width, 1.0), Sense::hover());
		page_rule(ui, page, rule.min.y, Stroke::new(1.0_f32, p.div));
		ui.add_space(11.0);

		columns(ui, wide, "crossbell-notes", (width * 0.48).round(), 165.0, |col| {
			col.spacing_mut().item_spacing = Vec2::new(8.0, 6.0);
			aligned_head(col, wide, "Detective’s Guidelines", 16.0, 16.0, &p);
			col.add_space(4.0);
			for (i, t) in GUIDELINES.iter().enumerate() {
				line(col, &format!("{}. {t}", i + 1), f_body(14.0), p.muted);
			}
		}, |col| {
			let d = &mut **d.borrow_mut();
			col.spacing_mut().item_spacing = Vec2::new(8.0, 6.0);
			aligned_head(col, wide, "Sepith", 16.0, 16.0, &p);
			let per_row = if col.available_width() >= 327.0 { 2 } else { 1 };
			for first in (0..SEPITH.len()).step_by(per_row) {
				col.horizontal(|row| {
					for k in first..(first + per_row).min(SEPITH.len()) {
						sepith_big(row, &atlas, k, Vec2::new(21.0, ROW_H));
						label(row, 46.0, SEPITH[k], &p);
						let o = g.sepith + k * 4;
						let mut v = save::u32_at(d, o);
						if number(row, &mut v, 99_999, FIELD, "") {
							save::set_u32(d, o, v);
						}
					}
				});
			}
		});
		let d = d.into_inner();

		let used = ui.cursor().min.y - top;
		ui.add_space((view_h - used - PLAY_TIME_H).max(18.0));
		let (r, _) = ui.allocate_exact_size(Vec2::new(width, PLAY_TIME_H), Sense::hover());
		let total = save::u32_at(d, g.time);
		if let Some((h, m, s)) = play_time_block(ui, r, (p.text, p.muted), (total / 3600, total / 60 % 60, total % 60), 9_999) {
			save::set_u32(d, g.time, h * 3600 + m * 60 + s);
		}
	}

	/// Right page: Combat Notebook and the summary of the fishing notebook (if the game has fishing).
	///
	/// Правая страница: боевой блокнот и сводка рыболовного блокнота (если у игры есть рыбалка).
	fn general_records(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, page: (f32, f32)) {
		self.combat_notebook(ui);
		if self.fish.is_empty() {
			return;
		}
		let (g, p) = (self.g, self.pal);
		let Some(d) = self.data.as_ref() else { return };
		let counts = fish::counts(g, d, &self.fish);
		ui.add_space(18.0);
		let (rule, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 6.0), Sense::hover());
		page_rule(ui, page, rule.center().y, Stroke::new(1.0_f32, p.div));
		ui.add_space(10.0);
		ui.label(egui::RichText::new("Fishing Notebook").font(f_semi(22.0)).color(p.text));
		let atlas = self.fish_tex(ctx, "fishnote.png");
		let stamp = self.nb_tex(ctx, "fishing-stamp");
		let scale = (ui.available_width() / 692.0).min(0.9);
		let (page, _) = ui.allocate_exact_size(Vec2::new(692.0, 453.0) * scale, Sense::hover());
		let Some(atlas) = &atlas else { return };
		let c = Canvas { pt: ui.painter_at(page), tex: atlas, o: page.min, base: Pos2::ZERO, k: scale };
		let Some(d) = self.data.as_ref() else { return };
		let medals = fish_tab::summary(ui, &c, &p, g, d, counts, stamp.as_ref(), &self.items, &self.item_of);
		if !medals.is_empty() {
			let d = self.data.as_mut().unwrap();
			for (n, on) in medals {
				fish::set_medal(g, d, &fish::medals(g)[n], on);
			}
		}
	}

	/// Combat Notebook: the heading with the count of logged enemies and the battle counters (in two columns if they fit).
	///
	/// Боевой блокнот: заголовок со счётом записанных врагов и счётчики боёв (в две колонки, если влезают).
	fn combat_notebook(&mut self, ui: &mut egui::Ui) {
		let (p, g) = (self.pal, self.g);
		let Some(d) = self.data.as_mut() else { return };
		let label_font = f_num(13.0);
		let field = Vec2::new(FIELD, 26.0);
		let spacing = 12.0;
		let label_w = save::BATTLE_STATS.iter().map(|(nm, _)| layout(ui, &format!("{nm}:"), label_font.clone(), p.muted).size().x).fold(0.0, f32::max).ceil();
		let cols = if ui.available_width() >= 2.0 * (label_w + spacing + field.x) + 16.0 { 2 } else { 1 };
		ui.spacing_mut().item_spacing = Vec2::new(spacing, 6.0);
		ui.add_space(4.0);
		let journal: HashMap<String, [u8; 4]> = save::journal(g, d).into_iter().collect();
		let recorded = self.mons.iter().filter(|m| journal.get(&m.id).is_some_and(|&f| save::journal_full(f))).count();
		let info = format!("Information Recorded {recorded}/{}", self.mons.len());
		let title = "Combat Notebook";
		let width = ui.available_width();
		let (tw, iw) = (layout(ui, title, f_semi(26.0), p.text).size().x, layout(ui, &info, f_body(18.0), p.text).size().x);
		let scale = ((width - 20.0) / (tw + iw)).min(1.0);
		if scale >= 0.72 {
			let title_g = layout(ui, title, f_semi(26.0 * scale), p.text);
			let info_g = layout(ui, &info, f_body(18.0 * scale), p.text);
			let (head, _) = ui.allocate_exact_size(Vec2::new(width, 34.0), Sense::hover());
			let y = head.center().y - title_g.size().y / 2.0;
			let base = y + baseline(&title_g);
			let x = head.max.x - info_g.size().x;
			let by = base - baseline(&info_g);
			ui.painter().galley(Pos2::new(head.min.x, y), title_g, p.text);
			ui.painter().galley(Pos2::new(x, by), info_g, p.text);
		} else {
			ui.label(egui::RichText::new(title).font(f_semi(26.0)).color(p.text));
			line(ui, &info, f_body(18.0), p.text);
		}
		ui.add_space(12.0);
		for row in save::BATTLE_STATS.chunks(cols) {
			ui.horizontal(|ui| {
				for (nm, off) in row {
					ui.allocate_ui_with_layout(Vec2::new(label_w, field.y), egui::Layout::left_to_right(egui::Align::Center), |c| {
						c.set_min_width(label_w);
						c.label(egui::RichText::new(format!("{nm}:")).font(label_font.clone()).color(p.muted));
					});
					let at = g.battle + off;
					let mut v = save::u16_at(d, at);
					if ui.add_sized(field, egui::DragValue::new(&mut v).range(0..=65_535).speed(drag_speed(65_535.0)).clamp_existing_to_range(false)).changed() {
						save::set_u16(d, at, v);
					}
				}
			});
		}
	}
}
