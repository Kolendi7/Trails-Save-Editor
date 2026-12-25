//! General tab of Calvard-SaveEditor: the game's notebook. On the left: the profile (card with the rank by SP), currency, difficulty
//! and time, motto (in Horizon the notebook's charter), sepith; on the right: L.G.C. Alignment on squared paper and the symbols.
//! Daybreak II has two notebooks (Van, Swin and Nadia), Horizon has three (Van, Rean, Kevin), like the game's "Switch Notebooks".
//! Every game has its own pictures: `<game>/general/*` in data.dat. The notebook's text is the game's.
//!
//! Вкладка «Общее» Calvard-SaveEditor — записная книжка игры. Слева — профиль (карточка с рангом по SP), валюта, сложность и время,
//! девиз (у Horizon — устав книжки), сепит; справа — L.G.C. Alignment на клетчатом листе и символы. У Daybreak II две книжки (Ван,
//! Свин и Надия), у Horizon три (Ван, Рин, Кевин) — как «Switch Notebooks» игры. Картинки у каждой игры свои: `<игра>/general/*`
//! в data.dat. Текст книжки — как в игре.

use super::*;

/// Horizon notebook: card heading, portrait, card fields (country, name, workplace in one or two lines, position), heading and picture of the charter, symbols and their colour on the graphite sheet.
///
/// Книжка Horizon: заголовок карточки, портрет, поля карточки (страна, имя, место работы в одну или две строки, должность),
/// заголовок и картинка устава, символы и цвет символов на графитовом листе.
struct Notebook {
	name: &'static str,
	head: &'static str,
	face: &'static str,
	card: [Option<&'static str>; 5],
	rules: &'static str,
	text: &'static str,
	symbols: &'static str,
	ink: Option<Color32>,
}

/// Horizon notebooks (portraits, charters and emblems are the game's textures note0 / note4 from asset_image_eng).
///
/// Книжки Horizon (портреты, уставы и гербы — текстуры игры note0 / note4 из asset_image_eng).
const HZ: [Notebook; 3] = [
	Notebook { name: "Van Arkride", head: "Agency Profile", face: "van", card: [Some("The Republic of Calvard"), Some("Van Arkride"), Some("Arkride Solutions"), None, Some("Spriggan")], rules: "Company Motto", text: "motto", symbols: "symbols", ink: Some(Color32::from_rgb(0xdd, 0xd6, 0xc7)) },
	Notebook { name: "Rean Schwarzer", head: "Academy Profile", face: "rean", card: [Some("The Erebonian Empire"), Some("Rean Schwarzer"), Some("Thors Military Academy"), Some("Branch Campus"), Some("Class VII Instructor")], rules: "Academy Charter", text: "charter-rean", symbols: "symbols-rean", ink: None },
	Notebook { name: "Kevin Graham", head: "Church Profile", face: "kevin", card: [Some("The Holy City of Arteria"), Some("Kevin Graham"), Some("Septian Church"), Some("Gralsritter"), Some("Fifth Dominion")], rules: "Gralsritter Principles", text: "charter-kevin", symbols: "symbols-kevin", ink: None },
];

/// Colour of the "Associated Symbols" caption picture on the graphite sheet.
///
/// Цвет подписи-картинки «Associated Symbols» на графитовом листе.
const INK_CAPTION: Color32 = Color32::from_rgb(0x9d, 0xc0, 0xdb);

fn white_a(a: u8) -> Color32 {
	Color32::from_rgba_premultiplied(a, a, a, a)
}

fn text_w(ui: &egui::Ui, text: &str, font: egui::FontId) -> f32 {
	ui.fonts(|f| f.layout_no_wrap(text.to_string(), font, Color32::WHITE).size().x)
}

/// A picture fitted into `r` with its own proportions: centred or from the top left corner.
///
/// Картинка, вписанная по своей пропорции в `r`: по центру или от левого верхнего угла.
fn fit(pt: &egui::Painter, t: &Option<egui::TextureHandle>, r: Rect, top_left: bool) {
	if let Some(t) = t
		&& r.width() > 0.0
		&& r.height() > 0.0
	{
		let z = t.size_vec2();
		let s = z * (r.width() / z.x).min(r.height() / z.y);
		let to = if top_left { Rect::from_min_size(r.min, s) } else { Rect::from_center_size(r.center(), s) };
		pt.image(t.id(), to, UV_ALL, Color32::WHITE);
	}
}

fn heading(ui: &mut egui::Ui, text: &str, p: &Pal) {
	ui.label(egui::RichText::new(text).font(f_semi(17.0)).color(p.text));
}

fn number(ui: &mut egui::Ui, w: f32, h: f32, v: &mut u32, max: u32, suffix: &str) -> egui::Response {
	ui.spacing_mut().interact_size.y = h;
	ui.spacing_mut().button_padding = Vec2::new(2.0, 1.0);
	if ui.style().override_font_id.is_none() {
		ui.style_mut().override_font_id = Some(f_num(13.0));
	}
	ui.add_sized([w, h], egui::DragValue::new(v).range(0..=max).speed(drag_speed(max as f64)).clamp_existing_to_range(false).suffix(suffix))
}

/// "Caption — field" row: the caption in small type `width` wide, then whatever `draw` draws.
///
/// Строка «подпись — поле»: подпись мелким шрифтом в ширину `width`, дальше — что нарисует `draw`.
fn row<R>(ui: &mut egui::Ui, label: &str, width: f32, p: &Pal, draw: impl FnOnce(&mut egui::Ui) -> R) -> R {
	ui.horizontal(|row| {
		let (r, _) = row.allocate_exact_size(Vec2::new(width, 22.0), Sense::hover());
		paint_label_fit(row, &row.painter_at(r), r, label, 12.0, f_num(13.0), p.muted);
		draw(row)
	})
	.inner
}

/// Pictures of the tab (taken before the slot's data is edited: loading needs `&mut self`).
///
/// Картинки вкладки (берутся до правки данных слота: загрузка — через `&mut self`).
struct Art {
	book: Option<egui::TextureHandle>,
	rule: Option<egui::TextureHandle>,
	profile: Option<egui::TextureHandle>,
	face: Option<egui::TextureHandle>,
	motto: Option<egui::TextureHandle>,
	sticker: Option<egui::TextureHandle>,
	chart: Option<egui::TextureHandle>,
	caption: Option<egui::TextureHandle>,
	gallery: Option<egui::TextureHandle>,
	/// photos of the Geneses by their places on the sheet (Daybreak: the found ones, Daybreak II: 1–7 and the right look of the 8th): picture, top left corner, taken away or not
	///
	/// фото Геннезисов по местам листа (Daybreak — найденные, Daybreak II — 1–7 и нужный вид 8-го): картинка, левый верхний угол, забран ли
	geneses: Vec<(egui::TextureHandle, Vec2, bool)>,
	/// the tallest motto picture of this game: the sepith below it (narrow window) must not move when the notebook is switched
	///
	/// самая высокая картинка девиза этой игры: сепит под ним (узкое окно) не должен ездить при смене книжки
	motto_tall: f32,
}

/// "Collected Geneses" sheet: size and top left corners of the photos, from note_main.lay (overlapping, as in the game); Daybreak has seven,
/// Daybreak II also has the 8th and, in the finale, the old genesis-old-N.
///
/// Лист «Collected Geneses»: размер и левые верхние углы фото — note_main.lay (внахлёст, как в игре); у Daybreak семь, у Daybreak II
/// ещё 8-е, в финале — старые genesis-old-N.
const GENESES1_SIZE: Vec2 = Vec2::new(516.0, 353.0);
const GENESES1_AT: [(f32, f32); 7] = [(0.0, 16.0), (124.0, 7.0), (248.0, 0.0), (368.0, 45.0), (26.0, 176.0), (161.0, 201.0), (262.0, 168.0)];
const GENESES_SIZE: Vec2 = Vec2::new(544.0, 362.0);
const GENESES_AT: [(f32, f32); 8] = [(7.0, 16.0), (131.0, 7.0), (255.0, 0.0), (392.0, 40.0), (0.0, 176.0), (135.0, 201.0), (266.0, 168.0), (392.0, 200.0)];
/// Motto: its share of the game's picture, the same size in all games; the sepith stands in the same place in all notebooks: it is
/// measured from the widest caption (555 points), not from its own; on a narrow page, as much as fits next to the sepith (262).
///
/// Девиз: доля от картинки игры, один размер у всех игр; сепит стоит на одном месте у всех книжек — отсчёт от самой широкой
/// надписи (555 точек), а не от своей; узкая страница — сколько помещается рядом с сепитом (262).
const MOTTO_K: f32 = 0.7;
const MOTTO_WIDE: f32 = 555.0;
const SEPITH_ROOM: f32 = 262.0;

/// Notebook sheet (General and Fishing tabs): the game's own sheet picture and a frame.
///
/// Лист записной книжки (вкладки «Общее» и «Рыбалка»): картинка листа своей игры, рамка.
pub(super) fn book_paper(ui: &egui::Ui, r: Rect, book: &Option<egui::TextureHandle>, p: &Pal) {
	let pt = ui.painter();
	pt.rect_filled(r, 5, if p.dark { Color32::from_rgb(48, 50, 54) } else { Color32::from_rgb(246, 247, 248) });
	if let Some(t) = book {
		egui::Image::new(t).corner_radius(5).paint_at(ui, r);
	}
	pt.rect_stroke(r, 5, Stroke::new(2.0_f32, if p.dark { p.div } else { Color32::from_rgb(164, 166, 173) }), StrokeKind::Inside);
}

/// Squared paper on the right: a whole number of squares with similar margins on all sides.
///
/// Клетчатый лист справа: целое число клеток с близкими отступами со всех сторон.
fn grid_bounds(page: Rect) -> (Rect, usize, usize, f32) {
	let margin = (page.width().min(page.height()) * 0.1).floor().min(30.0);
	let (w, h) = ((page.width() - 2.0 * margin).max(1.0), (page.height() - 2.0 * margin).max(1.0));
	let ideal = (w / 32.0).clamp(20.0, 25.0);
	let target = (h / ideal).round().max(1.0) as i32;
	let mut best: Option<(usize, usize, f32, f32)> = None;
	for rows in (target - 5).max(1)..=target + 5 {
		let rows = rows as usize;
		let cols = ((w * rows as f32 / h).round() as usize).max(1);
		let step = (w / cols as f32).min(h / rows as f32);
		let score = ((w - cols as f32 * step) - (h - rows as f32 * step)).abs() + 0.6 * (step - ideal).abs() + (19.0 - step).max(0.0) * 6.0;
		if best.is_none_or(|b| score < b.3) {
			best = Some((cols, rows, step, score));
		}
	}
	let (cols, rows, step, _) = best.unwrap_or((1, 1, 20.0, 0.0));
	(Rect::from_center_size(page.center(), Vec2::new(cols as f32 * step, rows as f32 * step)), cols, rows, step)
}

impl App {
	/// Notebook picture: `<game>/general/<name>.png` (Horizon) or `.webp` (Daybreak, Daybreak II).
	///
	/// Картинка книжки: `<игра>/general/<name>.png` (Horizon) или `.webp` (Daybreak, Daybreak II).
	pub(super) fn nb(&mut self, ctx: &egui::Context, name: &str) -> Option<egui::TextureHandle> {
		self.art(ctx, &format!("gen:{name}.png")).or_else(|| self.art(ctx, &format!("gen:{name}.webp")))
	}
	/// The same in one colour (dark theme), if a colour is given.
	///
	/// То же одним цветом (тёмная тема), если цвет задан.
	fn nb_ink(&mut self, ctx: &egui::Context, name: &str, ink: Option<Color32>) -> Option<egui::TextureHandle> {
		match ink {
			Some(c) => self.art_ink(ctx, &format!("gen:{name}.png"), c).or_else(|| self.art_ink(ctx, &format!("gen:{name}.webp"), c)),
			None => self.nb(ctx, name),
		}
	}

