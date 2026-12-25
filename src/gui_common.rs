#![allow(dead_code)]
//! Shared look of the program windows (egui): light and dark theme colors,
//! fonts, path fields, segmented switches, buttons, dialogs.
//!
//! Общее оформление окон программ (egui): цвета светлой и тёмной темы,
//! шрифты, поля путей, сегментные переключатели, кнопки, диалоги.


use eframe::egui::{self, Align2, Color32, CornerRadius, FontFamily, FontId, Pos2, Rect, Response, Sense, Stroke, StrokeKind, Ui, Vec2};
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};

/// Cover picture for a background: scaled down and blurred (blurring a small picture is cheap and smooth when stretched).
///
/// Обложка для фона: уменьшена и размыта (размытие на маленькой картинке дешёвое, при растяжении сглаживается).
pub fn blurred_texture(ctx: &egui::Context, name: &str, png: &[u8]) -> Option<egui::TextureHandle> {
	let img = image::load_from_memory(png).ok()?.to_rgba8();
	let w = 240u32.min(img.width());
	let h = (img.height() * w / img.width().max(1)).max(1);
	let small = image::imageops::resize(&img, w, h, image::imageops::FilterType::Triangle);
	let blur = image::imageops::blur(&small, 2.5);
	Some(ctx.load_texture(name, egui::ColorImage::from_rgba_unmultiplied([blur.width() as usize, blur.height() as usize], blur.as_raw()), egui::TextureOptions::LINEAR))
}

/// Window background from game covers: each game has its own opacity (0..1, rises smoothly under the cursor and fades),
/// so the covers blend into each other when the cards change quickly. On top is a film of the theme's background color
/// so the text and cards stay readable: 160 of 255 in the dark theme, 40 in the light one.
///
/// Фон окна из обложек игр: у каждой игры своя прозрачность (0..1, плавно растёт под курсором и гаснет), поэтому при
/// быстрой смене карточек обложки перетекают одна в другую. Сверху — плёнка цвета фона темы, чтобы текст и карточки
/// читались: в тёмной теме 160 из 255, в светлой 40 (светлые обложки под белой плёнкой пропадают).
pub fn picker_backdrops(ui: &Ui, rect: Rect, layers: &[(&egui::TextureHandle, f32)], bg: Color32) {
	let mut top = 0.0f32;
	let mut order: Vec<&(&egui::TextureHandle, f32)> = layers.iter().filter(|l| l.1 > 0.0).collect();
	order.sort_by(|a, b| a.1.total_cmp(&b.1));
	for (tex, t) in order {
		picker_image(ui, rect, tex, *t);
		top = top.max(*t);
	}
	if top > 0.0 {
		let light = bg.r() as u32 + bg.g() as u32 + bg.b() as u32 > 3 * 128;
		let veil = if light { 40.0 } else { 160.0 };
		ui.painter().rect_filled(rect, 0, Color32::from_rgba_unmultiplied(bg.r(), bg.g(), bg.b(), (top * veil) as u8));
	}
}

/// Game selection screen background: the cover of the game under the cursor, each game fading in on its own (0.4 s),
/// so they blend when switching quickly; the header and the bottom panel over the cover are semi-transparent.
///
/// Экран выбора игры — фон: обложка игры под курсором, у каждой игры своё плавное появление (0,4 с), при быстрой смене
/// они перетекают; шапка и нижняя панель под обложкой полупрозрачные. Одинаково во всех редакторах сохранений.
pub fn picker_bg(ui: &Ui, p: &Pal, full: Rect, covers: &[Option<egui::TextureHandle>], hovered: Option<usize>) -> (Rect, Rect) {
	let fades: Vec<f32> = (0..covers.len()).map(|i| ui.ctx().animate_bool_with_time(egui::Id::new(("picker_bg", i)), hovered == Some(i) && covers[i].is_some(), 0.4)).collect();
	let layers: Vec<(&egui::TextureHandle, f32)> = covers.iter().zip(&fades).filter_map(|(t, f)| t.as_ref().map(|t| (t, *f))).collect();
	let fade = fades.iter().copied().fold(0.0f32, f32::max);
	let head = Rect::from_min_size(full.min, Vec2::new(full.width(), 56.0));
	let foot = Rect::from_min_max(Pos2::new(full.min.x, full.max.y - 72.0), full.max);
	let tint = |c: Color32, a: f32| Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), a as u8);
	if fade > 0.0 {
		picker_backdrops(ui, full, &layers, p.bg);
		ui.painter().rect_filled(head, 0, tint(p.bg, fade * if p.dark { 200.0 } else { 110.0 }));
	}
	ui.painter().rect_filled(foot, 0, tint(p.surface, if p.dark { 255.0 } else { 255.0 - fade * 100.0 }));
	for y in [head.max.y, foot.min.y] {
		ui.painter().line_segment([Pos2::new(full.min.x, y), Pos2::new(full.max.x, y)], Stroke::new(1.0_f32, p.div));
	}
	(head, foot)
}

/// Game card on the selection screen.
///
/// Карточка игры на экране выбора.
pub struct PickCard<'a> {
	pub cover: Option<&'a egui::TextureHandle>,
	pub arc: &'a str,
	pub title: &'a str,
	pub color: Color32,
	pub selected: bool,
	/// the game is released: the card can be chosen
	///
	/// игра вышла — карточку можно выбрать
	pub ready: bool,
}

/// Draws a card: the cover on top (height `art_h`), the arc and the name below it, and a Continue button on the
/// selected one (its rectangle is returned: a click there opens the game); frame and fill under the cursor in the game's color.
///
/// Нарисовать карточку: обложка сверху (высота `art_h`), под ней арка и название, у выбранной — кнопка «Продолжить»
/// (её место возвращается: щелчок по нему открывает игру); рамка и заливка под курсором — цветом игры.
pub fn picker_card(ui: &Ui, p: &Pal, r: Rect, art_h: f32, c: &PickCard, hovered: bool) -> Option<Rect> {
	let hovered = hovered && c.ready;
	let pt = ui.painter();
	pt.rect_filled(r, 12, if hovered { p.div2 } else { p.surface });
	let ar = Rect::from_min_size(r.min, Vec2::new(r.width(), art_h));
	let top = egui::CornerRadius { nw: 12, ne: 12, sw: 0, se: 0 };
	match c.cover {
		Some(t) => {
			let ts = t.size_vec2();
			let (want, have) = (ar.width() / art_h, ts.x / ts.y.max(1.0));
			let uv = if have < want {
				let h = have / want;
				let y0 = ((1.0 - h) * 0.6).clamp(0.0, 1.0 - h);
				Rect::from_min_max(Pos2::new(0.0, y0), Pos2::new(1.0, y0 + h))
			} else {
				let w = want / have;
				Rect::from_min_max(Pos2::new((1.0 - w) / 2.0, 0.0), Pos2::new((1.0 + w) / 2.0, 1.0))
			};
			egui::Image::new(t).uv(uv).corner_radius(top).paint_at(ui, ar);
			if !c.ready {
				pt.rect_filled(ar, top, p.bg.gamma_multiply(0.6));
			}
		}
		None => {
			pt.rect_filled(ar, top, p.log);
			if !c.ready {
				pt.text(ar.center(), Align2::CENTER_CENTER, "Not released yet", f_semi(16.0), p.muted);
			}
		}
	}
	let tx = r.min.x + 20.0;
	pt.text(Pos2::new(tx, ar.max.y + 18.0), Align2::LEFT_TOP, c.arc, f_semi(11.0), if !c.ready { p.muted } else if p.dark { c.color } else { over(p.text, c.color, 0.4) });
	pt.text(Pos2::new(tx, ar.max.y + 36.0), Align2::LEFT_TOP, c.title, f_semi(19.0), if c.ready { p.text } else { p.muted });
	let on = c.selected && c.ready;
	let mut go = None;
	if !c.ready {
		pt.text(Pos2::new(tx, r.max.y - 25.0), Align2::LEFT_CENTER, "Not available yet", f_body(12.5), p.muted);
	} else if on {
		let label = "Continue";
		let tw = ui.fonts(|f| f.layout_no_wrap(label.to_string(), f_semi(14.0), p.on_accent).size().x);
		let br = Rect::from_min_max(Pos2::new(r.max.x - 20.0 - tw - 44.0, r.max.y - 44.0), Pos2::new(r.max.x - 16.0, r.max.y - 12.0));
		let hot = ui.rect_contains_pointer(br);
		pt.rect_filled(br, 9, if hot { p.accent_strong } else { p.accent });
		pt.text(Pos2::new(br.min.x + 14.0, br.center().y), Align2::LEFT_CENTER, label, f_semi(14.0), p.on_accent);
		paint_arrow_right(pt, Pos2::new(br.max.x - 18.0, br.center().y), p.on_accent);
		go = Some(br);
	}
	let stroke = if on || hovered { Stroke::new(2.0_f32, c.color) } else { Stroke::new(1.0_f32, p.div) };
	pt.rect_stroke(r, 12, stroke, StrokeKind::Inside);
	go
}

/// The "→" arrow of the card button, drawn with lines (the program font may not have it).
///
/// Стрелка «→» кнопки карточки (линиями: в шрифте программы её может не быть).
fn paint_arrow_right(pt: &egui::Painter, c: Pos2, col: Color32) {
	let s = Stroke::new(1.8_f32, col);
	pt.line_segment([c + Vec2::new(-6.0, 0.0), c + Vec2::new(6.0, 0.0)], s);
	pt.line_segment([c + Vec2::new(1.5, -4.5), c + Vec2::new(6.0, 0.0)], s);
	pt.line_segment([c + Vec2::new(1.5, 4.5), c + Vec2::new(6.0, 0.0)], s);
}

/// Text of the game selection screen over the blurred cover: no backing; a soft halo of the background colour around the letters keeps it readable; the text's left edge is exactly `pos.x`.
///
/// Текст экрана выбора игры на размытой обложке: без подложки, читаемость — мягкий ореол цвета фона вокруг букв; левый край текста — ровно `pos.x`.
pub fn plate_text(ui: &Ui, p: &Pal, pos: Pos2, text: &str, font: egui::FontId, color: Color32) {
	let painter = ui.painter();
	for (r, a) in [(2.0_f32, 0.22_f32), (1.0, 0.45)] {
		let halo = p.bg.gamma_multiply(a);
		let g = painter.layout_no_wrap(text.to_string(), font.clone(), halo);
		for k in 0..8 {
			let t = k as f32 * std::f32::consts::FRAC_PI_4;
			painter.galley(pos + Vec2::new(t.cos(), t.sin()) * r, g.clone(), halo);
		}
	}
	painter.galley(pos, painter.layout_no_wrap(text.to_string(), font, color), color);
}

/// Cover filling the whole `rect` (the rest is cropped) with opacity `t`.
///
/// Обложка на весь `rect` (лишнее обрезается) с прозрачностью `t`.
fn picker_image(ui: &Ui, rect: Rect, tex: &egui::TextureHandle, t: f32) {
	let ts = tex.size_vec2();
	let (want, have) = (rect.width() / rect.height().max(1.0), ts.x / ts.y.max(1.0));
	let uv = if have < want {
		let h = have / want;
		Rect::from_min_max(Pos2::new(0.0, (1.0 - h) / 2.0), Pos2::new(1.0, (1.0 + h) / 2.0))
	} else {
		let w = want / have;
		Rect::from_min_max(Pos2::new((1.0 - w) / 2.0, 0.0), Pos2::new((1.0 + w) / 2.0, 1.0))
	};
	let a = (t * 255.0) as u8;
	ui.painter().image(tex.id(), rect, uv, Color32::from_rgba_unmultiplied(255, 255, 255, a));
}

pub fn set_ui_en(_en: bool) {}

/// Text that is built anew each time it is shown: after a language change it becomes the new language by itself.
///
/// Надпись, которая собирается заново при каждом показе: после смены языка окна она сама станет на новом языке.
pub type LangText = std::rc::Rc<dyn Fn() -> String>;

/// Wrap the building of a text in LangText.
///
/// Обернуть сборку надписи в LangText.
pub fn lang_text(f: impl Fn() -> String + 'static) -> LangText {
	std::rc::Rc::new(f)
}

/// A status line built through LangText: after a language change it is written again unless another message has replaced it.
///
/// Строка состояния, собранная через LangText: после смены языка окна переписывается заново,
/// если её с тех пор не сменило другое сообщение.
pub fn relive(status: &mut String, live: &mut Option<(String, LangText)>) {
	let Some((was, f)) = live.as_mut() else { return };
	if status != was {
		*live = None;
		return;
	}
	let now = f();
	if now != *was {
		*status = now.clone();
		*was = now;
	}
}

pub struct Settings {
	map: BTreeMap<String, String>,
	path: PathBuf,
	title: &'static str,
}

impl Settings {
	pub fn load(file: &str, title: &'static str) -> Settings {
		let path = exe_dir().join(file);
		let mut map = BTreeMap::new();
		if let Ok(s) = if cfg!(test) { Err(std::io::ErrorKind::NotFound.into()) } else { std::fs::read_to_string(&path) } {
			for l in s.trim_start_matches('\u{feff}').lines() {
				if let Some((k, v)) = l.split_once('=') {
					map.insert(k.trim().to_string(), v.trim().to_string());
				}
			}
		}
		Settings { map, path, title }
	}
	pub fn get(&self, k: &str) -> Option<&str> {
		self.map.get(k).map(|s| s.as_str())
	}
	pub fn set(&mut self, k: &str, v: &str) {
		self.map.insert(k.to_string(), v.to_string());
	}
	pub fn save(&self) {
		let mut s = format!("; settings {}\r\n", self.title);
		for (k, v) in &self.map {
			s.push_str(&format!("{k}={v}\r\n"));
		}
		#[cfg(not(test))]
		let _ = std::fs::write(&self.path, s);
	}
}

pub fn exe_dir() -> PathBuf {
	std::env::current_exe().ok().and_then(|p| p.parent().map(|d| d.to_path_buf())).unwrap_or_default()
}

#[derive(Clone, Copy)]
pub struct Pal {
	pub dark: bool,
	pub bg: Color32,
	pub surface: Color32,
	pub log: Color32,
	pub text: Color32,
	pub muted: Color32,
	pub div: Color32,
	pub div2: Color32,
	pub accent: Color32,
	pub accent_strong: Color32,
	pub on_accent: Color32,
	pub sel: Color32,
	pub hit: Color32,
	pub dict: Color32,
	pub ok: Color32,
	pub ok_strong: Color32,
	pub warn: Color32,
	/// a weaker warning (orange) and gold (rank A, folders)
	///
	/// предупреждение послабее (оранжевый) и золото (ранг A, папки)
	pub caution: Color32,
	pub gold: Color32,
}

fn hex(v: u32) -> Color32 {
	Color32::from_rgb((v >> 16) as u8, (v >> 8) as u8, v as u8)
}

/// Text color with opacity over a background, already blended into an opaque color.
///
/// Цвет текста с прозрачностью поверх фона (как rgba в макете) — уже смешанный, без прозрачности.
fn over(fg: Color32, bg: Color32, a: f32) -> Color32 {
	let m = |f: u8, b: u8| (f as f32 * a + b as f32 * (1.0 - a)).round() as u8;
	Color32::from_rgb(m(fg.r(), bg.r()), m(fg.g(), bg.g()), m(fg.b(), bg.b()))
}

impl Pal {
	pub fn light() -> Pal {
		let bg = hex(0xf2f2f3);
		let text = hex(0x1d1f20);
		Pal {
			dark: false,
			bg,
			surface: hex(0xe9e9ea),
			log: hex(0xebebec),
			text,
			muted: over(text, bg, 0.6),
			div: over(text, bg, 0.16),
			div2: over(text, bg, 0.08),
			accent: hex(0x3b6ea5),
			accent_strong: hex(0x346191),
			on_accent: hex(0xffffff),
			sel: hex(0xd6ebff),
			hit: hex(0xb5d9fd),
			dict: hex(0xf9d68c),
			ok: hex(0xb3e4bd),
			ok_strong: hex(0x3f8a55),
			warn: hex(0xc0502e),
			caution: hex(0xb0600c),
			gold: hex(0x946800),
		}
	}
	pub fn graphite() -> Pal {
		let bg = hex(0x2a2c2f);
		let text = hex(0xd6d8da);
		Pal {
			dark: true,
			bg,
			surface: hex(0x323538),
			log: hex(0x26282b),
			text,
			muted: over(text, bg, 0.6),
			div: over(text, bg, 0.14),
			div2: over(text, bg, 0.07),
			accent: hex(0x8fb0d0),
			accent_strong: hex(0xaac6e2),
			on_accent: hex(0x1f2124),
			sel: hex(0x3a4a5c),
			hit: hex(0x3f5870),
			dict: hex(0xa07e45),
			ok: hex(0x2f4134),
			ok_strong: hex(0x8fd3a0),
			warn: hex(0xe8916f),
			caution: hex(0xe69646),
			gold: hex(0xe6be5a),
		}
	}
	pub fn get(dark: bool) -> Pal {
		if dark { Pal::graphite() } else { Pal::light() }
	}
}

/// Common egui visuals for the palette. The scroll bar's track is noticeably darker (lighter in the dark theme) than the window and the lists.
///
/// Общие визуальные настройки egui под палитру.
/// Цвет дорожки полосы прокрутки — заметно темнее (в тёмной теме светлее) и фона окна, и списков.
pub fn scroll_track(p: &Pal) -> Color32 {
	over(p.text, p.surface, if p.dark { 0.12 } else { 0.14 })
}

