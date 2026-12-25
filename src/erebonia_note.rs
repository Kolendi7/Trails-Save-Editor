//! Pages of the Cold Steel notebook (Note -> Battle, Fishing, the student page) for Erebonia-SaveEditor, as in the game. The textures are in
//! data.dat: `<game>/fishnote`, `<game>/monnote`, `<game>/student`, `general/pages_*`; the sheet under Battle and Fishing is the right
//! half of the spread; the captions use the window's bold font. Places are in points of the game's 1240x892 sheet (1920x1080
//! screen, the sheet starts at 620,148); the sheet fills all the space: width and height have their own scales, while letters,
//! plates and pictures use a single one (no distortion).
//!
//! Страницы записной книжки Cold Steel (Note → Battle, Fishing, страница студента) для Erebonia-SaveEditor — как в игре. Текстуры — из
//! data.dat: `<игра>/fishnote`, `<игра>/monnote`, `<игра>/student`, `general/pages_*`; лист под Battle и Fishing — правая половина
//! разворота; надписи — полужирным шрифтом окна. Места — в точках листа игры 1240×892 (экран 1920×1080, лист от точки 620,148);
//! лист тянется на всё место: по ширине и высоте свои масштабы, буквы, плашки и картинки — в одном (без искажения).

use super::gui_common::*;
use eframe::egui::{self, Color32, CornerRadius, Pos2, Rect, Stroke, StrokeKind, Vec2};
use std::cell::RefCell;
use std::collections::HashMap;

/// Ink of the sheet: text, captions, blue captions of the parameters and fish points.
///
/// Чернила листа: текст, подписи, синие подписи характеристик и очки рыбы.
pub const INK: Color32 = Color32::from_rgb(23, 33, 42);
pub const LABEL: Color32 = Color32::from_rgb(75, 97, 118);
pub const BLUE: Color32 = Color32::from_rgb(40, 70, 200);
pub const STAT_BLUE: Color32 = Color32::from_rgb(58, 104, 196);
pub const RULE: Color32 = Color32::from_rgb(176, 181, 186);
pub const PW: f32 = 1240.0;
pub const PH: f32 = 892.0;

/// White with transparency (premultiplied sRGB): `Color32::from_white_alpha` works in linear colour and the panels came out almost white.
///
/// Белый с прозрачностью (предумноженный sRGB): `Color32::from_white_alpha` считает в линейном цвете, и панели выходили почти белыми.
pub fn white_a(a: u8) -> Color32 {
	Color32::from_rgba_premultiplied(a, a, a, a)
}

/// Page textures of one game (loaded once; another game has a new set).
///
/// Текстуры страниц одной игры (загружаются один раз; другая игра — новый набор).
pub struct Note {
	short: &'static str,
	tex: RefCell<HashMap<String, Option<egui::TextureHandle>>>,
}

/// Half-transparent pictures (emblems, pale captions, stamps) are `premultiplied`: in linear colour they were noticeably brighter.
///
/// Полупрозрачные картинки (гербы, бледные надписи, печати) — `premultiplied`: в линейном цвете они выходили заметно ярче.
fn load(ctx: &egui::Context, name: &str) -> Option<egui::TextureHandle> {
	let png = kiseki_tool::pack::get(&format!("{name}.png"))?;
	let img = image::load_from_memory(&png).ok()?.to_rgba8();
	let opt = egui::TextureOptions { magnification: egui::TextureFilter::Linear, minification: egui::TextureFilter::Linear, wrap_mode: egui::TextureWrapMode::ClampToEdge, mipmap_mode: Some(egui::TextureFilter::Linear) };
	Some(ctx.load_texture(format!("note:{name}"), premultiplied(&img), opt))
}