	pub(super) fn general(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
		page_scroll(ui, |ui, back| self.general_page(ui, back, ctx));
	}

	/// The General sheet in `ui.max_rect()`, the paper goes on `back`; returns the bottom edge of the contents.
	///
	/// Лист «Общего» в `ui.max_rect()`, бумага — на `back`; отдаёт нижний край содержимого.
	fn general_page(&mut self, ui: &mut egui::Ui, back: &mut egui::Ui, ctx: &egui::Context) -> f32 {
		let game = self.game.unwrap_or(0);
		let (db2, horizon) = (game == 1, game == 2);
		let dark = self.pal.dark;
		let theme = if dark { "graphite" } else { "light" };
		let nb = &HZ[self.hz_notebook.min(2)];
		let duo = db2 && self.db2_notebook == 1;
		let geneses: Vec<(egui::TextureHandle, Vec2, bool)> = match self.data.as_ref() {
			Some(d) if db2 => {
				let s = save::geneses(d);
				(0..8)
					.filter(|&i| i < 7 || s.eighth > 0 || s.old)
					.filter_map(|i| {
						let name = if s.old {
							format!("genesis-old-{}", i + 1)
						} else if i < 7 {
							format!("genesis-{}", i + 1)
						} else {
							format!("genesis-8-{}", s.eighth)
						};
						self.nb(ctx, &name).map(|t| (t, Vec2::from(GENESES_AT[i]), s.taken[i] && !s.old))
					})
					.collect()
			}
			Some(d) if !horizon => {
				let found = save::geneses1(d);
				(0..7).filter(|&i| found[i]).filter_map(|i| self.nb(ctx, &format!("genesis-{}", i + 1)).map(|t| (t, Vec2::from(GENESES1_AT[i]), false))).collect()
			}
			_ => Vec::new(),
		};
		let mottos: Vec<String> = if horizon {
			HZ.iter().map(|x| format!("{}{}", x.text, if dark { "-dark" } else { "" })).collect()
		} else if db2 {
			vec![format!("motto-{theme}"), format!("motto-duo-{theme}")]
		} else {
			vec![format!("motto-{theme}")]
		};
		let motto_name = mottos[if horizon { self.hz_notebook.min(2) } else { usize::from(duo) }].clone();
		let motto_tall = mottos.iter().filter_map(|n| self.nb(ctx, n)).map(|t| t.size_vec2().y).fold(0.0, f32::max);
		let art = Art {
			geneses,
			motto_tall,
			book: self.nb(ctx, &format!("book-{theme}")),
			rule: self.nb(ctx, "rule"),
			profile: self.nb(ctx, &format!("{}-{theme}", if duo { "profile-duo" } else { "profile" })),
			face: if horizon { self.nb(ctx, nb.face) } else { None },
			motto: self.nb(ctx, &motto_name),
			sticker: self.nb(ctx, &if horizon { format!("alignment-sticker-{theme}") } else { format!("alignment-{theme}") }),
			chart: self.nb(ctx, &match (horizon, dark) {
				(true, true) => "alignment-chart-graphite".into(),
				(true, false) => "alignment-chart".into(),
				(false, true) => "chart-graphite".to_string(),
				(false, false) => "chart".to_string(),
			}),
			caption: if horizon { self.nb_ink(ctx, "associated", dark.then_some(INK_CAPTION)) } else { self.nb(ctx, &format!("caption-{theme}")) },
			gallery: if horizon { self.nb_ink(ctx, nb.symbols, if dark { nb.ink } else { None }) } else { None },
		};
		let atlas = self.icons(ctx);
		let g = self.g;
		let cell = |c: u32| atlas.as_ref().map(|t| (t.id(), atlas_uv(t, c)));
		let rank_rows: Vec<RankRow> = g.ranks.iter().zip(g.rank_rewards).map(|(&(r, t), rew)| RankRow { name: r.into(), pts: t, rewards: rew.iter().filter(|&&i| i > 0).map(|&i| self.items.iter().find(|it| it.id == i).map_or((None, format!("#{i}")), |it| (it.icon.and_then(cell), it.en.clone()))).collect() }).collect();
		let (title, sub) = self.sel.and_then(|i| self.slots.get(i)).map(|s| (if s.chapter.is_empty() { s.title.clone() } else { s.chapter.clone() }, s.sub.clone())).unwrap_or_default();
		let mut db2_nb = self.db2_notebook;
		let mut hz_nb = self.hz_notebook;
		let chrome = self.pal;
		let mut pal = chrome;
		if !dark {
			pal.text = Color32::from_rgb(29, 39, 48);
			pal.muted = Color32::from_rgb(62, 75, 83);
		}
		let area = ui.max_rect();
		let Some(d) = self.data.as_mut() else { return area.max.y };

		let mut book = area.expand2(Vec2::new(16.0, 10.0));
		let sheet = back.max_rect().expand2(Vec2::new(16.0, 10.0));
		book_paper(back, sheet, &art.book, &chrome);
		ui.spacing_mut().item_spacing = Vec2::new(5.0, 3.0);
		let w = area.width() - 5.0;
		let left = ((w - 36.0) * 0.5).floor();
		let x0 = book.min.x + 15.0;
		let left_end = area.min.x + left + 4.0;
		let mut tu = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_max(Pos2::new(x0, area.min.y), Pos2::new(left_end, area.max.y))).id_salt("chapter"));
		tu.spacing_mut().item_spacing = Vec2::new(5.0, 3.0);
		title_line(&mut tu, if title.is_empty() { "—" } else { title.as_str() }, 24.0, pal.text, left_end - x0);
		title_line(&mut tu, &sub, 13.0, pal.muted, left_end - x0);
		let top = tu.cursor().min.y + 3.0;
		let height = area.max.y - top - PLAY_TIME_H - 14.0;