/// The smallest window size is never larger than the screen (with Windows scaling of 125/150 % on 1280x720 there is less room than the
/// minimum, and the window couldn't be made to fit). The screen is known after the first frame: the minimum is cut to 94 % of its width
/// and its height without 72 points (taskbar, title); a window larger than the screen is made smaller.
///
/// Наименьший размер окна — не больше экрана (при масштабе Windows 125/150 % на 1280×720 места меньше заданного минимума, и окно
/// нельзя было уменьшить до экрана). Экран известен после первого кадра: минимум урезается до 94 % ширины и экрана без 72 точек
/// (панель задач, заголовок); окно больше экрана — уменьшается.
pub fn fit_min_size(ctx: &egui::Context, min: [f32; 2]) {
	let id = egui::Id::new("fit_min_size");
	if ctx.data(|d| d.get_temp::<bool>(id)).is_some() {
		return;
	}
	let Some(m) = ctx.input(|i| i.viewport().monitor_size).filter(|m| m.x > 0.0 && m.y > 0.0) else { return };
	ctx.data_mut(|d| d.insert_temp(id, true));
	let room = Vec2::new(m.x * 0.94, m.y - 72.0).max(Vec2::new(320.0, 240.0));
	let want = Vec2::from(min);
	if want.x <= room.x && want.y <= room.y {
		return;
	}
	ctx.send_viewport_cmd(egui::ViewportCommand::MinInnerSize(want.min(room)));
	if let Some(r) = ctx.input(|i| i.viewport().inner_rect)
		&& (r.width() > room.x || r.height() > room.y) {
		ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(r.size().min(room)));
		ctx.send_viewport_cmd(egui::ViewportCommand::OuterPosition(egui::pos2(0.0, 0.0)));
	}
}

/// Smooth theme change (260 ms, ease): the colours flow from the old palette to the new one. The state is in egui's memory, the program keeps only the `dark` flag of its palette.
///
/// Плавная смена темы (260 мс, ease): цвета перетекают от прежней палитры к новой. Состояние — в памяти egui, программа хранит только флаг `dark` своей палитры.
#[derive(Clone, Copy)]
struct ThemeAnim {
	dark: bool,
	from: Pal,
	shown: Pal,
	start: f64,
}

const THEME_ANIM: f64 = 0.26;

fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
	let m = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
	Color32::from_rgba_unmultiplied(m(a.r(), b.r()), m(a.g(), b.g()), m(a.b(), b.b()), m(a.a(), b.a()))
}

fn pal_mix(a: &Pal, b: &Pal, t: f32) -> Pal {
	Pal {
		dark: b.dark,
		bg: mix(a.bg, b.bg, t),
		surface: mix(a.surface, b.surface, t),
		log: mix(a.log, b.log, t),
		text: mix(a.text, b.text, t),
		muted: mix(a.muted, b.muted, t),
		div: mix(a.div, b.div, t),
		div2: mix(a.div2, b.div2, t),
		accent: mix(a.accent, b.accent, t),
		accent_strong: mix(a.accent_strong, b.accent_strong, t),
		on_accent: mix(a.on_accent, b.on_accent, t),
		sel: mix(a.sel, b.sel, t),
		hit: mix(a.hit, b.hit, t),
		dict: mix(a.dict, b.dict, t),
		ok: mix(a.ok, b.ok, t),
		ok_strong: mix(a.ok_strong, b.ok_strong, t),
		warn: mix(a.warn, b.warn, t),
		caution: mix(a.caution, b.caution, t),
		gold: mix(a.gold, b.gold, t),
	}
}

/// Call it at the start of each frame: `pal` is the program's palette, its `dark` flag is the target. During the change, `pal` gets the in-between palette and egui is set up for it.
///
/// Вызывать в начале каждого кадра: `pal` — палитра программы; её флаг `dark` — цель. Пока идёт смена, в `pal`
/// кладётся промежуточная палитра и под неё настраивается egui.
pub fn theme_frame(ctx: &egui::Context, pal: &mut Pal) {
	let id = egui::Id::new("theme_anim");
	let now = ctx.input(|i| i.time);
	let target = Pal::get(pal.dark);
	let mut st = ctx.data(|d| d.get_temp::<ThemeAnim>(id)).unwrap_or(ThemeAnim { dark: pal.dark, from: target, shown: target, start: f64::NEG_INFINITY });
	if st.dark != pal.dark {
		st = ThemeAnim { dark: pal.dark, from: st.shown, shown: st.shown, start: now };
	}
	let t = ((now - st.start) / THEME_ANIM).clamp(0.0, 1.0) as f32;
	let was_running = st.start.is_finite();
	let e = t * t * (3.0 - 2.0 * t);
	st.shown = if t >= 1.0 { target } else { pal_mix(&st.from, &target, e) };
	if t >= 1.0 {
		st.start = f64::NEG_INFINITY;
	}
	*pal = st.shown;
	ctx.data_mut(|d| d.insert_temp(id, st));
	resize_grip(ctx, pal);
	if was_running {
		apply_visuals_now(ctx, pal);
		if t < 1.0 {
			ctx.request_repaint();
		}
	}
}

/// Corner grip at the bottom right edge of the window, dots in a triangle as in Windows: the window can be resized there. Drawn on top of everything, it doesn't catch clicks.
///
/// Уголок у правого нижнего края окна — точки треугольником, как в Windows: окно можно растянуть за край. Рисуется поверх всего, щелчки не ловит.
pub fn resize_grip(ctx: &egui::Context, p: &Pal) {
	let r = ctx.screen_rect();
	let pt = ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::new("resize_grip")));
	let base = r.max - Vec2::splat(5.0);
	for i in 0..3 {
		for j in 0..3 - i {
			pt.circle_filled(base - Vec2::new(i as f32 * 4.0, j as f32 * 4.0), 1.1, p.muted);
		}
	}
}

/// Set egui up for the palette. If the program calls `theme_frame`, the theme changes smoothly: here egui stays with the in-between palette and `theme_frame` carries it on.
///
/// Настроить egui под палитру. Если программа вызывает `theme_frame`, смена темы идёт плавно: здесь egui остаётся
/// на текущей промежуточной палитре, а дальше её ведёт `theme_frame`.
pub fn apply_visuals(ctx: &egui::Context, p: &Pal) {
	if let Some(st) = ctx.data(|d| d.get_temp::<ThemeAnim>(egui::Id::new("theme_anim"))) {
		apply_visuals_now(ctx, &st.shown);
		return;
	}
	apply_visuals_now(ctx, p);
}

fn apply_visuals_now(ctx: &egui::Context, p: &Pal) {
	let mut v = if p.dark { egui::Visuals::dark() } else { egui::Visuals::light() };
	v.override_text_color = Some(p.text);
	v.panel_fill = p.bg;
	v.window_fill = p.bg;
	v.extreme_bg_color = scroll_track(p);
	v.faint_bg_color = p.div2;
	v.window_stroke = Stroke::new(1.0_f32, p.div);
	v.window_corner_radius = CornerRadius::same(round(10));
	v.menu_corner_radius = CornerRadius::same(round(10));
	v.selection.bg_fill = p.hit;
	v.selection.stroke = Stroke::new(1.0_f32, p.text);
	v.hyperlink_color = p.accent;
	v.text_cursor.stroke = Stroke::new(1.5_f32, p.text);
	for w in [&mut v.widgets.noninteractive, &mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active, &mut v.widgets.open] {
		w.corner_radius = CornerRadius::same(round(7));
		w.fg_stroke = Stroke::new(1.0_f32, p.text);
	}
	v.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, p.div);
	v.widgets.noninteractive.bg_fill = p.bg;
	v.widgets.inactive.bg_fill = p.accent;
	v.widgets.inactive.weak_bg_fill = p.surface;
	v.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, p.div);
	v.widgets.hovered.bg_fill = p.accent_strong.gamma_multiply(0.9);
	v.widgets.hovered.weak_bg_fill = p.sel;
	v.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, p.div);
	v.widgets.active.bg_fill = p.accent_strong;
	v.widgets.active.weak_bg_fill = p.sel;
	v.widgets.active.bg_stroke = Stroke::new(1.0_f32, p.accent);
	v.widgets.hovered.expansion = 0.0;
	v.widgets.active.expansion = 0.0;
	v.widgets.open.bg_fill = p.surface;
	v.widgets.open.weak_bg_fill = p.surface;
	v.widgets.open.bg_stroke = Stroke::new(1.0_f32, p.accent);
	v.popup_shadow = egui::epaint::Shadow { offset: [0, 12], blur: 32, spread: 0, color: Color32::from_black_alpha(if p.dark { 90 } else { 56 }) };
	v.window_shadow = v.popup_shadow;
	ctx.set_visuals(v);
	ctx.style_mut(|s| {
		s.spacing.item_spacing = ed(Vec2::new(10.0, 5.0), Vec2::new(8.0, 6.0));
		s.spacing.button_padding = Vec2::new(10.0, ed(5.0, 4.0));
		s.spacing.interact_size.y = ed(25.0, 26.0);
		s.interaction.selectable_labels = false;
		s.spacing.scroll = egui::style::ScrollStyle {
			bar_width: 10.0,
			handle_min_length: 64.0,
			bar_inner_margin: 4.0,
			dormant_background_opacity: 1.0,
			active_background_opacity: 1.0,
			interact_background_opacity: 1.0,
			dormant_handle_opacity: 1.0,
			active_handle_opacity: 1.0,
			interact_handle_opacity: 1.0,
			..egui::style::ScrollStyle::solid()
		};
		s.text_styles.insert(egui::TextStyle::Body, f_body(14.0));
		s.text_styles.insert(egui::TextStyle::Button, FontId::new(13.0, FontFamily::Name("num".into())));
		s.text_styles.insert(egui::TextStyle::Small, f_body(11.5));
		s.text_styles.insert(egui::TextStyle::Monospace, f_mono(12.5));
		s.text_styles.insert(egui::TextStyle::Heading, f_semi(19.0));
	});
}

/// Fonts: the text uses Segoe UI, headings Segoe UI Semibold, the log and file names Consolas (if they are installed),
/// because the design font has no Cyrillic.
///
/// Barlow из макета не содержит кириллицы, поэтому, как и предусмотрено макетом без встраивания,
/// текст — Segoe UI, заголовки — Segoe UI Semibold, журнал и файлы — Consolas (если есть в системе).
pub fn setup_fonts(ctx: &egui::Context) {
	let read = |names: &[&str]| -> Option<Vec<u8>> {
		let win = std::env::var("WINDIR").map(|w| PathBuf::from(w).join("Fonts")).unwrap_or_else(|_| PathBuf::from("C:\\Windows\\Fonts"));
		for n in names {
			let cands = [win.join(n), PathBuf::from(n)];
			for c in cands {
				if let Ok(b) = std::fs::read(&c) {
					return Some(b);
				}
			}
		}
		None
	};
	let mut fd = egui::FontDefinitions::default();
	let mut add = |key: &str, bytes: Option<Vec<u8>>| -> bool {
		match bytes {
			Some(b) => {
				let mut d = egui::FontData::from_owned(b);
				if key == "cjk" {
					d.tweak.y_offset_factor = 0.21;
				}
				if key == "num" || key == "num_semi" {
					d.tweak.y_offset_factor = NUM_Y;
				}
				fd.font_data.insert(key.to_string(), std::sync::Arc::new(d));
				true
			}
			None => false,
		}
	};
	let lin = |f: &str| format!("/usr/share/fonts/truetype/{f}");
	let zlin = |f: &str| format!("Z:\\usr\\share\\fonts\\truetype\\{}", f.replace('/', "\\"));
	let body = add("body", read(&["segoeui.ttf", &lin("liberation/LiberationSans-Regular.ttf"), &zlin("liberation/LiberationSans-Regular.ttf"), &lin("dejavu/DejaVuSans.ttf")]));
	let semi = add("semi", read(&["seguisb.ttf", "segoeuib.ttf", &lin("liberation/LiberationSans-Bold.ttf"), &zlin("liberation/LiberationSans-Bold.ttf"), &lin("dejavu/DejaVuSans-Bold.ttf")]));
	let bold = add("bold", read(&["segoeuib.ttf", &lin("liberation/LiberationSans-Bold.ttf"), &zlin("liberation/LiberationSans-Bold.ttf"), &lin("dejavu/DejaVuSans-Bold.ttf")]));
	let num = add("num", read(&["segoeui.ttf", &lin("liberation/LiberationSans-Regular.ttf"), &zlin("liberation/LiberationSans-Regular.ttf"), &lin("dejavu/DejaVuSans.ttf")]));
	let num_semi = add("num_semi", read(&["seguisb.ttf", "segoeuib.ttf", &lin("liberation/LiberationSans-Bold.ttf"), &zlin("liberation/LiberationSans-Bold.ttf"), &lin("dejavu/DejaVuSans-Bold.ttf")]));
	let mono = add("mono", read(&["consola.ttf", &lin("dejavu/DejaVuSansMono.ttf"), &zlin("dejavu/DejaVuSansMono.ttf")]));
	let sym = add("sym", read(&["seguisym.ttf", &lin("dejavu/DejaVuSans.ttf"), &zlin("dejavu/DejaVuSans.ttf")]));
	let cjk = add("cjk", read(&["YuGothR.ttc", "meiryo.ttc", "msgothic.ttc", "/usr/share/fonts/opentype/ipafont-gothic/ipag.ttf", r"Z:\usr\share\fonts\opentype\ipafont-gothic\ipag.ttf"]));
	let zh = add("zh", read(&["msyh.ttc", "simsun.ttc", "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc", r"Z:\usr\share\fonts\opentype\noto\NotoSansCJK-Regular.ttc"]));
	let ko = add("ko", read(&["malgun.ttf", "gulim.ttc", "/usr/share/fonts/truetype/nanum/NanumGothic.ttf", r"Z:\usr\share\fonts\truetype\nanum\NanumGothic.ttf"]));
	let prop = fd.families.get(&FontFamily::Proportional).cloned().unwrap_or_default();
	let monos = fd.families.get(&FontFamily::Monospace).cloned().unwrap_or_default();
	let mut body_fam = Vec::new();
	if body {
		body_fam.push("body".to_string());
	}
	if sym {
		body_fam.push("sym".to_string());
	}
	if cjk {
		body_fam.push("cjk".to_string());
	}
	if zh {
		body_fam.push("zh".to_string());
	}
	if ko {
		body_fam.push("ko".to_string());
	}
	body_fam.extend(prop.iter().cloned());
	let mut semi_fam = Vec::new();
	if semi {
		semi_fam.push("semi".to_string());
	}
	semi_fam.extend(body_fam.iter().cloned());
	let mut bold_fam = Vec::new();
	if bold {
		bold_fam.push("bold".to_string());
	}
	bold_fam.extend(semi_fam.iter().cloned());
	let mut mono_fam = Vec::new();
	if mono {
		mono_fam.push("mono".to_string());
	}
	mono_fam.extend(monos.iter().cloned());
	mono_fam.extend(body_fam.iter().cloned());
	fd.families.insert(FontFamily::Proportional, body_fam);
	fd.families.insert(FontFamily::Name("semi".into()), semi_fam);
	fd.families.insert(FontFamily::Name("bold".into()), bold_fam);
	fd.families.insert(FontFamily::Monospace, mono_fam);
	let mut num_fam = Vec::new();
	if num {
		num_fam.push("num".to_string());
	}
	num_fam.extend(fd.families.get(&FontFamily::Proportional).cloned().unwrap_or_default());
	let mut num_semi_fam = Vec::new();
	if num_semi {
		num_semi_fam.push("num_semi".to_string());
	}
	num_semi_fam.extend(num_fam.iter().cloned());
	fd.families.insert(FontFamily::Name("num".into()), num_fam);
	fd.families.insert(FontFamily::Name("num_semi".into()), num_semi_fam);
	ctx.set_fonts(fd);
}

/// Caption on the left in `r`: shrinks to the width (no larger than `size`, the "num" font), and its letters stand on the same line as text of
/// the font `base` centred in `r`: the caption is on one line with the number of a field of the same height even if shrunk
/// (notebooks of the editors). The bottom of the letters is taken from flat ones (not round, without tails), as `ink_texts` does.
///
/// Подпись слева в `r`: ужимается по ширине (не крупнее `size`, шрифт «num»), а низ знаков — как у текста шрифта `base`
/// по центру `r`: подпись стоит на одной линии с числом поля той же высоты, даже если ужата (записные книжки SE). Низ
/// знаков — по плоским знакам (без круглых и хвостатых), как его меряет `ink_texts`.
pub fn paint_label_fit(ui: &Ui, pt: &egui::Painter, r: Rect, text: &str, size: f32, base: FontId, col: Color32) {
	const FLAT: &str = "ABDEFHIKLMNPRTXZhiklmnrxz1247\u{411}\u{413}\u{415}\u{401}\u{416}\u{418}\u{419}\u{41a}\u{41c}\u{41d}\u{41f}\u{420}\u{422}\u{425}\u{428}\u{433}\u{436}\u{438}\u{439}\u{43a}\u{43c}\u{43d}\u{43f}\u{442}\u{445}\u{448}";
	let foot = |g: &egui::Galley| -> f32 {
		let Some(row) = g.rows.first() else { return g.size().y * 0.8 };
		let mut b: Vec<f32> = row.glyphs.iter().filter(|gl| FLAT.contains(gl.chr) && !gl.uv_rect.is_nothing()).map(|gl| (gl.pos.y + gl.uv_rect.offset.y).round() + gl.uv_rect.size.y).collect();
		b.sort_by(f32::total_cmp);
		b.get(b.len() / 2).copied().unwrap_or_else(|| row.glyphs.first().map_or(g.size().y * 0.8, |gl| gl.pos.y))
	};
	let full = ui.fonts(|f| f.layout_no_wrap(text.to_string(), f_num(size), col)).size().x;
	let s = (size * r.width() / full.max(1.0)).min(size);
	let g = ui.fonts(|f| f.layout_no_wrap(text.to_string(), f_num(s), col));
	let reference = ui.fonts(|f| f.layout_no_wrap("1247".to_string(), base, col));
	let line = r.center().y - reference.size().y / 2.0 + foot(&reference);
	pt.galley(Pos2::new(r.min.x, line - foot(&g)), g, col);
}

