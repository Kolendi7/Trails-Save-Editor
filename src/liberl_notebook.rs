//! General tab of Liberl-SaveEditor: the bracer's notebook as in the game. On the left: the badge, portraits, branch and rank, requests,
//! battles, BP, save parameters, sepith and the guild's stamp; on the right: in Sky 1st the bracer's history up to the slot's chapter,
//! in Sky 2nd the guild's charter. Every game has its own pictures: `<game>/general/*` in data.dat. The notebook's text is the game's.
//!
//! Вкладка «Общее» Liberl-SaveEditor — книжка брейсера, как в игре. Слева — значок, портреты, филиал и ранг, поручения, бои, BP,
//! параметры сохранения, сепит и печать гильдии; справа — у Sky 1st история брейсера до главы слота, у Sky 2nd — устав гильдии.
//! Картинки у каждой игры свои: `<игра>/general/*` в data.dat. Текст книжки — как в игре.

use super::*;

/// The bracer's history (Sky 1st), in the order of the game's notebook.
///
/// История брейсера (Sky 1st) — по порядку, как в книжке игры.
const STORIES: [&str; 12] = [
	"Passed certification exam and became a junior bracer.",
	"Assigned to the Rolent Bracer Guild in the Kingdom of Liberl.",
	"Received Recommendation for Senior Bracer Status (Rolent).",
	"Transferred to the Bose Bracer Guild.",
	"Received Recommendation for Senior Bracer Status (Bose).",
	"Transferred to the Ruan Bracer Guild.",
	"Received Recommendation for Senior Bracer Status (Ruan).",
	"Transferred to the Zeiss Bracer Guild.",
	"Received Recommendation for Senior Bracer Status (Zeiss).",
	"Transferred to the Grancel Bracer Guild.",
	"Received Recommendation for Senior Bracer Status (Grancel).",
	"Officially promoted to senior bracer.",
];

/// Guild branch by the chapter of Sky 1st: prologue: Rolent, 1: Bose, 2: Ruan, 3: Zeiss, final: Grancel.
///
/// Филиал гильдии по главе Sky 1st: пролог — Rolent, 1 — Bose, 2 — Ruan, 3 — Zeiss, финальная — Grancel.
const BRANCH: [&str; 5] = ["Rolent", "Bose", "Ruan", "Zeiss", "Grancel"];

/// Joshua in the Sky 2nd notebook (picture, caption), the game's table t_notemenu NoteMainPartnerInfo: an empty place; flag 0x59D8 (chapter 7):
/// "Joshua Astray"; flag 0x61FE (epilogue and clear data): "Joshua Bright", another photo. The last row whose flag is set is used
/// (sora_2nd.exe 0x427750).
///
/// Joshua в книжке Sky 2nd (картинка, подпись) — таблица игры t_notemenu NoteMainPartnerInfo: пустое место; флаг 0x59D8 (глава 7) — «Joshua
/// Astray»; флаг 0x61FE (эпилог и данные о прохождении) — «Joshua Bright», фото другое. Действует последняя строка, чей флаг стоит
/// (sora_2nd.exe 0x427750).
fn partner(d: &[u8]) -> (&'static str, &'static str) {
	if ls::story_flag(d, 0x61FE) {
		("joshua-bright", "Joshua Bright")
	} else if ls::story_flag(d, 0x59D8) {
		("joshua-astray", "Joshua Astray")
	} else {
		("joshua-blank", "")
	}
}

/// The guild's charter (Sky 2nd): article heading and text.
///
/// Устав гильдии (Sky 2nd): заголовок статьи и текст.
const PROTOCOL: [(&str, &str); 4] = [
	("Article 1 · Basic Ideology", "Bracers defend peace and public safety across national borders."),
	("Article 2 · Protecting Civilians", "When civilians are in danger, bracers must protect their lives and rights."),
	("Article 3 · National Authority", "The guild has no authority to detain state officials or investigate sovereign governments and their institutions."),
	("Senior Bracer Ranks", "Senior bracers progress from G to A. A plus sign indicates an intermediate rank."),
];