		let left_low = {
			let mut au = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_max(Pos2::new(x0, top + 11.0), Pos2::new(left_end, top + 11.0 + height))).id_salt("agency"));
			let ui = &mut au;
			ui.spacing_mut().item_spacing = Vec2::new(5.0, 3.0);
			let w = ui.available_width();
			let bp = save::total_sp(g, d);
			if db2 || horizon {
				ui.horizontal(|row| {
					heading(row, if db2 { "Company Information" } else { nb.head }, &pal);
					row.with_layout(egui::Layout::right_to_left(egui::Align::Center), |part| {
						let names: Vec<&str> = if db2 { vec!["Van Arkride", "Swin & Nadia"] } else { HZ.iter().map(|x| x.name).collect() };
						let v = if db2 { &mut db2_nb } else { &mut hz_nb };
						egui::ComboBox::from_id_salt(if db2 { "db2_notebook" } else { "hz_notebook" }).width((if db2 { 125.0f32 } else { 140.0 }).min(w * 0.4)).selected_text(names[(*v).min(names.len() - 1)]).show_ui(part, |ui| {
							for (i, n) in names.iter().enumerate() {
								ui.selectable_value(v, i, *n);
							}
						});
					});
				});
			} else {
				heading(ui, "Company Information", &pal);
			}
			let rule = |ui: &mut egui::Ui| {
				let (r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 5.0), Sense::hover());
				let r = Rect::from_x_y_ranges(book.min.x + PAGE_PAD..=book.center().x - PAGE_PAD, r.y_range());
				match (&art.rule, dark) {
					(Some(t), false) => {
						ui.painter().image(t.id(), r, UV_ALL, Color32::WHITE);
					}
					_ => {
						ui.painter().line_segment([r.left_center(), r.right_center()], Stroke::new(1.0_f32, pal.div));
					}
				}
			};
			rule(ui);
			let gap = 12.0;
			let card_w = ((w - gap) * 0.57).floor();
			let settings_w = w - card_w - gap;
			let k = 1.0f32.min(card_w / 566.0).min((height * 0.48).max(100.0) / 360.0);
			let top_h = (360.0 * k).max(207.0);
			let (prow, _) = ui.allocate_exact_size(Vec2::new(w, top_h), Sense::hover());
			let card = Rect::from_min_size(prow.min, Vec2::new(566.0, 360.0) * k);
			let at = |x: f32, y: f32| Pos2::new(card.min.x + x * k, card.min.y + y * k);
			let pt = ui.painter().clone();
			match &art.profile {
				Some(t) => {
					pt.image(t.id(), card, UV_ALL, Color32::WHITE);
				}
				None => {
					pt.rect_filled(card, 5, if dark { Color32::from_rgb(51, 53, 57) } else { Color32::from_rgb(246, 247, 248) });
				}
			}
			fit(&pt, &art.face, Rect::from_min_size(at(23.0, 83.0), Vec2::new(172.0, 242.0) * k), false);
			let ink = if dark { Color32::from_rgb(234, 237, 242) } else { Color32::from_rgb(28, 31, 33) };
			let mut paper_pal = chrome;
			paper_pal.text = ink;
			let rank = save::office_rank(g, bp).to_string();
			let mut labels: Vec<(f32, f32, &str, f32)> = Vec::new();
			if horizon {
				for (i, (x, y, size)) in [(160.0, 38.0, 26.0), (305.0, 93.0, 24.0), (315.0, 130.0, 20.0), (315.0, 160.0, 20.0), (315.0, 204.0, 20.0)].into_iter().enumerate() {
					if let Some(t) = nb.card[i] {
						labels.push((x, y, t, size));
					}
				}
				labels.push((344.0, 264.0, &rank, 38.0));
			} else {
				labels.push((330.0, 270.0, &rank, 36.0));
			}
			for (x, y, t, size) in labels {
				pt.text(at(x, y), Align2::LEFT_CENTER, t, f_semi((size * k).max(10.0)), ink);
			}
			let (sp_top, sp_bottom) = if horizon { (281.0, 313.0) } else { (289.0, 320.0) };
			let sp_c = at(if horizon { 352.0 } else { 365.0 }, (sp_top + sp_bottom) / 2.0);
			let (sp_w, sp_h) = ((70.0 * k).clamp(36.0, 70.0), ((sp_bottom - sp_top - 6.0) * k).min(22.0));
			{
				let mut f = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_center_size(sp_c, Vec2::new(sp_w, sp_h))).id_salt("total_sp"));
				f.style_mut().override_font_id = Some(f_num((sp_h * 0.73).min(13.0)));
				f.spacing_mut().button_padding = Vec2::new(2.0, 1.0);
				f.spacing_mut().interact_size = Vec2::new(sp_w, sp_h);
				let (fill, line) = if dark { (Color32::from_rgb(55, 60, 67), Color32::from_rgb(108, 115, 126)) } else { (chrome.surface, chrome.div) };
				let v = f.visuals_mut();
				v.override_text_color = Some(ink);
				for wv in [&mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active] {
					wv.weak_bg_fill = fill;
					wv.bg_fill = fill;
					wv.bg_stroke = Stroke::new(1.0_f32, line);
				}
				let mut sp = bp;
				let top = g.ranks.last().map_or(9_999, |r| r.1).max(bp);
				let r = f.add_enabled_ui(save::any_quest_done(g, d), |f| number(f, sp_w, sp_h, &mut sp, top, "")).inner;
				if r.changed() {
					save::set_total_sp(g, d, sp);
				}
				r.on_hover_text(if g.sp_extra.is_some() { "The game counts SP from completed quests plus an extra amount; the difference goes into that extra amount" } else { "The game counts SP from completed quests; the difference goes into those quests' bonuses" });
			}
			{
				let mut hu = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_center_size(Pos2::new(sp_c.x + sp_w / 2.0 + 15.0, sp_c.y), Vec2::splat(18.0))).id_salt("sp_help"));
				let sp = save::total_sp(g, d);
				let cur = g.ranks.iter().rposition(|&(_, t)| sp >= t);
				help_icon(&mut hu, &paper_pal, |ui| rank_table(ui, &paper_pal, "Agency ranks", "SP", &rank_rows, cur));
			}
			{
				let mut su = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_size(Pos2::new(prow.min.x + card_w + gap, prow.min.y), Vec2::new(settings_w, top_h))).id_salt("profile_settings"));
				self_settings(&mut su, g, d, &pal);
			}
			ui.add_space(5.0);
			heading(ui, if horizon { nb.rules } else { "Company Motto" }, &pal);
			rule(ui);
			let remaining = (ui.max_rect().max.y - ui.cursor().min.y - 3.0).max(1.0);
			let (details, _) = ui.allocate_exact_size(Vec2::new(w, remaining), Sense::hover());
			let free = ((w - 11.0) * 0.43).max(w - 11.0 - SEPITH_ROOM);
			let k = MOTTO_K.min(free / MOTTO_WIDE);
			let motto_w = (MOTTO_WIDE * k).round();
			let size = art.motto.as_ref().map_or(Vec2::new(510.0, 184.0), |t| t.size_vec2());
			let motto = Rect::from_min_size(details.min, Vec2::new((size.x * k).round(), (size.y * k).round()));
			fit(&ui.painter_at(motto), &art.motto, motto, !horizon);
			let beside = Pos2::new(details.min.x + motto_w + 11.0, details.min.y);
			let at = if details.max.x - beside.x < 230.0 { Pos2::new(details.min.x, motto.min.y + motto.height().max((art.motto_tall * k).round()) + 6.0) } else { beside };
			let mut su = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_max(at, Pos2::new(details.max.x, details.max.y.max(at.y + 1.0)))).id_salt("sepith"));
			sepith(&mut su, g, d, &pal, &atlas);
			su.min_rect().max.y.max(motto.max.y)
		};

		let footer = (area.max.y - PLAY_TIME_H).max(left_low + 6.0);
		{
			let t = save::playtime(g, d);
			let r = Rect::from_min_max(Pos2::new(x0, footer), Pos2::new(left_end, footer + PLAY_TIME_H));
			if let Some((h, m, s)) = play_time_block(ui, r, (pal.text, pal.muted), ((t / 3600.0) as u32, (t % 3600.0 / 60.0) as u32, (t % 60.0) as u32), 9_999) {
				save::set_playtime(g, d, (h * 3600 + m * 60 + s) as f64 + t.fract());
			}
		}
		book.max.y = book.max.y.max(footer + PLAY_TIME_H);

		{
			let mut ru = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_max(Pos2::new(book.center().x, book.min.y), book.max)).id_salt("right_page"));
			right_page(&mut ru, g, d, &pal, &art, game);
		}
		self.db2_notebook = db2_nb;
		self.hz_notebook = hz_nb;
		footer + PLAY_TIME_H
	}
}