/// vertical shift of the "num" font glyphs (fraction of the size; minus is up)
///
/// сдвиг знаков шрифта «num» (доля размера; минус — вверх)
pub const NUM_Y: f32 = -0.10;

pub fn f_body(size: f32) -> FontId {
	FontId::new(size, FontFamily::Proportional)
}
/// "num" font: glyphs centered in the field (number fields, names in item cells)
///
/// шрифт «num» — знаки по центру поля (поля чисел, названия в ячейках предметов)
pub fn f_num(size: f32) -> FontId {
	FontId::new(size, FontFamily::Name("num".into()))
}
/// semibold "num": a text value in rows with fields (rank, "1st Class"), on one line with the numbers
///
/// полужирный «num» — текст-значение в строках с полями (ранг, «1st Class»), на одной линии с числами
pub fn f_num_semi(size: f32) -> FontId {
	FontId::new(size, FontFamily::Name("num_semi".into()))
}
pub fn f_semi(size: f32) -> FontId {
	FontId::new(size, FontFamily::Name("semi".into()))
}
/// bold: section titles on the plates
///
/// жирный — названия разделов на плашках
pub fn f_bold(size: f32) -> FontId {
	FontId::new(size, FontFamily::Name("bold".into()))
}
pub fn f_mono(size: f32) -> FontId {
	FontId::new(size, FontFamily::Monospace)
}

pub fn icon(name: &str) -> egui::ImageSource<'static> {
	let (uri, bytes): (&'static str, &'static [u8]) = match name {
		"archive" => ("bytes://archive.svg", include_bytes!("icons/archive.svg")),
		"package" => ("bytes://package.svg", include_bytes!("icons/package.svg")),
		"folder" => ("bytes://folder.svg", include_bytes!("icons/folder.svg")),
		"folder-fill" => ("bytes://folder-fill.svg", include_bytes!("icons/folder-fill.svg")),
		"moon" => ("bytes://moon.svg", include_bytes!("icons/moon.svg")),
		"sun" => ("bytes://sun.svg", include_bytes!("icons/sun.svg")),
		"search" => ("bytes://search.svg", include_bytes!("icons/search.svg")),
		"folder-open" => ("bytes://folder-open.svg", include_bytes!("icons/folder-open.svg")),
		"download" => ("bytes://download.svg", include_bytes!("icons/download.svg")),
		"save" => ("bytes://save.svg", include_bytes!("icons/save.svg")),
		"file-plus" => ("bytes://file-plus.svg", include_bytes!("icons/file-plus.svg")),
		"file" => ("bytes://file.svg", include_bytes!("icons/file.svg")),
		"sheet" => ("bytes://sheet.svg", include_bytes!("icons/sheet.svg")),
		"undo" => ("bytes://undo.svg", include_bytes!("icons/undo.svg")),
		"stop" => ("bytes://stop.svg", include_bytes!("icons/stop.svg")),
		"pause" => ("bytes://pause.svg", include_bytes!("icons/pause.svg")),
		"play" => ("bytes://play.svg", include_bytes!("icons/play.svg")),
		"x" => ("bytes://x.svg", include_bytes!("icons/x.svg")),
		"refresh" => ("bytes://refresh.svg", include_bytes!("icons/refresh.svg")),
		"info" => ("bytes://info.svg", include_bytes!("icons/info.svg")),
		"help" => ("bytes://help.svg", include_bytes!("icons/help.svg")),
		"languages" => ("bytes://languages.svg", include_bytes!("icons/languages.svg")),
		"arrow-left" => ("bytes://arrow-left.svg", include_bytes!("icons/arrow-left.svg")),
		"arrow-right" => ("bytes://arrow-right.svg", include_bytes!("icons/arrow-right.svg")),
		"switch" => ("bytes://switch.svg", include_bytes!("icons/switch.svg")),
		"heart" => ("bytes://heart.svg", include_bytes!("icons/heart.svg")),
		"list-plus" => ("bytes://list-plus.svg", include_bytes!("icons/list-plus.svg")),
		"chevron-down" => ("bytes://chevron-down.svg", include_bytes!("icons/chevron-down.svg")),
		"chevron-up" => ("bytes://chevron-up.svg", include_bytes!("icons/chevron-up.svg")),
		"eye-off" => ("bytes://eye-off.svg", include_bytes!("icons/eye-off.svg")),
		"external" => ("bytes://external.svg", include_bytes!("icons/external.svg")),
		"rotate-ccw" => ("bytes://rotate-ccw.svg", include_bytes!("icons/rotate-ccw.svg")),
		"eraser" => ("bytes://eraser.svg", include_bytes!("icons/eraser.svg")),
		"filter" => ("bytes://filter.svg", include_bytes!("icons/filter.svg")),
		"trash" => ("bytes://trash.svg", include_bytes!("icons/trash.svg")),
		"gamepad" => ("bytes://gamepad.svg", include_bytes!("icons/gamepad.svg")),
		"book" => ("bytes://book.svg", include_bytes!("icons/book.svg")),
		"columns" => ("bytes://columns.svg", include_bytes!("icons/columns.svg")),
		"wrench" => ("bytes://wrench.svg", include_bytes!("icons/wrench.svg")),
		_ => ("bytes://check.svg", include_bytes!("icons/check.svg")),
	};
	egui::ImageSource::Bytes { uri: uri.into(), bytes: egui::load::Bytes::Static(bytes) }
}

pub fn paint_icon(ui: &Ui, name: &str, rect: Rect, color: Color32) {
	let ppp = ui.ctx().pixels_per_point();
	let side = (rect.width().min(rect.height()) * ppp).round().max(1.0);
	let c = rect.center() * ppp;
	let min = Pos2::new((c.x - side / 2.0).round(), (c.y - side / 2.0).round());
	let rect = Rect::from_min_size(Pos2::new(min.x / ppp, min.y / ppp), Vec2::splat(side / ppp));
	let tex = icon_texture(ui.ctx(), name, side as u32);
	ui.painter().image(tex.id(), rect, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), color);
}

/// Icon rasterized exactly at `px` screen pixels. Its own cache by (name, size): egui's image loader keeps one texture
/// per file regardless of size, so an icon first drawn at another size would be stretched and blurry.
///
/// Значок, растеризованный ровно под `px` пикселей экрана. Свой кэш по (имя, размер): загрузчик картинок egui
/// запоминает текстуру один раз на файл, без учёта размера, — и значок, впервые нарисованный другим размером,
/// потом растягивался и мылился.
fn icon_texture(ctx: &egui::Context, name: &str, px: u32) -> egui::TextureHandle {
	let id = egui::Id::new(("icon_tex", name, px));
	if let Some(t) = ctx.data(|d| d.get_temp::<egui::TextureHandle>(id)) {
		return t;
	}
	let bytes: &[u8] = match icon(name) {
		egui::ImageSource::Bytes { bytes: egui::load::Bytes::Static(b), .. } => b,
		_ => &[],
	};
	let img = egui_extras::image::load_svg_bytes_with_size(bytes, Some(egui::load::SizeHint::Size(px, px))).unwrap_or_else(|_| egui::ColorImage::new([1, 1], Color32::TRANSPARENT));
	let t = ctx.load_texture(format!("icon:{name}:{px}"), img, egui::TextureOptions::LINEAR);
	ctx.data_mut(|d| d.insert_temp(id, t.clone()));
	t
}

/// Field caption: 11 px, capitals, letter spacing 0.08em, muted.
///
/// Подпись поля: 11 px, прописные, разрядка 0.08em, приглушённая.
pub fn caps_job(text: &str, color: Color32) -> egui::text::LayoutJob {
	let mut job = egui::text::LayoutJob::default();
	job.append(&text.to_uppercase(), 0.0, egui::TextFormat { font_id: f_body(ed(10.0, 11.0)), color, extra_letter_spacing: ed(1.0, 0.9), ..Default::default() });
	job
}

/// One line of text, cut with an ellipsis to fit the width.
///
/// Текст одной строкой, обрезанный многоточием по ширине.
pub fn paint_text_clipped(ui: &Ui, rect: Rect, text: &str, font: FontId, color: Color32, align: Align2) {
	let mut job = egui::text::LayoutJob::single_section(text.to_string(), egui::TextFormat { font_id: font, color, ..Default::default() });
	job.wrap = egui::text::TextWrapping { max_width: rect.width().max(1.0), max_rows: 1, break_anywhere: true, overflow_character: Some('…') };
	let g = ui.fonts(|f| f.layout_job(job));
	let pos = align.align_size_within_rect(g.size(), rect).min;
	ui.painter().with_clip_rect(rect).galley(pos, g, color);
}

/// Used slot in the "Write to slot" window.
///
/// Занятый слот в окне «Записать в слот».
pub struct UsedSlot {
	pub title: String,
	pub when: String,
	/// the folder holds something other than a save (the game's own data): writing there is not allowed
	///
	/// папка занята не сохранением (данные самой игры) — писать туда нельзя
	pub locked: bool,
}

/// The "Write to slot" window: suggests the first free number; one can be chosen in the list or typed in;
/// a used one is overwritten (the caller makes a backup first).
///
/// Окно «Записать в слот»: предлагается первый свободный номер, можно выбрать в списке или
/// вписать; занятый — перезаписать (вызывающий сначала делает копию).
pub struct SlotPick {
	pub num: u32,
	first: Option<u32>,
	range: (u32, u32),
	used: BTreeMap<u32, UsedSlot>,
	scroll: bool,
}

impl SlotPick {
	/// `range`: slot numbers as the program shows them; None if there are no free ones and nothing to choose.
	///
	/// `range` — номера слотов, как их показывает программа; None — свободных нет и выбрать нечего.
	pub fn new(range: (u32, u32), used: BTreeMap<u32, UsedSlot>) -> SlotPick {
		let first = (range.0..=range.1).find(|n| !used.contains_key(n));
		SlotPick { num: first.unwrap_or(range.0), first, range, used, scroll: true }
	}

	pub fn taken(&self, n: u32) -> bool {
		self.used.contains_key(&n)
	}

	fn locked(&self, n: u32) -> bool {
		self.used.get(&n).is_some_and(|u| u.locked)
	}
}

/// Shows the window; Some(Some(n)) writes to slot n, Some(None) closes it.
///
/// Показать окно; Some(Some(n)) — записать в слот n, Some(None) — закрыть.
pub fn slot_pick_window(ctx: &egui::Context, p: &Pal, s: &mut SlotPick, backup_note: &str) -> Option<Option<u32>> {
	let mut out = None;
	let (warn, green) = (p.caution, p.ok_strong);
	let screen = ctx.screen_rect();
	egui::Area::new(egui::Id::new("slot_dim")).order(egui::Order::Middle).fixed_pos(screen.min).show(ctx, |ui| {
		let (r, _) = ui.allocate_exact_size(screen.size(), Sense::click());
		ui.painter().rect_filled(r, 0, Color32::from_black_alpha(if p.dark { 120 } else { 70 }));
	});
	egui::Area::new(egui::Id::new("slot_box")).order(egui::Order::Foreground).anchor(Align2::CENTER_CENTER, Vec2::ZERO).show(ctx, |ui| {
		egui::Frame::new().fill(p.bg).stroke(Stroke::new(1.0_f32, p.div)).corner_radius(12).inner_margin(egui::Margin::same(20)).show(ui, |ui| {
			let w = (screen.width() - 120.0).clamp(420.0, 660.0);
			ui.set_width(w);
			ui.label(egui::RichText::new("Save to a slot").font(f_semi(18.0)).color(p.text));
			ui.add_space(8.0);
			ui.horizontal(|ui| {
				ui.label(egui::RichText::new("Slot number").font(f_body(14.0)).color(p.muted));
				ui.add_space(6.0);
				if ui.add_sized([80.0, 28.0], egui::DragValue::new(&mut s.num).range(s.range.0..=s.range.1).speed(0.0)).on_hover_cursor(egui::CursorIcon::Text).changed() {
					s.scroll = true;
				}
				ui.add_space(8.0);
				let (t, c) = if s.locked(s.num) {
					("used by the game itself — choose another", warn)
				} else if s.taken(s.num) {
					("in use — will be overwritten", warn)
				} else if s.first == Some(s.num) {
					("free — the first free one", green)
				} else {
					("free", green)
				};
				ui.label(egui::RichText::new(t).font(f_body(14.0)).color(c));
			});
			ui.add_space(8.0);
			const ROW: f32 = 34.0;
			let total = (s.range.1 - s.range.0 + 1) as usize;
			let view = (screen.height() - 300.0).clamp(ROW * 4.0, ROW * 9.0);
			let mut area = egui::ScrollArea::vertical().id_salt("slot_pick").max_height(view).auto_shrink([false, false]);
			if std::mem::take(&mut s.scroll) {
				area = area.vertical_scroll_offset(((s.num - s.range.0) as f32 * ROW - view / 2.0 + ROW / 2.0).max(0.0));
			}
			ui.spacing_mut().item_spacing.y = 0.0;
			area.show_rows(ui, ROW, total, |ui, rows| {
				for k in rows {
					let n = s.range.0 + k as u32;
					let (r, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width() - 8.0, ROW), Sense::click());
					let on = n == s.num;
					let b = r.shrink2(Vec2::new(0.0, 1.0));
					if on {
						ui.painter().rect(b, 7, p.sel, Stroke::new(1.0_f32, p.accent), StrokeKind::Inside);
					} else if resp.hovered() {
						ui.painter().rect_filled(b, 7, p.div2);
					}
					let u = s.used.get(&n);
					let pt = ui.painter();
					pt.text(Pos2::new(r.min.x + 14.0, r.center().y), Align2::LEFT_CENTER, n.to_string(), f_semi(14.0), if u.is_none() || on { p.text } else { p.muted });
					let (t, c) = match u {
						None => ("free", green),
						Some(u) if u.locked => ("game data", p.muted),
						Some(u) => (u.title.as_str(), if on { p.text } else { p.muted }),
					};
					let when = u.map_or("", |u| u.when.as_str());
					paint_text_clipped(ui, Rect::from_min_max(Pos2::new(r.min.x + 66.0, r.min.y), Pos2::new(r.max.x - 140.0, r.max.y)), t, f_body(14.0), c, Align2::LEFT_CENTER);
					ui.painter().text(Pos2::new(r.max.x - 10.0, r.center().y), Align2::RIGHT_CENTER, when, f_body(12.0), p.muted);
					if resp.clicked() {
						s.num = n;
					}
				}
			}).middle_scroll(ui);
			ui.add_space(10.0);
			let over = s.taken(s.num) && !s.locked(s.num);
			ui.label(egui::RichText::new(if over { backup_note } else { " " }).font(f_body(13.0)).color(warn));
			ui.add_space(10.0);
			ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
				let ok = !s.locked(s.num);
				let mut q = *p;
				if over {
					(q.accent, q.accent_strong) = (warn, warn);
				}
				let t = if over { trn("", "Overwrite", s.num) } else { trn("", "Save to", s.num) };
				if primary_button_icon(ui, &q, &t, Some("save"), Vec2::new(190.0, 34.0), 8, f_semi(15.0), ok).clicked() {
					out = Some(Some(s.num));
				}
				ui.add_space(8.0);
				if small_button(ui, p, "Cancel", Some("x"), 34.0, true, p.text).clicked() {
					out = Some(None);
				}
			});
		});
	});
	if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
		out = Some(None);
	}
	out
}

fn trn(_ru: &'static str, en: &'static str, n: u32) -> String {
	format!("{} {n}", en)
}

/// Chapter title in General: always one line `size` high; a long one is made smaller, otherwise wrapping would move the whole sheet. The
/// game's wide spaces (U+3000) become one space; an empty line keeps its place. The same in all the editors.
///
/// Название главы на General — всегда одной строкой высотой в `size`: длинное уменьшается, иначе перенос сдвигал весь лист. Широкие
/// пробелы игры (U+3000) — одним пробелом; пустая строка место держит. Одинаково у всех редакторов.
pub fn title_line(ui: &mut Ui, text: &str, size: f32, color: Color32, max_w: f32) {
	let t = text.split_whitespace().collect::<Vec<_>>().join(" ");
	let t = if t.is_empty() { "\u{a0}".to_string() } else { t };
	let w = max_w.min(ui.available_width()).max(40.0);
	let ctx = ui.ctx().clone();
	let lay = |s: f32| ctx.fonts(|f| f.layout_no_wrap(t.clone(), f_semi(s), color));
	let full = lay(size);
	let need = full.size().x;
	let (r, _) = ui.allocate_exact_size(Vec2::new(need.min(w), full.size().y), Sense::hover());
	let g = if need > w { lay((size * w / need).max(9.0)) } else { full };
	ui.painter().galley(Pos2::new(r.min.x, r.min.y + (r.height() - g.size().y) / 2.0), g, color);
}

/// Icon from an atlas: the texture and the area in it.
///
/// Значок из атласа: текстура и область в ней.
pub type Cell = (egui::TextureId, Rect);

/// Row of a rank table: name, threshold, rewards (icon, name).
///
/// Строка таблицы рангов: название, порог, награды (значок, название).
pub struct RankRow {
	pub name: String,
	pub pts: u32,
	pub rewards: Vec<(Option<Cell>, String)>,
}