/// The slot's chapter from the description the game writes: 0: prologue, 1–3: chapters, 4: final, 5: clear data (None: not recognised); the second value: a save at the end of a chapter ("…End").
///
/// Глава слота — из описания, которое пишет игра: 0 пролог, 1–3 главы, 4 финальная, 5 — данные после прохождения (None —
/// не распознана); второе — сохранение в конце главы («…End» / «…Конец»).
fn chapter(title: &str, sub: &str) -> (Option<usize>, bool) {
	let t = title.to_lowercase();
	let end = {
		let s = sub.trim_end().to_lowercase();
		s.ends_with("end") || s.ends_with("\u{43a}\u{43e}\u{43d}\u{435}\u{446}")
	};
	let c = if t.contains("clear") || t.contains("\u{43e}\u{447}\u{438}\u{441}\u{442}") {
		Some(5)
	} else if t.contains("final") || t.contains("\u{444}\u{438}\u{43d}\u{430}\u{43b}\u{44c}\u{43d}") {
		Some(4)
	} else if let Some(n) = ["chapter", "\u{433}\u{43b}\u{430}\u{432}\u{430}"].iter().find_map(|w| t.find(w).and_then(|i| t[i + w.len()..].trim_start().chars().next()?.to_digit(10))) {
		Some(n as usize)
	} else if t.contains("prologue") || t.contains("\u{43f}\u{440}\u{43e}\u{43b}\u{43e}\u{433}") {
		Some(0)
	} else {
		None
	};
	(c, end)
}

/// How many history lines there are by a chapter: transfer to a branch and recommendation, two per chapter; at the end of a chapter the recommendation is already there.
///
/// Сколько строк истории к главе: перевод в филиал и рекомендация — по две на главу; в конце главы — уже с рекомендацией.
fn story_count((c, end): (Option<usize>, bool)) -> usize {
	match c {
		None | Some(5..) => STORIES.len(),
		Some(c) => (2 + 2 * c + usize::from(end)).min(STORIES.len()),
	}
}

/// Lines of a text wrapped to a width.
///
/// Строки текста при переносе по ширине.
fn wrap_rows(ui: &egui::Ui, text: &str, font: egui::FontId, width: f32) -> Vec<String> {
	let g = ui.fonts(|f| f.layout(text.to_string(), font, Color32::WHITE, width.max(1.0)));
	g.rows.iter().map(|r| r.glyphs.iter().map(|g| g.chr).collect()).collect()
}

fn text_w(ui: &egui::Ui, text: &str, font: egui::FontId) -> f32 {
	ui.fonts(|f| f.layout_no_wrap(text.to_string(), font, Color32::WHITE).size().x)
}

/// A picture fitted into `r` with its own proportions (centred).
///
/// Картинка, вписанная по своей пропорции в `r` (по центру).
fn sprite(pt: &egui::Painter, t: &Option<egui::TextureHandle>, r: Rect) {
	if let Some(t) = t {
		let z = t.size_vec2();
		let s = (r.width() / z.x).min(r.height() / z.y);
		pt.image(t.id(), Rect::from_center_size(r.center(), z * s), UV_ALL, Color32::WHITE);
	}
}

/// Notebook spread: each half of the sheet is stretched to its own width, the fold is at the border of the pages (`fold`).
///
/// Разворот книжки: половины листа тянутся каждая до своей ширины, сгиб — по границе страниц (`fold`).
fn paper(ui: &egui::Ui, pages: &Option<egui::TextureHandle>, p: &Pal, r: Rect, radius: u8, fold: f32) {
	let pt = ui.painter();
	pt.rect_filled(r, radius, if p.dark { Color32::from_rgb(48, 50, 54) } else { Color32::from_rgb(246, 247, 248) });
	if let Some(t) = pages {
		let f = fold.clamp(r.min.x + 1.0, r.max.x - 1.0);
		egui::Image::new(t).uv(Rect::from_min_max(Pos2::ZERO, Pos2::new(0.5, 1.0))).corner_radius(egui::CornerRadius { nw: radius, sw: radius, ne: 0, se: 0 }).paint_at(ui, Rect::from_min_max(r.min, Pos2::new(f, r.max.y)));
		egui::Image::new(t).uv(Rect::from_min_max(Pos2::new(0.5, 0.0), Pos2::new(1.0, 1.0))).corner_radius(egui::CornerRadius { nw: 0, sw: 0, ne: radius, se: radius }).paint_at(ui, Rect::from_min_max(Pos2::new(f, r.min.y), r.max));
	}
	pt.rect_stroke(r, radius, Stroke::new(2.0_f32, if p.dark { p.div } else { Color32::from_rgb(164, 166, 173) }), StrokeKind::Inside);
}