/// Currency and difficulty, to the right of the card.
///
/// Валюта и сложность — справа от карточки.
fn self_settings(ui: &mut egui::Ui, g: &save::Profile, d: &mut [u8], pal: &Pal) {
	let width = ui.max_rect().width();
	ui.spacing_mut().item_spacing = Vec2::new(4.0, 2.0);
	let label_w = (width * 0.49).round().min(105.0);
	let list_w = (width - label_w - 9.0).min(79.0);
	let field_w = list_w.min(70.0);
	heading(ui, "Currency", pal);
	for (label, at) in [("Mira", Some(g.mira)), (g.token_name, g.s_token), ("Casino Tokens", g.casino)] {
		if let Some(o) = at {
			row(ui, label, label_w, pal, |r| {
				let mut v = save::u32_at(d, o);
				if number(r, field_w, 22.0, &mut v, 9_999_999, "").changed() {
					save::set_u32(d, o, v);
				}
			});
		}
	}
	ui.add_space(3.0);
	heading(ui, "Difficulty", pal);
	let (mut cmd, mut fld) = save::difficulty(g, d);
	let old = (cmd, fld);
	const CMD: [&str; 5] = ["Very Easy", "Easy", "Normal", "Hard", "Nightmare"];
	const FLD: [&str; 3] = ["Easy", "Normal", "Hard"];
	row(ui, "Command Battle", label_w, pal, |r| {
		combo_height(r, 22.0);
		egui::ComboBox::from_id_salt("difficulty0").width(list_w).selected_text(CMD.get(cmd as usize).copied().unwrap_or("?")).show_ui(r, |ui| {
			for (i, t) in CMD.iter().enumerate() {
				ui.selectable_value(&mut cmd, i as u32, *t);
			}
		});
	});
	row(ui, "Field Battle", label_w, pal, |r| {
		combo_height(r, 22.0);
		egui::ComboBox::from_id_salt("difficulty1").width(list_w).selected_text(FLD.get((fld as usize).wrapping_sub(1)).copied().unwrap_or("?")).show_ui(r, |ui| {
			for (i, t) in FLD.iter().enumerate() {
				ui.selectable_value(&mut fld, i as u32 + 1, *t);
			}
		});
	});
	if (cmd, fld) != old {
		save::set_difficulty(g, d, cmd, fld);
	}
	ui.add_space(3.0);
	let was = save::ng_plus(d);
	let mut on = was;
	checkbox(ui, pal, &mut on, "New Game+", 16.0, f_body(13.0)).on_hover_text("Second playthrough: tutorials are skipped; this game has no extra content for it. The save's own flag; it doesn't carry over items or levels.");
	if on != was {
		save::set_ng_plus(d, on);
	}
}