/// Rank table: rank and points centered, the icon at the right edge of its column, the reward name;
/// lines only between ranks; two rewards one under the other; the current rank is highlighted.
///
/// Таблица рангов: ранг и очки по центру, значок у правого края своего столбца, название
/// награды; линии только между рангами; две награды — друг под другом; текущий ранг подсвечен.
pub fn rank_table(ui: &mut Ui, p: &Pal, title: &str, unit: &str, rows: &[RankRow], cur: Option<usize>) {
	const LH: f32 = 25.0;
	const ICON: f32 = 22.0;
	let width = |t: &str, f: FontId| ui.fonts(|x| x.layout_no_wrap(t.to_string(), f, p.text).size().x);
	let c1 = rows.iter().map(|r| width(&r.name, f_semi(13.0))).fold(60.0, f32::max) + 28.0;
	let c2 = 64.0;
	let c4 = rows.iter().flat_map(|r| &r.rewards).map(|x| width(&x.1, f_body(13.0))).fold(120.0, f32::max) + 16.0;
	let lines: usize = rows.iter().map(|r| r.rewards.len().max(1)).sum();
	let w = c1 + c2 + ICON + 18.0 + c4;
	ui.set_min_width(w);
	let (r, _) = ui.allocate_exact_size(Vec2::new(w, 30.0 + 24.0 + lines as f32 * LH + 4.0), Sense::hover());
	let pt = ui.painter();
	let xs = [r.min.x + c1 / 2.0, r.min.x + c1 + c2 / 2.0, r.min.x + c1 + c2 + 8.0 + ICON, r.min.x + c1 + c2 + ICON + 18.0];
	pt.text(Pos2::new(r.center().x, r.min.y + 14.0), Align2::CENTER_CENTER, title, f_semi(15.0), p.text);
	let mut y = r.min.y + 30.0;
	let line = |y: f32| pt.line_segment([Pos2::new(r.min.x, y), Pos2::new(r.max.x, y)], Stroke::new(1.0_f32, p.div));
	line(y);
	for (x, a, t) in [(xs[0], Align2::CENTER_CENTER, "Rank"), (xs[1], Align2::CENTER_CENTER, unit), (xs[3], Align2::LEFT_CENTER, "Reward")] {
		pt.text(Pos2::new(x, y + 12.0), a, t, f_body(12.0), p.muted);
	}
	y += 24.0;
	line(y);
	for (k, row) in rows.iter().enumerate() {
		let h = row.rewards.len().max(1) as f32 * LH;
		let on = cur == Some(k);
		if on {
			pt.rect_filled(Rect::from_min_size(Pos2::new(r.min.x, y + 1.0), Vec2::new(w, h - 1.0)), 5, p.sel);
		}
		let col = if on { p.accent } else { p.text };
		pt.text(Pos2::new(xs[0], y + h / 2.0), Align2::CENTER_CENTER, &row.name, f_semi(13.0), col);
		pt.text(Pos2::new(xs[1], y + h / 2.0), Align2::CENTER_CENTER, row.pts.to_string(), f_body(13.0), col);
		let rc = if cur.is_some_and(|c| k <= c) { p.text } else { p.text.gamma_multiply(0.75) };
		if row.rewards.is_empty() {
			pt.text(Pos2::new(xs[3], y + h / 2.0), Align2::LEFT_CENTER, "—", f_body(13.0), p.muted);
		}
		for (j, (icon, name)) in row.rewards.iter().enumerate() {
			let cy = y + (j as f32 + 0.5) * LH;
			if let Some((t, uv)) = icon {
				pt.image(*t, Rect::from_min_size(Pos2::new(xs[2] - ICON, cy - ICON / 2.0), Vec2::splat(ICON)), *uv, Color32::WHITE);
			}
			pt.text(Pos2::new(xs[3], cy), Align2::LEFT_CENTER, name, f_body(13.0), rc);
		}
		y += h;
		line(y);
	}
}

/// width of the reward column in Achievements (rewards are centered in it)
///
/// ширина столбца награды в «Достижениях» (награды — по центру столбца)
const REWARD_W: f32 = 380.0;

/// Header of an achievement section: arrow, name, count, and "Reward" above the reward column when open;
/// a click on the bar collapses or expands it.
///
/// Заголовок раздела достижений: стрелка, название, число, у открытого — «Reward» над столбцом наград; щелчок по полосе —
/// свернуть / развернуть.
pub fn ach_head(ui: &mut Ui, p: &Pal, open: bool, title: &str, count: usize) -> bool {
	let (r, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 34.0), Sense::click());
	let pt = ui.painter();
	pt.rect_filled(r, 14, if resp.hovered() { p.sel } else { p.div2 });
	let mut c = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_max(Pos2::new(r.min.x + 18.0, r.min.y + 6.0), r.max)));
	let hit = section_head(&mut c, p, open, title, count).clicked();
	if open {
		let rew = REWARD_W.min((r.width() - 28.0) * 0.4);
		ui.painter().text(Pos2::new(r.max.x - 14.0 - rew / 2.0, r.center().y), Align2::CENTER_CENTER, "Reward", f_semi(15.0), p.text);
	}
	resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() || hit
}

/// Achievement row: a box, the name and a thin progress bar under it, centered vertically; the rewards centered in the
/// column on the right, several of them one under the other.
///
/// Строка достижения: квадрат, название, тонкая полоса счётчика под ним — по середине строки; награды — по центру столбца
/// справа, несколько — друг под другом.
pub struct AchRow<'a> {
	pub id: egui::Id,
	pub done: bool,
	pub name: &'a str,
	pub rewards: &'a [(Option<Cell>, String, u32)],
	/// counter and goal; None if there is no counter
	///
	/// счётчик и цель; None — счётчика нет
	pub counter: Option<(u32, u32)>,
	/// the counter can be dragged
	///
	/// счётчик можно тянуть
	pub slider: bool,
	pub tip: &'a str,
	/// icons of the game's box (empty, ticked); None means drawn
	///
	/// значки квадрата игры (пустой, с галкой); None — рисованный
	pub check: Option<(Cell, Cell)>,
	/// description of a reward on a click (its number in rewards), like the items of the Items tab
	///
	/// описание награды по щелчку (номер награды в rewards) — как у предметов во вкладке «Предметы»
	pub reward_tip: Option<&'a dyn Fn(&mut Ui, usize)>,
}

#[derive(Default)]
pub struct AchAct {
	pub clicked: bool,
	pub secondary: bool,
	pub counter: Option<u32>,
}

pub fn ach_row(ui: &mut Ui, p: &Pal, a: &AchRow) -> AchAct {
	let mut act = AchAct::default();
	let h = 62.0 + a.rewards.len().saturating_sub(1) as f32 * 34.0;
	let (r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), h), Sense::hover());
	if !ui.is_rect_visible(r) {
		return act;
	}
	let cy = r.center().y;
	ui.painter().rect_filled(r, 5, p.surface);
	row_border(ui.painter(), p, r);
	let br = Rect::from_center_size(Pos2::new(r.min.x + 28.0, cy), Vec2::splat(28.0));
	let resp = ui.interact(br, a.id.with("box"), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
	match a.check {
		Some((off, on)) => {
			let (t, uv) = if a.done { on } else { off };
			ui.painter().image(t, br, uv, if resp.hovered() { Color32::WHITE } else { Color32::from_gray(220) });
		}
		None => paint_tick(ui, br.shrink(3.0), if a.done { 2 } else { 0 }, resp.hovered()),
	}
	let resp = resp.on_hover_text(a.tip);
	act.clicked = resp.clicked();
	act.secondary = resp.secondary_clicked();
	let x = r.min.x + 52.0;
	let rew = REWARD_W.min((r.width() - 28.0) * 0.4);
	let name_y = if a.counter.is_some() { cy - 12.0 } else { cy };
	paint_text_clipped(ui, Rect::from_min_max(Pos2::new(x, name_y - 14.0), Pos2::new(r.max.x - 14.0 - rew - 10.0, name_y + 14.0)), a.name, f_semi(17.0), p.text, Align2::LEFT_CENTER);
	if let Some((c, goal)) = a.counter {
		let bw = ((r.width() - 28.0) * 0.45).max(200.0).min(r.width() - 28.0 - rew - 160.0);
		let zone = Rect::from_min_size(Pos2::new(x, cy + 4.0), Vec2::new(bw, 22.0));
		let track = Rect::from_center_size(zone.center(), Vec2::new(bw, 4.0));
		let frac = if goal > 0 { (c as f32 / goal as f32).min(1.0) } else { 1.0 };
		let pt = ui.painter();
		pt.rect_filled(track, 2, p.div);
		pt.rect_filled(Rect::from_min_size(track.min, Vec2::new(track.width() * frac, track.height())), 2, p.accent);
		pt.text(Pos2::new(zone.max.x + 16.0, zone.center().y), Align2::LEFT_CENTER, format!("{c} / {goal}"), f_body(14.0), p.muted);
		if a.slider {
			let resp = ui.interact(zone, a.id.with("bar"), Sense::click_and_drag()).on_hover_cursor(egui::CursorIcon::ResizeHorizontal);
			ui.painter().circle_filled(Pos2::new(track.min.x + track.width() * frac, track.center().y), if resp.hovered() || resp.dragged() { 7.0 } else { 5.5 }, p.text);
			if (resp.dragged() || resp.clicked())
				&& let Some(pos) = resp.interact_pointer_pos()
			{
				let v = (((pos.x - track.min.x) / track.width()).clamp(0.0, 1.0) * goal as f32).round() as u32;
				act.counter = (v != c.min(goal)).then_some(v);
			}
		}
	}
	let pt = ui.painter();
	let lay: Vec<_> = a.rewards.iter().map(|(_, n, k)| (pt.layout_no_wrap(n.clone(), f_body(16.0), p.text), pt.layout_no_wrap(format!("×{k}"), f_semi(16.0), p.text))).collect();
	let total = lay.iter().map(|(n, k)| 36.0 + n.size().x + 14.0 + k.size().x).fold(0.0, f32::max);
	let x0 = r.max.x - 14.0 - rew / 2.0 - total / 2.0;
	for (j, ((n, k), (icon, ..))) in lay.into_iter().zip(a.rewards).enumerate() {
		let yy = cy + (j as f32 - (a.rewards.len() as f32 - 1.0) / 2.0) * 34.0;
		if let Some((t, uv)) = icon {
			pt.image(*t, Rect::from_min_size(Pos2::new(x0, yy - 14.0), Vec2::splat(28.0)), *uv, Color32::WHITE);
		}
		let nw = n.size().x;
		let nh = n.size().y;
		pt.galley(Pos2::new(x0 + 36.0, yy - nh / 2.0), n, p.text);
		pt.galley(Pos2::new(x0 + 36.0 + nw + 14.0, yy - k.size().y / 2.0), k, p.text);
		if let Some(f) = a.reward_tip {
			let rr = Rect::from_min_size(Pos2::new(x0, yy - 15.0), Vec2::new(36.0 + nw, 30.0));
			let resp = ui.interact(rr, a.id.with(("reward", j)), Sense::click());
			if resp.hovered() {
				ui.painter().line_segment([Pos2::new(x0 + 36.0, yy + nh / 2.0), Pos2::new(x0 + 36.0 + nw, yy + nh / 2.0)], Stroke::new(1.0_f32, p.text.gamma_multiply(0.5)));
			}
			let under = Rect::from_min_max(Pos2::new(x0 + 36.0, yy + nh / 2.0 - 1.0), Pos2::new(x0 + 36.0 + nw, yy + nh / 2.0 + 1.0));
			click_tip_at(ui, &resp, (a.id, "reward", j), under, |ui| f(ui, j));
		}
	}
	act
}

/// Checkbox mark (the same in all programs): 2 tick, 1 partial (a dash), 0 empty.
///
/// Квадрат-отметка (одинаковая во всех программах): 2 — галка, 1 — неполная запись (черта), 0 — пусто.
pub fn tick(ui: &mut Ui, state: u8) -> Response {
	let (r, resp) = ui.allocate_exact_size(Vec2::splat(26.0), Sense::click());
	paint_tick(ui, r.shrink(3.0), state, resp.hovered());
	resp.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Checkbox, true, state > 0, ""));
	resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Drawing in game screen points: `o` is where point `base` is on screen, `k` is the scale.
///
/// Рисование в точках экрана игры: `o` — где на экране точка `base`, `k` — масштаб.
pub struct Canvas<'a> {
	pub pt: egui::Painter,
	pub tex: &'a egui::TextureHandle,
	pub o: Pos2,
	pub base: Pos2,
	pub k: f32,
}

impl Canvas<'_> {
	pub fn at(&self, x: f32, y: f32) -> Pos2 {
		self.o + (Pos2::new(x, y) - self.base) * self.k
	}
	pub fn rect(&self, x0: f32, y0: f32, x1: f32, y1: f32) -> Rect {
		Rect::from_min_max(self.at(x0, y0), self.at(x1, y1))
	}
	/// part of the sheet taken by piece `s` = [x0, y0, x1, y1]
	///
	/// доля листа, которую занимает кусок `s` = [x0, y0, x1, y1]
	pub fn uv(&self, s: [f32; 4]) -> Rect {
		let z = self.tex.size_vec2();
		Rect::from_min_max(Pos2::new(s[0] / z.x, s[1] / z.y), Pos2::new(s[2] / z.x, s[3] / z.y))
	}
	/// piece `s` = [x0, y0, x1, y1] of the sheet into rectangle `r`
	///
	/// кусок листа `s` = [x0, y0, x1, y1] в прямоугольник `r`
	pub fn img(&self, s: [f32; 4], r: Rect) {
		self.pt.image(self.tex.id(), r, self.uv(s), Color32::WHITE);
	}
	/// piece of the sheet at 1:1 with its top-left corner at (x, y)
	///
	/// кусок листа 1:1 с левым верхним углом в (x, y)
	pub fn piece(&self, s: [f32; 4], x: f32, y: f32) {
		self.img(s, self.rect(x, y, x + s[2] - s[0], y + s[3] - s[1]));
	}
	pub fn font(&self, size: f32, semi: bool) -> egui::FontId {
		if semi { f_semi(size * self.k) } else { f_body(size * self.k) }
	}
	#[allow(clippy::too_many_arguments)]
	pub fn text(&self, x: f32, y: f32, a: Align2, t: &str, size: f32, col: Color32, semi: bool) {
		self.pt.text(self.at(x, y), a, t, self.font(size, semi), col);
	}
	/// the same, but no wider than `w` game points
	///
	/// то же, но не шире `w` точек игры
	#[allow(clippy::too_many_arguments)]
	pub fn fit(&self, x: f32, y: f32, a: Align2, t: &str, size: f32, w: f32, col: Color32, semi: bool) {
		let full = self.pt.layout_no_wrap(t.to_string(), self.font(size, semi), col).size().x;
		self.text(x, y, a, t, size * (w * self.k / full.max(1.0)).min(1.0), col, semi);
	}
	/// tick on a colored bar: white outline
	///
	/// галочка на цветной полосе: белый контур
	pub fn check(&self, r: Rect, on: bool) {
		tick_box(&self.pt, r, if on { 2 } else { 0 }, Some(hex(0xececec)), tick_color(true));
	}
	/// tick on paper: gray outline (as in the game's notebook); `drawn` means the box is already in the picture
	///
	/// галочка на бумаге: серый контур (как в блокноте игры); `drawn` — квадрат уже есть на рисунке
	pub fn check_paper(&self, r: Rect, on: bool, drawn: bool) {
		tick_box(&self.pt, r, if on { 2 } else { 0 }, (!drawn).then(|| hex(0x676767)), tick_color(false));
	}
}

pub fn paint_tick(ui: &Ui, b: Rect, state: u8, hovered: bool) {
	tick_mark(ui.painter(), b, state);
	if hovered && state == 0 {
		ui.painter().rect_filled(b.shrink(b.height() * 0.22), 2, tick_color(ui.visuals().dark_mode).gamma_multiply(0.35));
	}
}

/// Window of a save editor: green ticks and its own sizes of the common buttons, fields and gaps, corner radius 5. Other programs keep the ordinary ones.
///
/// Окно редактора сохранений: зелёные галки и свои размеры общих кнопок, полей и промежутков, скругление 5. У остальных программ — обычные.
static EDITOR: AtomicBool = AtomicBool::new(false);

pub fn editor_look() {
	EDITOR.store(true, Ordering::Relaxed);
}

/// A number of a common element: for a save editor and for the other programs.
///
/// Число общего элемента: у редактора сохранений и у остальных программ.
fn ed<T>(editor: T, other: T) -> T {
	if EDITOR.load(Ordering::Relaxed) { editor } else { other }
}

/// Corner radius of a common element: 5 everywhere in the save editors.
///
/// Скругление общего элемента: у редакторов сохранений везде 5.
fn round(other: u8) -> u8 {
	ed(5, other)
}

fn tick_color(dark: bool) -> Color32 {
	hex(match (EDITOR.load(Ordering::Relaxed), dark) {
		(true, true) => 0x4be651,
		(true, false) => 0x0fa836,
		(false, true) => 0x60a5eb,
		(false, false) => 0x2f72b8,
	})
}

/// Pictures needed one at a time (enemy portraits, fish): loaded when shown, the last `KEEP` stay in memory.
///
/// Картинки, которые нужны по одной (портреты врагов, рыбы): загружаются при показе, в памяти — последние `KEEP`.
#[derive(Default)]
pub struct Pics(std::cell::RefCell<std::collections::HashMap<String, (Option<egui::TextureHandle>, u64)>>);