/// "Caption — value" row: the caption on the left `width` wide (a long one shrinks), on one line with the number of a field `field_w` wide (the field's font follows its width, see `number`); on the right, the place for the field.
///
/// Строка «подпись — значение»: подпись слева в ширину `width` (длинная ужимается) на одной линии с числом поля шириной
/// `field_w` (шрифт поля — по его ширине, см. `number`), справа — место под поле.
fn row_ui(ui: &mut egui::Ui, text: &str, width: f32, height: f32, field_w: f32, p: &Pal) -> egui::Ui {
	let (r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), height), Sense::hover());
	let label = Rect::from_min_size(r.min, Vec2::new(width, height));
	paint_label_fit(ui, &ui.painter_at(label), Rect::from_min_max(label.min, Pos2::new(label.max.x - 2.0, label.max.y)), text, 13.0, f_num((field_w * 0.27).min(13.0)), p.muted);
	let mut row = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_max(Pos2::new(r.min.x + width + 4.0, r.min.y), r.max)).layout(egui::Layout::left_to_right(egui::Align::Center)).id_salt(("sky_row", text)));
	row.spacing_mut().item_spacing = Vec2::new(4.0, 2.0);
	row.spacing_mut().interact_size = Vec2::new(0.0, height);
	row.spacing_mut().button_padding = Vec2::new(2.0, 1.0);
	row
}

/// Number field (width and height are given, the font follows the field's width).
///
/// Поле числа (ширина и высота заданы, шрифт — по ширине поля).
fn number(ui: &mut egui::Ui, width: f32, height: f32, v: &mut u32, max: u32, suffix: &str) -> bool {
	ui.style_mut().override_font_id = Some(f_num((width * 0.27).min(13.0)));
	ui.add_sized([width, height], egui::DragValue::new(v).range(0..=max).speed(drag_speed(max as f64)).clamp_existing_to_range(false).suffix(suffix)).changed()
}

fn heading(ui: &mut egui::Ui, text: &str, p: &Pal) {
	ui.label(egui::RichText::new(text).font(f_semi(17.0)).color(p.text));
}

/// Pictures of the tab for one game.
///
/// Картинки вкладки одной игры.
struct Art {
	pages: Option<egui::TextureHandle>,
	senior: Option<egui::TextureHandle>,
	estelle: Option<egui::TextureHandle>,
	joshua: Option<egui::TextureHandle>,
	seal: Option<egui::TextureHandle>,
}

impl App {
	/// Notebook picture of the game `g`: `<game>/general/<name>.png` or `.webp`.
	///
	/// Картинка книжки игры `g`: `<игра>/general/<name>.png` или `.webp`.
	fn nb_tex(&self, ctx: &egui::Context, g: Sky, name: &str) -> Option<egui::TextureHandle> {
		["png", "webp"].iter().find_map(|ext| {
			let n = format!("{}/general/{name}.{ext}", sky_folder(g));
			self.pics.get(ctx, &n, egui::TextureOptions::LINEAR, premultiplied, || kiseki_tool::pack::get(&n))
		})
	}

	pub(super) fn general(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
		page_scroll(ui, |ui, back| self.general_page(ui, back, ctx));
	}