impl Note {
	pub fn new(short: &'static str) -> Note {
		Note { short, tex: RefCell::new(HashMap::new()) }
	}
	/// The game's picture: `<game>/<name>.png`.
	///
	/// Картинка игры: `<игра>/<name>.png`.
	pub fn img(&self, ctx: &egui::Context, name: &str) -> Option<egui::TextureHandle> {
		self.shared(ctx, &format!("{}/{name}", self.short))
	}
	/// A picture shared by the games (`general/pages_light`).
	///
	/// Картинка, общая для игр (`general/pages_light`).
	pub fn shared(&self, ctx: &egui::Context, name: &str) -> Option<egui::TextureHandle> {
		self.tex.borrow_mut().entry(name.to_string()).or_insert_with(|| load(ctx, name)).clone()
	}
}

/// Ratio of the window's font size to the game's (`cap`: the game's font is 36 points on the screen): capitals of the same height.
///
/// Размер шрифта окна к размеру шрифта игры (`cap` — шрифт игры 36 точек на экране): заглавные той же высоты.
const TEXT_K: f32 = 1.3;

/// Text on the sheet in the window's bold font. `a` is 'l' | 'c' | 'r', pos is the middle of the capitals vertically (as with the game's font); `maxw` > 0: shrink to this width.
///
/// Надпись на листе — полужирным шрифтом окна. `a` — 'l' | 'c' | 'r', pos — середина заглавных по высоте (как у шрифта игры); `maxw` > 0 — сжать до ширины.
#[allow(clippy::too_many_arguments)]
pub fn gtext(pt: &egui::Painter, pos: Pos2, a: char, text: &str, cap: f32, color: Color32, maxw: f32) {
	gtext_in(pt, f_semi, pos, a, text, cap, color, maxw);
}

/// The same with the font `font`.
///
/// То же шрифтом `font`.
#[allow(clippy::too_many_arguments)]
fn gtext_in(pt: &egui::Painter, font: fn(f32) -> egui::FontId, pos: Pos2, a: char, text: &str, cap: f32, color: Color32, maxw: f32) {
	let mut size = cap * TEXT_K;
	let mut g = pt.layout_no_wrap(text.to_string(), font(size), color);
	if maxw > 0.0 && g.size().x > maxw {
		size *= maxw / g.size().x;
		g = pt.layout_no_wrap(text.to_string(), font(size), color);
	}
	let w = g.size().x;
	let x = match a {
		'r' => pos.x - w,
		'c' => pos.x - w / 2.0,
		_ => pos.x,
	};
	let base = g.rows.first().and_then(|r| r.glyphs.first()).map_or(size * 0.8, |gl| gl.pos.y);
	pt.galley(Pos2::new(x, (pos.y + size * 0.35 - base).round()), g, color);
}

/// The sheet with places in points of the game's sheet.
///
/// Лист с местами в точках листа игры.
pub struct Book<'a> {
	pub note: &'a Note,
	pub ctx: egui::Context,
	pub pt: egui::Painter,
	pub r: Rect,
	pub kx: f32,
	pub ky: f32,
	pub k: f32,
	pub ink: Color32,
	pub label: Color32,
	pub rule: Color32,
	/// blue numbers and captions (fish points, parameters)
	///
	/// синие числа и подписи (очки рыбы, характеристики)
	pub blue: Color32,
	/// dark theme (General, Battle, Fishing): panels and lines in the window's colour
	///
	/// тёмная тема (General, Battle, Fishing): панели и черты — цветом окна
	pub dark: Option<Color32>,
}