impl Pics {
	/// about one screenful with a margin
	///
	/// столько видно на одном экране с запасом
	const KEEP: usize = 48;

	pub fn get(&self, ctx: &egui::Context, name: &str, opt: egui::TextureOptions, conv: fn(&image::RgbaImage) -> egui::ColorImage, load: impl FnOnce() -> Option<Vec<u8>>) -> Option<egui::TextureHandle> {
		let now = ctx.cumulative_pass_nr();
		let mut map = self.0.borrow_mut();
		if let Some(p) = map.get_mut(name) {
			p.1 = now;
			return p.0.clone();
		}
		let t = load().and_then(|b| image::load_from_memory(&b).ok()).map(|i| ctx.load_texture(name, conv(&i.to_rgba8()), opt));
		while map.len() >= Self::KEEP
			&& let Some(old) = map.iter().filter(|p| p.1.1 < now).min_by_key(|p| p.1.1).map(|p| p.0.clone())
		{
			map.remove(&old);
		}
		map.insert(name.to_string(), (t.clone(), now));
		t
	}

	/// Picture from data.dat by its name there (conv is `premultiplied` or `plain`).
	///
	/// Картинка из data.dat по её имени в нём (conv — `premultiplied` или `plain`).
	pub fn pack(&self, ctx: &egui::Context, name: &str, opt: egui::TextureOptions, conv: fn(&image::RgbaImage) -> egui::ColorImage) -> Option<egui::TextureHandle> {
		self.get(ctx, name, opt, conv, || kiseki_tool::pack::get(name))
	}

	/// Picture from data.dat, scaled down in advance (Lanczos) to exactly `side` screen points (× window scale), without
	/// mip levels: with mip levels a portrait was blended with a half-size copy and looked blurry. Each size is its own texture.
	///
	/// Картинка из data.dat, заранее уменьшенная (Lanczos) точно до `side` точек на экране (× масштаб окна), без
	/// mip-уровней: с mip-уровнями портрет смешивался с копией вдвое меньше и выходил «мыльным». Каждый размер — своя текстура.
	pub fn pack_sized(&self, ctx: &egui::Context, name: &str, side: f32) -> Option<egui::TextureHandle> {
		let px = (side * ctx.pixels_per_point()).round().max(8.0) as u32;
		let key = format!("{name}@{px}");
		let now = ctx.cumulative_pass_nr();
		if let Some(p) = self.0.borrow_mut().get_mut(&key) {
			p.1 = now;
			return p.0.clone();
		}
		let opts = egui::TextureOptions { magnification: egui::TextureFilter::Linear, minification: egui::TextureFilter::Linear, wrap_mode: egui::TextureWrapMode::ClampToEdge, mipmap_mode: None };
		self.get(ctx, &key, opts, premultiplied, || {
			let img = image::load_from_memory(&kiseki_tool::pack::get(name)?).ok()?.to_rgba8();
			let k = px as f32 / img.width().max(img.height()) as f32;
			let (w, h) = (((img.width() as f32 * k).round() as u32).max(1), ((img.height() as f32 * k).round() as u32).max(1));
			let small = image::imageops::resize(&img, w, h, image::imageops::FilterType::Lanczos3);
			let mut out = Vec::new();
			small.write_to(&mut std::io::Cursor::new(&mut out), image::ImageFormat::Png).ok()?;
			Some(out)
		})
	}
}

/// The whole picture.
///
/// Вся картинка целиком.
pub const UV_ALL: Rect = Rect { min: Pos2::ZERO, max: Pos2::new(1.0, 1.0) };

/// Pixels as they are (egui multiplies the alpha).
///
/// Точки как есть (прозрачность умножает egui).
pub fn plain(img: &image::RgbaImage) -> egui::ColorImage {
	egui::ColorImage::from_rgba_unmultiplied([img.width() as usize, img.height() as usize], img.as_raw())
}

/// Alpha premultiplied as in the game (from_rgba_unmultiplied does it in linear color, which makes semi-transparent areas lighter).
///
/// Прозрачность умножается как в игре (from_rgba_unmultiplied делает это в линейном цвете — полупрозрачное светлее).
pub fn premultiplied(img: &image::RgbaImage) -> egui::ColorImage {
	let mul = |v: u8, a: u8| (v as u16 * a as u16 / 255) as u8;
	let pixels = img.pixels().map(|q| Color32::from_rgba_premultiplied(mul(q[0], q[3]), mul(q[1], q[3]), mul(q[2], q[3]), q[3])).collect();
	egui::ColorImage { size: [img.width() as usize, img.height() as usize], pixels }
}

/// Bar at the top of the window when something is wrong with data.dat.
///
/// Полоса вверху окна, если с data.dat что-то не так (сохранение при этом править можно).
pub fn data_warning(ctx: &egui::Context, p: &Pal) {
	if !cfg!(test) {
		data_bar(ctx, p, kiseki_tool::pack::state());
	}
}

pub fn data_bar(ctx: &egui::Context, p: &Pal, state: kiseki_tool::pack::State) {
	use kiseki_tool::pack::State;
	let t = match state {
		State::Ok => return,
		State::Missing => "No data.dat — unpack the whole archive: without it there are no pictures or names",
		State::Broken => "data.dat is damaged — unpack the archive again",
		State::Old => "data.dat is from an older version — unpack the whole archive",
	};
	egui::TopBottomPanel::top("data_warning").frame(egui::Frame::new().fill(p.warn).inner_margin(egui::Margin::symmetric(16, 7))).show_separator_line(false).show(ctx, |ui| {
		ui.label(egui::RichText::new(t).font(f_semi(14.0)).color(if p.dark { hex(0x1f2124) } else { Color32::WHITE }));
	});
}

/// Check mark shared by all programs: a box with rounded corners, transparent inside, with an even outline (white in the
/// dark theme, gray in the light one); 2 is a tick, 1 a dash (partial).
///
/// Отметка — одна на все программы: прозрачный внутри квадрат с закруглёнными углами и ровным контуром (в тёмной теме белым, в
/// светлой серым); 2 — галка, 1 — черта (частично).
pub fn tick_mark(pt: &egui::Painter, b: Rect, state: u8) {
	let dark = pt.ctx().style().visuals.dark_mode;
	tick_box(pt, b, state, Some(hex(if dark { 0xececec } else { 0x7c8084 })), tick_color(dark));
}

/// The same with the outline and tick color given by the caller (None: no outline).
///
/// То же с контуром и цветом галки по месту (None — без контура).
pub fn tick_box(pt: &egui::Painter, b: Rect, state: u8, edge: Option<Color32>, color: Color32) {
	let k = pt.ctx().pixels_per_point();
	let b = Rect::from_min_max((b.min * k).round() / k, (b.max * k).round() / k);
	let z = b.height();
	if let Some(edge) = edge {
		pt.rect_stroke(b, (z * 0.2).round() as u8, Stroke::new(if z < 16.0 { 1.0_f32 } else { 2.0 }, edge), StrokeKind::Inside);
	}
	let at = |x: f32, y: f32| b.min + Vec2::new(x * z, y * z);
	let line = Stroke::new((z * 0.13).max(1.5), color);
	match state {
		2 => {
			pt.add(egui::Shape::line(vec![at(0.24, 0.52), at(0.42, 0.71), at(0.77, 0.29)], line));
		}
		1 => {
			pt.line_segment([at(0.27, 0.5), at(0.73, 0.5)], line);
		}
		_ => {}
	}
}

/// Border of a list row, shared by all programs.
///
/// Граница строки списка — одна на все редакторы.
pub fn row_border(pt: &egui::Painter, p: &Pal, r: Rect) {
	pt.rect_stroke(r, 5, Stroke::new(1.5_f32, p.div), StrokeKind::Inside);
}

/// Folder colour: lighter than the palette's gold in the light theme, the palette's gold in the dark one.
///
/// Цвет папки: в светлой теме — светлее золотого палитры, в тёмной — золотой палитры.
pub fn folder_gold(p: &Pal) -> Color32 {
	if p.dark { p.gold } else { Color32::from_rgb(209, 158, 53) }
}

/// Icon of an area folder: filled if everything is logged, otherwise an outline (yellow if at least one is logged).
///
/// Значок папки области: все записаны — закрашенная, иначе контур (цвет — жёлтый, если записан хоть один).
pub fn folder_icon(done: usize, n: usize) -> &'static str {
	if n > 0 && done >= n { "folder-fill" } else { "folder" }
}

/// Folder row of a list (like the enemy areas): ▸/▾, a yellow folder, the title, the count "logged/total" on the right. A click opens or closes it.
///
/// Строка-папка списка (как места врагов): ▸/▾, жёлтая папка, название, счёт «записано/всего» справа. Щелчок — раскрыть или свернуть.
pub fn folder_row(ui: &mut Ui, p: &Pal, open: bool, title: &str, done: usize, n: usize) -> Response {
	let (r, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 34.0), Sense::click());
	ui.painter().rect_filled(r, 5, if resp.hovered() { p.div2 } else { p.surface });
	row_border(ui.painter(), p, r);
	let known = done > 0;
	let tc = if known { p.text } else { p.muted };
	ui.painter().text(Pos2::new(r.min.x + 10.0, r.center().y), Align2::LEFT_CENTER, if open { "▾" } else { "▸" }, f_body(13.0), tc);
	paint_icon(ui, folder_icon(done, n), Rect::from_center_size(Pos2::new(r.min.x + 32.0, r.center().y), Vec2::splat(15.0)), if known { folder_gold(p) } else { p.muted });
	paint_text_clipped(ui, Rect::from_min_max(Pos2::new(r.min.x + 46.0, r.min.y), Pos2::new(r.max.x - 52.0, r.max.y)), title, f_semi(13.5), tc, Align2::LEFT_CENTER);
	ui.painter().text(Pos2::new(r.max.x - 10.0, r.center().y), Align2::RIGHT_CENTER, format!("{done}/{n}"), f_body(12.0), if done == n { p.ok_strong } else { p.muted });
	resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// List row: highlight for the selected row and the one under the cursor, border.
///
/// Строка списка: подсветка выбранной и под курсором, граница.
pub fn list_row(ui: &mut Ui, p: &Pal, h: f32, sel: bool) -> (Rect, Response) {
	let (r, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), h), Sense::click());
	if sel || resp.hovered() {
		ui.painter().rect_filled(r, 5, if sel { p.sel } else { p.div2 });
	}
	row_border(ui.painter(), p, r);
	(r, resp.on_hover_cursor(egui::CursorIcon::PointingHand))
}

/// Mouse drag speed of a number field: the whole range from 0 to `max` takes about 400 points (at least 0.05 per point).
///
/// Скорость перетягивания поля числа мышью: весь путь от 0 до `max` — за ~400 точек (не меньше 0,05 на точку).
pub fn drag_speed(max: f64) -> f64 {
	(max / 400.0).max(0.05)
}

/// Scrolling a list with the middle mouse button, as in a browser: a middle click inside the list sets the anchor;
/// the farther the cursor from it, the faster it scrolls; another click of any button or Esc stops it. The button can
/// also be held: releasing it stops. Called on the result of a ScrollArea: `….show(ui, …).middle_scroll(ui)`.
///
/// Прокрутка списка средней кнопкой мыши, как в браузере: щелчок колесом внутри списка — точка отсчёта, чем дальше от неё
/// курсор, тем быстрее; повторный щелчок любой кнопкой или Esc — стоп. Можно и держать кнопку: отпустили — стоп.
/// Вызывается у результата ScrollArea: `….show(ui, …).middle_scroll(ui)`.
pub trait MiddleScroll {
	fn middle_scroll(self, ui: &Ui) -> Self;
}

impl<R> MiddleScroll for egui::scroll_area::ScrollAreaOutput<R> {
	fn middle_scroll(mut self, ui: &Ui) -> Self {
		let key = egui::Id::new("middle_scroll");
		let me = self.id;
		let (down, up, stop, pos, dt) = ui.input(|i| {
			let b = |b| i.pointer.button_pressed(b);
			(b(egui::PointerButton::Middle), i.pointer.button_released(egui::PointerButton::Middle), b(egui::PointerButton::Primary) || b(egui::PointerButton::Secondary) || i.key_pressed(egui::Key::Escape), i.pointer.latest_pos(), i.stable_dt.min(0.1))
		});
		let mut st: Option<(egui::Id, Pos2, bool)> = ui.data(|d| d.get_temp(key));
		match st {
			Some((who, ..)) if stop || down && who == me => {
				ui.data_mut(|d| d.remove::<(egui::Id, Pos2, bool)>(key));
				return self;
			}
			_ if down && ui.rect_contains_pointer(self.inner_rect) => st = pos.map(|p| (me, p, false)),
			_ => {}
		}
		let Some((who, from, mut moved)) = st else { return self };
		let (true, Some(pos)) = (who == me, pos) else { return self };
		let dy = pos.y - from.y;
		moved |= dy.abs() > 12.0;
		if up && moved {
			ui.data_mut(|d| d.remove::<(egui::Id, Pos2, bool)>(key));
			return self;
		}
		ui.data_mut(|d| d.insert_temp(key, (me, from, moved)));
		if dy.abs() > 12.0 {
			let end = (self.content_size.y - self.inner_rect.height()).max(0.0);
			self.state.offset.y = (self.state.offset.y + (dy - 12.0 * dy.signum()) * 8.0 * dt).clamp(0.0, end);
			self.state.store(ui.ctx(), me);
		}
		autoscroll_marks(ui.ctx(), from, 12.0);
		ui.ctx().request_repaint();
		self
	}
}

pub fn autoscroll_marks(ctx: &egui::Context, anchor: Pos2, dead: f32) {
	let pos = ctx.input(|i| i.pointer.latest_pos());
	let pt = ctx.layer_painter(egui::LayerId::new(egui::Order::Tooltip, egui::Id::new("autoscroll_marks")));
	paint_autoscroll(&pt, anchor, pos, dead);
	ctx.set_cursor_icon(egui::CursorIcon::None);
	ctx.request_repaint();
}

/// Draws the autoscroll_marks icons; `pos` is where the cursor is.
///
/// Рисунок значков autoscroll_marks: `pos` — где курсор.
fn paint_autoscroll(pt: &egui::Painter, anchor: Pos2, pos: Option<Pos2>, dead: f32) {
	let dy = pos.map_or(0.0, |p| p.y - anchor.y);
	let ink = Color32::from_rgb(22, 32, 74);
	let tri = |c: Pos2, s: f32, w: f32, h: f32| vec![c + Vec2::new(-w, 0.0), c + Vec2::new(w, 0.0), c + Vec2::new(0.0, h * s)];
	if dy.abs() <= dead {
		pt.circle(anchor, 13.0, Color32::WHITE, Stroke::new(1.0_f32, Color32::from_gray(90)));
		for s in [-1.0_f32, 1.0] {
			pt.add(egui::Shape::convex_polygon(tri(anchor + Vec2::new(0.0, 5.0 * s), s, 3.5, 4.5), ink, Stroke::NONE));
		}
		pt.circle_filled(anchor, 1.8, ink);
	} else if let Some(p) = pos {
		let s = dy.signum();
		let dark = Color32::from_gray(26);
		pt.circle_stroke(p, 4.0, Stroke::new(3.0_f32, dark));
		pt.circle_stroke(p, 4.0, Stroke::new(1.5_f32, Color32::WHITE));
		let t = tri(p + Vec2::new(0.0, 7.5 * s), s, 7.0, 8.0);
		pt.add(egui::Shape::convex_polygon(t.clone(), Color32::from_rgb(42, 42, 48), Stroke::new(3.0_f32, dark)));
		pt.add(egui::Shape::closed_line(t, Stroke::new(1.5_f32, Color32::WHITE)));
	}
}