	/// The General sheet in `ui.max_rect()`, the paper goes on `back`; returns the bottom edge of the contents.
	///
	/// Лист «Общего» в `ui.max_rect()`, бумага — на `back`; отдаёт нижний край содержимого.
	fn general_page(&mut self, ui: &mut egui::Ui, back: &mut egui::Ui, ctx: &egui::Context) -> f32 {
		let bottom = ui.max_rect().max.y;
		let Some(gk) = self.game else { return bottom };
		let second = gk == Sky::Second;
		let chrome = self.pal;
		let mut pal = chrome;
		if !chrome.dark {
			pal.text = Color32::from_rgb(29, 69, 87);
			pal.muted = Color32::from_rgb(58, 77, 86);
			pal.div = Color32::from_rgb(159, 167, 164);
		}
		let (joshua, joshua_name) = if second { self.loaded.as_ref().map_or(("joshua-blank", ""), |l| partner(&l.data)) } else { ("joshua", "Joshua Bright") };
		let art = Art {
			pages: self.nb_tex(ctx, gk, if chrome.dark { "pages-graphite" } else { "pages-light" }),
			senior: self.nb_tex(ctx, gk, "senior"),
			estelle: self.nb_tex(ctx, gk, "estelle"),
			joshua: self.nb_tex(ctx, gk, joshua),
			seal: self.nb_tex(ctx, gk, "seal"),
		};
		let atlas = self.atlas(ctx);
		let g = self.profile();
		let cell = |c: u32| atlas.as_ref().filter(|_| c != 0).map(|t| (t.id(), atlas_uv(t, c)));
		let rank_rows: Vec<RankRow> = g.ranks.iter().map(|&(r, t, rew)| RankRow { name: r.into(), pts: t, rewards: rew.iter().filter(|&&i| i > 0).map(|i| self.item_of.get(i).map_or((None, format!("#{i}")), |&k| (cell(self.items[k].icon), self.items[k].name.clone()))).collect() }).collect();
		let (title, sub) = self.cur.and_then(|i| self.slots.get(i)).map(|s| (s.title.clone(), s.sub.clone())).unwrap_or_default();
		let ch = chapter(&title, &sub);
		let Some(d) = self.loaded.as_mut().map(|l| &mut l.data) else { return bottom };

		let area = ui.max_rect();
		let body = area.expand2(Vec2::new(16.0, 10.0));
		let area = body.shrink2(Vec2::new(15.0, 10.0));
		let width = area.width() - 4.0;
		let gap = 14.0;
		let left = ((width - gap) * 0.56).floor();
		let sheet = back.max_rect().expand2(Vec2::new(16.0, 10.0));
		paper(back, &art.pages, &chrome, sheet, 5, area.min.x + left + gap / 2.0);
		let mut tu = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_max(area.min, Pos2::new(area.min.x + left, area.max.y))).id_salt("chapter"));
		tu.spacing_mut().item_spacing = Vec2::new(6.0, 3.0);
		title_line(&mut tu, if title.is_empty() { "-" } else { title.as_str() }, 24.0, pal.text, left);
		title_line(&mut tu, &sub, 13.0, pal.muted, left);
		let top = tu.cursor().min.y + 5.0;
		let footer_top = area.max.y - PLAY_TIME_H;
		let upper = footer_top - top - 6.0;
		let panel = |ui: &mut egui::Ui, id: &str, x: f32, y: f32, w: f32, h: f32| ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_size(Pos2::new(area.min.x + x, y), Vec2::new(w, h))).id_salt(id));

		let mut left_end = 0.0f32;
		{
		let mut ui_l = panel(ui, "profiles", 0.0, top, left, upper);
		let ui = &mut ui_l;
		let w = ui.available_width();
		let bp = ls::total_bp(g, d);
		let cur = g.ranks.iter().rposition(|&(_, t, _)| bp >= t);
		heading(ui, "Bracer Notebook", &pal);
		ui.add_space(4.0);
		let compact = upper < 490.0;
		let row_h = if compact { 19.0 } else { 22.0 };
		let face_h = (upper - if compact { 322.0 } else { 315.0 }).clamp(48.0, 220.0);
		let (faces, _) = ui.allocate_exact_size(Vec2::new(w, face_h + 32.0), Sense::hover());
		let face_w = (w * 0.41).floor();
		let pt = ui.painter().clone();
		sprite(&pt, &art.senior, Rect::from_min_size(faces.min + Vec2::new(4.0, 7.0), Vec2::splat((w * 0.1).min(57.0))));
		for (i, (t, name)) in [(&art.estelle, "Estelle Bright"), (&art.joshua, joshua_name)].into_iter().enumerate() {
			let x = faces.min.x + w * 0.11 + i as f32 * face_w;
			if !name.is_empty() {
				pt.text(Pos2::new(x + face_w / 2.0, faces.min.y + 13.0), Align2::CENTER_CENTER, name, f_semi(if w >= 450.0 { 20.0 } else { 16.0 }), pal.text);
			}
			let fr = Rect::from_min_size(Pos2::new(x + 6.0, faces.min.y + 31.0), Vec2::new(face_w - 12.0, face_h));
			if joshua == "joshua-blank" && i == 1 && !pal.dark {
				if let Some(t) = t {
					let z = t.size_vec2();
					let r = Rect::from_center_size(fr.center(), z * (fr.width() / z.x).min(fr.height() / z.y));
					pt.rect(r, 2, Color32::from_rgb(226, 224, 220), Stroke::new(1.0_f32, Color32::from_rgb(186, 182, 176)), egui::StrokeKind::Inside);
				}
			}
			sprite(&pt, t, fr);
		}
		ui.add_space(6.0);
		let (rule, _) = ui.allocate_exact_size(Vec2::new(w, 1.0), Sense::hover());
		page_rule(ui, (area.min.x, area.min.x + left + gap / 2.0 - PAGE_PAD), rule.min.y, Stroke::new(1.0_f32, pal.div));
		let section = ui.cursor().min;
		let details_w = (w * 0.42).floor();
		let section_h = ui.max_rect().max.y - section.y;
		{
			let mut info = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_size(section, Vec2::new(details_w, section_h))).id_salt("bracer-details"));
			info.spacing_mut().item_spacing = Vec2::new(4.0, 2.0);
			let label_w = (details_w * 0.5).floor().min(143.0);
			let value_w = (details_w - label_w - 26.0).clamp(38.0, 70.0);
			let mut rows: Vec<(&str, String)> = Vec::new();
			if !second {
				rows.push(("Branch", ch.0.map_or("-".into(), |c| format!("{} Bracer Guild", BRANCH[c.min(4)]))));
			}
			rows.push((if second { "Senior Bracer Rank" } else { "Rank" }, cur.map_or("-".into(), |i| g.ranks[i].0.to_string())));
			for (label, value) in rows {
				let mut r = row_ui(&mut info, label, label_w, row_h, 52.0, &pal);
				let space = (details_w - label_w - 5.0).max(1.0);
				let size = (14.0 * space / text_w(&r, &value, f_num_semi(14.0)).max(1.0)).min(14.0);
				r.label(egui::RichText::new(value).font(f_num_semi(size)).color(pal.text));
			}
			{
				let mut r = row_ui(&mut info, "Requests", label_w, row_h, 52.0, &pal);
				let (c, _) = r.allocate_exact_size(Vec2::new(value_w, row_h), Sense::hover());
				r.painter().text(c.center(), Align2::CENTER_CENTER, ls::requests_done(g, d).to_string(), f_num_semi(14.0), pal.text);
			}
			for (label, o) in [("Battle Victories", g.victories), ("Total BP", 0), ("Enemies Defeated", g.enemies)] {
				let mut r = row_ui(&mut info, label, label_w, row_h, value_w, &pal);
				if label == "Total BP" {
					let mut v = bp;
					let top = g.ranks.last().map_or(99_999, |r| r.1).max(bp);
					let resp = r.add_enabled_ui(ls::any_quest_done(g, d), |r| number(r, value_w, row_h, &mut v, top, ""));
					if resp.inner {
						ls::set_total_bp(g, d, v);
					}
					if let Some(next) = g.ranks.get(cur.map_or(0, |i| i + 1)) {
						resp.response.on_hover_text(format!("{} BP to the next rank", next.1 - bp));
					}
					help_icon(&mut r, &chrome, |ui| rank_table(ui, &chrome, "Bracer ranks", "BP", &rank_rows, cur));
				} else {
					let mut v = ls::var(d, o);
					if number(&mut r, value_w, row_h, &mut v, 999_999, "") {
						ls::set_var(d, o, v);
					}
				}
			}
			info.add_space(4.0);
			let lw = (details_w * 0.34).round().min(105.0);
			let fw = (details_w * 0.31).round().min(70.0);
			heading(&mut info, "Save details", &pal);
			{
				let mut r = row_ui(&mut info, "Mira", lw, row_h, fw, &pal);
				let mut v = ls::u32_at(d, g.mira());
				if number(&mut r, fw, row_h, &mut v, 99_999_999, "") {
					ls::set_u32(d, g.mira(), v);
				}
			}
			if let Some(o) = g.medals() {
				let mut r = row_ui(&mut info, "Medals", lw, row_h, fw, &pal);
				let mut v = ls::u32_at(d, o);
				if number(&mut r, fw, row_h, &mut v, 99_999_999, "") {
					ls::set_u32(d, o, v);
				}
			}
			{
				let mut r = row_ui(&mut info, "Difficulty", lw, row_h, 52.0, &pal);
				let mut v = ls::var(d, g.difficulty);
				let v0 = v;
				let cur = g.difficulties.get(v as usize).map_or_else(|| "?".to_string(), |x| x.to_string());
				egui::ComboBox::from_id_salt("diff").width((details_w - lw - 8.0).min(96.0)).selected_text(cur).show_ui(&mut r, |ui| {
					for (k, t) in g.difficulties.iter().enumerate() {
						ui.selectable_value(&mut v, k as u32, *t);
					}
				});
				if v != v0 {
					ls::set_var(d, g.difficulty, v);
				}
				let was = ls::ng_plus(g, d);
				let mut on = was;
				let tip = "Second playthrough: tutorials are skipped; this game has no extra content for it. The save's own flag. It doesn't change enemy levels — that is a separate New Game+ option.";
				let mut tick = |ui: &mut egui::Ui| {
					checkbox(ui, &chrome, &mut on, "New Game+", 16.0, f_body(13.0)).on_hover_text(tip);
				};
				if r.available_width() >= 104.0 {
					let row = Rect::from_min_max(Pos2::new(r.min_rect().max.x + 10.0, r.max_rect().min.y - 2.0), r.max_rect().max - Vec2::new(0.0, 2.0));
					tick(&mut info.new_child(egui::UiBuilder::new().max_rect(row).layout(egui::Layout::left_to_right(egui::Align::Center)).id_salt("sky_ng_plus")));
				} else {
					tick(&mut row_ui(&mut info, "", 0.0, row_h, 52.0, &pal));
				}
				if on != was {
					ls::set_ng_plus(g, d, on);
				}
			}
			left_end = left_end.max(info.min_rect().max.y);
		}
		{
			let mut su = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_max(Pos2::new(section.x + details_w + 12.0, section.y), ui.max_rect().max)).id_salt("bracer-sepith"));
			let sw = su.max_rect().width();
			let icon = (row_h - 3.0).min(18.0);
			let (label_w, number_w) = sepith_cols(&su, &SEPITH, 12.0, sw - 8.0 - 2.0 * (icon + 4.0));
			su.spacing_mut().item_spacing = Vec2::new(4.0, 2.0);
			heading(&mut su, "Sepith", &pal);
			for pair in [[0usize, 1], [2, 3], [4, 5], [6, 7]] {
				let (row, _) = su.allocate_exact_size(Vec2::new(sw, row_h), Sense::hover());
				for (col, key) in pair.into_iter().enumerate() {
					let (x, y) = (row.min.x + col as f32 * (icon + 4.0 + label_w[0] + number_w + 8.0), row.min.y);
					let ir = Rect::from_min_size(Pos2::new(x, y), Vec2::new(icon, row_h));
					if let Some(t) = &atlas {
						su.painter_at(ir.expand2(Vec2::new(0.0, 2.0))).image(t.id(), Rect::from_center_size(ir.center(), Vec2::splat(28.0)), atlas_uv(t, CELL_SEPITH + key as u32), Color32::WHITE);
					}
					let label = format!("{}:", SEPITH[key]);
					let lb = Rect::from_min_size(Pos2::new(x + icon + 4.0, y), Vec2::new((label_w[col] - 4.0).max(1.0), row_h));
					paint_label_fit(&su, &su.painter_at(lb), lb, &label, 12.0, f_num((number_w * 0.27).min(13.0)), pal.muted);
					let mut f = su.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_size(Pos2::new(x + icon + 4.0 + label_w[col], y), Vec2::new(number_w, row_h))).id_salt(("sepith", key)));
					f.spacing_mut().interact_size = Vec2::new(0.0, row_h);
					f.spacing_mut().button_padding = Vec2::new(2.0, 1.0);
					let o = g.sepith() + key * 4;
					let mut v = ls::u32_at(d, o);
					if number(&mut f, number_w, row_h, &mut v, 99_999, "") {
						ls::set_u32(d, o, v);
					}
				}
			}
			let top = su.cursor().min.y + 6.0;
			left_end = left_end.max(top - 6.0);
			let size = 185.0f32.min(sw * 0.72).min(su.max_rect().max.y - top);
			if size >= 32.0
				&& let Some(t) = &art.seal
			{
				let z = t.size_vec2();
				let fit = z * (size / z.x.max(z.y));
				let seal = Rect::from_center_size(Pos2::new(su.max_rect().center().x, top + size / 2.0), fit);
				let stamp = Rect::from_min_max(seal.min + Vec2::new(fit.x * 0.33, fit.y * 0.25), seal.min + Vec2::new(fit.x * 0.81, fit.y * 0.79));
				let sp = su.painter_at(su.max_rect());
				sp.rect_stroke(stamp, 0, Stroke::new(1.0_f32, if chrome.dark { Color32::from_rgb(103, 117, 128) } else { Color32::from_rgb(166, 175, 177) }), StrokeKind::Inside);
				sp.image(t.id(), seal, UV_ALL, Color32::WHITE);
			}
		}
		}

		let inset = (width * 0.014).round().min(20.0);
		let h_top = area.min.y + 3.0;
		let footer_top = footer_top.max(left_end + 6.0);
		let bottom = bottom.max(footer_top + PLAY_TIME_H);
		let h_h = body.max.y.max(bottom) - h_top - 9.0;
		let mut ur = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_size(Pos2::new(area.min.x + left + gap + inset, h_top), Vec2::new(width - left - gap - inset, h_h))).id_salt("history"));
		if second {
			protocol(&mut ur, &pal, h_h);
		} else {
			history(&mut ur, &pal, h_h, story_count(ch));
		}
		let at = g.playtime();
		let secs = f64::from_le_bytes(d[at..at + 8].try_into().unwrap()).max(0.0);
		let whole = secs as u64;
		let r = Rect::from_min_size(Pos2::new(area.min.x, footer_top), Vec2::new(left, PLAY_TIME_H));
		if let Some((h, m, s)) = play_time_block(ui, r, (pal.text, pal.muted), ((whole / 3600) as u32, (whole % 3600 / 60) as u32, (whole % 60) as u32), 9_999) {
			let v = (h as u64 * 3600 + m as u64 * 60 + s as u64) as f64 + (secs - whole as f64);
			d[at..at + 8].copy_from_slice(&v.to_le_bytes());
		}
		footer_top + PLAY_TIME_H
	}
}