impl<'a> Book<'a> {
	pub fn new(note: &'a Note, ui: &egui::Ui, r: Rect) -> Book<'a> {
		let (kx, ky) = (r.width() / PW, r.height() / PH);
		Book { note, ctx: ui.ctx().clone(), pt: ui.painter().clone(), r, kx, ky, k: kx.min(ky), ink: INK, label: LABEL, rule: RULE, blue: BLUE, dark: None }
	}
	/// The sheet by the window's theme: graphite in the dark one (General, Battle and Fishing).
	///
	/// Лист по теме окна: в тёмной — графитовый (General, Battle и Fishing).
	pub fn themed(note: &'a Note, ui: &egui::Ui, r: Rect, p: &Pal) -> Book<'a> {
		let b = Book::new(note, ui, r);
		if p.dark { b.darken(p) } else { b }
	}
	/// Dark theme (the pages_dark spread): light ink of the window, panels and lines in the window's colours, the window's accent instead of blue.
	///
	/// Тёмная тема (разворот pages_dark): светлые чернила окна, панели и черты — цвета окна, синее — акцент окна.
	pub fn darken(mut self, p: &Pal) -> Self {
		self.ink = p.text;
		self.label = p.muted;
		self.rule = Color32::from_rgb(104, 111, 121);
		self.blue = p.accent_strong;
		self.dark = Some(p.div);
		self
	}
	/// The game's ink -> the colour of the theme's sheet: in the dark theme text, captions and blue become lighter.
	///
	/// Чернила игры → цвет листа темы: в тёмной теме текст, подписи и синее светлеют.
	fn ink_of(&self, col: Color32) -> Color32 {
		if self.dark.is_none() {
			col
		} else if col == INK {
			self.ink
		} else if col == LABEL {
			self.label
		} else if col == BLUE || col == STAT_BLUE {
			self.blue
		} else {
			col
		}
	}
	/// Emblem on the sheet: dimmed in the dark theme.
	///
	/// Герб на листе: в тёмной теме приглушён.
	pub fn emblem_tint(&self) -> Color32 {
		if self.dark.is_some() { white_a(116) } else { Color32::WHITE }
	}
	pub fn at(&self, x: f32, y: f32) -> Pos2 {
		Pos2::new(self.r.min.x + x * self.kx, self.r.min.y + y * self.ky)
	}
	pub fn rect(&self, x0: f32, y0: f32, x1: f32, y1: f32) -> Rect {
		Rect::from_min_max(self.at(x0, y0), self.at(x1, y1))
	}
	/// Without distortion: the top left corner at a point of the sheet, the size at the scale k.
	///
	/// Без искажения: левый верхний угол в точке листа, размер — в масштабе k.
	pub fn fix(&self, x: f32, y: f32, w: f32, h: f32) -> Rect {
		Rect::from_min_size(self.at(x, y), Vec2::new(w * self.k, h * self.k))
	}
	pub fn img(&self, name: &str) -> Option<egui::TextureHandle> {
		self.note.img(&self.ctx, name)
	}
	pub fn image(&self, t: &egui::TextureHandle, r: Rect, tint: Color32) {
		self.pt.image(t.id(), r, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), tint);
	}
	/// A picture fitted into the place (x, y, w, h) of the sheet with its own proportions, centred.
	///
	/// Картинка, вписанная по своей пропорции в место листа (x, y, w, h), по центру.
	pub fn place(&self, name: &str, x: f32, y: f32, w: f32, h: f32, tint: Color32) {
		if let Some(t) = self.img(name) {
			let [tw, th] = t.size();
			let z = (w * self.kx / tw as f32).min(h * self.ky / th as f32);
			self.image(&t, Rect::from_center_size(self.at(x + w / 2.0, y + h / 2.0), Vec2::new(tw as f32 * z, th as f32 * z)), tint);
		}
	}
	/// Text on the sheet; size is in points of the game's screen, w limits the width (sheet points, 0: no limit).
	///
	/// Надпись на листе; size — в точках экрана игры, w — предел ширины (точки листа, 0 — без предела).
	#[allow(clippy::too_many_arguments)]
	pub fn text(&self, x: f32, y: f32, a: char, t: &str, size: f32, col: Color32, w: f32) {
		gtext(&self.pt, self.at(x, y), a, t, size * 0.85 * self.k, self.ink_of(col), w * self.kx);
	}
	/// Width of the text on the screen (size is in points of the game's screen, as in `text`).
	///
	/// Ширина надписи на экране (size — в точках экрана игры, как у `text`).
	pub fn text_width(&self, t: &str, size: f32) -> f32 {
		self.pt.layout_no_wrap(t.to_string(), f_semi(size * 0.85 * self.k * TEXT_K), Color32::WHITE).size().x
	}
	pub fn line(&self, x0: f32, y: f32, x1: f32) {
		self.pt.line_segment([self.at(x0, y), self.at(x1, y)], Stroke::new(1.0_f32, self.rule));
	}
	/// Line under a page heading at the height `y` of the sheet, the ends are in screen points.
	///
	/// Черта под заголовком страницы на высоте `y` листа, концы — точки экрана.
	pub fn rule_px(&self, x: (f32, f32), y: f32, w: f32) {
		let y = self.at(0.0, y).y;
		self.pt.line_segment([Pos2::new(x.0, y), Pos2::new(x.1, y)], Stroke::new(w, self.rule));
	}
	/// The same across the whole sheet: 15 points from the spine and from the right edge.
	///
	/// То же во весь лист: по 15 точек от корешка и от правого края.
	pub fn sheet_rule(&self, y: f32, w: f32) {
		self.rule_px((page_start(self.r.min.x, self.r.max.x), self.r.max.x - PAGE_PAD), y, w);
	}
	/// Ruled lines under an enemy's description: `n` lines from `y`, `step` apart.
	///
	/// Линовка под описанием врага: `n` черт от `y` через `step`.
	pub fn ruled(&self, x0: f32, x1: f32, y: f32, step: f32, n: usize) {
		for k in 0..n {
			let y = y + step * k as f32;
			self.pt.line_segment([self.at(x0, y), self.at(x1, y)], Stroke::new(1.0_f32, self.dark.unwrap_or(RULE)));
		}
	}
	/// Section plate above a table: `top` is the table's top edge, the plate is GAP sheet points above it at any window size. The game's picture
	/// without words, the title is in the window's bold font.
	///
	/// Плашка раздела над таблицей: `top` — верхний край таблицы, плашка на GAP точек листа выше него при любом размере окна. Картинка
	/// игры без слов, название — жирным шрифтом окна.
	pub fn pill(&self, title: &str, x: f32, top: f32) {
		const TEXT: Color32 = Color32::from_rgb(32, 47, 61);
		const SIZE: f32 = 33.0;
		const W: f32 = 440.0;
		const H: f32 = 38.0;
		const GAP: f32 = 7.0;
		const LEFT: f32 = 54.0;
		let (k, at) = (self.k, self.at(x, top));
		let r = Rect::from_min_size(Pos2::new(at.x, at.y - (H + GAP) * k), Vec2::new(W * k, H * k));
		if let Some(t) = self.img("monnote/pill") {
			self.image(&t, r, Color32::WHITE);
		}
		gtext_in(&self.pt, f_bold, Pos2::new(r.min.x + LEFT * k, r.center().y), 'l', title, SIZE / TEXT_K * k, TEXT, (W - LEFT - 16.0) * k);
	}
	/// Panel slightly lighter than the paper with a gray frame; lines between the rows (ys): a dark gray-blue one and a light one below it.
	///
	/// Панель чуть светлее бумаги с серой рамкой; черты между строками (ys) — тёмная серо-синяя и светлая под ней.
	pub fn panel(&self, x0: f32, y0: f32, x1: f32, y1: f32, ys: &[f32]) {
		let r = self.rect(x0, y0, x1, y1);
		let cr = CornerRadius::same((8.0 * self.k).round().clamp(1.0, 20.0) as u8);
		match self.dark {
			Some(div) => {
				self.pt.rect(r, cr, white_a(8), Stroke::new(1.0_f32, div), StrokeKind::Inside);
				for &y in ys {
					self.pt.line_segment([self.at(x0 + 10.0, y), self.at(x1 - 10.0, y)], Stroke::new(1.0_f32, div));
				}
			}
			None => {
				self.pt.rect(r, cr, white_a(46), Stroke::new(1.0_f32, Color32::from_rgb(190, 190, 192)), StrokeKind::Inside);
				for &y in ys {
					self.pt.line_segment([self.at(x0 + 10.0, y), self.at(x1 - 10.0, y)], Stroke::new((1.5 * self.k).max(1.0), RULE));
					self.pt.line_segment([self.at(x0 + 10.0, y + 2.0), self.at(x1 - 10.0, y + 2.0)], Stroke::new(1.0_f32, Color32::from_rgb(234, 234, 234)));
				}
			}
		}
	}
}

/// Base of the Main cards (CS-3, CS-4, Reverie): the sheet's heading with a line and the card below it. Places are points of the game's
/// card `cw` x `ch`, one scale (`k`); the sheet is wider than the game's card, so only its middle is stretched (`slab`), photos,
/// emblems and letters are not distorted. x in `text`, `line`, `rect` are screen points from the card's left edge, y are points of the game's card.
///
/// Основа карточек Main (CS-3, CS-4, Reverie): заголовок листа с чертой и карточка под ним. Места — точки карточки игры `cw` × `ch`,
/// масштаб один (`k`); лист шире карточки игры — тянется только её середина (`slab`), фото, гербы и буквы — без искажения. x в
/// `text`, `line`, `rect` — точки экрана от левого края карточки, y — точки карточки игры.
pub struct Sheet<'a> {
	pub b: Book<'a>,
	/// height of the line under the heading (screen), left edge and width of the card
	///
	/// высота черты под заголовком (экран), левый край и ширина карточки
	pub rule: f32,
	pub x0: f32,
	pub y0: f32,
	pub w: f32,
	pub k: f32,
	pub ch: f32,
	pub ink: Color32,
	pub lab: Color32,
}