/// Header of a list section: arrow, name and count on the right, on one baseline.
///
/// Заголовок раздела списка: стрелка, название и число справа — на одной строке (общая базовая линия).
pub fn section_head(ui: &mut Ui, p: &Pal, open: bool, title: &str, count: usize) -> Response {
	let lay = |t: String, f: FontId, c: Color32| ui.fonts(|x| x.layout_no_wrap(t, f, c));
	let name = lay(format!("{} {title}", if open { "▾" } else { "▸" }), f_semi(14.0), p.text);
	let num = lay(count.to_string(), f_body(13.0), p.muted);
	let cap = lay("H".into(), f_semi(14.0), p.text).mesh_bounds.height();
	let base = |g: &egui::Galley| g.rows.first().and_then(|r| r.glyphs.last()).map_or(0.0, |g| g.pos.y);
	let (nw, uw) = (name.size().x, num.size().x);
	let (r, resp) = ui.allocate_exact_size(Vec2::new(nw + 8.0 + uw, 22.0), Sense::click());
	let y = r.center().y + cap / 2.0;
	let (yn, yu) = (y - base(&name), y - base(&num));
	ui.painter().galley(Pos2::new(r.min.x, yn), name, p.text);
	ui.painter().galley(Pos2::new(r.min.x + nw + 8.0, yu), num, p.muted);
	resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Party card: size and portrait. Each editor has its own, larger in battle.
///
/// Карточка «Отряда»: размер и портрет. Свои у каждого редактора, крупнее в бою.
#[derive(Clone, Copy)]
pub struct CardSize {
	pub size: Vec2,
	pub face: f32,
}

/// Portrait size in the texture, by the largest card portrait.
///
/// Портрет в текстуре — по самому крупному портрету карточек.
const FACE: f32 = 84.0;

/// Party portraits: with mip levels, so no pixels show when scaled down.
///
/// Портреты «Отряда»: с mip-уровнями — при уменьшении не видно пикселей.
pub const FACE_TEX: egui::TextureOptions = egui::TextureOptions { magnification: egui::TextureFilter::Linear, minification: egui::TextureFilter::Linear, wrap_mode: egui::TextureWrapMode::ClampToEdge, mipmap_mode: Some(egui::TextureFilter::Linear) };

/// Party portrait as a texture: scaled down in advance with a quality filter (Lanczos) to exactly its screen size
/// (FACE × window scale), without mip levels, which made portraits blurry.
///
/// Портрет «Отряда» как текстура: заранее уменьшен качественным фильтром (Lanczos) точно до размера на экране
/// (FACE × масштаб окна), без mip-уровней — с ними портреты были «мыльными».
pub fn face_texture(ctx: &egui::Context, name: String, img: &image::RgbaImage) -> egui::TextureHandle {
	let px = (FACE * ctx.pixels_per_point()).round().max(16.0) as u32;
	let img = if img.width() > px || img.height() > px {
		let k = px as f32 / img.width().max(img.height()) as f32;
		image::imageops::resize(img, ((img.width() as f32 * k).round() as u32).max(1), ((img.height() as f32 * k).round() as u32).max(1), image::imageops::FilterType::Lanczos3)
	} else {
		img.clone()
	};
	let opts = egui::TextureOptions { magnification: egui::TextureFilter::Linear, minification: egui::TextureFilter::Linear, wrap_mode: egui::TextureWrapMode::ClampToEdge, mipmap_mode: None };
	ctx.load_texture(name, egui::ColorImage::from_rgba_unmultiplied([img.width() as usize, img.height() as usize], img.as_raw()), opts)
}

#[allow(clippy::too_many_arguments)]
fn paint_card(pt: &egui::Painter, p: &Pal, r: Rect, cs: CardSize, tex: Option<&egui::TextureHandle>, name: &str, tag: &str, a: f32) {
	let fr = Rect::from_center_size(Pos2::new(r.center().x, r.min.y + 8.0 + cs.face / 2.0), Vec2::splat(cs.face));
	if let Some(t) = tex {
		pt.image(t.id(), fr, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE.gamma_multiply(a));
	}
	let ny = fr.max.y + 12.0;
	let clip = |y: f32, h: f32| Rect::from_center_size(Pos2::new(r.center().x, y), Vec2::new(cs.size.x - 10.0, h));
	let room = cs.size.x - 10.0;
	let w = |t: &str, s: f32| pt.layout_no_wrap(t.to_owned(), f_body(s), p.text).size().x;
	let mut lines = vec![name.to_owned()];
	let mut size = 13.0;
	if w(name, size) > room {
		let words: Vec<&str> = name.split(' ').collect();
		if let Some((_, l)) = (1..words.len())
			.map(|k| {
				let l = vec![words[..k].join(" "), words[k..].join(" ")];
				(w(&l[0], size).max(w(&l[1], size)), l)
			})
			.min_by(|x, y| x.0.total_cmp(&y.0))
		{
			lines = l;
		}
		while size > 10.0 && lines.iter().map(|l| w(l, size)).fold(0.0, f32::max) > room {
			size -= 0.5;
		}
	}
	let two = lines.len() == 2;
	let y0 = if two { ny - 2.0 } else { ny };
	for (i, l) in lines.iter().enumerate() {
		let y = y0 + i as f32 * 14.0;
		pt.with_clip_rect(clip(y, 18.0)).text(Pos2::new(r.center().x, y), Align2::CENTER_CENTER, l, f_body(size), p.text.gamma_multiply(a));
	}
	let col = if tag.starts_with('⚠') { p.warn } else { p.muted };
	let ty = if two { y0 + 14.0 + 15.0 } else { ny + 16.0 };
	pt.with_clip_rect(clip(ty, 16.0)).text(Pos2::new(r.center().x, ty), Align2::CENTER_CENTER, tag, f_body(11.0), col.gamma_multiply(a));
}

/// Name on a Party card with the character's number (ID): "Renne #158". Those without a name already have the number instead ("#76"), so it isn't written twice.
///
/// Имя на карточке «Отряда» вместе с номером персонажа (ID): «Renne #158». У кого имени нет, у того вместо имени уже стоит номер («#76») — второй раз он не пишется.
pub fn card_name(name: &str, id: u32, show: bool) -> String {
	let sign = '#';
	let base = name.strip_suffix(&id.to_string()).unwrap_or(name).trim_end_matches(['#', '№', ' ']);
	match (base.is_empty(), show) {
		(true, _) => format!("{sign}{id}"),
		(false, true) => format!("{base} {sign}{id}"),
		(false, false) => base.to_string(),
	}
}

/// The tick in About: hidden characters in "Can be added" and IDs next to the names (the show_hidden setting). true: it was switched.
///
/// Галка «О программе»: спрятанные персонажи в «Можно добавить» и ID у имён (настройка show_hidden). true — переключена.
pub fn hidden_check(ui: &mut Ui, p: &Pal, on: &mut bool) -> bool {
	checkbox(ui, p, on, "Show hidden characters (◆)", 16.0, f_body(13.0))
		.on_hover_text("Guests and other characters normally left out of «Party» → «Can be added». With the tick they are listed there, marked with ◆, and names show their IDs.")
		.changed()
}

/// Card: a click selects it, dragging moves it.
///
/// Карточка: щелчок — выбрать, тянуть — перенести.
#[allow(clippy::too_many_arguments)]
pub fn lineup_card(ui: &mut Ui, p: &Pal, cs: CardSize, tex: Option<&egui::TextureHandle>, name: &str, tag: &str, selected: bool, target: bool) -> Response {
	let (r, resp) = ui.allocate_exact_size(cs.size, Sense::click_and_drag());
	let pt = ui.painter();
	pt.rect_filled(r, 8, if resp.hovered() || target { p.div2 } else { p.bg });
	paint_card(pt, p, r, cs, tex, name, tag, 1.0);
	let stroke = if selected || target { Stroke::new(2.0_f32, p.accent) } else { Stroke::new(1.0_f32, p.div) };
	pt.rect_stroke(r, 8, stroke, StrokeKind::Inside);
	if resp.drag_started() {
		egui::DragAndDrop::set_payload(ui.ctx(), name.to_string());
	}
	resp.on_hover_cursor(egui::CursorIcon::Grab)
}

/// Semi-transparent copy of a card under the cursor while it is dragged.
///
/// Полупрозрачная копия карточки под курсором, пока её тащат.
pub fn lineup_ghost(ctx: &egui::Context, p: &Pal, cs: CardSize, pos: Pos2, tex: Option<&egui::TextureHandle>, name: &str, tag: &str) {
	let pt = ctx.layer_painter(egui::LayerId::new(egui::Order::Tooltip, egui::Id::new("lineup_drag")));
	let a = 0.85;
	let r = Rect::from_center_size(pos, cs.size);
	pt.rect(r, 8, p.bg.gamma_multiply(a), Stroke::new(2.0_f32, p.accent.gamma_multiply(a)), StrokeKind::Inside);
	paint_card(&pt, p, r, cs, tex, name, tag, a);
}

/// empty party place: "+" in a frame (`dashed` for a dashed one); under the cursor a fill and a bright frame, and while a
/// card is selected (`armed`) a bright frame on every place where it can go
///
/// пустое место «Отряда»: «+» в рамке (`dashed` — пунктир); под курсором — заливка и яркая рамка, а пока выбрана карточка
/// (`armed`) — яркая рамка у всех мест, куда её можно поставить
pub fn empty_slot(ui: &Ui, p: &Pal, rect: Rect, dashed: bool, armed: bool) {
	let over = ui.rect_contains_pointer(rect);
	let pt = ui.painter();
	if over {
		pt.rect_filled(rect, 8, p.div2);
	}
	let col = if over || armed { p.accent } else { p.muted };
	let w = if over { 2.0_f32 } else { 1.0 };
	if dashed {
		let r = rect.shrink(1.0);
		let corners = [r.left_top(), r.right_top(), r.right_bottom(), r.left_bottom(), r.left_top()];
		for c in corners.windows(2) {
			pt.extend(egui::Shape::dashed_line(&[c[0], c[1]], Stroke::new(w, col), 6.0, 4.0));
		}
	} else {
		pt.rect_stroke(rect, 8, Stroke::new(w, if over || armed { col } else { p.muted.gamma_multiply(0.6) }), StrokeKind::Inside);
	}
	pt.text(rect.center(), Align2::CENTER_CENTER, "+", f_semi(26.0), col);
}

/// Whether a slot matches a number search: the digits of the query are in the slot name ("114" → data0114).
///
/// Подходит ли слот под поиск по номеру: цифры запроса входят в цифры имени слота («114» → data0114).
pub fn slot_matches(name: &str, q: &str) -> bool {
	let qd: String = q.chars().filter(char::is_ascii_digit).collect();
	qd.is_empty() || name.chars().filter(char::is_ascii_digit).collect::<String>().contains(&qd)
}

/// Slot search by number (digits only) with "found N of M" under it. The cross and Esc clear it.
/// Takes 52 px of height. Returns true if the query changed.
///
/// Строка поиска слота по номеру (только цифры) и под ней «найдено N из M». Крестик и Esc очищают.
/// Занимает 52 px по высоте. Возвращает true, если запрос изменился.
pub fn slot_search(ui: &mut Ui, p: &Pal, id: &str, q: &mut String, found: usize, total: usize) -> bool {
	let w = ui.available_width();
	let (rect, _) = ui.allocate_exact_size(Vec2::new(w, 30.0), Sense::hover());
	let te_id = ui.id().with(id);
	let focused = ui.memory(|m| m.has_focus(te_id));
	ui.painter().rect(rect, round(7), p.surface, Stroke::new(1.0_f32, if focused { p.accent } else { p.div }), StrokeKind::Inside);
	paint_icon(ui, "search", Rect::from_center_size(Pos2::new(rect.min.x + 15.0, rect.center().y), Vec2::splat(15.0)), p.muted);
	let mut changed = false;
	let xr = Rect::from_center_size(Pos2::new(rect.max.x - 15.0, rect.center().y), Vec2::splat(20.0));
	if !q.is_empty() {
		let xresp = ui.interact(xr, te_id.with("x"), Sense::click()).on_hover_text("Clear (Esc)");
		paint_icon(ui, "x", xr.shrink(3.0), if xresp.hovered() { p.text } else { p.muted });
		if xresp.clicked() {
			q.clear();
			changed = true;
		}
	}
	let trect = Rect::from_min_max(Pos2::new(rect.min.x + 30.0, rect.min.y), Pos2::new(xr.min.x - 4.0, rect.max.y));
	let mut child = ui.new_child(egui::UiBuilder::new().max_rect(trect).layout(egui::Layout::left_to_right(egui::Align::Center)));
	let resp = child.add(
		egui::TextEdit::singleline(q)
			.id(te_id)
			.frame(false)
			.font(f_body(15.0))
			.hint_text(egui::RichText::new("Slot number").color(p.muted))
			.text_color(p.text)
			.char_limit(6)
			.desired_width(trect.width())
			.margin(egui::Margin::ZERO),
	);
	if resp.changed() {
		q.retain(|c| c.is_ascii_digit());
		changed = true;
	}
	if focused && ui.input(|i| i.key_pressed(egui::Key::Escape)) && !q.is_empty() {
		q.clear();
		changed = true;
	}
	let (info, _) = ui.allocate_exact_size(Vec2::new(w, if q.is_empty() { 3.0 } else { 22.0 }), Sense::hover());
	if !q.is_empty() {
		ui.painter().text(Pos2::new(info.min.x + 6.0, info.center().y), Align2::LEFT_CENTER, format!("found {found} of {total}"), f_body(11.5), p.muted);
	}
	changed
}

/// Search field: frame, magnifier, gray hint, cross (Esc clears). Returns true if the query changed.
///
/// Поле поиска: рамка, лупа, серая подсказка, крестик (Esc — очистить). Возвращает true, если запрос изменился.
#[allow(clippy::too_many_arguments)]
pub fn search_box(ui: &mut Ui, p: &Pal, id: &str, q: &mut String, hint: &str, w: f32, h: f32, fill: Color32) -> bool {
	let (rect, _) = ui.allocate_exact_size(Vec2::new(w, h), Sense::hover());
	let te_id = ui.id().with(id);
	let focused = ui.memory(|m| m.has_focus(te_id));
	ui.painter().rect(rect, 7, fill, Stroke::new(1.0_f32, if focused { p.accent } else { p.div }), StrokeKind::Inside);
	paint_icon(ui, "search", Rect::from_center_size(Pos2::new(rect.min.x + 15.0, rect.center().y), Vec2::splat(14.0)), p.muted);
	let mut changed = false;
	let xr = Rect::from_center_size(Pos2::new(rect.max.x - 14.0, rect.center().y), Vec2::splat(18.0));
	if !q.is_empty() {
		let resp = ui.interact(xr, te_id.with("x"), Sense::click()).on_hover_text("Clear (Esc)");
		paint_icon(ui, "x", xr.shrink(3.0), if resp.hovered() { p.text } else { p.muted });
		if resp.clicked() || focused && ui.input(|i| i.key_pressed(egui::Key::Escape)) {
			q.clear();
			changed = true;
		}
	}
	let tr_ = Rect::from_min_max(Pos2::new(rect.min.x + 28.0, rect.min.y), Pos2::new(xr.min.x - 4.0, rect.max.y));
	let mut c = ui.new_child(egui::UiBuilder::new().max_rect(tr_).layout(egui::Layout::left_to_right(egui::Align::Center)));
	changed |= c.add(egui::TextEdit::singleline(q).id(te_id).frame(false).font(f_body(13.0)).hint_text(egui::RichText::new(hint).color(p.muted)).text_color(p.text).desired_width(tr_.width()).margin(egui::Margin::ZERO)).changed();
	changed
}

/// Path field: frame, rounding, editable text and a button on the right after a divider.
/// Returns (the text changed, the button was clicked, the button rectangle).
///
/// Поле пути: рамка, скругление, редактируемый текст и кнопка справа за разделителем.
/// Возвращает (изменился ли текст, нажата ли кнопка, прямоугольник кнопки).
#[allow(clippy::too_many_arguments)]
pub fn path_field(ui: &mut Ui, p: &Pal, id: &str, value: &mut String, height: f32, hint: &str, button: &str, highlight: bool, enabled: bool) -> (bool, bool, Rect) {
	let w = ui.available_width();
	let (rect, _) = ui.allocate_exact_size(Vec2::new(w, height), Sense::hover());
	let r = round(8);
	let stroke = if highlight { p.accent } else { p.div };
	ui.painter().rect(rect, r, p.surface, Stroke::new(1.0_f32, stroke), StrokeKind::Inside);
	let font = f_body(ed(15.0, 13.0));
	let tw = ui.fonts(|f| f.layout_no_wrap(button.to_string(), font.clone(), p.text).size().x);
	let bw = tw + ed(25.0, 26.0) + 20.0;
	let brect = Rect::from_min_max(Pos2::new(rect.max.x - bw, rect.min.y), rect.max);
	let bresp = ui.interact(brect, ui.id().with(id).with("btn"), if enabled { Sense::click() } else { Sense::hover() });
	bresp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, enabled, button));
	if bresp.hovered() && enabled {
		ui.painter().rect_filled(brect.shrink(1.0), CornerRadius { nw: 0, sw: 0, ne: r - 1, se: r - 1 }, p.div2);
	}
	ui.painter().line_segment([Pos2::new(brect.min.x, rect.min.y + 1.0), Pos2::new(brect.min.x, rect.max.y - 1.0)], Stroke::new(1.0_f32, p.div));
	let bc = if enabled { p.text } else { p.muted };
	let bx = brect.min.x + ed(15.0, 13.0);
	paint_icon(ui, "folder-open", Rect::from_center_size(Pos2::new(bx + 7.0, brect.center().y), Vec2::splat(ed(15.0, 14.0))), bc);
	ui.painter().text(Pos2::new(bx + 20.0, brect.center().y), Align2::LEFT_CENTER, button, font.clone(), bc);
	let trect = Rect::from_min_max(Pos2::new(rect.min.x + ed(10.0, 12.0), rect.min.y), Pos2::new(brect.min.x - 6.0, rect.max.y));
	let mut child = ui.new_child(egui::UiBuilder::new().max_rect(trect).layout(egui::Layout::left_to_right(egui::Align::Center)));
	let te = egui::TextEdit::singleline(value)
		.id(ui.id().with(id))
		.frame(false)
		.font(font)
		.hint_text(egui::RichText::new(hint).color(p.muted))
		.text_color(p.text)
		.desired_width(trect.width())
		.interactive(enabled)
		.margin(egui::Margin::ZERO);
	let resp = child.add(te);
	(resp.changed(), bresp.clicked() && enabled, brect)
}

/// Whether the editor's window tabs fit to the left of the row of buttons (Tips, theme) that starts at `right`.
///
/// Помещаются ли вкладки окна редактора слева от ряда кнопок («Подсказки», тема), который начинается с `right`.
pub fn tabs_fit(ui: &Ui, labels: &[&str], left: f32, right: f32) -> bool {
	left + labels.iter().map(|t| text_w(ui, t, f_body(15.0)) + 30.0).sum::<f32>() + 10.0 <= right
}

/// Width of a line of text.
///
/// Ширина строки текста.
pub fn text_w(ui: &Ui, t: &str, font: FontId) -> f32 {
	ui.fonts(|f| f.layout_no_wrap(t.to_string(), font, Color32::WHITE).size().x)
}