/// Sepith: two columns of "icon, caption, field".
///
/// Сепит: две колонки «значок, подпись, поле».
fn sepith(ui: &mut egui::Ui, g: &save::Profile, d: &mut [u8], pal: &Pal, atlas: &Option<egui::TextureHandle>) {
	let width = ui.max_rect().width().min(356.0);
	heading(ui, "Sepith", pal);
	let row_h = if width >= 300.0 { 26.0 } else { 22.0 };
	let (label_w, number_w) = sepith_cols(ui, &SEPITH, 12.0, width - 12.0 - 2.0 * 22.0);
	for first in (0..SEPITH.len()).step_by(2) {
		let (r, _) = ui.allocate_exact_size(Vec2::new(width, row_h), Sense::hover());
		for (k, nm) in SEPITH.iter().enumerate().skip(first).take(2) {
			let col = k - first;
			let (x, y) = (r.min.x + col as f32 * (22.0 + label_w[0] + number_w + 12.0), r.min.y);
			let ir = Rect::from_min_size(Pos2::new(x, y), Vec2::new(18.0, row_h));
			if let Some(t) = atlas {
				ui.painter_at(ir).image(t.id(), Rect::from_center_size(ir.center(), Vec2::splat(28.0)), atlas_uv(t, save::cells::SEPITH + k as u32), Color32::WHITE);
			}
			let lr = Rect::from_min_size(Pos2::new(x + 22.0, y), Vec2::new((label_w[col] - 4.0).max(1.0), row_h));
			let label = format!("{nm}:");
			paint_label_fit(ui, &ui.painter_at(lr), lr, &label, 12.0, f_num(13.0), pal.muted);
			let mut f = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_size(Pos2::new(x + 22.0 + label_w[col], y), Vec2::new(number_w, row_h))).id_salt(("sepith", k)));
			let o = g.sepith + 4 * k;
			let mut v = save::u32_at(d, o);
			if number(&mut f, number_w, row_h, &mut v, 99_999, "").changed() {
				save::set_u32(d, o, v);
			}
		}
	}
}