impl<'a> Sheet<'a> {
	pub fn new(note: &'a Note, ui: &egui::Ui, p: &Pal, rule_y: f32, ends: (f32, f32), cw: f32, ch: f32) -> Sheet<'a> {
		let r = ui.max_rect();
		let b = Book::themed(note, ui, r, p);
		b.text(73.0, 66.0, 'l', "Overall Achievements", 40.0, b.ink, 0.0);
		b.rule_px(ends, rule_y, 1.0);
		let rule = b.at(0.0, rule_y).y;
		let (x0, y0) = (r.min.x, rule + 8.0);
		let w = r.max.x.min(ends.1) - x0;
		let k = ((r.max.y - y0) / ch).min(w / cw);
		let (ink, lab) = (b.ink, if p.dark { b.label } else { Color32::from_rgb(96, 126, 164) });
		Sheet { b, rule, x0, y0, w, k, ch, ink, lab }
	}
	pub fn y(&self, y: f32) -> f32 {
		self.y0 + y * self.k
	}
	pub fn rect(&self, xa: f32, ya: f32, xb: f32, yb: f32) -> Rect {
		Rect::from_min_max(Pos2::new(self.x0 + xa, self.y(ya)), Pos2::new(self.x0 + xb, self.y(yb)))
	}
	/// The whole card: corners and edges (`e` picture points) keep their size, the middle follows the sheet's width.
	///
	/// Карточка целиком: углы и края (`e` точек картинки) — своим размером, середина — по ширине листа.
	pub fn slab(&self, name: &str, y: f32, h: f32, e: f32) {
		let Some(t) = self.b.img(name) else { return };
		let u = e / t.size()[0] as f32;
		let (x0, x1, a, b, ek) = (self.x0, self.x0 + self.w, self.y(y), self.y(y + h), e * self.k);
		for (xa, xb, ua, ub) in [(x0, x0 + ek, 0.0, u), (x0 + ek, x1 - ek, u, 1.0 - u), (x1 - ek, x1, 1.0 - u, 1.0)] {
			self.b.pt.image(t.id(), Rect::from_min_max(Pos2::new(xa, a), Pos2::new(xb, b)), Rect::from_min_max(Pos2::new(ua, 0.0), Pos2::new(ub, 1.0)), Color32::WHITE);
		}
	}
	/// Text; `size` is in points of the game's card, `w` limits the width on the screen (0: no limit).
	///
	/// Надпись; `size` — точки карточки игры, `w` — предел ширины на экране (0 — без предела).
	#[allow(clippy::too_many_arguments)]
	pub fn text(&self, x: f32, y: f32, a: char, t: &str, size: f32, col: Color32, w: f32) {
		gtext_in(&self.b.pt, f_semi, Pos2::new(self.x0 + x, self.y(y)), a, t, size * self.k / TEXT_K, col, w);
	}
	#[allow(clippy::too_many_arguments)]
	pub fn bold(&self, x: f32, y: f32, a: char, t: &str, size: f32, col: Color32, w: f32) {
		gtext_in(&self.b.pt, f_bold, Pos2::new(self.x0 + x, self.y(y)), a, t, size * self.k / TEXT_K, col, w);
	}
	/// Width of the text on the screen.
	///
	/// Ширина надписи на экране.
	pub fn width(&self, t: &str, size: f32, bold: bool) -> f32 {
		self.b.pt.layout_no_wrap(t.to_string(), if bold { f_bold(size * self.k) } else { f_semi(size * self.k) }, Color32::WHITE).size().x
	}
	pub fn line(&self, xa: f32, xb: f32, y: f32) {
		let col = self.b.dark.map_or(Color32::from_rgb(143, 166, 196), |_| self.b.rule);
		self.b.pt.line_segment([Pos2::new(self.x0 + xa, self.y(y)), Pos2::new(self.x0 + xb, self.y(y))], Stroke::new(1.0_f32, col));
	}
	/// A picture in its own size, the top left corner is (screen x, card y).
	///
	/// Картинка в своём размере, левый верхний угол — (x экрана, y карточки).
	pub fn pic(&self, name: &str, x: f32, y: f32, tint: Color32) {
		if let Some(t) = self.b.img(name) {
			let [w, h] = t.size();
			self.b.image(&t, Rect::from_min_size(Pos2::new(self.x0 + x, self.y(y)), Vec2::new(w as f32, h as f32) * self.k), tint);
		}
	}
	/// Text size for `field`: there it is in sheet points.
	///
	/// Размер надписи для `field`: там он в точках листа.
	pub fn field_size(&self, size: f32) -> f32 {
		size * self.k / (0.85 * TEXT_K * self.b.k)
	}
}

/// What isn't there yet (empty places, future medals): the theme's pale gray.
///
/// Чего ещё нет (пустые места, будущие медали): бледный серый темы.
pub fn pale(p: &Pal) -> Color32 {
	if p.dark { Color32::from_rgb(98, 103, 110) } else { Color32::from_rgb(158, 166, 175) }
}

/// A number on the sheet as in the game, at the right edge; edited by dragging or a click (the field's frame is shown only while typing). `edit` is the field being typed in.
///
/// Число на листе — как в игре: у правого края; правится перетаскиванием или щелчком (рамка поля — только пока
/// вводят с клавиатуры). `edit` — какое поле сейчас вводят.
#[allow(clippy::too_many_arguments)]
pub fn field<N: egui::emath::Numeric>(ui: &mut egui::Ui, b: &Book, edit: &mut Option<String>, key: &str, fr: Rect, v: &mut N, range: std::ops::RangeInclusive<N>, speed: f64, decimals: Option<usize>, on: bool, shown: &str, size: f32) -> egui::Response {
	let typing = edit.as_deref() == Some(key);
	let mut cu = ui.new_child(egui::UiBuilder::new().max_rect(fr).id_salt(("note_field", key)));
	if !on {
		cu.disable();
	}
	{
		let vis = cu.visuals_mut();
		if typing {
			if b.dark.is_none() {
				for w in [&mut vis.widgets.inactive, &mut vis.widgets.hovered, &mut vis.widgets.active] {
					w.bg_fill = Color32::from_rgb(250, 250, 247);
					w.weak_bg_fill = Color32::from_rgb(250, 250, 247);
					w.bg_stroke = Stroke::new(1.0_f32, Color32::from_rgb(150, 146, 140));
					w.fg_stroke.color = Color32::from_rgb(46, 44, 50);
				}
				vis.extreme_bg_color = Color32::from_rgb(250, 250, 247);
				vis.override_text_color = Some(Color32::from_rgb(46, 44, 50));
			}
		} else {
			for w in [&mut vis.widgets.inactive, &mut vis.widgets.hovered, &mut vis.widgets.active, &mut vis.widgets.noninteractive] {
				w.bg_fill = Color32::TRANSPARENT;
				w.weak_bg_fill = Color32::TRANSPARENT;
				w.bg_stroke = Stroke::NONE;
				w.fg_stroke.color = Color32::TRANSPARENT;
			}
			vis.override_text_color = Some(Color32::TRANSPARENT);
		}
	}
	let mut dv = egui::DragValue::new(v).range(range).speed(speed).clamp_existing_to_range(false);
	if let Some(n) = decimals {
		dv = dv.fixed_decimals(n);
	}
	let resp = cu.add_sized(fr.size(), dv);
	if resp.has_focus() {
		*edit = Some(key.to_string());
	} else if typing {
		*edit = None;
	}
	if !typing {
		if resp.hovered() && on {
			b.pt.rect_filled(fr, CornerRadius::same((4.0 * b.k).round().clamp(1.0, 10.0) as u8), white_a(if b.dark.is_some() { 25 } else { 60 }));
		}
		gtext(&b.pt, Pos2::new(fr.max.x - 4.0 * b.k, fr.center().y), 'r', shown, size * 0.85 * b.k, if on { b.ink } else { b.label }, 0.0);
	}
	resp
}

/// Sheet under Battle and Fishing: the right half of the General spread (pages_light / pages_dark), the fold is at the border of the list and the sheet; graphite in the dark theme.
///
/// Лист под Battle и Fishing: правая половина разворота General (pages_light / pages_dark) — сгиб у границы списка и листа; в тёмной теме — графитовый лист.
pub fn paper(ui: &egui::Ui, note: &Note, p: &Pal, r: Rect) {
	let pt = ui.painter();
	pt.rect_filled(r, 5, if p.dark { Color32::from_rgb(48, 50, 54) } else { Color32::from_rgb(246, 247, 248) });
	if let Some(t) = note.shared(ui.ctx(), if p.dark { "general/pages_dark" } else { "general/pages_light" }) {
		egui::Image::new(&t).uv(Rect::from_min_max(Pos2::new(0.5, 0.0), Pos2::new(1.0, 1.0))).corner_radius(5).paint_at(ui, r);
	}
	pt.rect_stroke(r, 5, Stroke::new(2.0_f32, if p.dark { p.div } else { Color32::from_rgb(164, 166, 173) }), StrokeKind::Inside);
}

/// Notebook spread of the General tab (light and dark): two pages, the fold is at the border of the columns (fold), each half is stretched to its own width.
///
/// Разворот блокнота вкладки General (светлый и тёмный): две страницы, сгиб — по границе колонок (fold), обе половины тянутся каждая до своей ширины.
pub fn spread(ui: &egui::Ui, note: &Note, p: &Pal, r: Rect, radius: u8, fold: Option<f32>) {
	let pt = ui.painter();
	pt.rect_filled(r, radius, if p.dark { Color32::from_rgb(48, 50, 54) } else { Color32::from_rgb(246, 247, 248) });
	if let Some(t) = note.shared(ui.ctx(), if p.dark { "general/pages_dark" } else { "general/pages_light" }) {
		let f = fold.unwrap_or(r.center().x).clamp(r.min.x + 1.0, r.max.x - 1.0);
		let rad = radius;
		egui::Image::new(&t).uv(Rect::from_min_max(Pos2::ZERO, Pos2::new(0.5, 1.0))).corner_radius(CornerRadius { nw: rad, sw: rad, ne: 0, se: 0 }).paint_at(ui, Rect::from_min_max(r.min, Pos2::new(f, r.max.y)));
		egui::Image::new(&t).uv(Rect::from_min_max(Pos2::new(0.5, 0.0), Pos2::new(1.0, 1.0))).corner_radius(CornerRadius { nw: 0, sw: 0, ne: rad, se: rad }).paint_at(ui, Rect::from_min_max(Pos2::new(f, r.min.y), r.max));
	}
	pt.rect_stroke(r, radius, Stroke::new(2.0_f32, if p.dark { p.div } else { Color32::from_rgb(164, 166, 173) }), StrokeKind::Inside);
}