/// Width of a `small_button` without an icon.
///
/// Ширина `small_button` без значка.
pub fn small_button_w(ui: &Ui, t: &str) -> f32 {
	text_w(ui, t, f_body(ed(15.0, 13.0))) + ed(25.0, 24.0)
}

/// Achievement tabs with a hint on the right; if it doesn't fit, the hint goes to the next line.
///
/// Вкладки достижений и подсказка справа; не помещается — подсказка строкой ниже.
pub fn tabs_with_hint(ui: &mut Ui, p: &Pal, id: &str, items: &[&str], sel: &mut usize, hint: &str) {
	let tabs: f32 = items.iter().map(|t| text_w(ui, t, f_body(13.0)) + ed(30.0, 28.0)).sum();
	let wide = tabs + 30.0 + text_w(ui, hint, f_body(12.0)) <= ui.available_width();
	let text = egui::RichText::new(hint).font(f_body(12.0)).color(p.muted);
	ui.horizontal(|ui| {
		segmented(ui, p, id, items, sel, None, 32.0, 8, f_body(13.0), &[]);
		if wide {
			ui.add_space(12.0);
			ui.label(text.clone());
		}
	});
	if !wide {
		ui.add(egui::Label::new(text).wrap());
	}
}

/// Segmented switch. Returns true if the selection changed.
///
/// Сегментный переключатель. Возвращает true, если выбор изменился.
#[allow(clippy::too_many_arguments)]
pub fn segmented(ui: &mut Ui, p: &Pal, id: &str, items: &[&str], sel: &mut usize, width: Option<f32>, height: f32, radius: u8, font: FontId, tips: &[&str]) -> bool {
	let (pad, radius) = (ed(15.0, 14.0), round(radius));
	let widths: Vec<f32> = items.iter().map(|t| ui.fonts(|f| f.layout_no_wrap(t.to_string(), font.clone(), p.text).size().x) + pad * 2.0).collect();
	let total = width.unwrap_or_else(|| widths.iter().sum());
	let equal = width.is_some();
	let (rect, _) = ui.allocate_exact_size(Vec2::new(total, height), Sense::hover());
	ui.painter().rect(rect, radius, Color32::TRANSPARENT, Stroke::new(1.0_f32, p.div), StrokeKind::Inside);
	let mut x = rect.min.x;
	let mut changed = false;
	let n = items.len();
	for (i, t) in items.iter().enumerate() {
		let w = if equal { total / n as f32 } else { widths[i] };
		let r = Rect::from_min_size(Pos2::new(x, rect.min.y), Vec2::new(w, height));
		let mut resp = ui.interact(r, ui.id().with(id).with(i), Sense::click());
		resp.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, true, *sel == i, *t));
		if let Some(tip) = tips.get(i) {
			resp = resp.on_hover_text(*tip);
		}
		let cr = CornerRadius {
			nw: if i == 0 { radius } else { 0 },
			sw: if i == 0 { radius } else { 0 },
			ne: if i == n - 1 { radius } else { 0 },
			se: if i == n - 1 { radius } else { 0 },
		};
		if *sel == i {
			ui.painter().rect_filled(r, cr, p.accent);
		} else if resp.hovered() {
			ui.painter().rect_filled(r.shrink(1.0), cr, p.div2);
		}
		if i > 0 && *sel != i && *sel != i - 1 {
			ui.painter().line_segment([Pos2::new(x, rect.min.y + 1.0), Pos2::new(x, rect.max.y - 1.0)], Stroke::new(1.0_f32, p.div));
		}
		ui.painter().text(r.center(), Align2::CENTER_CENTER, *t, font.clone(), if *sel == i { p.on_accent } else { p.text });
		if resp.clicked() && *sel != i {
			*sel = i;
			changed = true;
		}
		x += w;
	}
	changed
}

/// Tooltip window opened by a click (not by hovering): a click on the element opens it under the element,
/// the next click anywhere closes it; only one such window is open at a time.
///
/// Окно-подсказка по щелчку (вместо наведения): щелчок по элементу открывает его под элементом,
/// следующий щелчок в любом месте закрывает; открыто только одно такое окно.
pub fn click_tip(ui: &Ui, resp: &Response, id: impl std::hash::Hash, add: impl FnOnce(&mut Ui)) {
	click_tip_at(ui, resp, id, resp.rect, add);
}

/// The same, the window is centred below `anchor` (for achievement rewards: below the underlined name). The window is as wide as its text.
///
/// То же, окно — по центру под `anchor` (у наград «Достижений» — под подчёркнутым названием). Ширина окна — по тексту.
pub fn click_tip_at(ui: &Ui, resp: &Response, id: impl std::hash::Hash, anchor: Rect, add: impl FnOnce(&mut Ui)) {
	let pid = ui.id().with(("click_tip", id));
	let resp = resp.clone().on_hover_cursor(egui::CursorIcon::PointingHand);
	if resp.clicked() {
		ui.memory_mut(|m| m.toggle_popup(pid));
	} else if ui.memory(|m| m.is_popup_open(pid)) && ui.input(|i| i.pointer.any_click()) {
		ui.memory_mut(|m| m.close_popup());
	}
	if !ui.memory(|m| m.is_popup_open(pid)) {
		return;
	}
	egui::Area::new(pid)
		.kind(egui::UiKind::Popup)
		.order(egui::Order::Foreground)
		.fixed_pos(Pos2::new(anchor.center().x, anchor.max.y + 4.0))
		.pivot(Align2::CENTER_TOP)
		.constrain(true)
		.show(ui.ctx(), |ui| {
			egui::Frame::popup(ui.style()).show(ui, |ui| {
				ui.set_max_width(380.0);
				add(ui);
			});
		});
}

/// Small framed button: height h, rounding 7, optional icon.
///
/// Небольшая кнопка с рамкой: высота h, скругление 7, необязательная иконка.
pub fn small_button(ui: &mut Ui, p: &Pal, text: &str, icon_name: Option<&str>, h: f32, enabled: bool, color: Color32) -> Response {
	let font = f_body(ed(15.0, 13.0));
	let is = ed(15.0, 16.0);
	let tw = ui.fonts(|f| f.layout_no_wrap(text.to_string(), font.clone(), color).size().x);
	let iw = if icon_name.is_some() { is + ed(5.0, 6.0) } else { 0.0 };
	let (rect, resp) = ui.allocate_exact_size(Vec2::new(tw + iw + ed(25.0, 24.0), h), if enabled { Sense::click() } else { Sense::hover() });
	resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, enabled, text));
	let fill = if resp.hovered() && enabled { p.div2 } else { Color32::TRANSPARENT };
	let alpha = if enabled { 1.0 } else { 0.4 };
	let c = color.gamma_multiply(alpha);
	ui.painter().rect(rect, round(7), fill, Stroke::new(1.0_f32, p.div.gamma_multiply(alpha)), StrokeKind::Inside);
	let mut x = rect.min.x + ed(10.0, 12.0);
	if let Some(n) = icon_name {
		paint_icon(ui, n, Rect::from_center_size(Pos2::new(x + 8.0, rect.center().y), Vec2::splat(is)), c);
		x += iw;
	}
	ui.painter().text(Pos2::new(x, rect.center().y), Align2::LEFT_CENTER, text, font, c);
	if enabled { resp.on_hover_cursor(egui::CursorIcon::PointingHand) } else { resp }
}

/// Primary button (accent fill) with an icon left of the label (the icon and label are centered together).
///
/// Основная кнопка (заливка акцентом) со значком слева от подписи (значок и подпись — по центру вместе).
#[allow(clippy::too_many_arguments)]
pub fn primary_button_icon(ui: &mut Ui, p: &Pal, text: &str, icon_name: Option<&str>, size: Vec2, radius: u8, font: FontId, enabled: bool) -> Response {
	let (rect, resp) = ui.allocate_exact_size(size, if enabled { Sense::click() } else { Sense::hover() });
	resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, enabled, text));
	let fill = if !enabled { p.accent.gamma_multiply(0.55) } else if resp.hovered() { p.accent_strong } else { p.accent };
	ui.painter().rect_filled(rect, round(radius), fill);
	let is = (font.size + 1.0).round();
	let gap = ed(10.0, 7.0);
	let tw = ui.fonts(|f| f.layout_no_wrap(text.to_string(), font.clone(), p.on_accent).size().x);
	match icon_name {
		Some(n) if tw + is + gap < size.x - 12.0 => {
			let x = rect.center().x - (tw + is + gap) / 2.0;
			paint_icon(ui, n, Rect::from_center_size(Pos2::new(x + is / 2.0, rect.center().y), Vec2::splat(is)), p.on_accent);
			ui.painter().text(Pos2::new(x + is + gap, rect.center().y), Align2::LEFT_CENTER, text, font, p.on_accent);
		}
		_ => {
			ui.painter().text(rect.center(), Align2::CENTER_CENTER, text, font, p.on_accent);
		}
	}
	if enabled { resp.on_hover_cursor(egui::CursorIcon::PointingHand) } else { resp }
}

/// A drop-down list exactly `h` high: with the button's usual margins it is taller and its text is not on one line with the caption.
///
/// Выпадающий список ровно в высоту строки `h`: с обычными полями кнопки он выше, и текст в нём не на линии с подписью.
pub fn combo_height(ui: &mut Ui, h: f32) {
	ui.spacing_mut().interact_size.y = h;
	ui.spacing_mut().button_padding.y = ((h - 18.0) / 2.0).max(1.0).floor();
}

thread_local! {
	/// Collapsed lists of the Party tab (keys: party, support, reserve, guests, avail), the same for all the games of the program.
	///
	/// Свёрнутые списки «Отряда» (ключи: party, support, reserve, guests, avail) — одни для всех игр программы.
	static ZONES_OFF: std::cell::RefCell<std::collections::BTreeSet<String>> = const { std::cell::RefCell::new(std::collections::BTreeSet::new()) };
	/// A list was just collapsed or expanded: drop the chosen card and write the settings.
	///
	/// Список только что свернули или развернули: снять выбор карточки и записать настройки.
	static ZONES_TOUCHED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Collapsed lists of the Party tab from the settings ("reserve,avail").
///
/// Свёрнутые списки «Отряда» из настроек («reserve,avail»).
pub fn zones_load(s: Option<&str>) {
	ZONES_OFF.with_borrow_mut(|z| *z = s.unwrap_or("").split(',').filter(|k| !k.is_empty()).map(str::to_string).collect());
}

/// Collapsed lists of the Party tab for the settings.
///
/// Свёрнутые списки «Отряда» для настроек.
pub fn zones_text() -> String {
	ZONES_OFF.with_borrow(|z| z.iter().map(String::as_str).collect::<Vec<_>>().join(","))
}

/// A list was collapsed or expanded in the previous frame (answers once).
///
/// Список свернули или развернули в прошлом кадре (отвечает один раз).
pub fn zones_touched() -> bool {
	ZONES_TOUCHED.take()
}

/// Arrow before the name of a Party list: ▾ open, ▸ collapsed.
///
/// Стрелка перед названием списка «Отряда»: ▾ — открыт, ▸ — свёрнут.
pub fn zone_arrow(ui: &mut Ui, p: &Pal, key: &str) -> bool {
	let open = !ZONES_OFF.with_borrow(|z| z.contains(key));
	ui.add(egui::Label::new(egui::RichText::new(if open { "▾" } else { "▸" }).font(f_semi(13.5)).color(p.text)).selectable(false));
	open
}

/// A click on the row with the name of a Party list collapses it and opens it again.
///
/// Щелчок по строке названия списка «Отряда» сворачивает его и открывает обратно.
pub fn zone_click(ui: &Ui, key: &str, head: Rect) {
	if ui.interact(head, ui.id().with(("zone_head", key)), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
		ZONES_OFF.with_borrow_mut(|z| {
			if !z.remove(key) {
				z.insert(key.to_string());
			}
		});
		ZONES_TOUCHED.set(true);
		ui.ctx().request_repaint();
	}
}

/// Backing of a fish picture in the list, each theme has its own: graphite or the paper colour; paler for a fish that isn't caught.
///
/// Подложка рисунка рыбы в списке — своя у каждой темы: графитовая и цвета бумаги; непойманная — бледнее.
pub fn fish_tile(p: &Pal, caught: bool) -> Color32 {
	let c = if p.dark { Color32::from_rgb(64, 68, 74) } else { Color32::from_rgb(246, 247, 248) };
	if caught { c } else { c.gamma_multiply(0.45) }
}

/// Line under a page heading: this many points from the sheet's edges (and from the fold) in all the editors.
///
/// Черта под заголовком страницы — столько точек от краёв листа (и от сгиба) у всех редакторов.
pub const PAGE_PAD: f32 = 15.0;

/// Spine of the right page: a thin black line of the paper to the right of the fold, column 621.5 with the fold at 612 of 1224 (all the notebooks have the same paper).
///
/// Корешок правой страницы — тонкая чёрная линия бумаги правее сгиба: столбец 621,5 при сгибе 612 из 1224 (бумага у всех книжек одна).
pub const PAGE_SPINE: f32 = 9.5 / 612.0;

/// Start of the line on the right page (or on a single sheet) from `x0` to `x1`: `PAGE_PAD` from the spine, the line doesn't run over it.
///
/// Начало черты на правой странице (или на отдельном листе) от `x0` до `x1`: `PAGE_PAD` от корешка — на него черта не заходит.
pub fn page_start(x0: f32, x1: f32) -> f32 {
	x0 + (x1 - x0) * PAGE_SPINE + PAGE_PAD
}

/// Line under a page heading from `x.0` to `x.1`: a column may be narrower than the page, so its frame doesn't cut the line.
///
/// Черта под заголовком страницы от `x.0` до `x.1`: колонка бывает уже страницы, поэтому по ширине её рамка не обрезает.
pub fn page_rule(ui: &Ui, x: (f32, f32), y: f32, stroke: Stroke) {
	let mut pt = ui.painter().clone();
	let c = pt.clip_rect();
	pt.set_clip_rect(Rect::from_min_max(Pos2::new(c.min.x.min(x.0), c.min.y), Pos2::new(c.max.x.max(x.1), c.max.y)));
	pt.line_segment([Pos2::new(x.0, y), Pos2::new(x.1, y)], stroke);
}

/// The General sheet (Sky, Calvard): `page` draws it in `ui.max_rect()` and returns the bottom edge of the contents. If it doesn't fit (narrow window), the sheet scrolls; the paper stays in place, it is drawn on the second Ui (`back`).
///
/// Лист «Общего» (Sky, Calvard): `page` рисует его в `ui.max_rect()` и отдаёт нижний край содержимого. Не помещается по высоте
/// (узкое окно) — лист прокручивается; бумага остаётся на месте: она рисуется на втором Ui (`back`).
pub fn page_scroll(ui: &mut Ui, mut page: impl FnMut(&mut Ui, &mut Ui) -> f32) {
	let id = ui.id().with("page_need");
	let view = ui.max_rect();
	let need = ui.data(|d| d.get_temp::<f32>(id)).unwrap_or(0.0);
	let mut back = ui.new_child(egui::UiBuilder::new().max_rect(view).id_salt("page_back"));
	let got = if need <= view.height() + 0.5 {
		page(ui, &mut back) - view.min.y
	} else {
		let r = egui::ScrollArea::vertical().id_salt("page_scroll").auto_shrink([false, false]).show(ui, |ui| {
			let at = ui.cursor().min;
			let r = Rect::from_min_size(at, Vec2::new(ui.available_width(), view.height()));
			let mut c = ui.new_child(egui::UiBuilder::new().max_rect(r).id_salt("page"));
			let h = page(&mut c, &mut back) - at.y;
			ui.allocate_rect(Rect::from_min_size(at, Vec2::new(r.width(), h)), Sense::hover());
			h
		});
		let h = r.inner;
		r.middle_scroll(ui);
		h
	};
	if (got - need).abs() > 0.5 {
		ui.data_mut(|d| d.insert_temp(id, got));
		ui.ctx().request_repaint();
	}
}

/// Sepith in General: 15 points from the end of the column's longest caption to the field, the same everywhere; SE-Crossbell has a row of its own
/// without Sepith Mass. `avail` is the room for the captions and fields of both columns, `size` is the caption font. Returns the caption
/// widths together with this gap and the field width; when it is tight, first the fields become narrower (down to 37), then the captions.
///
/// Сепит «Общего»: от конца самой длинной подписи столбца до поля — 15, везде одинаково; в SE-Crossbell свой ряд без Sepith Mass.
/// `avail` — место под подписи и поля обоих столбцов, `size` — шрифт подписей. Отдаёт ширины подписей вместе с этим промежутком и
/// ширину поля; тесно — сначала уже поля (от 37), потом подписи.
pub fn sepith_cols(ui: &Ui, names: &[&str], size: f32, avail: f32) -> ([f32; 2], f32) {
	const GAP: f32 = 15.0;
	let mut l = [0.0f32; 2];
	for (k, t) in names.iter().enumerate() {
		let w = ui.fonts(|f| f.layout_no_wrap(format!("{t}:"), f_num(size), Color32::WHITE).size().x).ceil();
		l[k % 2] = l[k % 2].max(w + GAP);
	}
	let n = ((avail - l[0] - l[1]) / 2.0).floor().clamp(37.0, 70.0);
	let k = ((avail - 2.0 * n) / (l[0] + l[1])).clamp(0.1, 1.0);
	(l.map(|w| (w * k).floor()), n)
}

/// Height of the play time block (`play_time_block`).
///
/// Высота блока «Время игры» (`play_time_block`).
pub const PLAY_TIME_H: f32 = 77.0;

/// Play time at the bottom left of General, the same block in all the save editors: heading, caption and three fields of 70, a note below. `r` is
/// the block's place (PLAY_TIME_H high), `(text, muted)` are the sheet's colours. Returns the new time (hours, minutes, seconds) if it was changed.
///
/// «Время игры» в нижнем левом углу «Общего» — один и тот же блок у всех редакторов сохранений: заголовок, подпись и три поля по 70, под
/// ними примечание. `r` — место блока (высота PLAY_TIME_H), `(text, muted)` — цвета листа. Возвращает новое время (часы, минуты,
/// секунды), если его изменили.
pub fn play_time_block(ui: &mut Ui, r: Rect, (text, muted): (Color32, Color32), (mut h, mut m, mut s): (u32, u32, u32), hours_max: u32) -> Option<(u32, u32, u32)> {
	const LABEL: f32 = 102.0;
	const GAP: f32 = 8.0;
	let (x, y) = (r.min.x, r.min.y);
	let pt = ui.painter().clone();
	pt.text(Pos2::new(x, y + 11.0), Align2::LEFT_CENTER, "Play time", f_semi(16.0), text);
	pt.text(Pos2::new(x, y + 40.0), Align2::LEFT_CENTER, "Playtime:", f_num(13.0), muted);
	let w = ((r.width() - LABEL - 2.0 * GAP) / 3.0).floor().min(70.0);
	let mut changed = false;
	for (i, (v, max, unit)) in [(&mut h, hours_max, " h"), (&mut m, 59, " min"), (&mut s, 59, " s")].into_iter().enumerate() {
		let f = Rect::from_min_size(Pos2::new(x + LABEL + i as f32 * (w + GAP), y + 26.5), Vec2::new(w, 27.0));
		let mut c = ui.new_child(egui::UiBuilder::new().max_rect(f).id_salt(("play_time", i)));
		c.style_mut().override_font_id = Some(f_num(13.0));
		c.spacing_mut().interact_size.y = f.height();
		c.spacing_mut().button_padding = Vec2::new(2.0, 1.0);
		changed |= c.add_sized(f.size(), egui::DragValue::new(v).range(0..=max).speed(drag_speed(max as f64)).clamp_existing_to_range(false).suffix(unit)).changed();
	}
	let note = "The game updates the time and difficulty in the slot description on the next save.";
	let size = (12.0 * r.width() / text_w(ui, note, f_body(12.0)).max(1.0)).min(12.0);
	pt.text(Pos2::new(x, y + 69.0), Align2::LEFT_CENTER, note, f_body(size), muted);
	changed.then_some((h, m, s))
}

/// Checkbox with a label: the same mark as in the lists.
///
/// Переключатель с подписью: отметка та же, что в списках.
pub fn checkbox(ui: &mut Ui, p: &Pal, value: &mut bool, text: &str, size: f32, font: FontId) -> Response {
	let tw = ui.fonts(|f| f.layout_no_wrap(text.to_string(), font.clone(), p.text).size().x);
	let (rect, mut resp) = ui.allocate_exact_size(Vec2::new(size + 8.0 + tw, size.max(20.0)), Sense::click());
	let b = Rect::from_min_size(Pos2::new(rect.min.x, rect.center().y - size / 2.0), Vec2::splat(size));
	paint_tick(ui, b, if *value { 2 } else { 0 }, resp.hovered());
	ui.painter().text(Pos2::new(b.max.x + 8.0, rect.center().y), Align2::LEFT_CENTER, text, font, p.text);
	if resp.clicked() {
		*value = !*value;
		resp.mark_changed();
	}
	let v = *value;
	resp.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Checkbox, true, v, text));
	resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// All "max": every item gets its limit of the game.