/// Right page: squared paper, the L.G.C. sticker with the chart, levels with their point fields, symbols.
///
/// Правая страница: клетчатый лист, наклейка L.G.C. с диаграммой, уровни с полями опыта, символы.
fn right_page(ui: &mut egui::Ui, g: &save::Profile, d: &mut [u8], pal: &Pal, art: &Art, game: usize) {
	let (db2, horizon) = (game == 1, game == 2);
	let names = ["Law", "Gray", "Chaos"];
	let levels: [usize; 3] = std::array::from_fn(|k| save::lgc_level(g, k, save::lgc(g, d, k)).0);
	let exact: [f32; 3] = std::array::from_fn(|k| save::lgc_exact(g, k, save::lgc(g, d, k)));
	let page = ui.max_rect();
	let (board, cols, rows, step) = grid_bounds(page);
	ui.painter_at(page).text(Pos2::new(board.min.x, (page.min.y + board.min.y) / 2.0), Align2::LEFT_CENTER, "L.G.C. Alignment", f_semi(17.0), pal.text);
	let pt = ui.painter_at(board);
	let line = Stroke::new(1.0_f32, if pal.dark { white_a(37) } else { Color32::from_rgba_premultiplied(0, 0, 0, 29) });
	for i in 1..cols {
		let x = board.min.x + i as f32 * step;
		pt.line_segment([Pos2::new(x, board.min.y), Pos2::new(x, board.max.y)], line);
	}
	for i in 1..rows {
		let y = board.min.y + i as f32 * step;
		pt.line_segment([Pos2::new(board.min.x, y), Pos2::new(board.max.x, y)], line);
	}
	pt.rect_stroke(board, 0, Stroke::new(1.0_f32, if pal.dark { Color32::from_rgb(163, 159, 142) } else { Color32::from_rgb(151, 148, 131) }), StrokeKind::Inside);

	let inner = board.shrink(9.0);
	let side = inner.width() >= 365.0;
	let name_cols = ((88.0 / step).ceil() as usize).min(cols.saturating_sub(4).max(1));
	let control_cols = name_cols + 2;
	let control_col = if side { cols.saturating_sub(control_cols + 1) } else { cols.saturating_sub(control_cols) / 2 };
	let grid_x = |c: f32| board.min.x + c * step;
	let grid_y = |r: f32| board.min.y + r * step;
	let chart_space = if side { grid_x(control_col as f32) - inner.min.x - 8.0 } else { inner.width() };
	let scale = (chart_space / 576.0).min(inner.height() * if side { 0.54 } else { 0.38 } / 320.0).clamp(0.1, 1.0);
	let chart_size = Vec2::new(576.0, 320.0) * scale;
	let chart_o = Pos2::new(inner.min.x + (chart_space - chart_size.x) / 2.0, inner.min.y + 2.0);
	let mut cu = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_size(chart_o, chart_size)).id_salt("lgc_chart"));
	match (&art.sticker, &art.chart) {
		(Some(bg), Some(ch)) => lgc_game(&mut cu, bg, ch, levels, exact, save::lgc_max(g), g.lgc_digits, scale, pal.dark),
		_ => lgc_chart(&mut cu, pal, levels, save::lgc_max(g)),
	}
	let chart_bottom = chart_o.y + chart_size.y;
	let control_top = if side { chart_o.y + ((chart_size.y - 3.0 * step) / 2.0).max(0.0) } else { chart_bottom + 3.0 };
	let first_row = (((control_top - board.min.y) / step).round() as i64).clamp(1, (rows as i64 - 4).max(1)) as usize;
	for (i, nm) in names.iter().enumerate() {
		let y = grid_y((first_row + i) as f32);
		let lr = Rect::from_min_size(Pos2::new(grid_x(control_col as f32) + 2.0, y + 2.0), Vec2::new(name_cols as f32 * step - 4.0, step - 4.0));
		pt.rect_filled(lr, 3, if pal.dark { Color32::from_rgb(48, 50, 54) } else { Color32::from_rgb(246, 247, 248) });
		let caption = format!("{nm} · LV {}", levels[i]);
		let nr = Rect::from_min_size(Pos2::new(grid_x((control_col + name_cols) as f32) + 2.0, y + 2.0), Vec2::splat(step - 4.0));
		let value = save::lgc(g, d, i);
		let steps = g.lgc_steps[i];
		let limit = steps.last().copied().unwrap_or(99_999_999).max(value);
		let dw = text_w(ui, &limit.to_string(), f_num(12.0));
		let num_font = f_num((12.0 * (nr.width() - 3.0) / dw.max(1.0)).min(12.0));
		let cr = Rect::from_min_max(Pos2::new(lr.min.x + 2.0, lr.min.y), Pos2::new(lr.max.x - 2.0, lr.max.y));
		paint_label_fit(ui, &ui.painter_at(lr), cr, &caption, 12.0, num_font.clone(), pal.text);
		let mut nu = ui.new_child(egui::UiBuilder::new().max_rect(nr).id_salt(("lgc_points", i)));
		nu.style_mut().override_font_id = Some(num_font);
		nu.spacing_mut().button_padding = Vec2::new(1.0, 1.0);
		nu.spacing_mut().interact_size = nr.size();
		let mut v = value;
		if number(&mut nu, nr.width(), nr.height(), &mut v, limit, "").changed() {
			save::set_lgc(g, d, i, v);
			save::give_mare_form(g, d, i);
		}
		let mut hu = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_center_size(Pos2::new(grid_x((control_col + name_cols) as f32 + 1.5), y + step / 2.0), Vec2::splat(18.0))).id_salt(("lgc_help", i)));
		help_icon(&mut hu, pal, |ui| {
			let rows: Vec<[String; 2]> = steps.iter().enumerate().map(|(k, x)| [format!("LV {}", g.lgc_first + k), x.to_string()]).collect();
			tip_table(ui, pal, "Alignment EXP", ["Level", "EXP"], &rows, levels[i].checked_sub(g.lgc_first));
		});
	}
	let symbols_y = chart_bottom.max(grid_y((first_row + 3) as f32)) + 6.0;
	let available = (inner.max.y - symbols_y).max(0.0);
	if available <= 0.0 {
		return;
	}
	let cap_h = (available * 0.24).min(43.0);
	let caption = Rect::from_min_size(Pos2::new(inner.min.x + inner.width() * 0.13, symbols_y), Vec2::new(inner.width() * 0.74, cap_h));
	fit(&ui.painter_at(caption), &art.caption, caption, false);
	let gw = inner.width() * if horizon { 0.76 } else { 0.94 };
	let gallery = Rect::from_min_size(Pos2::new(inner.center().x - gw / 2.0, symbols_y + cap_h), Vec2::new(gw, available - cap_h));
	fit(&ui.painter_at(gallery), &art.gallery, gallery, false);
	if gallery.width() > 0.0 && gallery.height() > 0.0 {
		let size = if db2 { GENESES_SIZE } else { GENESES1_SIZE };
		let k = (gallery.width() / size.x).min(gallery.height() / size.y);
		let o = Rect::from_center_size(gallery.center(), size * k).min;
		for (t, at, taken) in &art.geneses {
			let tint = if *taken { Color32::from_gray(128) } else { Color32::WHITE };
			ui.painter_at(gallery).image(t.id(), Rect::from_min_size(o + *at * k, t.size_vec2() * k), UV_ALL, tint);
		}
	}
}