/// The bracer's history on ruled paper: the first `count` lines, wrapped by words. Entries go in pairs: transfer to a branch and recommendation; only the
/// first has a dash, an empty line separates the pairs. The size of letters and lines comes from the full history: it is the same for all
/// the slots, however many entries are open.
///
/// История брейсера на линованном листе: первые `count` строк, перенос по словам. Записи парами: перевод в филиал и рекомендация; тире —
/// только у первой, между парами — пустая строка. Размер букв и строк — по полной истории: одинаков у всех слотов, сколько бы
/// записей ни было открыто.
fn history(ui: &mut egui::Ui, p: &Pal, height: f32, count: usize) {
	let width = ui.available_width();
	if height <= 1.0 || width <= 24.0 {
		return;
	}
	let (leading, inset) = (6.0, 22.0);
	let text_w = width - inset - 4.0;
	let usable = (height - leading - 1.0).max(1.0);
	let prepare = |size: f32, shown: usize| -> Vec<(bool, String)> {
		let mut v = Vec::new();
		for (n, t) in STORIES[..shown].iter().enumerate() {
			if n > 0 && n % 2 == 0 {
				v.push((false, String::new()));
			}
			v.extend(wrap_rows(ui, t, f_body(size), text_w).into_iter().enumerate().map(|(i, r)| (i == 0 && n % 2 == 0, r)));
		}
		v
	};
	let mut size = (usable / 26.0).clamp(8.0, 21.0);
	let mut full = prepare(size, STORIES.len());
	while size > 8.0 && full.len() as f32 * (size + 4.0) > usable {
		size = (size - 1.0).max(8.0);
		full = prepare(size, STORIES.len());
	}
	let rows = (full.len() + 1).max((usable / (size + 6.0)).ceil() as usize);
	let entries = prepare(size, count);
	let lh = usable / rows as f32;
	let (paper, _) = ui.allocate_exact_size(Vec2::new(width, height), Sense::hover());
	let pt = ui.painter_at(paper);
	for i in 0..=rows {
		let y = paper.min.y + leading + i as f32 * lh;
		pt.line_segment([Pos2::new(paper.min.x, y), Pos2::new(paper.max.x, y)], Stroke::new(1.0_f32, p.div));
	}
	for (i, (first, t)) in entries.iter().enumerate() {
		let y = paper.min.y + leading + (i as f32 + 0.52) * lh;
		if *first {
			pt.text(Pos2::new(paper.min.x + 9.0, y), Align2::LEFT_CENTER, "-", f_body(size), p.text);
		}
		pt.text(Pos2::new(paper.min.x + inset, y), Align2::LEFT_CENTER, t, f_body(size), p.text);
	}
}