///
/// «Всё «max»»: каждому предмету — его предел в игре.
pub const ALL_MAX: u32 = u32::MAX;

/// The row "Set all to: 0 / 1 / max" above the item grid; returns what was pressed (`ALL_MAX` is the limit).
///
/// Ряд «Поставить значение: Всё «0» / «1» / «max»» над сеткой предметов; отдаёт нажатое (`ALL_MAX` — предел).
pub fn set_all_buttons(ui: &mut Ui, p: &Pal, vals: &[u32], enabled: bool) -> Option<u32> {
	let mut hit = None;
	ui.horizontal(|ui| {
		ui.label(egui::RichText::new("Set value:").font(f_body(13.0)).color(p.muted));
		for &n in vals {
			let what = if n == ALL_MAX { "max".to_string() } else { n.to_string() };
			let r = small_button(ui, p, &format!("All “{what}”"), None, 26.0, enabled, p.text);
			let r = if n == ALL_MAX { r.on_hover_text("Each item gets its limit in the game; a larger amount stays as it is") } else { r };
			if r.clicked() {
				hit = Some(n);
			}
		}
	});
	hit
}

/// How many of an item the "Set all to" button gives: no more than its limit; "max" is the limit, but not less than there already is.
///
/// Сколько поставить предмету кнопкой «Всё …»: не больше его предела; «max» — предел, но не меньше того, что есть.
pub fn set_all_value(n: u32, limit: u32, have: u32) -> u32 {
	if n == ALL_MAX { limit.max(have) } else { n.min(limit) }
}

/// Number of the items.….all command: "max" or 0…top.
///
/// Число команды items.….all: «max» или 0…top.
pub fn all_value(s: &str, top: u32) -> Result<u32, String> {
	let t = s.trim();
	if t.eq_ignore_ascii_case("max") {
		return Ok(ALL_MAX);
	}
	t.parse::<u32>().ok().filter(|&n| n <= top).ok_or_else(|| format!("“{s}” — a number from 0 to {top} or max is needed"))
}

/// Theme button: "Dark theme" + moon / "Light theme" + sun.
///
/// Кнопка темы: «Тёмная тема» + луна / «Светлая тема» + солнце.
pub fn theme_button(ui: &mut Ui, p: &Pal, h: f32) -> Response {
	let (t, i) = if p.dark { ("Light theme", "sun") } else { ("Dark theme", "moon") };
	small_button(ui, p, t, Some(i), h, true, p.text)
}

/// Interface language from the "lang" setting.
///
/// Язык интерфейса из настройки «lang».
pub fn load_ui_lang(lang: Option<&str>) {
	set_ui_en(lang == Some("en"));
}

/// Value of the "lang" setting for the current interface language.
///
/// Значение настройки «lang» для текущего языка интерфейса.
pub fn ui_lang() -> &'static str {
	"en"
}

/// Drop-down list in the theme's style.
///
/// Выпадающий список в оформлении темы.
#[allow(clippy::too_many_arguments)]
pub fn combo(ui: &mut Ui, p: &Pal, id: &str, items: &[String], sel: &mut usize, width: f32, height: f32, radius: u8, font: FontId) -> bool {
	let mut changed = false;
	let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, height), Sense::click());
	let popup_id = ui.id().with(id).with("popup");
	let open = ui.memory(|m| m.is_popup_open(popup_id));
	ui.painter().rect(rect, radius, p.surface, Stroke::new(1.0_f32, if open { p.accent } else { p.div }), StrokeKind::Inside);
	let label = items.get(*sel).cloned().unwrap_or_default();
	paint_text_clipped(ui, Rect::from_min_max(Pos2::new(rect.min.x + 12.0, rect.min.y), Pos2::new(rect.max.x - 28.0, rect.max.y)), &label, font.clone(), p.text, Align2::LEFT_CENTER);
	let c = Pos2::new(rect.max.x - 15.0, rect.center().y);
	ui.painter().add(egui::Shape::line(vec![Pos2::new(c.x - 4.0, c.y - 2.0), Pos2::new(c.x, c.y + 2.0), Pos2::new(c.x + 4.0, c.y - 2.0)], Stroke::new(1.5_f32, p.text)));
	if resp.clicked() {
		ui.memory_mut(|m| m.toggle_popup(popup_id));
	}
	let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
	let widest = ui.fonts(|f| items.iter().map(|t| f.layout_no_wrap(t.clone(), font.clone(), p.text).size().x).fold(0.0, f32::max));
	egui::popup::popup_below_widget(ui, popup_id, &resp, egui::PopupCloseBehavior::CloseOnClick, |ui| {
		ui.set_min_width((width - 12.0).max(widest + 24.0));
		egui::ScrollArea::vertical().max_height(360.0).show(ui, |ui| {
			for (i, t) in items.iter().enumerate() {
				let tw = ui.available_width();
				let (r, rr) = ui.allocate_exact_size(Vec2::new(tw, 28.0), Sense::click());
				if rr.hovered() || i == *sel {
					ui.painter().rect_filled(r, 7, if rr.hovered() { p.sel } else { p.div2 });
				}
				paint_text_clipped(ui, r.shrink2(Vec2::new(10.0, 0.0)), t, font.clone(), p.text, Align2::LEFT_CENTER);
				if rr.clicked()
					&& *sel != i {
						*sel = i;
						changed = true;
					}
			}
		}).middle_scroll(ui);
	});
	changed
}

#[derive(Clone)]
pub enum Dialog<A: Clone> {
	None,
	Info(String),
	Ask(String, A),
	Check(String, String, String, bool),
}

/// Shows a dialog over the window. Returns the action if the user answered Yes.
///
/// Показать диалог поверх окна. Возвращает действие, если пользователь ответил «Да».
pub fn show_dialog<A: Clone>(ctx: &egui::Context, p: &Pal, title: &str, d: &mut Dialog<A>) -> Option<A> {
	let (text, ask) = match d {
		Dialog::None => return None,
		Dialog::Info(t) | Dialog::Check(t, ..) => (t.clone(), None),
		Dialog::Ask(t, a) => (t.clone(), Some(a.clone())),
	};
	let mut check = match d {
		Dialog::Check(_, label, note, on) => Some((label.clone(), note.clone(), *on)),
		_ => None,
	};
	let mut result = None;
	let mut close = false;
	let screen = ctx.screen_rect();
	egui::Area::new(egui::Id::new("dlg_dim")).order(egui::Order::Middle).fixed_pos(screen.min).show(ctx, |ui| {
		let (r, resp) = ui.allocate_exact_size(screen.size(), Sense::click());
		ui.painter().rect_filled(r, 0, Color32::from_black_alpha(if p.dark { 120 } else { 70 }));
		let _ = resp;
	});
	egui::Area::new(egui::Id::new("dlg_box")).order(egui::Order::Foreground).anchor(Align2::CENTER_CENTER, Vec2::ZERO).show(ctx, |ui| {
		egui::Frame::new()
			.fill(p.bg)
			.stroke(Stroke::new(1.0_f32, p.div))
			.corner_radius(12)
			.inner_margin(egui::Margin::same(20))
			.shadow(egui::epaint::Shadow { offset: [0, 12], blur: 32, spread: 0, color: Color32::from_black_alpha(64) })
			.show(ui, |ui| {
				ui.set_max_width(520.0);
				ui.label(egui::RichText::new(title).font(f_semi(18.0)).color(p.text));
				ui.add_space(8.0);
				ui.label(egui::RichText::new(&text).font(f_body(14.0)).color(p.text));
				if let Some((label, note, on)) = check.as_mut() {
					ui.add_space(12.0);
					checkbox(ui, p, on, label, 18.0, f_semi(14.0));
					ui.add_space(4.0);
					ui.label(egui::RichText::new(note.as_str()).font(f_body(13.0)).color(p.muted));
				}
				ui.add_space(16.0);
				ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
					if ask.is_some() {
						if primary_button_icon(ui, p, "Yes", Some("check"), Vec2::new(96.0, 34.0), 8, f_semi(15.0), true).clicked() {
							result = ask.clone();
							close = true;
						}
						if small_button(ui, p, "No", Some("x"), 34.0, true, p.text).clicked() {
							close = true;
						}
					} else if primary_button_icon(ui, p, "OK", Some("check"), Vec2::new(96.0, 34.0), 8, f_semi(15.0), true).clicked() {
						close = true;
					}
				});
			});
	});
	if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
		close = true;
	}
	if ask.is_none() && ctx.input(|i| i.key_pressed(egui::Key::Enter)) {
		close = true;
	}
	if let (Some((_, _, v)), Dialog::Check(_, _, _, on)) = (check, &mut *d) {
		*on = v;
	}
	if close {
		*d = Dialog::None;
	}
	result
}

pub fn open_folder(path: &str) {
	let p = path.trim();
	if p.is_empty() {
		return;
	}
	let _ = std::fs::create_dir_all(p);
	#[cfg(windows)]
	let _ = std::process::Command::new("explorer").arg(p).spawn();
	#[cfg(not(windows))]
	let _ = std::process::Command::new("xdg-open").arg(p).spawn();
}

/// Program window, the owner of the file / folder dialogs. Without an owner, Windows sometimes doesn't finish drawing
/// the dialog's address bar (a black strip with overlapping text).
///
/// Окно программы — владелец диалогов выбора файла/папки. Без владельца Windows иногда
/// не дорисовывает адресную строку диалога (чёрная полоса с наложенным текстом).
#[cfg(windows)]
static MAIN_HWND: std::sync::atomic::AtomicIsize = std::sync::atomic::AtomicIsize::new(0);

pub fn set_dialog_owner(cc: &eframe::CreationContext) {
	#[cfg(windows)]
	{
		use raw_window_handle::{HasWindowHandle, RawWindowHandle};
		if let Ok(h) = cc.window_handle()
			&& let RawWindowHandle::Win32(w) = h.as_raw() {
				MAIN_HWND.store(w.hwnd.get(), std::sync::atomic::Ordering::Relaxed);
			}
	}
	#[cfg(not(windows))]
	let _ = cc;
}

/// Folder picker that shows the folder's contents: a file-open dialog with "This folder" in the name field, so Open
/// takes the shown folder; a file can be chosen too. Returns an existing folder or file.
///
/// Выбор папки, в котором видно её содержимое: окно открытия файла, где в поле имени стоит «Эта папка» — «Открыть»
/// берёт показанную папку; можно выбрать и сам файл. Результат — существующая папка или файл.
pub fn pick_folder_with_files(start: &str, title: &str) -> Option<PathBuf> {
	#[cfg(windows)]
	{
		use std::os::windows::ffi::{OsStrExt, OsStringExt};
		use windows_sys::Win32::UI::Controls::Dialogs::*;
		let wide = |s: &std::ffi::OsStr| s.encode_wide().chain(Some(0)).collect::<Vec<u16>>();
		let mut name = vec![0u16; 4096];
		let here = wide("This folder".as_ref());
		name[..here.len()].copy_from_slice(&here);
		let filter: Vec<u16> = format!("{}\0*.*\0\0", "All files").encode_utf16().collect();
		let dir = wide(start.trim().as_ref());
		let title = wide(title.as_ref());
		let mut o: OPENFILENAMEW = unsafe { std::mem::zeroed() };
		o.lStructSize = std::mem::size_of::<OPENFILENAMEW>() as u32;
		o.hwndOwner = MAIN_HWND.load(std::sync::atomic::Ordering::Relaxed) as _;
		o.lpstrFilter = filter.as_ptr();
		o.lpstrFile = name.as_mut_ptr();
		o.nMaxFile = name.len() as u32;
		if std::path::Path::new(start.trim()).is_dir() {
			o.lpstrInitialDir = dir.as_ptr();
		}
		o.lpstrTitle = title.as_ptr();
		o.Flags = OFN_EXPLORER | OFN_NOVALIDATE | OFN_HIDEREADONLY | OFN_NOCHANGEDIR | OFN_NOTESTFILECREATE;
		if unsafe { GetOpenFileNameW(&mut o) } == 0 {
			return None;
		}
		let n = name.iter().position(|&c| c == 0).unwrap_or(0);
		picked_path(std::ffi::OsString::from_wide(&name[..n]).into())
	}
	#[cfg(not(windows))]
	{
		let _ = (start, title);
		None
	}
}

/// What was chosen: an existing file or folder as it is; "…\This folder" means the folder where that name was typed.
///
/// Что выбрано: существующий файл или папка — как есть; «…\Эта папка» — папка, где это имя введено.
pub fn picked_path(p: PathBuf) -> Option<PathBuf> {
	if p.exists() { Some(p) } else { p.parent().filter(|d| d.is_dir()).map(PathBuf::from) }
}

/// Window icon from a PNG embedded in the program (an accent-colored square if it can't be read).
///
/// Значок окна из PNG, встроенного в программу (если не читается — квадрат цвета акцента).
pub fn icon_from(png: &[u8]) -> egui::IconData {
	match image::load_from_memory(png) {
		Ok(im) => {
			let im = im.to_rgba8();
			egui::IconData { width: im.width(), height: im.height(), rgba: im.into_raw() }
		}
		Err(_) => window_icon(),
	}
}

/// Window icon: an accent-colored square with rounding 3.
///
/// Значок окна: квадрат цвета акцента со скруглением 3 (как в заголовке макета).
pub fn window_icon() -> egui::IconData {
	let n = 32usize;
	let mut rgba = vec![0u8; n * n * 4];
	for y in 0..n {
		for x in 0..n {
			let inside = (3..29).contains(&x) && (3..29).contains(&y);
			let corner = |cx: f32, cy: f32| ((x as f32 + 0.5 - cx).powi(2) + (y as f32 + 0.5 - cy).powi(2)).sqrt() > 5.0;
			let cut = (x < 8 && y < 8 && corner(8.0, 8.0)) || (x >= 24 && y < 8 && corner(24.0, 8.0)) || (x < 8 && y >= 24 && corner(8.0, 24.0)) || (x >= 24 && y >= 24 && corner(24.0, 24.0));
			if inside && !cut {
				let i = (y * n + x) * 4;
				rgba[i..i + 4].copy_from_slice(&[0x59, 0x80, 0xa6, 255]);
			}
		}
	}
	egui::IconData { rgba, width: n as u32, height: n as u32 }
}