/// Charter of the bracer guild (Sky 2nd) on ruled paper.
///
/// Устав гильдии брейсеров (Sky 2nd) на линованном листе.
fn protocol(ui: &mut egui::Ui, p: &Pal, height: f32) {
	if height <= 1.0 {
		return;
	}
	let width = ui.available_width();
	let fs = 21.0f32.min((height / 24.0).max(9.0)).min((width / 20.0).max(11.0));
	let mut entries: Vec<(String, bool)> = vec![("Bracer Guild Protocol".into(), true)];
	for (i, (title, body)) in PROTOCOL.iter().enumerate() {
		if i > 0 {
			entries.push((String::new(), false));
		}
		entries.push((title.to_string(), true));
		entries.extend(wrap_rows(ui, body, f_body(fs), width - 22.0).into_iter().map(|r| (r, false)));
	}
	let rows = (entries.len() + 1).max(((height - 1.0) / (fs + 7.0)).ceil() as usize);
	let step = (height - 1.0) / rows as f32;
	let (paper, _) = ui.allocate_exact_size(Vec2::new(width, height), Sense::hover());
	let pt = ui.painter_at(paper);
	for i in 0..=rows {
		let y = paper.min.y + i as f32 * step;
		pt.line_segment([Pos2::new(paper.min.x, y), Pos2::new(paper.max.x, y)], Stroke::new(1.0_f32, p.div));
	}
	for (i, (t, bold)) in entries.iter().enumerate() {
		if t.is_empty() {
			continue;
		}
		let font = |s: f32| if *bold { f_semi(s) } else { f_body(s) };
		let size = fs.min(step - 2.0).min(fs * (width - 20.0) / text_w(ui, t, font(fs)).max(1.0));
		pt.text(Pos2::new(paper.min.x + if *bold { 8.0 } else { 12.0 }, paper.min.y + (i as f32 + 0.52) * step), Align2::LEFT_CENTER, t, font(size), p.text);
	}
}

