#![cfg_attr(windows, windows_subsystem = "windows")]
//! Calvard-SaveEditor: save editor for Trails through Daybreak, Daybreak II and Trails beyond the Horizon: mira, sepith,
//! level, EXP and stats of the characters (with portraits), item counts (with the game's icons). Before writing, the slot is
//! backed up; the checksum is recalculated. Portraits and icons are in data.dat next to the program.
//!
//! Calvard-SaveEditor — редактор сохранений Trails through Daybreak, Daybreak II и Trails beyond the Horizon: мира, сепит,
//! уровень, опыт и характеристики персонажей (с портретами), количество предметов (со значками игры). Перед записью —
//! резервная копия слота; контрольная сумма пересчитывается. Портреты и значки — в data.dat рядом с программой.


mod cli_common;
mod save_cli;
mod gui_common;
mod extra;

use eframe::egui::{self, Align2, Color32, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2};
use gui_common::*;
use kiseki_tool::calvard::save::{self, db1};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

const TITLE: &str = concat!("Calvard Save Editor ", env!("VER_CALVARDSAVEEDITOR"), env!("VER_SUFFIX"));

/// Window title in the selected language.
///
/// Заголовок окна на выбранном языке.
fn title() -> &'static str {
	TITLE
}

#[path = "calvard_notebook.rs"]
mod notebook;
#[path = "calvard_fish.rs"]
mod fish;
#[path = "calvard_battle.rs"]
mod battle;

/// Games on the selection screen (in order): cover key in data.dat (covers/<key>.png), title; false: the game isn't released yet, its card is only shown.
///
/// Игры на экране выбора (по порядку): ключ обложки в data.dat (covers/<ключ>.png), название; false — игра ещё не вышла,
/// её карточка только показывается
const GAMES: [(&str, &str, bool); 4] = [("db1", "Trails through Daybreak", true), ("db2", "Trails through Daybreak II", true), ("horizon", "Trails beyond the Horizon", true), ("horizon2", "Trails beyond the Horizon II", false)];
/// How many of the first games in the list are released: the program works with these.
///
/// Сколько первых игр списка вышло: с ними программа и работает.
const OUT: usize = 3;

/// Profile of the selected game (index in GAMES) and the game's save folder in "Saved Games\Falcom".
///
/// Профиль выбранной игры (номер в GAMES) и папка сохранений игры в «Saved Games\Falcom».
fn profile(game: usize) -> &'static save::Profile {
	match game {
		1 => &save::DB2,
		2 => &save::HZ,
		_ => &save::DB1,
	}
}
fn falcom_dir(game: usize) -> &'static str {
	match game {
		1 => "Kuro2",
		2 => "Kai",
		_ => "Kuro",
	}
}

const SEPITH: [&str; 8] = ["Earth", "Water", "Fire", "Wind", "Time", "Space", "Mirage", "Sepith Mass"];

/// A small "?" in a circle: on hover it shows the table next to it at once (without the usual tooltip delay).
///
/// Маленький значок «?» в кружке: при наведении сразу (без задержки обычных подсказок) показывает таблицу рядом.
fn help_icon(ui: &mut egui::Ui, p: &Pal, tip: impl FnOnce(&mut egui::Ui)) {
	let (r, resp) = ui.allocate_exact_size(Vec2::splat(18.0), Sense::hover());
	let col = if resp.hovered() { p.accent } else { p.muted };
	ui.painter().circle_stroke(r.center(), 7.5, Stroke::new(1.2_f32, col));
	ui.painter().text(r.center() + Vec2::new(0.0, 0.5), Align2::CENTER_CENTER, "?", f_semi(11.5), col);
	if resp.hovered() {
		egui::Area::new(resp.id.with("help"))
			.order(egui::Order::Tooltip)
			.fixed_pos(r.right_top() + Vec2::new(8.0, 0.0))
			.constrain(true)
			.interactable(false)
			.show(ui.ctx(), |ui| egui::Frame::popup(ui.style()).show(ui, tip));
	}
}

/// Tooltip table: rows (name, number on the right); the selected one is highlighted.
///
/// Подсказка-таблица: строки (название, число справа), выделенная — подсвечена.
fn tip_table(ui: &mut egui::Ui, p: &Pal, title: &str, head: [&str; 2], rows: &[[String; 2]], cur: Option<usize>) {
	ui.label(egui::RichText::new(title).font(f_semi(13.5)).color(p.text));
	ui.add_space(4.0);
	egui::Grid::new(("tip", title)).num_columns(2).spacing([28.0, 3.0]).show(ui, |ui| {
		for h in head {
			ui.label(egui::RichText::new(h).font(f_body(12.0)).color(p.muted));
		}
		ui.end_row();
		for (i, row) in rows.iter().enumerate() {
			let col = if cur == Some(i) { p.accent } else { p.text };
			for (j, c) in row.iter().enumerate() {
				let t = egui::RichText::new(c).font(if j == 0 { f_semi(13.0) } else { f_body(13.0) }).color(col);
				if j == 0 {
					ui.label(t);
				} else {
					ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| ui.label(t));
				}
			}
			ui.end_row();
		}
	});
}

/// Linear sampling without mip levels: stays sharp when shrunk to half,
/// while blending mip levels blurred everything.
///
/// Линейная выборка без mip-уровней: при уменьшении до половины остаётся резкой,
/// а смешивание mip-уровней размывало всё.
const TEX_SMOOTH: egui::TextureOptions = egui::TextureOptions { magnification: egui::TextureFilter::Linear, minification: egui::TextureFilter::Linear, wrap_mode: egui::TextureWrapMode::ClampToEdge, mipmap_mode: None };

/// Card on the Party tab: its place in the party list or in "Can be added".
///
/// Карточка на вкладке «Отряд»: место в списке отряда или в «Можно добавить».
#[derive(Clone, Copy, PartialEq, Debug)]
enum LPos {
	Line(usize),
	Avail(usize),
	Extra(usize),
}

/// The L.G.C. chart as in the game: a circle, three axes (Gray top right, Law left, Chaos bottom right),
/// dotted triangles for levels 1-5 and a filled triangle for the current levels (Law, Gray, Chaos).
///
/// Диаграмма L.G.C. как в игре: круг, три оси (Gray — вверху справа, Law — слева, Chaos — внизу справа),
/// пунктирные треугольники уровней 1–5 и закрашенный треугольник по текущим уровням (Law, Gray, Chaos).
fn lgc_chart(ui: &mut egui::Ui, p: &Pal, lv: [usize; 3], max: usize) {
	let (rect, _) = ui.allocate_exact_size(Vec2::new(300.0, 230.0), Sense::hover());
	let pt = ui.painter();
	let c = Pos2::new(rect.center().x - 10.0, rect.center().y + 6.0);
	let r = 86.0;
	let ang = [std::f32::consts::PI, -std::f32::consts::FRAC_PI_3, std::f32::consts::FRAC_PI_3];
	let at = |k: usize, f: f32| c + Vec2::angled(ang[k]) * r * f;
	let law = Color32::from_rgb(40, 130, 180);
	let chaos = Color32::from_rgb(190, 60, 140);
	pt.circle_stroke(c, r + 6.0, Stroke::new(2.0_f32, p.text));
	for lvl in 1..=max {
		let f = lvl as f32 / max as f32;
		let pts = [at(0, f), at(1, f), at(2, f), at(0, f)];
		for w in pts.windows(2) {
			pt.extend(egui::Shape::dashed_line(&[w[0], w[1]], Stroke::new(1.0_f32, p.div2), 4.0, 3.0));
		}
	}
	for k in 0..3 {
		pt.line_segment([c, at(k, 1.0)], Stroke::new(1.0_f32, p.div2));
	}
	let f = |k: usize| (lv[k] as f32 / max as f32).max(0.06);
	let tri = vec![at(0, f(0)), at(1, f(1)), at(2, f(2))];
	pt.add(egui::Shape::convex_polygon(tri.clone(), Color32::from_rgba_unmultiplied(90, 90, 170, 150), Stroke::new(1.5_f32, Color32::from_rgb(70, 70, 140))));
	for k in 0..3 {
		let q = at(k, 1.0);
		pt.add(egui::Shape::convex_polygon(vec![q + Vec2::new(0.0, -5.0), q + Vec2::new(5.0, 0.0), q + Vec2::new(0.0, 5.0), q + Vec2::new(-5.0, 0.0)], p.text, Stroke::NONE));
	}
	let label = |k: usize| if lv[k] >= max { format!("{max} MAX") } else { lv[k].to_string() };
	pt.text(at(0, 1.0) + Vec2::new(-14.0, -10.0), Align2::RIGHT_BOTTOM, "LAW", f_semi(13.0), law);
	pt.text(at(0, 1.0) + Vec2::new(-14.0, 6.0), Align2::RIGHT_TOP, label(0), f_semi(15.0), law);
	pt.text(at(1, 1.0) + Vec2::new(10.0, -8.0), Align2::LEFT_BOTTOM, format!("GRAY {}", label(1)), f_semi(13.0), p.text);
	pt.text(at(2, 1.0) + Vec2::new(10.0, 8.0), Align2::LEFT_TOP, format!("CHAOS {}", label(2)), f_semi(13.0), chaos);
}

/// Colour of the L.G.C. triangle on light paper: a mix of the sides' colours by level: Law and Gray together give blue (1/1/0), all equal give lilac (6/6/6), as in the game.
///
/// Цвет треугольника L.G.C. на светлой бумаге — смесь цветов сторон по уровням: Law и Gray вместе — синий (1/1/0), все поровну — сиреневый (6/6/6), как в игре.
fn lgc_color(lv: [usize; 3]) -> Color32 {
	let (a, c) = ((lv[0] + lv[1]) as f32, lv[2] as f32);
	let n = (a + c).max(1.0);
	let mix = |x: f32, y: f32| if a + c == 0.0 { x as u8 } else { ((a * x + c * y) / n).round() as u8 };
	Color32::from_rgba_unmultiplied(mix(84.0, 102.0), mix(113.0, 50.0), mix(152.0, 101.0), 220)
}

/// L.G.C. as in the game's notebook (note_main.lay -> LGC_alignment), from its textures: the 576x320 paper sheet with the caption
/// (lgc_bg), on it the alignment_chart diagram at scale 0.7 centred at (414, 134): backing, the triangle of levels, the circle with
/// the axes, the LAW/GRAY/CHAOS captions, level digits (each game has its own row of digits) and MAX. k is the scale of the whole sheet.
/// `dark` is the graphite notebook sheet: the triangle is lighter, digits and MAX are light gray.
///
/// L.G.C. как в блокноте игры (note_main.lay → LGC_alignment) из её текстур: бумажный лист 576×320 с надписью (lgc_bg), на нём
/// диаграмма alignment_chart в масштабе 0.7 с центром в (414, 134): подложка, треугольник уровней, круг с осями, подписи
/// LAW/GRAY/CHAOS, цифры уровня (ряд цифр — свой у каждой игры) и MAX. k — масштаб всего листа. `dark` — графитовый лист
/// записной книжки: треугольник светлее, цифры и MAX — светло-серые.
#[allow(clippy::too_many_arguments)]
fn lgc_game(ui: &mut egui::Ui, bg: &egui::TextureHandle, ch: &egui::TextureHandle, lv: [usize; 3], exact: [f32; 3], max: usize, digits: ([f32; 4], &str), k: f32, dark: bool) {
	let (rect, _) = ui.allocate_exact_size(Vec2::new(576.0, 320.0) * k, Sense::hover());
	let pt = ui.painter_at(rect);
	let ts = ch.size_vec2();
	let uv = |x: f32, y: f32, w: f32, h: f32| Rect::from_min_size(Pos2::new(x / ts.x, y / ts.y), Vec2::new(w / ts.x, h / ts.y));
	pt.image(bg.id(), rect, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE);
	let g = 0.7;
	let c = rect.min + Vec2::new(414.0, 134.0) * k;
	let at = |x: f32, y: f32| c + Vec2::new(x, y) * g * k;
	let sprite = |cx: f32, cy: f32, u: Rect, w: f32, h: f32, tint: Color32| pt.image(ch.id(), Rect::from_center_size(at(cx, cy), Vec2::new(w, h) * g * k), u, tint);
	if dark {
		sprite(-1.67, -3.33, uv(0.0, 318.0, 321.0, 319.0), 321.0, 319.0, Color32::WHITE);
	}
	let o = Vec2::new(0.5, -0.5);
	let tip = [Vec2::new(-136.5, -6.5), Vec2::new(72.5, -113.5), Vec2::new(64.5, 118.5)];
	let tri: Vec<Pos2> = (0..3).map(|i| at(o.x, o.y) + (tip[i] - o) * save::lgc_part(exact[i], max, 0.04) * g * k).collect();
	pt.add(egui::Shape::convex_polygon(tri, if dark { Color32::from_rgba_unmultiplied(125, 143, 214, 210) } else { lgc_color(lv.map(|v| v.min(max))) }, Stroke::NONE));
	sprite(0.0, 0.0, uv(0.0, 0.0, 321.0, 319.0), 321.0, 319.0, Color32::WHITE);
	type Grp = ((f32, f32), f32, [f32; 3], (f32, f32), (f32, f32));
	let groups: [Grp; 3] = [
		((-227.0, -56.0), 9.0, [0.13, 0.4, 0.56], (27.5, 24.0), (12.0, 80.0)),
		((39.0, -165.0), 44.0, [0.33, 0.33, 0.33], (72.5, 9.0), (102.0, 40.0)),
		((8.0, 140.0), 79.0, [0.56, 0.26, 0.49], (89.5, -22.0), (119.0, 8.0)),
	];
	for (i, &((gx, gy), ty, col, (nx, ny), (mx, my))) in groups.iter().enumerate() {
		let tint = if dark { Color32::from_rgb(224, 224, 224) } else { Color32::from_rgb((col[0] * 255.0) as u8, (col[1] * 255.0) as u8, (col[2] * 255.0) as u8) };
		sprite(gx + 43.0, gy + 17.0, uv(426.0, ty, 86.0, 34.0), 86.0, 34.0, Color32::WHITE);
		let d = lv[i].min(max);
		let ([dx, dy, dw, dh], order) = digits;
		let gw = dw / order.chars().count() as f32;
		if let Some(slot) = order.chars().position(|c| c.to_digit(10) == Some(d as u32)) {
			pt.image(ch.id(), Rect::from_min_size(at(gx + nx, gy + ny), Vec2::new(gw, dh) * g * k), uv(dx + slot as f32 * gw, dy, gw, dh), tint);
		}
		if d >= max {
			pt.image(ch.id(), Rect::from_min_size(at(gx + mx, gy + my), Vec2::new(46.0, 24.0) * g * k), uv(513.0, 9.0, 46.0, 24.0), tint);
		}
	}
}

/// Cell area in icons.png: 48-pixel cells, 21 per row (the atlas is 1024x1024, so a margin is left on the right and bottom).
///
/// Область ячейки в icons.png: ячейки по 48 точек, 21 в ряду (атлас 1024×1024 — справа и снизу остаётся поле).
fn atlas_uv(t: &egui::TextureHandle, c: u32) -> Rect {
	let s = t.size();
	let (w, h) = (48.0 / s[0] as f32, 48.0 / s[1] as f32);
	Rect::from_min_size(Pos2::new((c % 21) as f32 * w, (c / 21) as f32 * h), Vec2::new(w, h))
}

/// Icon from the icons.png atlas; without the atlas, an empty space of the same size.
///
/// Значок из атласа icons.png; без атласа — пустое место того же размера.
fn atlas_cell(ui: &mut egui::Ui, atlas: &Option<egui::TextureHandle>, cell: Option<u32>, size: f32) {
	match (atlas, cell) {
		(Some(t), Some(c)) => {
			ui.add(egui::Image::new(t).uv(atlas_uv(t, c)).fit_to_exact_size(Vec2::splat(size)));
		}
		_ => {
			ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
		}
	}
}

const VAN_STAYS: &str = "Van is always in the party — he can't be removed";

/// Place in the party in words, for the command line (lineup.seats).
///
/// Место в отряде словами — для командной строки (lineup.seats).
fn seat_word(s: save::Seat) -> &'static str {
	match s {
		save::Seat::Attack => "in battle",
		save::Seat::Support => "support",
		save::Seat::Reserve => "reserve",
		save::Seat::Away => "away from the party",
		save::Seat::Walk => "only walks along",
		save::Seat::Guest => "guest",
	}
}

/// The party as shown on the screen: those who can be moved (the ones with seats first), "Can be added", Guest/Extra seats; `places` is how many have seats (DB1: no limit).
///
/// Показанный отряд, как на экране: кого переставляют (сначала стоящие на местах), «Можно добавить», места Guest/Extra; `places` — сколько
/// стоит на местах (DB1 — без предела).
struct Party<'a> {
	list: &'a [u32],
	have: &'a [u32],
	extra: &'a [u32],
	places: usize,
}

/// Result of an action with the Guest/Extra seats.
///
/// Чем кончилось действие с местами Guest/Extra.
#[derive(Clone, Copy, PartialEq, Debug)]
enum ExtraAct {
	Done,
	Walks(u32),
	Guest(u32),
	OnlyThere(u32),
	Van,
}

/// Mark for a Guest/Extra seat: for Towa and Lapis the one the game sets (262), for the others the guest mark.
///
/// Отметка на месте Guest/Extra: Towa и Lapis — как ставит игра (262), остальные — гость.
fn extra_flag(g: &save::Profile, c: u32) -> u32 {
	if save::extra_only(g).contains(&c) { save::seat_flag::EXTRA } else { save::seat_flag::GUEST }
}

/// Someone who hasn't joined yet gets Van's level, the EXP and the stats of that level.
///
/// Ещё не присоединявшемуся — уровень как у Van, опыт и параметры этого уровня.
fn join_new(g: &save::Profile, d: &mut [u8], c: u32) {
	if let Some(&(_, k)) = save::candidates(g).iter().find(|a| a.0 == c)
		&& save::u32_at(d, save::chr_at(g, k)) == 0
	{
		let lv = save::u32_at(d, save::chr_at(g, 0)).max(1);
		save::join(g, d, c, k, lv);
	}
}

/// `c` from the party goes to a Guest/Extra seat; `old` (if the seat was taken) goes to their place in the party; "away from the party"
/// (0x40) stays with the place. The order of the party in the save already matches the screen.
///
/// `c` из отряда — на место Guest/Extra; `old` (если место было занято) — на его прежнее место отряда; «не с группой» (0x40) остаётся у
/// места. Порядок отряда в сохранении уже такой, как на экране.
fn extra_swap(g: &save::Profile, d: &mut [u8], l: &Party, c: u32, old: Option<u32>) {
	let away = save::lineup_entries(g, d).iter().find(|e| e.0 == c).map_or(0, |e| e.1) & save::seat_flag::AWAY;
	if let Some(old) = old {
		let mut f = save::lineup(g, d);
		if let (Some(i), Some(j)) = (f.iter().position(|&x| x == c), f.iter().position(|&x| x == old)) {
			f.swap(i, j);
		}
		save::set_lineup(g, d, &f);
		save::set_lineup_flag(g, d, old, away);
	}
	save::set_lineup_flag(g, d, c, extra_flag(g, c));
	if l.places != usize::MAX {
		let left = old.is_none() && l.list.iter().position(|&x| x == c).is_some_and(|i| i < l.places);
		save::set_lineup_placed(g, d, l.places - usize::from(left));
	}
}

/// A Party action that touches the Guest/Extra seats (anyone can be placed there). `a` is what is dragged or clicked, `b` is a card or an
/// empty place (0: battle, 1: support, 2: remove, 3: reserve, 5: Guest/Extra, 255: click), `sel` is the card selected before.
/// None: an ordinary action, the save is not touched.
///
/// Действие «Отряда», которое касается мест Guest/Extra (поставить туда можно любого). `a` — что тащат или щёлкнули, `b` — карточка
/// или пустое место (0 — бой, 1 — поддержка, 2 — убрать, 3 — запас, 5 — Guest/Extra, 255 — щелчок), `sel` — выбранная раньше
/// карточка. None — обычное действие, сохранение не тронуто.
fn extra_act(g: &save::Profile, d: &mut [u8], l: &Party, a: LPos, b: Result<LPos, u8>, sel: Option<LPos>) -> Option<ExtraAct> {
	let click = b == Err(255);
	let x = if click { sel? } else { a };
	let y = if click { Some(a) } else { b.ok() };
	let zn = if click { None } else { b.err() };
	if Some(x) == y {
		return None;
	}
	let at = |q: LPos| match q {
		LPos::Line(i) => l.list.get(i).copied(),
		LPos::Avail(j) => l.have.get(j).copied(),
		LPos::Extra(k) => l.extra.get(k).copied(),
	};
	let is_extra = |q: LPos| matches!(q, LPos::Extra(_));
	let is_line = |q: LPos| matches!(q, LPos::Line(_));
	let only = |c: u32| save::extra_only(g).contains(&c);
	let cx = at(x)?;
	let cy = y.and_then(at);
	let told = |c: u32| Some(if only(c) { ExtraAct::Walks(c) } else { ExtraAct::Guest(c) });
	let order = |d: &mut [u8], new: &[u32]| {
		let e = save::lineup_entries(g, d);
		let full = save::merge_lineup(&e, &save::seats(&e, save::lineup_open(g, d)), new);
		save::set_lineup(g, d, &full);
	};
	let replace = |f: &mut Vec<u32>, old: u32, new: u32| {
		if let Some(i) = f.iter().position(|&v| v == old) {
			f[i] = new;
		}
	};
	if zn == Some(5) || y.is_some_and(is_extra) && !is_extra(x) {
		if is_extra(x) {
			return Some(ExtraAct::Done);
		}
		if is_line(x) {
			if cx == 0 {
				return Some(ExtraAct::Van);
			}
			if let Some(c) = cy.filter(|&c| only(c)) {
				return Some(ExtraAct::OnlyThere(c));
			}
			order(d, l.list);
			extra_swap(g, d, l, cx, cy);
			return told(cx);
		}
		let mut f = save::lineup(g, d);
		match cy {
			Some(old) => replace(&mut f, old, cx),
			None if f.len() >= db1::LINEUP_MAX => return Some(ExtraAct::Done),
			None => f.push(cx),
		}
		save::set_lineup(g, d, &f);
		save::set_lineup_flag(g, d, cx, extra_flag(g, cx));
		join_new(g, d, cx);
		return told(cx);
	}
	if is_extra(x) {
		return match (y, cy, zn) {
			(Some(LPos::Extra(_)), Some(c), _) => {
				let mut f = save::lineup(g, d);
				if let (Some(i), Some(j)) = (f.iter().position(|&v| v == cx), f.iter().position(|&v| v == c)) {
					f.swap(i, j);
				}
				save::set_lineup(g, d, &f);
				Some(ExtraAct::Done)
			}
			(Some(LPos::Avail(_)), Some(c), _) => {
				let mut f = save::lineup(g, d);
				replace(&mut f, cx, c);
				save::set_lineup(g, d, &f);
				save::set_lineup_flag(g, d, c, extra_flag(g, c));
				join_new(g, d, c);
				told(c)
			}
			(_, _, Some(2)) => {
				let mut f = save::lineup(g, d);
				if let Some(i) = f.iter().position(|&v| v == cx) {
					f.remove(i);
				}
				save::set_lineup(g, d, &f);
				Some(ExtraAct::Done)
			}
			_ if only(cx) => Some(ExtraAct::OnlyThere(cx)),
			(Some(LPos::Line(_)), Some(0), _) => Some(ExtraAct::Van),
			(Some(LPos::Line(_)), Some(c), _) => {
				order(d, l.list);
				extra_swap(g, d, l, c, Some(cx));
				told(c)
			}
			(None, _, Some(z)) => {
				let (n, active) = (l.places, db1::LINEUP_ACTIVE);
				let counted = n != usize::MAX;
				let can = match z {
					3 => counted,
					0 if counted => n < active,
					1 if counted => (active..save::PLACES_MAX).contains(&n),
					0 => l.list.len() < active,
					1 => l.list.len() >= active,
					_ => false,
				};
				if can {
					save::set_lineup_flag(g, d, cx, 0);
					let mut new = l.list.to_vec();
					let seat = z != 3 && counted;
					new.insert(if seat { n } else { new.len() }, cx);
					order(d, &new);
					if counted {
						save::set_lineup_placed(g, d, n + usize::from(seat));
					}
				}
				Some(ExtraAct::Done)
			}
			_ => Some(ExtraAct::Done),
		};
	}
	if matches!(x, LPos::Avail(_)) && only(cx) && y.map_or(zn != Some(2), is_line) {
		return Some(ExtraAct::OnlyThere(cx));
	}
	match (x, y, cy) {
		(LPos::Line(_), Some(LPos::Avail(_)), Some(c)) if only(c) => Some(ExtraAct::OnlyThere(c)),
		_ => None,
	}
}

/// Swap two cards (inside the party: reorder; with "Can be added": replace).
///
/// Поменять местами две карточки (в отряде — переставить; с «Можно добавить» — заменить).
fn lineup_swap(list: &mut [u32], have: &[u32], a: LPos, b: LPos) -> Option<&'static str> {
	match (a, b) {
		(LPos::Line(i), LPos::Line(j)) => list.swap(i, j),
		(LPos::Line(i), LPos::Avail(j)) | (LPos::Avail(j), LPos::Line(i)) => {
			if list[i] == 0 {
				return Some(VAN_STAYS);
			}
			list[i] = have[j];
		}
		_ => {}
	}
	None
}

/// Move a card to a free place of a zone: 0: battle, 1: support, 2: remove from the party, 3: reserve (DB2, Horizon). `places` is how many
/// have seats (DB2, Horizon; the first ones in the list), in DB1 there is no limit (usize::MAX); `room` is how many movable characters
/// there can be (64 places of the list without the guests). DB2, Horizon: anyone from the reserve or "Can be added" can get a seat: in
/// battle while there are fewer than four, in support when the battle is full (8 at most); the character goes right after the
/// seated ones and there is one seat more; the number of open seats and the marks are written by save::set_lineup_placed.
///
/// Перенести карточку на свободное место зоны: 0 — в бой, 1 — в поддержку, 2 — убрать из отряда, 3 — в запас (DB2, Horizon).
/// `places` — сколько стоит на местах (DB2, Horizon; первые в списке), у DB1 — без предела (usize::MAX); `room` — сколько всего
/// может быть тех, кого переставляют (64 места списка без гостей). DB2, Horizon: на место можно поставить любого из запаса и из
/// «Можно добавить» — в бой, пока там меньше четырёх, в поддержку, когда бой полон (не больше 8); человек встаёт сразу за
/// стоящими, и мест на одно больше; число открытых мест и отметки пишет save::set_lineup_placed.
fn lineup_move(list: &mut Vec<u32>, have: &[u32], a: LPos, zone: u8, places: &mut usize, room: usize) -> Option<&'static str> {
	let attack = (*places).min(db1::LINEUP_ACTIVE);
	let c = match a {
		LPos::Line(i) => list[i],
		LPos::Avail(j) => have[j],
		LPos::Extra(_) => return None,
	};
	let counted = *places != usize::MAX;
	let opens = counted
		&& match zone {
			0 => *places < db1::LINEUP_ACTIVE,
			1 => (db1::LINEUP_ACTIVE..save::PLACES_MAX).contains(&*places),
			_ => false,
		};
	match (a, zone) {
		(LPos::Line(_), 2) if c == 0 => return Some(VAN_STAYS),
		(LPos::Line(i), 2) => {
			list.remove(i);
			if counted && i < *places {
				*places -= 1;
			}
		}
		(LPos::Line(i), 0 | 1) if opens && i >= *places => {
			let c = list.remove(i);
			list.insert(*places, c);
			*places += 1;
		}
		(LPos::Line(i), 1) if list.len() <= *places => {
			let c = list.remove(i);
			list.push(c);
		}
		(LPos::Line(i), 3) => {
			let c = list.remove(i);
			list.push(c);
			if counted && i < *places {
				*places -= 1;
			}
		}
		(LPos::Avail(_), 0 | 1) if opens && list.len() < room => {
			list.insert(*places, c);
			*places += 1;
		}
		(LPos::Avail(_), 0) if list.len() >= attack => {}
		(LPos::Avail(_), 1) if list.len() >= *places => {}
		(LPos::Avail(_), 0 | 1 | 3) if list.len() < room => list.push(c),
		_ => {}
	}
	None
}

/// Save slot: the saveNNN folder and the captions from detail.json.
///
/// Слот сохранения: папка saveNNN и подписи из detail.json.
struct Slot {
	name: String,
	dir: PathBuf,
	title: String,
	sub: String,
	when: String,
	playtime: String,
	/// the full chapter: the first line of detail ("Chapter 1: ...")
	///
	/// глава полностью — первая строка detail («Глава 1: …»)
	chapter: String,
}

fn read_slots(root: &Path) -> Vec<Slot> {
	let mut v: Vec<Slot> = std::fs::read_dir(root)
		.into_iter()
		.flatten()
		.flatten()
		.filter(|e| e.path().join("user.dat").is_file())
		.filter_map(|e| {
			let name = e.file_name().to_string_lossy().to_string();
			if !name.starts_with("save") {
				return None;
			}
			let j: serde_json::Value = std::fs::read_to_string(e.path().join("detail.json")).ok().and_then(|s| serde_json::from_str(s.trim_start_matches('\u{feff}')).ok()).unwrap_or_default();
			let s = |k: &str| j.get(k).and_then(|x| x.as_str()).unwrap_or("").to_string();
			let t = &j["Time"];
			let n = |k: &str| t.get(k).and_then(|x| x.as_u64()).unwrap_or(0);
			let detail = s("detail");
			let playtime = detail
				.lines()
				.filter_map(|l| l.split_once(": "))
				.find(|(_, v)| {
					let v = v.trim();
					v.len() >= 7 && v.chars().all(|c| c.is_ascii_digit() || c == ':') && v.matches(':').count() == 2
				})
				.map(|(_, v)| {
					let v = v.trim();
					let (h, rest) = v.split_once(':').unwrap_or((v, ""));
					format!("{}:{rest}", h.parse::<u32>().unwrap_or(0))
				})
				.unwrap_or_default();
			let chapter = detail.lines().next().unwrap_or("").trim().to_string();
			Some(Slot {
				name,
				dir: e.path(),
				title: s("title"),
				sub: s("subtitle"),
				when: if n("year") > 0 { format!("{:02}.{:02}.{} {:02}:{:02}", n("day"), n("month"), n("year"), n("hour"), n("minute")) } else { String::new() },
				playtime,
				chapter,
			})
		})
		.collect();
	v.sort_by(|a, b| a.name.cmp(&b.name));
	v
}

fn default_dir(game: usize) -> String {
	std::env::var_os("USERPROFILE").map(|h| PathBuf::from(h).join("Saved Games").join("Falcom").join(falcom_dir(game))).filter(|p| p.is_dir()).map(|p| p.display().to_string()).unwrap_or_default()
}

fn copy_dir(from: &Path, to: &Path) -> std::io::Result<()> {
	std::fs::create_dir_all(to)?;
	for e in std::fs::read_dir(from)?.flatten() {
		if e.path().is_file() {
			std::fs::copy(e.path(), to.join(e.file_name()))?;
		}
	}
	Ok(())
}

#[derive(Clone)]
enum Act {
	Overwrite,
	Close,
	Open(usize),
}

/// What is in the save folder: slot names and user.dat modification times, to notice that the game has saved.
///
/// Что лежит в папке сохранений: имена слотов и время изменения user.dat — чтобы заметить, что игра сохранила.
fn dir_signature(root: &Path) -> u64 {
	use std::hash::{Hash, Hasher};
	let mut h = std::collections::hash_map::DefaultHasher::new();
	let mut v: Vec<(String, u64)> = std::fs::read_dir(root)
		.into_iter()
		.flatten()
		.flatten()
		.filter_map(|e| {
			let m = std::fs::metadata(e.path().join("user.dat")).ok()?;
			let t = m.modified().ok()?.duration_since(std::time::UNIX_EPOCH).ok()?.as_secs();
			Some((e.file_name().to_string_lossy().to_string(), t))
		})
		.collect();
	v.sort();
	v.hash(&mut h);
	h.finish()
}

struct App {
	pal: Pal,
	st: Settings,
	dir: String,
	slots: Vec<Slot>,
	sel: Option<usize>,
	data: Option<Vec<u8>>,
	orig: Vec<u8>,
	tab: usize,
	item_tab: usize,
	/// Party: the selected card (the first of two clicks swaps them)
	///
	/// «Отряд»: выбранная карточка (первый щелчок из двух — поменять местами)
	lsel: Option<LPos>,
	/// Party: where a card is being dragged from
	///
	/// «Отряд»: откуда тянут карточку
	drag_src: Option<LPos>,
	/// Characters: the selected record
	///
	/// «Персонажи»: выбранная запись
	chr_sel: usize,
	/// the selected card on the game selection screen (the last opened one, from the settings)
	///
	/// выбранная карточка на экране выбора игры (последняя открытая — из настроек)
	pick_game: Option<usize>,

	search: String,
	owned_only: bool,
	items: Vec<save::Item>,
	/// enemy journal and achievements of the selected game (Battle and Achievements tabs)
	///
	/// журнал врагов и достижения выбранной игры (вкладки «Сражения», «Достижения»)
	mons: Vec<save::Mon>,
	achs: Vec<save::Ach>,
	/// Battle: the chosen area and enemy; Achievements: the tab (in progress / completed / claimed) and the chosen one; opened area folders in the enemy list
	///
	/// «Сражения»: выбранная область и враг; «Достижения»: вкладка (в процессе / выполнено / забрано) и выбранное
	/// раскрытые папки мест в списке врагов
	mon_open: std::collections::HashSet<u32>,
	mon_sel: usize,
	/// enemy cards (by journal number), difficulty multipliers; difficulty of the card (None = from the save)
	///
	/// карточки врагов (по номеру журнала), множители сложности; сложность карточки (None — из сохранения)
	enemies: HashMap<usize, save::Enemy>,
	btl: save::Battle,
	mon_diff: Option<u32>,
	ach_tab: usize,
	/// Fishing: the game's fish and the selected list row (0 = the overview page)
	///
	/// «Рыбалка»: рыбы игры и выбранная строка списка (0 — общая страница)
	fish: Vec<save::Fish>,
	fish_sel: usize,
	/// General: whose notebook is shown. Daybreak II: Van (0) or Swin and Nadia (1); Horizon: Van, Rean, Kevin ("Switch Notebooks")
	///
	/// «Общее»: чья записная книжка — Daybreak II: Ван (0) или Свин и Надия (1); Horizon: Ван, Рин, Кевин («Switch Notebooks»)
	db2_notebook: usize,
	hz_notebook: usize,
	names: HashMap<u32, (String, String)>,
	/// crafts and arts (t_skill) by number
	///
	/// крафты и арты (t_skill) по номеру
	skills: HashMap<u32, save::Skill>,
	/// item kind names (group headers), DLC sets and collapsed groups on the Items tab
	///
	/// названия видов предметов (заголовки групп), наборы DLC и свёрнутые группы во вкладке «Предметы»
	kinds: HashMap<u8, String>,
	dlcs: Vec<save::Dlc>,
	/// quartz lines: (character, line) -> (slot elements, number of slots)
	///
	/// линии кварца: (персонаж, линия) → (стихии ячеек, число ячеек)
	qlines: HashMap<(u32, usize), ([u8; 4], usize)>,
	collapsed: std::collections::HashSet<String>,
	/// the character model (chr####) and the loaded mp_/sn_/bp_ pictures from data.dat
	///
	/// модель персонажа (chr####) и загруженные рисунки mp_/sn_/bp_ из data.dat
	models: HashMap<u32, u32>,
	art_tex: HashMap<String, Option<egui::TextureHandle>>,
	/// fish, one at a time (fish.dat)
	///
	/// рыбы — по одной (fish.dat)
	pics: Pics,
	/// game selection screen: the card under the cursor and the game whose cover is in the background (kept while the background fades)
	///
	/// экран выбора игры: карточка под курсором и игра, чья обложка сейчас на фоне (остаётся, пока фон гаснет)
	hover_game: Option<usize>,
	/// the selected game (index in GAMES); None = the selection screen, as at startup
	///
	/// выбранная игра (номер в GAMES); None — экран выбора, как при запуске
	game: Option<usize>,
	/// addresses and tables of the selected game
	///
	/// адреса и таблицы выбранной игры
	g: &'static save::Profile,
	/// weapon -> owner (whose character record it is)
	///
	/// оружие → владелец (кто в записи персонажа)
	owners: HashMap<usize, u32>,
	/// portraits (PNG by t_name number) and the textures already loaded; the item icon atlas
	///
	/// портреты (PNG по номеру t_name) и уже загруженные текстуры; атлас значков предметов
	faces: HashMap<u32, Vec<u8>>,
	face_tex: HashMap<u32, Option<egui::TextureHandle>>,
	icons: Option<Option<egui::TextureHandle>>,
	status: String,
	/// how to build the status line again after a language change (relive)
	///
	/// как собрать строку состояния заново после смены языка (relive)
	status_live: Option<(String, LangText)>,
	dialog: Dialog<Act>,
	/// the "Save to slot" window
	///
	/// окно «Записать в слот»
	slot_pick: Option<SlotPick>,
	/// interface scale (Ctrl + wheel), from the settings
	///
	/// масштаб интерфейса (Ctrl + колесо), из настроек
	zoom: f32,
	/// the About and Tips windows (tips are shown on the first run)
	///
	/// окна «О программе» и «Подсказки» (подсказки — при первом запуске)
	about: bool,
	tips: bool,
	/// show the game's internal items (◆ / ◇): a switch in About
	///
	/// показывать служебные предметы игры (◆ / ◇) — переключатель в «О программе»
	show_service: bool,
	/// "Show hidden characters (◆)" in About: the hidden ones in "Can be added" and the IDs next to the names
	///
	/// «Показывать скрытых персонажей (◆)» в «О программе»: спрятанные в «Можно добавить» и ID у имён
	show_hidden: bool,
	/// close despite unsaved changes (the answer was Yes)
	///
	/// закрыть, несмотря на несохранённые изменения (ответили «Да»)
	allow_close: bool,
	/// auto-refresh of the slot list: when it was checked and what was in the folder
	///
	/// автообновление списка слотов: когда проверяли и что было в папке
	scan_at: f64,
	scan_sig: u64,
	/// the folder for which scan_sig was computed
	///
	/// папка, для которой посчитана scan_sig
	scan_dir: String,
	/// a slot was chosen with the arrow keys: scroll the list to it
	///
	/// слот выбран стрелками — прокрутить список к нему
	scroll_sel: bool,
	/// slot search by number (digits only; not kept between runs)
	///
	/// поиск слота по номеру (только цифры; между запусками не хранится)
	slot_q: String,
	/// the window title shown now (game and open slot)
	///
	/// заголовок окна, который сейчас показан (игра и открытый слот)
	shown_title: String,
}

impl App {
	fn new(cc: &eframe::CreationContext) -> App {
		setup_fonts(&cc.egui_ctx);
		editor_look();
		egui_extras::install_image_loaders(&cc.egui_ctx);
		let st = Settings::load("Calvard-SaveEditor.ini", "Calvard-SaveEditor");
		zones_load(st.get("zones"));
		let pal = Pal::get(st.get("dark") != Some("0"));
		apply_visuals(&cc.egui_ctx, &pal);
		let dir = st.get("dir").map(|s| s.to_string()).filter(|s| !s.is_empty()).unwrap_or_else(|| default_dir(0));
		let collapsed = st.get("ach_folded").unwrap_or("").split(',').filter(|k| !k.is_empty()).map(str::to_string).collect();
		let mut app = App {
			pal,
			dir,
			st,
			slots: Vec::new(),
			sel: None,
			data: None,
			orig: Vec::new(),
			tab: 0,
			item_tab: 0,
			lsel: None,
			drag_src: None,
			chr_sel: 0,
			pick_game: None,

			search: String::new(),
			owned_only: true,
			owners: HashMap::new(),
			faces: HashMap::new(),
			face_tex: HashMap::new(),
			icons: None,
			items: Vec::new(),
			mons: Vec::new(),
			achs: Vec::new(),
			mon_open: Default::default(),
			mon_sel: 0,
			enemies: HashMap::new(),
			btl: save::Battle::default(),
			mon_diff: None,
			ach_tab: 0,
			fish: Vec::new(),
			fish_sel: 0,
			db2_notebook: 0,
			hz_notebook: 0,
			names: HashMap::new(),
			skills: HashMap::new(),
			models: HashMap::new(),
			kinds: HashMap::new(),
			dlcs: Vec::new(),
			qlines: HashMap::new(),
			collapsed,
			art_tex: HashMap::new(),
			pics: Pics::default(),
			hover_game: None,
			game: None,
			g: &save::DB1,
			status: "Select a slot on the left. Before writing, the program backs the slot up to the «Backups» folder next to it.".into(),
			status_live: Some(("Select a slot on the left. Before writing, the program backs the slot up to the «Backups» folder next to it.".into(), lang_text(|| "Select a slot on the left. Before writing, the program backs the slot up to the «Backups» folder next to it.".into()))),
			dialog: Dialog::None,
			slot_pick: None,
			zoom: 1.0,
			about: false,
			tips: false,
			show_service: false,
			show_hidden: false,
			allow_close: false,
			scan_at: 0.0,
			scan_sig: 0,
			scan_dir: String::new(),
			scroll_sel: false,
			slot_q: String::new(),
			shown_title: String::new(),
		};
		app.zoom = app.st.get("zoom").and_then(|v| v.parse().ok()).unwrap_or(1.0f32).clamp(0.7, 1.6);
		cc.egui_ctx.set_zoom_factor(app.zoom);
		app.tips = app.st.get("tips_seen") != Some("1");
		app.show_service = app.st.get("show_service") == Some("1");
		app.show_hidden = app.st.get("show_hidden") == Some("1");
		app.tab = match app.st.get("tab3").and_then(|v| v.parse::<usize>().ok()) {
			Some(v) => v.min(5),
			None => match app.st.get("tab").and_then(|v| v.parse::<usize>().ok()).unwrap_or(0) {
				3 => 2,
				2 => 1,
				v => v.min(1),
			},
		};
		app.pick_game = app.st.get("last_game").and_then(|v| v.parse::<usize>().ok()).filter(|&i| i < OUT);
		app
	}

	/// Settings key of its own for each game: dir, slot, item_tab for Daybreak as before, with the suffix "2" for Daybreak II.
	///
	/// Ключ настройки своей для каждой игры: dir, slot, item_tab у Daybreak — как раньше, у Daybreak II — с суффиксом «2».
	fn key(&self, k: &str) -> String {
		match self.game {
			Some(1) => format!("{k}2"),
			Some(2) => format!("{k}3"),
			_ => k.to_string(),
		}
	}

	/// Select a game: its tables, portraits and icons, its save folder and the slot where you stopped.
	///
	/// Выбрать игру: таблицы, портреты и значки этой игры, её папка сохранений и слот, где остановились.
	fn set_game(&mut self, i: usize) {
		self.save_settings();
		self.game = Some(i);
		self.st.set("last_game", &i.to_string());
		let g = profile(i);
		self.g = g;
		self.items = save::items(save::table(g.items_tsv));
		self.mons = save::mons(save::table(save::notes(g).mons_tsv));
		let key = save::notes(g).mons_tsv.trim_end_matches("_mons.tsv");
		self.enemies = save::enemies(save::table(&format!("{key}_enemy.tsv")));
		self.btl = save::battle(save::table(&format!("{key}_btl.tsv")));
		self.mon_diff = None;
		self.achs = save::achs(save::table(save::notes(g).ach_tsv));
		self.fish = save::fishing(g).map(|f| save::fishes(save::table(f.tsv))).unwrap_or_default();
		self.fish_sel = 0;
		self.names = save::names(save::table(g.names_tsv));
		for n in self.names.values_mut() {
			let short = n.0.strip_suffix(" the Immovable").or_else(|| n.0.strip_prefix("Security Chief ")).or_else(|| n.0.strip_prefix("Dominion ")).map(str::to_string);
			if let Some(s) = short {
				n.0 = s;
			}
		}
		self.skills = save::skills(save::table(g.skills_tsv));
		self.models = save::models(save::table(g.names_tsv));
		self.kinds = save::kinds(save::table(g.kinds_tsv));
		self.dlcs = save::dlcs(save::table(g.dlc_tsv));
		self.qlines = save::qlines(save::table(g.qline_tsv));
		self.owners = self.items.iter().map(|it| (it.id, it.owner)).collect();
		let dir = g.faces.rsplit_once('/').map_or("", |x| x.0);
		self.faces = match (kiseki_tool::pack::get(&format!("{dir}/portraits.png")), kiseki_tool::pack::get(&format!("{dir}/portraits.tsv"))) {
			(Some(a), Some(t)) => save::faces_atlas(&a, &String::from_utf8_lossy(&t), 128),
			_ => kiseki_tool::pack::get(g.faces).map(|b| save::faces(&b)).unwrap_or_default(),
		};
		self.face_tex.clear();
		self.icons = None;
		self.art_tex.retain(|k, _| k.starts_with("cover:"));
		self.data = None;
		self.sel = None;
		self.chr_sel = 0;
		self.lsel = None;
		self.drag_src = None;
		self.dir = self.st.get(&self.key("dir")).map(|s| s.to_string()).filter(|s| !s.is_empty()).unwrap_or_else(|| default_dir(i));
		self.item_tab = self.st.get(&self.key("item_tab")).and_then(|v| v.parse().ok()).unwrap_or(0).min(g.tabs.len());
		self.rescan();
		if let Some(k) = self.st.get(&self.key("slot")).and_then(|n| self.slots.iter().position(|s| s.name == n)) {
			self.open(k);
		}
	}

	fn save_settings(&mut self) {
		self.st.set("dark", if self.pal.dark { "1" } else { "0" });
		self.st.set("tab3", &self.tab.to_string());
		self.st.set("zones", &zones_text());
		self.st.set("zoom", &format!("{:.2}", self.zoom));
		if self.game.is_some() {
			self.st.set(&self.key("dir"), &self.dir);
			self.st.set(&self.key("item_tab"), &self.item_tab.to_string());
			let slot = self.sel.and_then(|i| self.slots.get(i)).map(|s| s.name.clone()).unwrap_or_default();
			self.st.set(&self.key("slot"), &slot);
		}
		self.st.save();
	}

	/// Slots that match the number search (all of them if the search is empty).
	///
	/// Слоты, подходящие под поиск по номеру (все, если поиск пуст).
	fn vis_slots(&self) -> Vec<usize> {
		(0..self.slots.len()).filter(|&i| slot_matches(&self.slots[i].name, &self.slot_q)).collect()
	}

	fn rescan(&mut self) {
		let keep = self.sel.and_then(|i| self.slots.get(i)).map(|s| s.name.clone());
		self.slots = read_slots(Path::new(self.dir.trim()));
		self.sel = keep.and_then(|n| self.slots.iter().position(|s| s.name == n));
	}

	/// A status line that follows the window's language.
	///
	/// Строка состояния, которая следует за языком окна.
	fn set_status_live(&mut self, f: LangText) {
		self.status = f();
		self.status_live = Some((self.status.clone(), f));
	}

	fn open(&mut self, i: usize) {
		self.sel = Some(i);
		self.scroll_sel = true;
		match save::read_for(self.g, &self.slots[i].dir.join("user.dat")) {
			Ok(d) => {
				self.orig = d.clone();
				self.data = Some(d);
				self.pick_notebook();
				let (n, t, u) = (self.slots[i].name.clone(), self.slots[i].title.clone(), self.slots[i].sub.clone());
				self.set_status_live(lang_text(move || format!("Opened {}: {} — {}", n, t, u)));
			}
			Err(e) => {
				self.data = None;
				self.wrong_game(&e);
				self.status = format!("✖ {e}");
			}
		}
	}

	/// The General notebook of whoever is played in the opened slot (the list stays, to look at the others).
	///
	/// Книжка «Общего» — того, кем играют в открытом слоте (выбор в списке остаётся — посмотреть другие).
	fn pick_notebook(&mut self) {
		if let Some(d) = self.data.as_ref() {
			let k = save::notebook(self.g, d);
			match self.g.dir {
				"Horizon" => self.hz_notebook = k,
				"Daybreak-2" => self.db2_notebook = k,
				_ => {}
			}
		}
	}

	/// A save of another game (save::read_for: "...: this save is from <game>"): a warning window, not just a line at the bottom.
	///
	/// Сохранение другой игры (save::read_for: «…: это сохранение <игра>») — окно с предупреждением, а не только строка внизу.
	fn wrong_game(&mut self, e: &str) {
		if let (Some((_, other)), Some(i)) = (e.rsplit_once(": this save is from "), self.game) {
			self.dialog = Dialog::Info(format!("This is a save from {other}, but the selected game is {}.\n\nChoose the right game (“Select game”) or another save folder.", GAMES[i].1));
		}
	}

	/// Open user.dat from any folder: it becomes the save folder and its slot the selected one.
	///
	/// Открыть user.dat из любой папки: она становится папкой сохранений, её слот — выбранным.
	fn open_file(&mut self, file: &Path) {
		let (Some(slot), Some(root)) = (file.parent(), file.parent().and_then(|p| p.parent())) else { return };
		self.dir = root.display().to_string();
		self.rescan();
		match self.slots.iter().position(|s| s.dir == slot) {
			Some(i) => self.open(i),
			None => {
				match save::read_for(self.g, file) {
					Ok(d) => {
						self.slots.push(Slot { name: slot.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default(), dir: slot.to_path_buf(), title: "(opened file)".into(), sub: file.display().to_string(), when: String::new(), playtime: String::new(), chapter: String::new() });
						self.sel = Some(self.slots.len() - 1);
						self.orig = d.clone();
						self.data = Some(d);
						self.pick_notebook();
						let shown = file.display().to_string();
						self.set_status_live(lang_text(move || format!("Opened {}", shown)));
					}
					Err(e) => {
						self.wrong_game(&e);
						self.status = format!("✖ {e}");
					}
				}
			}
		}
		self.save_settings();
	}

	/// Character portrait (loaded the first time it is shown).
	///
	/// Портрет персонажа (загружается при первом показе).
	fn face(&mut self, ctx: &egui::Context, chr: u32) -> Option<egui::TextureHandle> {
		if let Some(t) = self.face_tex.get(&chr) {
			return t.clone();
		}
		let t = self.faces.get(&chr).and_then(|png| image::load_from_memory(png).ok()).map(|img| {
			face_texture(ctx, format!("face{chr}"), &img.to_rgba8())
		});
		self.face_tex.insert(chr, t.clone());
		t
	}

	/// Where a picture is in data.dat: `cover:` is a cover, `ui:` the game's pictures, `gen:` the General notebook
	/// (`<game>/general/<file>`), `fsh:` the fishing sheets (`<game>/fishing/<file>`), otherwise `<game>/art/<name>.png`.
	///
	/// Где рисунок в data.dat: `cover:` — обложка, `ui:` — рисунки игры, `gen:` — записная книжка «Общего»
	/// (`<игра>/general/<файл>`), `fsh:` — листы рыбалки (`<игра>/fishing/<файл>`), иначе `<игра>/art/<имя>.png`.
	fn art_path(&self, name: &str) -> String {
		if let Some(c) = name.strip_prefix("cover:") {
			format!("covers/{c}.png")
		} else if let Some(f) = name.strip_prefix("ui:") {
			format!("{}/ui/{f}", self.g.dir)
		} else if let Some(f) = name.strip_prefix("gen:") {
			format!("{}/general/{f}", self.g.dir)
		} else if let Some(f) = name.strip_prefix("fsh:") {
			format!("{}/fishing/{f}", self.g.dir)
		} else {
			format!("{}/art/{name}.png", self.g.dir)
		}
	}

	/// Picture from data.dat (Daybreak-1/art/<name>.png), loaded the first time it is shown.
	///
	/// Рисунок из data.dat (Daybreak-1/art/<имя>.png), загружается при первом показе.
	fn art(&mut self, ctx: &egui::Context, name: &str) -> Option<egui::TextureHandle> {
		if let Some(t) = self.art_tex.get(name) {
			return t.clone();
		}
		let path = self.art_path(name);
		if let Some(c) = name.strip_prefix("blur:") {
			let t = kiseki_tool::pack::get(&format!("covers/{c}.png")).and_then(|png| blurred_texture(ctx, name, &png));
			self.art_tex.insert(name.to_string(), t.clone());
			return t;
		}
		let t = kiseki_tool::pack::get(&path).and_then(|png| image::load_from_memory(&png).ok()).map(|img| {
			let img = img.to_rgba8();
			let size = [img.width() as usize, img.height() as usize];
			if name.starts_with("ui:fish") || name.starts_with("fsh:") {
				return ctx.load_texture(name, premultiplied(&img), FACE_TEX);
			}
			let ci = if name.starts_with("gen:") { premultiplied(&img) } else { egui::ColorImage::from_rgba_unmultiplied(size, img.as_raw()) };
			ctx.load_texture(name, ci, TEX_SMOOTH)
		});
		self.art_tex.insert(name.to_string(), t.clone());
		t
	}

	/// A notebook picture in one colour `ink` (its own transparency): dark captions and stamps become light on the graphite sheet.
	///
	/// Рисунок книжки одним цветом `ink` (прозрачность — как у рисунка): тёмные надписи и печати на графитовом листе — светлыми.
	fn art_ink(&mut self, ctx: &egui::Context, name: &str, ink: Color32) -> Option<egui::TextureHandle> {
		let key = format!("{name}#{:02x}{:02x}{:02x}", ink.r(), ink.g(), ink.b());
		if let Some(t) = self.art_tex.get(&key) {
			return t.clone();
		}
		let t = kiseki_tool::pack::get(&self.art_path(name)).and_then(|png| image::load_from_memory(&png).ok()).map(|img| {
			let mut img = img.to_rgba8();
			for px in img.pixels_mut() {
				px.0 = [ink.r(), ink.g(), ink.b(), px.0[3]];
			}
			ctx.load_texture(key.as_str(), premultiplied(&img), TEX_SMOOTH)
		});
		self.art_tex.insert(key, t.clone());
		t
	}

	/// Item icon atlas (the game's icons.png, 21x21 cells of 48 pixels).
	///
	/// Атлас значков предметов (icons.png игры, 21×21 ячейка по 48 точек).
	fn icons(&mut self, ctx: &egui::Context) -> Option<egui::TextureHandle> {
		self.icons
			.get_or_insert_with(|| {
				kiseki_tool::pack::get(self.g.icons).and_then(|png| image::load_from_memory(&png).ok()).map(|img| {
					let img = img.to_rgba8();
					ctx.load_texture("icons", premultiplied(&img), TEX_SMOOTH)
				})
			})
			.clone()
	}

	fn changed(&self) -> bool {
		self.data.as_ref().is_some_and(|d| *d != self.orig)
	}

	/// Open slot i; if there are unsaved changes, ask first.
	///
	/// Открыть слот i; есть несохранённые изменения — сначала спросить.
	fn ask_open(&mut self, i: usize) {
		if self.sel == Some(i) && self.data.is_some() {
			return;
		}
		if self.changed() {
			self.dialog = Dialog::Ask("There are unsaved changes. Open another slot without saving?".into(), Act::Open(i));
		} else {
			self.open(i);
		}
	}

	/// Write to the selected slot (backup first).
	///
	/// Записать в выбранный слот (сначала резервная копия).
	fn overwrite(&mut self) {
		let (Some(i), Some(mut d)) = (self.sel, self.data.clone()) else { return };
		let slot = &self.slots[i];
		let backup = kiseki_tool::backup::path(&exe_dir().join("Backups"), GAMES[self.game.unwrap_or(0)].1, &slot.name, "");
		if let Err(e) = copy_dir(&slot.dir, &backup) {
			self.dialog = Dialog::Info(format!("Could not back up the slot — it was not changed.\n{e}"));
			return;
		}
		match save::write(&slot.dir.join("user.dat"), &mut d) {
			Ok(()) => {
				self.orig = d.clone();
				self.data = Some(d);
				self.status = format!("Written to {}. Backup of the previous slot: {}", slot.name, backup.display());
			}
			Err(e) => self.dialog = Dialog::Info(format!("Could not write {}:\n{e}\n\nThe slot was not changed (backup: {}).", slot.name, backup.display())),
		}
	}

	/// The "Save to slot" window: taken numbers come from the folders next to it (a save or the game's own data).
	///
	/// Окно «Записать в слот»: занятые номера — по папкам рядом (сохранение или данные самой игры).
	fn ask_slot(&mut self) {
		let mut used = std::collections::BTreeMap::new();
		for e in std::fs::read_dir(self.dir.trim()).into_iter().flatten().flatten() {
			let name = e.file_name().to_string_lossy().to_string();
			let Some(n) = name.strip_prefix("save").filter(|n| n.len() == 3).and_then(|n| n.parse::<u32>().ok()) else { continue };
			let s = self.slots.iter().find(|s| s.name == name);
			used.insert(n, UsedSlot { title: s.map(|s| if s.chapter.is_empty() { s.title.clone() } else { s.chapter.clone() }).unwrap_or_default(), when: s.map(|s| s.when.clone()).unwrap_or_default(), locked: s.is_none() });
		}
		self.slot_pick = Some(SlotPick::new((0, 224), used));
	}

	/// Write to the slot with number `num` (picture and description from the open one). A taken slot is copied to "Backups" first.
	///
	/// Записать в слот с номером `num` (картинка и описание — от открытого). Занятый сначала копируется в «Backups».
	fn save_to(&mut self, num: u32) {
		let (Some(i), Some(mut d)) = (self.sel, self.data.clone()) else { return };
		let n = format!("save{num:03}");
		if self.slots[i].name == n {
			self.overwrite();
			return;
		}
		let to = PathBuf::from(self.dir.trim()).join(&n);
		let from = self.slots[i].dir.clone();
		let backup = to.exists().then(|| kiseki_tool::backup::path(&exe_dir().join("Backups"), GAMES[self.game.unwrap_or(0)].1, &n, ""));
		if let Some(b) = &backup
			&& let Err(e) = copy_dir(&to, b)
		{
			self.dialog = Dialog::Info(format!("Could not back up the slot — it was not changed.\n{e}"));
			return;
		}
		let res = (|| -> Result<(), String> {
			std::fs::create_dir_all(&to).map_err(|e| e.to_string())?;
			save::write(&to.join("user.dat"), &mut d)?;
			for f in ["detail.json", "icon0.png"] {
				if from.join(f).is_file() {
					std::fs::copy(from.join(f), to.join(f)).map_err(|e| e.to_string())?;
				}
			}
			Ok(())
		})();
		match res {
			Ok(()) => {
				let name = self.slots[i].name.clone();
				self.rescan();
				if let Some(k) = self.slots.iter().position(|s| s.name == n) {
					self.open(k);
				}
				self.status = match &backup {
					Some(b) => format!("Written to slot {n} (in game it looks like {name}). Backup of the previous one: {}", b.display()),
					None => format!("Written to new slot {n} (in game it looks like {name})."),
				};
			}
			Err(e) => match &backup {
				Some(b) => {
					let back = copy_dir(b, &to).is_ok();
					self.dialog = Dialog::Info(if back { format!("Could not write {n}:\n{e}\n\nThe previous slot was restored (backup: {}).", b.display()) } else { format!("Could not write {n}:\n{e}\n\nThe previous slot is in the backup: {}", b.display()) });
				}
				None => {
					let _ = std::fs::remove_dir_all(&to);
					self.dialog = Dialog::Info(format!("Could not write {n}:\n{e}"));
				}
			},
		}
	}

	/// Game selection screen: header, title, game cards (cover, arc, title), at the bottom the selected game, "Save folder..."
	/// and "Continue". A click selects a card, a double click opens the game at once.
	///
	/// Экран выбора игры: шапка, заголовок, карточки игр (обложка, арка, название), внизу — выбранная игра, «Папка
	/// сохранений…» и «Продолжить». Щелчок выбирает карточку, двойной щелчок — сразу открывает игру.
	fn picker(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
		let p = self.pal;
		let full = ui.max_rect();
		let covers: Vec<Option<egui::TextureHandle>> = GAMES.iter().map(|g| self.art(ctx, &format!("cover:{}", g.0))).collect();
		const ACCENT: [Color32; 4] = [Color32::from_rgb(0x4A, 0x8F, 0xE7), Color32::from_rgb(0xE5, 0x54, 0x3A), Color32::from_rgb(0x5C, 0xC3, 0xE0), Color32::from_rgb(0x9B, 0x7B, 0xE0)];
		const ARC: [&str; 4] = ["CALVARD ARC · I", "CALVARD ARC · II", "CALVARD ARC · III", "CALVARD ARC · IV"];
		let mut open = None;
		let blurs: Vec<Option<egui::TextureHandle>> = GAMES.iter().map(|g| self.art(ctx, &format!("blur:{}", g.0))).collect();
		let (head, foot) = picker_bg(ui, &p, full, &blurs, self.hover_game.or(self.pick_game));
		let mut hovered = None;
		ui.painter().text(Pos2::new(head.min.x + 24.0, head.center().y), Align2::LEFT_CENTER, title(), f_semi(15.0), p.text);
		{
			let mut r = ui.new_child(egui::UiBuilder::new().max_rect(head.shrink2(Vec2::new(24.0, 14.0))).layout(egui::Layout::right_to_left(egui::Align::Center)));
			r.spacing_mut().item_spacing.x = 8.0;
			if theme_button(&mut r, &p, 28.0).clicked() {
				self.pal = Pal::get(!self.pal.dark);
				apply_visuals(ctx, &self.pal);
				self.save_settings();
			}
			if small_button(&mut r, &p, "About", Some("info"), 28.0, true, p.text).clicked() {
				self.about = true;
			}
		}
		let cw = (full.width() - 64.0).min(1768.0);
		let x0 = full.center().x - cw / 2.0;
		let gap = 24.0;
		let cols = match ((cw + gap) / (280.0 + gap)).floor() as usize {
			0 | 1 => 1,
			2 | 3 => 2,
			_ => GAMES.len(),
		};
		let card_w = (cw - gap * (cols - 1) as f32) / cols as f32;
		let rows = GAMES.len().div_ceil(cols);
		let fit_h = (foot.min.y - head.max.y - 84.0 - 52.0 - (rows - 1) as f32 * gap) / rows as f32 - 116.0;
		let art_h = (card_w * 430.0 / 920.0).min(fit_h.max(120.0));
		let card_h = art_h + 116.0;
		let block_h = 84.0 + rows as f32 * card_h + (rows - 1) as f32 * gap;
		let mut y = head.max.y + ((foot.min.y - head.max.y - block_h) / 2.0).max(40.0);
		plate_text(ui, &p, Pos2::new(x0, y), "Select a game", f_semi(26.0), p.text);
		y += 40.0;
		plate_text(ui, &p, Pos2::new(x0, y), "Then pick a save slot. The editor backs up the slot before writing.", f_body(14.0), p.muted);
		y += 44.0;
		let area = Rect::from_min_max(Pos2::new(full.min.x, y), Pos2::new(full.max.x, foot.min.y - 12.0));
		let mut c = ui.new_child(egui::UiBuilder::new().max_rect(area));
		egui::ScrollArea::vertical().id_salt("picker").auto_shrink([false, false]).show(&mut c, |ui| {
			let top = ui.cursor().min.y;
			ui.allocate_space(Vec2::new(area.width(), rows as f32 * (card_h + gap)));
			for (i, g) in GAMES.iter().enumerate() {
				let r = Rect::from_min_size(Pos2::new(x0 + (i % cols) as f32 * (card_w + gap), top + (i / cols) as f32 * (card_h + gap)), Vec2::new(card_w, card_h));
				let resp = ui.interact(r, ui.id().with(("game", i)), if g.2 { Sense::click() } else { Sense::hover() });
				let resp = if g.2 { resp.on_hover_cursor(egui::CursorIcon::PointingHand) } else { resp };
				let on = self.pick_game == Some(i);
				if let Some(go) = picker_card(ui, &p, r, art_h, &PickCard { cover: covers[i].as_ref(), arc: ARC[i], title: g.1, color: ACCENT[i], selected: on, ready: g.2 }, resp.hovered())
					&& ui.interact(go, ui.id().with(("go", i)), Sense::click()).clicked()
				{
					open = Some(i);
				}
				if !g.2 {
					continue;
				}
				if resp.hovered() {
					hovered = Some(i);
				}
				if resp.double_clicked() {
					open = Some(i);
				} else if resp.clicked() {
					self.pick_game = if on { None } else { Some(i) };
				}
			}
		}).middle_scroll(&c);
		if hovered != self.hover_game {
			self.hover_game = hovered;
			ctx.request_repaint();
		}
		ui.painter().text(Pos2::new(x0, foot.center().y), Align2::LEFT_CENTER, "Back up your save files before editing. This is an unofficial fan tool.", f_body(13.0), p.muted);
		if let Some(i) = open {
			self.pick_game = Some(i);
			self.set_game(i);
			self.shown_title.clear();
		}
	}

	/// The About and Tips windows.
	///
	/// Окна «О программе» и «Подсказки».
	fn windows(&mut self, ctx: &egui::Context) {
		let p = self.pal;
		if self.about {
			let backups = exe_dir().join("Backups");
			let mut open = true;
			egui::Window::new("About").open(&mut open).collapsible(false).resizable(false).anchor(Align2::CENTER_CENTER, Vec2::ZERO).show(ctx, |ui| {
				ui.label(egui::RichText::new(title()).font(f_semi(16.0)).color(p.text));
				ui.label(egui::RichText::new("Save editor for Trails through Daybreak, Daybreak II and beyond the Horizon (PC).").font(f_body(13.0)).color(p.muted));
				ui.label(egui::RichText::new("Edits: mira and tokens, difficulty, rank, L.G.C., party, items and DLC, enemy log, fishing, achievements.").font(f_body(13.0)).color(p.muted));
				ui.add_space(8.0);
				ui.label(egui::RichText::new("Slot backups:").font(f_body(12.5)).color(p.muted));
				ui.label(egui::RichText::new(backups.display().to_string()).font(f_mono(12.0)).color(p.text));
				ui.add_space(8.0);
				ui.horizontal(|ui| {
					if small_button(ui, &p, "Open backups folder", Some("folder-open"), 28.0, true, p.text).clicked() {
						let _ = std::fs::create_dir_all(&backups);
						open_folder(&backups.display().to_string());
					}
					if small_button(ui, &p, "Program folder", Some("folder-open"), 28.0, true, p.text).clicked() {
						open_folder(&exe_dir().display().to_string());
					}
				});
				ui.add_space(10.0);
				let mut svc = self.show_service;
				if checkbox(ui, &p, &mut svc, "Show internal items (◆)", 16.0, f_body(13.0))
					.on_hover_text("Game entries marked with ◆: spare book slots, debug «Main Verification Slot» weapons, guest gear per chapter. Hidden by default.")
					.changed()
				{
					self.show_service = svc;
					self.st.set("show_service", if svc { "1" } else { "0" });
				}
				ui.add_space(4.0);
				if hidden_check(ui, &p, &mut self.show_hidden) {
					self.st.set("show_hidden", if self.show_hidden { "1" } else { "0" });
				}
				ui.add_space(6.0);
				ui.label(egui::RichText::new("Unofficial fan tool. Keep backups of your saves.").font(f_body(12.0)).color(p.muted));
			});
			self.about = open;
		}
		if self.tips && self.game.is_some() {
			if self.st.get("tips_seen") != Some("1") {
				self.st.set("tips_seen", "1");
				self.st.save();
			}
			let mut close = false;
			egui::Window::new("Tips").collapsible(false).resizable(false).anchor(Align2::CENTER_CENTER, Vec2::ZERO).show(ctx, |ui| {
				ui.set_max_width(560.0);
				for t in [
					"Save slots are on the left: search by number, Up / Down arrows — next slot. «Browse…» — the save folder or a file; you can also drop a user.dat file onto the window.",
					"«General» — the game's notebook: the card with rank and Total SP, mira and tokens, difficulty and play time, motto, sepith; on the right — L.G.C. Alignment. Daybreak II and Horizon switch notebooks (Van / Swin & Nadia; Van / Rean / Kevin).",
					"«Party» — drag a card onto another one, or click two cards, to swap them; click a card and then an empty «+» slot to move it. Into «Can be added» — remove from the party.",
					"«Items» — the amount of any item; untick «In inventory» to add a new one. Click a name for its description, a section title to fold it.",
					"«Battle» — the tick logs an enemy or removes it; log achievements follow.",
					"«Fishing» (Daybreak II, Horizon) — the tick: caught, rank A; the first row shows gear and all fish. The game derives rank A from the record.",
					"«Achievements» — click the box: complete / uncheck; right-click a completed one — reward claimed. Click a section title to fold it.",
					"«Save to new slot» — pick the number; a used slot gets overwritten. The previous save is always copied to «Backups» next to the program (About opens the folder) first.",
					"Ctrl+S — save to this slot, Ctrl + mouse wheel — zoom. Middle-click in a list — scroll by moving the mouse (click again or Esc to stop).",
					"Numbers: drag left/right, or click and type. «?» next to a rank — thresholds and rewards.",
					"Internal game items and some characters (◆) are hidden — you can show them in «About».",
				] {
					ui.label(egui::RichText::new(format!("•  {t}")).font(f_body(13.0)).color(p.text));
					ui.add_space(3.0);
				}
				ui.add_space(6.0);
				if primary_button_icon(ui, &p, "Got it", Some("check"), Vec2::new(120.0, 30.0), 5, f_semi(14.0), true).clicked() {
					close = true;
				}
			});
			if close {
				self.tips = false;
				self.st.set("tips_seen", "1");
				self.st.save();
			}
		}
	}

	/// Hotkeys, scale, file drag and drop, slot auto-refresh, closing with unsaved changes.
	///
	/// Горячие клавиши, масштаб, перетаскивание файла, автообновление слотов, закрытие с несохранёнными изменениями.
	fn global_input(&mut self, ctx: &egui::Context) {
		let z = ctx.input(|i| i.zoom_delta());
		if z != 1.0 {
			self.zoom = (self.zoom * z).clamp(0.7, 1.6);
			ctx.set_zoom_factor(self.zoom);
			self.save_settings();
		}
		if let Some(path) = ctx.input(|i| i.raw.dropped_files.iter().find_map(|f| f.path.clone())) {
			let game = save::read(&path).ok().and_then(|d| (0..OUT).find(|&i| profile(i).size == d.len()));
			match game {
				_ if self.changed() => self.dialog = Dialog::Info("There are unsaved changes — save them first or reopen the slot.".into()),
				Some(gi) => {
					if self.game != Some(gi) {
						self.pick_game = Some(gi);
						self.set_game(gi);
						self.shown_title.clear();
					}
					self.open_file(&path);
				}
				None => self.dialog = Dialog::Info(format!("{} is not a Calvard save.", path.display())),
			}
		}
		if ctx.input(|i| i.viewport().close_requested()) && self.changed() && !self.allow_close {
			ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
			self.dialog = Dialog::Ask("There are unsaved changes. Close without saving?".into(), Act::Close);
		}
		let now = ctx.input(|i| i.time);
		if self.game.is_some() && now - self.scan_at > 2.0 {
			self.scan_at = now;
			let sig = dir_signature(Path::new(self.dir.trim()));
			if self.scan_dir != self.dir.trim() {
				self.scan_dir = self.dir.trim().to_string();
				self.scan_sig = 0;
			}
			if self.scan_sig != 0 && sig != self.scan_sig {
				self.rescan();
				self.status = match (self.sel.and_then(|i| self.slots.get(i)), self.data.is_some()) {
					(Some(s), _) => format!("Slot list updated · open: {}", s.name),
					(None, true) => "Slot list updated · the open slot is no longer in the folder (save to a new slot)".into(),
					(None, false) => "Slot list updated — the save folder changed".into(),
				};
				self.scroll_sel = true;
			}
			self.scan_sig = sig;
		}
		ctx.request_repaint_after(std::time::Duration::from_secs(2));
		if self.game.is_none() || !matches!(self.dialog, Dialog::None) || self.slot_pick.is_some() {
			return;
		}
		let typing = ctx.memory(|m| m.focused().is_some());
		let (ctrl_s, up, down) = ctx.input(|i| (i.modifiers.command && i.key_pressed(egui::Key::S), i.key_pressed(egui::Key::ArrowUp), i.key_pressed(egui::Key::ArrowDown)));
		if ctrl_s && self.changed() {
			let name = self.sel.map(|i| self.slots[i].name.clone()).unwrap_or_default();
			self.dialog = Dialog::Ask(format!("Write changes to {name}?\n\nThe previous slot is first copied to the «Backups» folder next to the program."), Act::Overwrite);
		}
		if typing {
			return;
		}
		let vis = self.vis_slots();
		if (up || down) && !vis.is_empty() {
			let k = match self.sel.and_then(|s| vis.iter().position(|&v| v == s)) {
				Some(k) if up => k.saturating_sub(1),
				Some(k) => (k + 1).min(vis.len() - 1),
				None => 0,
			};
			self.ask_open(vis[k]);
			self.scroll_sel = true;
		}
	}

	/// Window tabs: number and caption; 5 is Fishing (only where the game has it), it stands before Achievements (4).
	///
	/// Вкладки окна: номер и подпись; 5 — «Рыбалка» (только где она есть), стоит перед «Достижениями» (4).
	fn tabs(&self) -> Vec<(usize, &'static str)> {
		let all = [(0, "General"), (1, "Party"), (2, "Items"), (3, "Battle"), (5, "Fishing"), (4, "Achievements")];
		all.into_iter().filter(|t| t.0 != 5 || self.has_fishing()).collect()
	}

	fn ui(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
		let p = self.pal;
		let full = ui.max_rect();
		let x0 = full.min.x + 20.0;
		let w = full.width() - 40.0;
		let mut y = full.min.y + 15.0;
		ui.painter().galley(Pos2::new(x0, y), ui.fonts(|f| f.layout_job(caps_job("Save folder", p.muted))), p.muted);
		{
			let mut r = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_size(Pos2::new(x0, y + 20.0), Vec2::new(w, 35.0))));
			let hint = format!("C:\\Users\\…\\Saved Games\\Falcom\\{}", falcom_dir(self.game.unwrap_or(0)));
			let (ch, cl, _) = path_field(&mut r, &p, "dir", &mut self.dir, 35.0, &hint, "Browse…", false, true);
			let br = Rect::from_min_size(Pos2::new(x0 + w - 360.0, y - 8.0), Vec2::new(360.0, 21.0));
			let mut b = ui.new_child(egui::UiBuilder::new().max_rect(br).layout(egui::Layout::right_to_left(egui::Align::Center)));
			if small_button(&mut b, &p, "Select game", Some("switch"), 21.0, true, p.text).on_hover_text("Back to game selection").clicked() {
				self.save_settings();
				self.game = None;
				self.status.clear();
				self.shown_title.clear();
			}
			let one = if cl { pick_folder_with_files(&self.dir, "Save folder (or a file)") } else { None };
			if one.is_some() && self.changed() {
				self.dialog = Dialog::Info("There are unsaved changes — save them first or reopen the slot.".into());
			} else if let Some(f) = one.as_ref().map(|d| if d.is_dir() { d.join("user.dat") } else { d.clone() }).filter(|f| f.is_file()) {
				self.open_file(&f);
			} else if ch || one.is_some() {
				if let Some(d) = one {
					self.dir = d.display().to_string();
				}
				self.data = None;
				self.sel = None;
				self.rescan();
				self.save_settings();
			}
		}
		y += 20.0 + 35.0 + 8.0;
		let buttons = {
			let mut r = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_size(Pos2::new(x0, y), Vec2::new(w, 30.0))).layout(egui::Layout::right_to_left(egui::Align::Center)));
			r.spacing_mut().item_spacing.x = 10.0;
			if theme_button(&mut r, &p, 26.0).clicked() {
				self.pal = Pal::get(!self.pal.dark);
				apply_visuals(ctx, &self.pal);
				self.save_settings();
			}
			if small_button(&mut r, &p, "About", Some("info"), 26.0, true, p.text).clicked() {
				self.about = true;
			}
			if small_button(&mut r, &p, "Tips", Some("help"), 26.0, true, p.text).clicked() {
				self.tips = true;
			}
			r.min_rect().min.x
		};
		let tabs = self.tabs();
		let labels: Vec<&str> = tabs.iter().map(|t| t.1).collect();
		y += if tabs_fit(ui, &labels, x0 + 300.0 + 15.0, buttons) { 7.0 } else { 37.0 };
		let bottom = full.max.y - 57.0;
		let lw = 300.0;
		let list = Rect::from_min_max(Pos2::new(x0, y), Pos2::new(x0 + lw, bottom));
		ui.painter().rect(list, 5, Color32::TRANSPARENT, Stroke::new(1.0_f32, p.div), StrokeKind::Inside);
		let mut open = None;
		{
			let mut c = ui.new_child(egui::UiBuilder::new().max_rect(list.shrink(5.0)));
			let total = self.slots.len();
			let found = self.vis_slots().len();
			if slot_search(&mut c, &p, "slot_q", &mut self.slot_q, found, total) {
				self.scroll_sel = true;
			}
			let vis = self.vis_slots();
			let mut area = egui::ScrollArea::vertical().id_salt(("slots", self.g.dir)).auto_shrink([false, false]);
			if std::mem::take(&mut self.scroll_sel)
				&& let Some(k) = self.sel.and_then(|s| vis.iter().position(|&v| v == s)) {
					let row = 80.0 + c.spacing().item_spacing.y;
					let view = c.available_height();
					let cur = egui::scroll_area::State::load(c.ctx(), c.make_persistent_id(egui::Id::new(("slots", self.g.dir)))).map_or(0.0, |s| s.offset.y);
					let top = k as f32 * row;
					if top < cur || top + 80.0 > cur + view {
						area = area.vertical_scroll_offset(if top < cur { top } else { top + 80.0 - view });
					}
				}
			area.show_rows(&mut c, 80.0, vis.len(), |ui, range| {
				for i in range.map(|k| vis[k]) {
					let s = &self.slots[i];
					let (r, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 80.0), Sense::click());
					if self.sel == Some(i) {
						ui.painter().rect_filled(r, 5, p.sel);
					} else if resp.hovered() {
						ui.painter().rect_filled(r, 5, p.div2.gamma_multiply(0.6));
					}
					ui.painter().rect_stroke(r, 5, Stroke::new(1.0_f32, p.div), StrokeKind::Inside);
					ui.painter().text(Pos2::new(r.min.x + 10.0, r.min.y + 13.0), Align2::LEFT_CENTER, slot_label(&s.name), f_mono(12.0), p.muted);
					ui.painter().text(Pos2::new(r.max.x - 10.0, r.min.y + 10.0), Align2::RIGHT_CENTER, &s.when, f_body(10.0), p.muted);
					let w = r.width() - 20.0;
					paint_text_clipped(ui, Rect::from_min_size(Pos2::new(r.min.x + 10.0, r.min.y + 19.0), Vec2::new(w, 20.0)), &s.title, f_semi(14.0), p.text, Align2::LEFT_CENTER);
					paint_text_clipped(ui, Rect::from_min_size(Pos2::new(r.min.x + 10.0, r.min.y + 40.0), Vec2::new(w, 17.0)), &s.sub, f_body(12.5), p.text, Align2::LEFT_CENTER);
					let pt = if s.playtime.is_empty() { String::new() } else { format!("Play time {}", s.playtime) };
					paint_text_clipped(ui, Rect::from_min_size(Pos2::new(r.min.x + 10.0, r.min.y + 60.0), Vec2::new(w, 16.0)), &pt, f_body(11.5), p.muted, Align2::LEFT_CENTER);
					if resp.clicked() {
						open = Some(i);
					}
				}
			}).middle_scroll(&c);
			if self.slots.is_empty() {
				ui.painter().text(list.center(), Align2::CENTER_CENTER, "No saves found", f_body(13.0), p.muted);
			} else if vis.is_empty() {
				ui.painter().text(list.center(), Align2::CENTER_CENTER, "No slot with this number", f_body(13.0), p.muted);
			}
		}
		if let Some(i) = open {
			self.ask_open(i);
		}
		let right = Rect::from_min_max(Pos2::new(x0 + lw + 15.0, y), Pos2::new(x0 + w, bottom));
		if self.data.is_none() {
			let right = Rect::from_min_max(Pos2::new(right.min.x, right.min.y + 48.0), right.max);
			ui.painter().rect(right, 5, Color32::TRANSPARENT, Stroke::new(1.0_f32, p.div), StrokeKind::Inside);
			ui.painter().text(right.center(), Align2::CENTER_CENTER, "Select a slot on the left", f_body(14.0), p.muted);
		} else {
			let mut r = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_size(right.min, Vec2::new(right.width(), 38.0))));
			let mut k = tabs.iter().position(|t| t.0 == self.tab).unwrap_or(0);
			segmented(&mut r, &p, "tab", &labels, &mut k, None, 38.0, 5, f_body(15.0), &[]);
			self.tab = tabs[k].0;
			let body = Rect::from_min_max(Pos2::new(right.min.x, right.min.y + 48.0), right.max);
			ui.painter().rect(body, 5, Color32::TRANSPARENT, Stroke::new(1.0_f32, p.div), StrokeKind::Inside);
			let mut c = ui.new_child(egui::UiBuilder::new().max_rect(body.shrink2(Vec2::new(16.0, 10.0))));
			match self.tab {
				0 => self.general(&mut c, ctx),
				1 => self.lineup(&mut c, ctx),
				2 => self.inventory(&mut c, ctx),
				3 => self.monsters(&mut c, ctx),
				5 => self.fishing(&mut c, ctx),
				_ => self.achievements(&mut c, ctx),
			}
		}
		let br = Rect::from_min_max(Pos2::new(x0, bottom + 10.0), Pos2::new(x0 + w, full.max.y - 10.0));
		let mut r = ui.new_child(egui::UiBuilder::new().max_rect(br).layout(egui::Layout::right_to_left(egui::Align::Center)));
		r.spacing_mut().item_spacing.x = 10.0;
		let can = self.changed();
		if small_button(&mut r, &p, "Save to new slot", Some("file-plus"), 35.0, self.data.is_some(), p.text).on_hover_text("Writes the edited save to another slot (you choose the number); the open one stays as it was").clicked() {
			self.ask_slot();
		}
		if primary_button_icon(&mut r, &p, "Save to this slot", Some("save"), Vec2::new(220.0, 35.0), 5, f_semi(15.0), can).clicked() {
			let name = self.sel.map(|i| self.slots[i].name.clone()).unwrap_or_default();
			self.dialog = Dialog::Ask(format!("Write changes to {name}?\n\nThe previous slot is first copied to the «Backups» folder next to the program."), Act::Overwrite);
		}
		if can && small_button(&mut r, &p, "Discard changes", Some("undo"), 35.0, true, p.muted).clicked() {
			self.data = Some(self.orig.clone());
		}
		let sw = r.available_width();
		paint_text_clipped(&r, Rect::from_min_size(Pos2::new(br.min.x, br.center().y - 9.0), Vec2::new(sw - 10.0, 18.0)), &self.status, f_body(13.0), if self.status.starts_with('✖') { p.warn } else { p.muted }, Align2::LEFT_CENTER);
	}

	/// Character name by t_name number (Rixia as in the game).
	///
	/// Имя персонажа по номеру t_name (у Rixia — как в игре).
	fn chr_name(&self, c: u32) -> String {
		match c {
			62 => "Yin (Rixia)".into(),
			_ => self.names.get(&c).map(|n| n.0.clone()).unwrap_or_else(|| format!("#{c}")),
		}
	}

	/// Character card of the Party tab: portrait, name, caption; it can be dragged and clicked.
	/// The line-up is like the game's Party Lineup: in battle (up to 4) and the Guest/Extra seats, support, reserve (DB2, Horizon), can be added;
	/// dragging or two clicks swap the cards. Seats come from the marks after the list and the number of open seats (`save::seats`).
	/// Those the player can't choose in the game (away from the party, guests, those only walking along) are pale and can't be moved.
	///
	/// Карточка персонажа для «Отряда»: портрет, имя, подпись; тянется и щёлкается.
	/// Line-up — как Party Lineup игры: в бою (до 4) и места Guest/Extra, поддержка, запас (DB2, Horizon), можно добавить; перетаскивание
	/// или два щелчка — поменять местами. Места — по отметкам за списком и числу открытых мест (`save::seats`). Тех, кого игрок в игре
	/// сам не выбирает (сейчас не с группой, гости, только идущие с отрядом), карточки показывают бледными и не переставляют.
	fn lineup(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
		if zones_touched() {
			self.lsel = None;
			self.save_settings();
		}
		let g = self.g;
		let p = self.pal;
		let (entries, seats, open, have, unjoined) = {
			let d = self.data.as_ref().unwrap();
			let entries = save::lineup_entries(g, d);
			let open = save::lineup_open(g, d);
			let seats = save::seats(&entries, open);
			let have: Vec<u32> = g.cast.iter().copied().filter(|c| !entries.iter().any(|e| e.0 == *c) && (self.show_hidden || !g.cast_hidden.contains(c))).collect();
			let unjoined: Vec<u32> = save::candidates(g).iter().filter(|&&(_, k)| save::u32_at(d, save::chr_at(g, k)) == 0).map(|a| a.0).collect();
			(entries, seats, open, have, unjoined)
		};
		let on_place = |s: &save::Seat| matches!(s, save::Seat::Attack | save::Seat::Support);
		let rest_seats: Vec<save::Seat> = seats.iter().copied().filter(|s| s.movable() && !on_place(s)).collect();
		let list: Vec<u32> = entries.iter().zip(&seats).filter(|(_, s)| on_place(s)).chain(entries.iter().zip(&seats).filter(|(_, s)| s.movable() && !on_place(s))).map(|(e, _)| e.0).collect();
		let filled = list.len() - rest_seats.len();
		let places = if open.is_some() { filled } else { usize::MAX };
		let open_n = open.map_or(usize::MAX, |m| m.min(save::PLACES_MAX));
		let attack = places.min(db1::LINEUP_ACTIVE);
		let seat_at = |i: usize| if i < filled { if i < db1::LINEUP_ACTIVE { save::Seat::Attack } else { save::Seat::Support } } else { rest_seats[i - filled] };
		let horizon = g.dir == "Horizon";
		let extra_only = save::extra_only(g);
		let bare = save::no_record(g);
		let extra: Vec<u32> = entries.iter().zip(&seats).filter(|(_, s)| !s.movable()).map(|(e, _)| e.0).collect();
		let room = db1::LINEUP_MAX - (entries.len() - list.len());
		let at = |pos: LPos| match pos {
			LPos::Line(i) => list.get(i).copied(),
			LPos::Avail(j) => have.get(j).copied(),
			LPos::Extra(k) => extra.get(k).copied(),
		};
		if self.lsel.is_some_and(|s| at(s).is_none()) {
			self.lsel = None;
		}
		let faces: HashMap<u32, Option<egui::TextureHandle>> = entries.iter().map(|e| e.0).chain(have.iter().copied()).map(|c| (c, self.face(ctx, c))).collect();
		let dragging = egui::DragAndDrop::has_any_payload(ctx);
		let mut act: Option<(LPos, Result<LPos, u8>)> = None;
		let mut zone_act: Option<(LPos, Result<LPos, u8>)> = None;
		let slot_click = std::cell::Cell::new(None::<u8>);
		let extra_drop = std::cell::Cell::new(false);
		let armed = self.lsel.is_some() || dragging;
		let mut drag_from: Option<LPos> = None;
		let zone = |ui: &mut egui::Ui, key: &str, title: &str, add: &mut dyn FnMut(&mut egui::Ui)| -> egui::Response {
			let r = egui::Frame::new().fill(p.surface).corner_radius(5).inner_margin(egui::Margin::symmetric(14, 10)).show(ui, |ui| {
				ui.set_width(ui.available_width());
				let head = ui.horizontal(|ui| {
					let open = zone_arrow(ui, &p, key);
					ui.label(egui::RichText::new(title).font(f_semi(13.5)).color(p.text));
					ui.add_space(ui.available_width().max(0.0));
					open
				});
				zone_click(ui, key, head.response.rect);
				if !head.inner {
					return;
				}
				ui.add_space(4.0);
				ui.horizontal_wrapped(|ui| {
					ui.spacing_mut().item_spacing = Vec2::new(8.0, 8.0);
					add(ui)
				});
			});
			ui.add_space(8.0);
			ui.interact(r.response.rect, ui.id().with(("zone", title)), Sense::hover())
		};
		const BIG: CardSize = CardSize { size: Vec2::new(150.0, 128.0), face: 60.0 };
		const SMALL: CardSize = CardSize { size: Vec2::new(140.0, 100.0), face: 44.0 };
		let mut card_at = |this: &Self, ui: &mut egui::Ui, pos: LPos, c: u32, big: bool, tag: &str| {
			let cs = if big { BIG } else { SMALL };
			let name = this.chr_name(c);
			let selected = this.lsel == Some(pos);
			let hovered_drop = dragging && ui.rect_contains_pointer(Rect::from_min_size(ui.cursor().min, cs.size));
			let r = lineup_card(ui, &p, cs, faces.get(&c).and_then(|t| t.as_ref()), &card_name(&name, c, this.show_hidden), tag, selected, hovered_drop);
			if r.drag_started() || r.dragged() {
				drag_from = Some(pos);
			}
			if r.dnd_release_payload::<String>().is_some()
				&& let Some(from) = this.drag_src {
					act = Some((from, Ok(pos)));
				}
			if r.clicked() {
				act = Some((pos, Err(255)));
			}
		};
		ui.label(egui::RichText::new("Drag a card, or click two cards to swap them. Drag a card into “Can be added” to remove it from the party.").font(f_body(12.5)).color(p.muted));
		ui.add_space(6.0);
		egui::ScrollArea::vertical().id_salt("lineup").auto_shrink([false, false]).show(ui, |ui| {
			let tag = |c: u32, seat: save::Seat| match seat {
				save::Seat::Away => "not with the group now",
				save::Seat::Walk if horizon => "guest / Extra",
				save::Seat::Walk => "only walks with the party",
				save::Seat::Guest => "guest, AI-controlled",
				_ if c == 0 => "can't be removed",
				_ if unjoined.contains(&c) => "not in the story yet",
				save::Seat::Attack => "in party",
				save::Seat::Support => "support",
				save::Seat::Reserve => "reserve",
			};
			let closed_slot = |ui: &mut egui::Ui, size: Vec2, zone: u8, i: usize| {
				let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
				empty_slot(ui, &p, rect, true, armed);
				let hint = "place closed by the story — drag here, or select a card and click here: the place opens (the game may close it again at the next scene)";
				if ui.interact(rect, ui.id().with(("closed", zone, i)), Sense::click()).on_hover_text(hint).clicked() {
					slot_click.set(Some(zone));
				}
			};
			let open_slot = |ui: &mut egui::Ui, size: Vec2, zone: u8| {
				let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
				if resp.clicked() {
					slot_click.set(Some(zone));
				}
				empty_slot(ui, &p, rect, false, armed);
			};
			let z0 = zone(ui, "party", "In party", &mut |ui| {
				for i in 0..db1::LINEUP_ACTIVE {
					match list.get(i) {
						Some(&c) if i < attack => card_at(self, ui, LPos::Line(i), c, true, tag(c, save::Seat::Attack)),
						_ if open.is_none() || i < open_n => open_slot(ui, BIG.size, 0),
						_ => closed_slot(ui, BIG.size, 0, i),
					}
				}
				let n = extra.len().max(save::EXTRA_SLOTS);
				let step = BIG.size.x + 8.0;
				let w = n.min((((ui.max_rect().width() + 8.0) / step) as usize).max(1)) as f32 * step - 8.0 + 1.0;
				if ui.available_size_before_wrap().x < w {
					ui.end_row();
				}
				let gap = ui.available_size_before_wrap().x - w;
				if gap > 0.5 {
					ui.add_space(gap);
				}
				for k in 0..n {
					match extra.get(k) {
						Some(&c) => card_at(self, ui, LPos::Extra(k), c, true, tag(c, entries.iter().position(|e| e.0 == c).map_or(save::Seat::Guest, |i| seats[i]))),
						None => {
							let (rect, _) = ui.allocate_exact_size(BIG.size, Sense::hover());
							let lit = armed || dragging && ui.rect_contains_pointer(rect);
							ui.painter().rect_stroke(rect, 5, Stroke::new(if lit { 2.0_f32 } else { 1.0 }, if lit { p.accent } else { p.div }), StrokeKind::Inside);
							ui.painter().text(rect.center(), Align2::CENTER_CENTER, "Guest/Extra", f_body(12.0), p.muted);
							let hint = "Guest/Extra slot — for any character: drag a card here, or select one and click here";
							let resp = ui.interact(rect, ui.id().with(("extra", k)), Sense::click()).on_hover_text(hint);
							if resp.dnd_release_payload::<String>().is_some() {
								extra_drop.set(true);
							}
							if resp.clicked() {
								slot_click.set(Some(5));
							}
						}
					}
				}
			});
			let mut zones = vec![(0u8, z0)];
			let drop_slot = |ui: &mut egui::Ui, hint: &str, zone: u8| {
				let (rect, _) = ui.allocate_exact_size(SMALL.size, Sense::hover());
				empty_slot(ui, &p, rect, true, armed);
				if ui.interact(rect, ui.id().with(("slot_tip", hint)), Sense::click()).on_hover_text(hint).clicked() {
					slot_click.set(Some(zone));
				}
			};
			if open.is_none() && places > attack || open.is_some() && places.max(open_n) >= db1::LINEUP_ACTIVE {
				let z1 = zone(ui, "support", "Support", &mut |ui| {
					for (i, &c) in list.iter().enumerate().take(places).skip(attack) {
						card_at(self, ui, LPos::Line(i), c, false, tag(c, save::Seat::Support));
					}
					if open.is_some() {
						for i in places.max(db1::LINEUP_ACTIVE)..save::PLACES_MAX {
							if i < open_n {
								open_slot(ui, SMALL.size, 1);
							} else {
								closed_slot(ui, SMALL.size, 1, i);
							}
						}
					} else {
						drop_slot(ui, "drag here, or select a card and click here", 1);
					}
				});
				zones.push((1, z1));
			}
			if open.is_some() {
				let z3 = zone(ui, "reserve", "Reserve", &mut |ui| {
					for (i, &c) in list.iter().enumerate().skip(filled) {
						card_at(self, ui, LPos::Line(i), c, false, tag(c, seat_at(i)));
					}
					drop_slot(ui, "drag here, or select a card and click here", 3);
				});
				zones.push((3, z3));
			}
			let z2 = zone(ui, "avail", "Can be added", &mut |ui| {
				for (j, &c) in have.iter().enumerate() {
					let tg = if bare.contains(&c) {
						"⚠ guest, no record"
					} else if extra_only.contains(&c) {
						"Guest/Extra only"
					} else if g.guests.contains(&c) {
						"guest"
					} else if unjoined.contains(&c) {
						"not in the story yet"
					} else {
						"not in party"
					};
					card_at(self, ui, LPos::Avail(j), c, false, &format!("{tg}{}", if g.cast_hidden.contains(&c) { " ◆" } else { "" }));
				}
				drop_slot(ui, "remove from party", 2);
			});
			zones.push((2, z2));
			for (k, z) in &zones {
				if z.dnd_release_payload::<String>().is_some()
					&& let Some(from) = self.drag_src {
						zone_act = Some((from, Err(*k)));
					}
			}
		}).middle_scroll(ui);
		if let (None, true, Some(from)) = (act, extra_drop.get(), self.drag_src) {
			act = Some((from, Err(5)));
		}
		if act.is_none() {
			act = zone_act;
		}
		if let (None, Some(z), Some(s)) = (act, slot_click.get(), self.lsel) {
			act = Some((s, Err(z)));
		}
		if let Some(f) = drag_from {
			self.drag_src = Some(f);
		}
		if !dragging && drag_from.is_none() && act.is_none() {
			self.drag_src = None;
		}
		if let (Some(from), Some(pos)) = (self.drag_src, ctx.pointer_interact_pos())
			&& dragging
				&& let Some(c) = at(from) {
					let sub = match from {
						LPos::Line(i) if i < attack => "in party",
						LPos::Line(i) if i < places => "support",
						LPos::Line(_) => "reserve",
						LPos::Avail(_) => "not in party",
						LPos::Extra(_) => "guest / Extra",
					};
					lineup_ghost(ctx, &p, SMALL, pos, faces.get(&c).and_then(|t| t.as_ref()), &card_name(&self.chr_name(c), c, self.show_hidden), sub);
				}
		let Some((a, b)) = act else { return };
		ctx.request_repaint();
		let party = Party { list: &list, have: &have, extra: &extra, places };
		if let Some(done) = extra_act(g, self.data.as_mut().unwrap(), &party, a, b, self.lsel) {
			self.lsel = None;
			self.drag_src = None;
			let said = match done {
				ExtraAct::Done => None,
				ExtraAct::Walks(c) => Some(format!("{} is in an Extra slot: walks with the party, can't be put into battle (as in the game)", self.chr_name(c))),
				ExtraAct::Guest(c) => Some(format!("{} is a guest: acts on their own in battle, not in the game's Party Lineup", self.chr_name(c))),
				ExtraAct::OnlyThere(c) => Some(format!("✖ {}", format!("{} goes to Guest/Extra slots only (right side of “In party”)", self.chr_name(c)))),
				ExtraAct::Van => Some(format!("✖ {}", "Van is always in the party — he can't be removed")),
			};
			if let Some(s) = said {
				self.status = s;
			}
			return;
		}
		let mut new = list.clone();
		let mut new_places = places;
		let mut warn = None;
		match b {
			Err(255) => match self.lsel.take() {
				None => self.lsel = Some(a),
				Some(s) if s == a => {}
				Some(s) => warn = lineup_swap(&mut new, &have, s, a),
			},
			Ok(t) => warn = lineup_swap(&mut new, &have, a, t),
			Err(z) => warn = lineup_move(&mut new, &have, a, z, &mut new_places, room),
		}
		if let Some(w) = warn {
			self.status = format!("✖ {}", if w == VAN_STAYS { "Van is always in the party — he can't be removed" } else { w });
		}
		if b != Err(255) {
			self.lsel = None;
			self.drag_src = None;
		}
		if new != list || new_places != places {
			let added: Vec<(u32, usize, String)> = new
				.iter()
				.filter(|c| !entries.iter().any(|e| e.0 == **c) && unjoined.contains(c))
				.filter_map(|&c| save::candidates(g).iter().find(|a| a.0 == c).map(|a| (c, a.1, self.chr_name(c))))
				.collect();
			let full = save::merge_lineup(&entries, &seats, &new);
			let d = self.data.as_mut().unwrap();
			save::set_lineup(g, d, &full);
			if let Some(m) = open.and_then(|_| save::set_lineup_placed(g, d, new_places))
				&& Some(m) != open {
					self.status = format!("Open places: {m} — the game sets them by the story and may close them again at the next scene");
				}
			let lv = save::u32_at(d, save::chr_at(g, 0)).max(1);
			for (c, k, name) in added {
				save::join(g, d, c, k, lv);
				self.status = format!("{name} hasn't joined yet: set to level {lv}, same as Van, with the EXP and stats of that level; no weapon or crafts — check in game on a new slot");
			}
		}
	}

	/// Battle: area tabs at the top, the list with portraits on the left, the enemy card on the right: everything the game's
	/// journal shows on its two pages: portrait, Base Lv, HP, EXP, stats (for the selected difficulty), elements, sepith, items.
	/// The check mark writes the record with the level from the table (+50 in New Game+; a recorded level is never lowered), the
	/// "enemies recorded" counter and the achievements it reaches (the reward is claimed in the game).
	///
	/// «Сражения»: вкладки мест сверху, слева список с портретами, справа карточка врага — всё, что журнал игры показывает
	/// на двух страницах: портрет, Base Lv, HP, EXP, параметры (по выбранной сложности), стихии, сепит, предметы.
	/// Отметка ставит запись с уровнем из таблицы (в новой игре+ — +50; записанный не понижается), счётчик
	/// «записано врагов» и достижения, до которых дотянули (награду забирают в игре).
	fn monsters(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
		let g = self.g;
		let p = self.pal;
		let atlas = self.icons(ctx);
		let d = self.data.as_ref().unwrap();
		let mut groups: Vec<(u32, String)> = Vec::new();
		for m in &self.mons {
			if !groups.iter().any(|x| x.0 == m.group) {
				groups.push((m.group, m.group_name.clone()));
			}
		}
		if groups.is_empty() {
			return;
		}
		let mut set: Vec<(usize, bool)> = Vec::new();
		let total = self.mons.iter().filter(|m| !m.uncounted).count();
		let done = save::mons_logged_count(g, d, &self.mons) as usize;
		let title = format!("Logged {done} of {total} (EX not counted)");
		let need = text_w(ui, &title, f_semi(14.0)) + 40.0 + ["Clear all", "Log all"].iter().map(|t| small_button_w(ui, t)).sum::<f32>() + 300.0;
		let one = need <= ui.available_width();
		if !one {
			ui.label(egui::RichText::new(&title).font(f_semi(14.0)).color(p.text));
		}
		ui.horizontal(|ui| {
			if one {
				ui.label(egui::RichText::new(&title).font(f_semi(14.0)).color(p.text));
			}
			ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
				if small_button(ui, &p, "Clear all", None, 28.0, true, p.muted).clicked() {
					set.extend((0..self.mons.len()).map(|i| (i, false)));
				}
				if small_button(ui, &p, "Log all", None, 28.0, true, p.text).clicked() {
					set.extend((0..self.mons.len()).map(|i| (i, true)));
				}
				let own = save::difficulty(g, d).0.min(4);
				let names: Vec<String> = ["Very Easy", "Easy", "Normal", "Hard", "Nightmare"].iter().enumerate().map(|(k, n)| if k as u32 == own { format!("{} — this save", n) } else { n.to_string() }).collect();
				let mut k = self.mon_diff.unwrap_or(own) as usize;
				ui.add_space(4.0);
				if combo(ui, &p, "mdiff", &names, &mut k, 210.0, 28.0, 6, f_body(13.0)) {
					self.mon_diff = Some(k as u32);
				}
				ui.label(egui::RichText::new("Difficulty").font(f_body(13.0)).color(p.muted));
			});
		});
		ui.add_space(6.0);
		if self.mon_sel >= self.mons.len() {
			self.mon_sel = 0;
		}
		let h = ui.available_height();
		let lw = (ui.available_width() * 0.3).clamp(250.0, 340.0);
		let diff = self.mon_diff.unwrap_or_else(|| save::difficulty(g, d).0.min(4));
		let pics = &self.pics;
		let pic = |name: &str, side: f32| if name.is_empty() { None } else { pics.pack_sized(ctx, &format!("{}/ui/mons/{name}.webp", g.dir), side) };
		let sheet = pics.pack(ctx, &format!("{}/ui/battle.png", g.dir), egui::TextureOptions::LINEAR, premultiplied);
		let fit = |r: Rect, t: &egui::TextureHandle| {
			let sz = t.size_vec2() / ctx.pixels_per_point();
			Rect::from_center_size(r.center(), sz)
		};
		let levels = |m: &save::Mon, e: &save::Enemy| match save::mon_level(g, d, m.id) {
			Some(l) => {
				let b = if l > 0 && save::mon_logged(g, d, m.id) { l as u32 } else { e.level };
				(b, b + 2)
			}
			None => (e.level, e.level),
		};
		let enemies = &self.enemies;
		let mut sel = self.mon_sel;
		ui.horizontal_top(|ui| {
			ui.allocate_ui_with_layout(Vec2::new(lw, h), egui::Layout::top_down(egui::Align::Min), |ui| {
				egui::Frame::new().fill(p.surface).corner_radius(5).inner_margin(egui::Margin::same(8)).show(ui, |ui| {
					ui.set_min_size(Vec2::new(lw - 16.0, h - 16.0));
					const ROW: f32 = 46.0;
					let mut open = std::mem::take(&mut self.mon_open);
					egui::ScrollArea::vertical().id_salt("mlist").auto_shrink([false, false]).show(ui, |ui| {
						ui.spacing_mut().item_spacing.y = 4.0;
						for (gid, gname) in &groups {
							let idx: Vec<usize> = (0..self.mons.len()).filter(|&i| self.mons[i].group == *gid).collect();
							let counted: Vec<usize> = idx.iter().copied().filter(|&i| !self.mons[i].uncounted).collect();
							let counted = if counted.is_empty() { idx.clone() } else { counted };
							let done = counted.iter().filter(|&&i| save::mon_logged(g, d, self.mons[i].id)).count();
							let title = if gname.is_empty() { format!("#{gid}") } else { gname.clone() };
							let is_open = open.contains(gid);
							if folder_row(ui, &p, is_open, &title, done, counted.len()).clicked() {
								if !open.remove(gid) {
									open.insert(*gid);
								}
							}
							if !is_open {
								continue;
							}
							ui.spacing_mut().item_spacing.y = 0.0;
							for &i in &idx {
								let m = &self.mons[i];
								let e = enemies.get(&m.id);
								ui.horizontal(|ui| {
									ui.set_height(ROW);
									let on = save::mon_logged(g, d, m.id);
									let tip = if on { "Logged — click to remove from the log" } else { "Not in the log — click to log" };
									if tick(ui, if on { 2 } else { 0 }).on_hover_text(tip).clicked() {
										set.push((i, !on));
									}
									let (r, resp) = list_row(ui, &p, ROW - 4.0, sel == i);
									let x = r.left() + 4.0;
									let ir = Rect::from_min_size(Pos2::new(x, r.center().y - 19.0), Vec2::splat(38.0));
									match e.and_then(|e| pic(&e.pic, 38.0)) {
										Some(t) => {
											ui.painter().image(t.id(), fit(ir, &t), UV_ALL, Color32::WHITE);
										}
										None => {
											ui.painter().rect_filled(ir, 5, p.div);
										}
									}
									let tr_ = Rect::from_min_max(Pos2::new(x + 46.0, r.top()), Pos2::new(r.right() - 8.0, r.bottom()));
									paint_text_clipped(ui, tr_, &m.name, f_body(15.0), if on { p.text } else { p.muted }, Align2::LEFT_CENTER);
									if resp.clicked() {
										sel = i;
									}
								});
							}
							ui.spacing_mut().item_spacing.y = 4.0;
						}
					})
					.middle_scroll(ui);
					self.mon_open = open;
				});
			});
			ui.vertical(|ui| {
				egui::Frame::new().fill(p.surface).corner_radius(5).show(ui, |ui| {
					ui.set_min_size(Vec2::new(ui.available_width(), h));
					egui::ScrollArea::vertical().id_salt("mcard").auto_shrink([false, false]).max_height(h).show(ui, |ui| {
						let Some(m) = self.mons.get(sel) else { return };
						let on = save::mon_logged(g, d, m.id);
						let e = enemies.get(&m.id);
						let (base, x) = e.map_or((0, 0), |e| levels(m, e));
						let hr = Rect::from_min_size(ui.cursor().min, Vec2::new(ui.available_width(), 52.0));
						let top = egui::CornerRadius { nw: 5, ne: 5, sw: 0, se: 0 };
						ui.painter().rect_filled(hr, top, p.sel);
						if e.is_some_and(|e| e.boss) {
							let pink = Color32::from_rgb(170, 60, 110);
							let mut mesh = egui::Mesh::default();
							let l = hr.left() + hr.width() * 0.55;
							for (pt, c) in [(Pos2::new(l, hr.top()), Color32::TRANSPARENT), (Pos2::new(hr.right() - 8.0, hr.top()), pink), (Pos2::new(hr.right() - 8.0, hr.bottom()), pink), (Pos2::new(l, hr.bottom()), Color32::TRANSPARENT)] {
								mesh.colored_vertex(pt, c);
							}
							mesh.add_triangle(0, 1, 2);
							mesh.add_triangle(0, 2, 3);
							ui.painter().add(mesh);
							ui.painter().rect_filled(Rect::from_min_max(Pos2::new(hr.right() - 8.0, hr.top()), hr.max), egui::CornerRadius { nw: 0, ne: 5, sw: 0, se: 0 }, pink);
						}
						ui.scope_builder(egui::UiBuilder::new().max_rect(hr.shrink2(Vec2::new(12.0, 0.0))).layout(egui::Layout::left_to_right(egui::Align::Center)), |ui| {
							ui.set_min_size(hr.shrink2(Vec2::new(12.0, 0.0)).size());
							ui.add_space(4.0);
							ui.label(egui::RichText::new(&m.name).font(f_semi(24.0)).color(p.text));
							ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
								let lv = if !on { "?".to_string() } else if base > 0 { base.to_string() } else { "—".into() };
								ui.label(egui::RichText::new(lv).font(f_num(30.0)).color(p.text));
								ui.label(egui::RichText::new("Base Lv.").font(f_body(13.0)).color(p.muted));
							});
						});
						let Some(e) = e else {
							ui.add_space(12.0);
							ui.label(egui::RichText::new("  No enemy data in the game tables").font(f_body(14.0)).color(p.muted));
							return;
						};
						let n = save::enemy_nums(&self.btl, e, diff, x);
						egui::Frame::new().inner_margin(egui::Margin::same(16)).show(ui, |ui| {
							let portrait = pic(&e.pic, battle::portrait_side(ui.available_width()));
							battle::show(&battle::Card { e, n, on, p, items: &self.items, atlas: atlas.as_ref(), sheet: sheet.as_ref(), portrait }, ui, h);
						});
					})
					.middle_scroll(ui);
				});
			});
		});
		self.mon_sel = sel;
		if set.is_empty() {
			return;
		}
		let d = self.data.as_mut().unwrap();
		let logged_before = save::mons_logged_count(g, d, &self.mons);
		for (i, on) in set {
			let lv = match self.enemies.get(&self.mons[i].id) {
				Some(e) if e.level > 0 => e.level.min(u16::MAX as u32) as u16,
				_ => save::area_level(g, d, &self.mons, self.mons[i].group),
			};
			save::set_mon_logged(g, d, &self.mons[i], on, lv);
		}
		let before: Vec<u8> = self.achs.iter().map(|a| save::ach_state(g, d, a.id)).collect();
		save::sync_mons_achs(g, d, &self.mons, &self.achs, logged_before);
		let got = self.achs.iter().zip(&before).filter(|(a, b)| **b == 0 && save::ach_state(g, d, a.id) == 1).count();
		let n = save::mons_logged_count(g, d, &self.mons);
		self.status = if got > 0 { format!("Enemies logged: {n}; achievements completed: {got} — claim the rewards in game") } else { format!("Enemies logged: {n}") };
	}

	/// Achievements, like the game's Reward screen: tabs "In progress / Completed / Claimed", the section bar
	/// ("Handbook ... Reward"), rows: check box, name, reward icon and name with its count, a "counter / goal" bar;
	/// the condition of the selected one at the bottom. The enemy journal is on the Battle tab.
	///
	/// «Достижения» — как экран Reward игры: вкладки «В процессе / Выполнено / Забрано», полоса раздела
	/// («Handbook … Reward»), строки: квадрат-отметка, название, значок и название награды с числом, полоса
	/// «счётчик / цель»; внизу — условие выбранного. Журнал врагов — через «Сражения».
	fn achievements(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
		let g = self.g;
		let p = self.pal;
		let atlas = self.icons(ctx);
		let d = self.data.as_ref().unwrap();
		let mons_type = save::notes(g).mons_type;
		let linked = |kind: u32| kind == mons_type || save::fish_kind(g, kind);
		let state = |id: usize| match save::ach_state(g, d, id) {
			0 => 0usize,
			3 => 2,
			_ => 1,
		};
		let cell = |c: u32| atlas.as_ref().map(|t| (t.id(), atlas_uv(t, c)));
		let shown = |a: &save::Ach| !a.cat_name.is_empty() && a.cat_name != "None";
		let counts: Vec<usize> = (0..3).map(|k| self.achs.iter().filter(|a| shown(a) && state(a.id) == k).count()).collect();
		let labels = [format!("In Progress  {}", counts[0]), format!("Completed  {}", counts[1]), format!("Claimed  {}", counts[2])];
		let lr: Vec<&str> = labels.iter().map(String::as_str).collect();
		tabs_with_hint(ui, &p, "atabs", &lr, &mut self.ach_tab, "Box: complete / uncheck (right-click a completed one — reward claimed). Slider — condition counter. Rewards for “completed” are claimed in game.");
		ui.add_space(6.0);
		let tab = self.ach_tab.min(2);
		let mut cats: Vec<(u32, String)> = Vec::new();
		for a in self.achs.iter().filter(|a| shown(a) && state(a.id) == tab) {
			if !cats.iter().any(|c| c.0 == a.cat) {
				cats.push((a.cat, a.cat_name.clone()));
			}
		}
		cats.sort_by_key(|c| c.0);
		let mut new_state: Option<(usize, u8)> = None;
		let mut new_counter: Option<(u32, u32)> = None;
		let mut fold: Option<String> = None;
		let list_h = ui.available_height().max(100.0);
		egui::ScrollArea::vertical().id_salt(("achs", tab)).max_height(list_h).auto_shrink([false, false]).show(ui, |ui| {
			if cats.is_empty() {
				ui.label(egui::RichText::new("Nothing here.").font(f_body(13.0)).color(p.muted));
			}
			for (cid, cname) in &cats {
				let key = format!("ach:{}:{cid}", g.dir);
				let open = !self.collapsed.contains(&key);
				let idx: Vec<usize> = (0..self.achs.len()).filter(|&i| self.achs[i].cat == *cid && shown(&self.achs[i]) && state(self.achs[i].id) == tab).collect();
				if ach_head(ui, &p, open, cname, idx.len()) {
					fold = Some(key);
				}
				ui.add_space(6.0);
				if !open {
					continue;
				}
				for i in idx {
					let a = &self.achs[i];
					let st = state(a.id);
					let rewards: Vec<(Option<Cell>, String, u32)> = a
						.rewards
						.iter()
						.map(|&(id, n)| {
							self.items.iter().find(|it| it.id == id).map_or((None, format!("#{id}"), n), |it| {
								let c = it.icon.or(((310..=317).contains(&id)).then(|| save::cells::SEPITH + (id - 310) as u32));
								(c.and_then(cell), it.en.clone(), n)
							})
						})
						.collect();
					let tip = match st {
						0 if save::fish_kind(g, a.kind) => "completed on the Fishing tab",
						0 if a.kind == mons_type => "completed by logging enemies on the Battle tab",
						0 => "mark completed (claim the reward in game)",
						1 => "uncheck (right click — reward claimed)",
						_ => "back to Completed",
					};
					let reward_tip = |ui: &mut egui::Ui, j: usize| {
						if let Some(it) = a.rewards.get(j).and_then(|&(id, _)| self.items.iter().find(|it| it.id == id)) {
							item_tip(ui, &p, it, &atlas);
						}
					};
					let act = ach_row(ui, &p, &AchRow { id: egui::Id::new(("ach", a.id, tab)), done: st > 0, name: &a.name, rewards: &rewards, counter: save::ach_counter(g, d, a.kind).map(|c| (c, a.goal)), slider: !linked(a.kind) && st == 0, tip, check: None, reward_tip: Some(&reward_tip) });
					if act.clicked && !(st == 0 && linked(a.kind)) {
						new_state = Some((i, [1u8, 0, 1][st]));
					}
					if act.secondary && st == 1 {
						new_state = Some((i, 3));
					}
					if let Some(v) = act.counter {
						new_counter = Some((a.kind, v));
					}
					ui.add_space(5.0);
				}
				ui.add_space(8.0);
			}
		}).middle_scroll(ui);
		if let Some(key) = fold {
			if !self.collapsed.remove(&key) {
				self.collapsed.insert(key);
			}
			let mut v: Vec<&str> = self.collapsed.iter().filter(|k| k.starts_with("ach:")).map(String::as_str).collect();
			v.sort_unstable();
			let v = v.join(",");
			self.st.set("ach_folded", &v);
			self.save_settings();
		}
		let d = self.data.as_mut().unwrap();
		if let Some((kind, c)) = new_counter {
			save::set_ach_counter(g, d, kind, c);
			let mut got = 0;
			for a in self.achs.iter().filter(|a| a.kind == kind && c >= a.goal) {
				if save::ach_state(g, d, a.id) == 0 {
					save::set_ach_state(g, d, a.id, 1);
					got += 1;
				}
			}
			self.status = if got > 0 { format!("Condition counter: {c}; achievements completed: {got} — claim the rewards in game") } else { format!("Condition counter: {c}") };
		}
		if let Some((i, v)) = new_state {
			let a = &self.achs[i];
			save::set_ach_state(g, d, a.id, v);
			if v != 0 && let Some(c) = save::ach_counter(g, d, a.kind) && c < a.goal {
				save::set_ach_counter(g, d, a.kind, a.goal);
			}
			self.status = format!("“{}”: {}", a.name, ["not completed", "completed — claim the reward in game", "", "claimed"][v as usize]);
		}
	}

	fn inventory(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
		let g = self.g;
		let p = self.pal;
		let atlas = self.icons(ctx);
		let names: Vec<&str> = g.tabs.iter().copied().chain(["DLC"]).collect();
		let need: f32 = names.iter().map(|t| ui.fonts(|f| f.layout_no_wrap(t.to_string(), f_body(12.0), p.text).size().x) + 28.0).sum();
		let rows: Vec<&[&str]> = if need <= ui.available_width() { vec![&names[..]] } else { let (a, b) = names.split_at(names.len().div_ceil(2)); vec![a, b] };
		let mut start = 0;
		for (k, row) in rows.iter().enumerate() {
			let top = ui.max_rect().min + Vec2::new(0.0, k as f32 * 38.0);
			let mut r = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_size(top, Vec2::new(ui.max_rect().width(), 32.0))));
			let mut s = self.item_tab.checked_sub(start).filter(|&s| s < row.len()).unwrap_or(usize::MAX);
			if segmented(&mut r, &p, &format!("itab{k}"), row, &mut s, None, 32.0, 5, f_body(12.0), &[]) {
				self.item_tab = start + s;
			}
			start += row.len();
		}
		ui.add_space(42.0 + (rows.len() - 1) as f32 * 38.0);
		ui.horizontal(|ui| {
			search_box(ui, &p, "item_search", &mut self.search, "Search by name", 260.0, 28.0, p.surface);
			extra::watch(ui.ctx(), &mut self.search);
			ui.add_space(12.0);
			checkbox(ui, &p, &mut self.owned_only, "In inventory", 16.0, f_body(13.0));
		});
		ui.add_space(6.0);
		let dlc_tab = self.item_tab == g.tabs.len();
		let q = self.search.trim().to_lowercase();
		let d = self.data.as_mut().unwrap();
		if dlc_tab {
			let item_of: HashMap<usize, &save::Item> = self.items.iter().map(|it| (it.id, it)).collect();
			let contents = |ui: &mut egui::Ui, pack: &save::Dlc| {
				if pack.items.is_empty() {
					ui.label(&pack.en);
				}
				let total = pack.items.len();
				let cols = if total > 48 { 3 } else if total > 14 { 2 } else { 1 };
				let rows = total.div_ceil(cols);
				egui::Grid::new(("dlc_tip", pack.id)).num_columns(cols).spacing([18.0, 2.0]).show(ui, |ui| {
					for r in 0..rows {
						for c in 0..cols {
							let Some(&(id, n)) = pack.items.get(c * rows + r) else { continue };
							let it = item_of.get(&id);
							let icon = it.and_then(|it| it.icon).or(match id {
								310..=317 => Some(save::cells::SEPITH + (id - 310) as u32),
								_ if it.is_some_and(|it| it.cat == 12) => Some(49),
								_ => None,
							});
							ui.horizontal(|ui| {
								match icon {
									Some(c) => atlas_cell(ui, &atlas, Some(c), 20.0),
									None => {
										ui.add_space(20.0);
									}
								}
								ui.label(egui::RichText::new(format!("{} ×{n}", it.map_or("?", |it| it.en.as_str()))).font(f_body(13.5)));
							});
						}
						ui.end_row();
					}
				});
			};
			let cols = ((ui.available_width() / 300.0).floor() as usize).max(1);
			let cell_w = ui.available_width() / cols as f32;
			let packs: Vec<u32> = self
				.dlcs
				.iter()
				.filter(|pk| q.is_empty() || pk.en.to_lowercase().contains(&q) || pk.ru.to_lowercase().contains(&q))
				.filter(|pk| !self.owned_only || save::dlc_received(g, d, pk.id, &pk.items))
				.map(|pk| pk.id)
				.collect();
			ui.horizontal(|ui| {
				ui.label(egui::RichText::new("Set value:").font(f_body(13.0)).color(p.muted));
				for n in [0u32, 1] {
					if small_button(ui, &p, &format!("All “{n}”"), None, 26.0, !packs.is_empty(), p.text).clicked() {
						for &id in &packs {
							if let Some(pk) = self.dlcs.iter().find(|pk| pk.id == id) {
								save::set_dlc(g, d, id, &pk.items, n == 1);
							}
						}
					}
				}
			});
			ui.add_space(6.0);
			egui::ScrollArea::vertical().id_salt(("dlc", g.dir)).auto_shrink([false, false]).show(ui, |ui| {
				for row in packs.chunks(cols) {
					ui.horizontal(|ui| {
						for &id in row {
							let Some(pack) = self.dlcs.iter().find(|pk| pk.id == id) else { continue };
							let (rect, _) = ui.allocate_exact_size(Vec2::new(cell_w - 8.0, 30.0), Sense::hover());
							ui.painter().rect_filled(rect, 5, if p.dark { p.surface } else { Color32::from_black_alpha(14) });
							{
								let ir = Rect::from_min_size(Pos2::new(rect.min.x + 6.0, rect.center().y - 12.0), Vec2::splat(24.0));
								if let Some(t) = &atlas {
									ui.painter().image(t.id(), ir, atlas_uv(t, 6), Color32::WHITE);
								}
								let field = Rect::from_min_max(Pos2::new(rect.max.x - 46.0, rect.min.y), rect.max).shrink(1.0);
								let nr = Rect::from_min_max(Pos2::new(ir.max.x + 8.0, rect.min.y), Pos2::new(field.min.x - 8.0, rect.max.y));
								let mut nc = ui.new_child(egui::UiBuilder::new().max_rect(nr).layout(egui::Layout::left_to_right(egui::Align::Center)));
								let r = nc.add(egui::Label::new(egui::RichText::new(&pack.en).font(f_body(13.5)).color(p.text)).truncate().sense(Sense::click()));
								click_tip(&nc, &r, ("pack", id), |ui| contents(ui, pack));
								let mut n = u32::from(save::dlc_received(g, d, id, &pack.items));
								let mut fc = ui.new_child(egui::UiBuilder::new().max_rect(field));
								{
									fc.style_mut().visuals.selection.stroke = Stroke::NONE;
									let v = &mut fc.style_mut().visuals.widgets;
									for w in [&mut v.inactive, &mut v.hovered, &mut v.active, &mut v.open] {
										w.bg_stroke = Stroke::NONE;
										w.corner_radius = egui::CornerRadius { nw: 0, sw: 0, ne: 5, se: 5 };
										w.expansion = 0.0;
									}
								}
								if fc.add_sized(field.size(), egui::DragValue::new(&mut n).clamp_existing_to_range(false).range(0..=1).speed(0.0)).on_hover_cursor(egui::CursorIcon::Text).on_hover_text("1 — set received: its items are put into the inventory (even without the DLC); 0 — not received, its items are removed").changed() {
									save::set_dlc(g, d, id, &pack.items, n == 1);
								}
								ui.painter().line_segment([Pos2::new(field.min.x, rect.min.y), Pos2::new(field.min.x, rect.max.y)], Stroke::new(1.0_f32, p.div));
								ui.painter().rect_stroke(rect, 5, Stroke::new(1.0_f32, p.div), StrokeKind::Inside);
							}
						}
					});
				}
				ui.add_space(10.0);
				ui.label(egui::RichText::new("«1» on a set puts its items into the inventory (costumes go to the «Key» tab), «0» removes them. The DLC doesn't need to be owned.").font(f_body(13.0)).color(p.muted));
			}).middle_scroll(ui);
			return;
		}
		let shown = |it: &save::Item, d: &[u8]| it.id <= g.item_max_id && (q.is_empty() || it.en.to_lowercase().contains(&q) || it.ru.to_lowercase().contains(&q)) && (!self.owned_only || save::item_count(g, d, it.id) > 0);
		let icon_of = |it: &save::Item| it.icon.or(if it.cat == 12 { Some(49) } else { None });
		let tab = self.item_tab;
		let weapons = g.tabs[tab] == "Weapons";
		let rank = |kind: u8| match self.kinds.get(&kind).map(|s| s.as_str()) {
			Some("Recipes") => -2,
			Some("Event Items") if g.dir == "Daybreak-1" => -1,
			_ => kind as i32,
		};
		type Group<'a> = (String, String, Option<u32>, Vec<&'a save::Item>, i32);
		let mut groups: Vec<Group> = Vec::new();
		let mut list: Vec<&save::Item> = self.items.iter().filter(|it| save::item_tab(g, it) == Some(tab) && shown(it, d) && (self.show_service || !it.service())).collect();
		if weapons {
			list.sort_by_key(|it| it.id);
		}
		for it in list {
			let (key, title, icon, place) = if weapons && it.cat == 12 {
				let who = self.names.get(&it.owner).map(|n| n.0.clone()).unwrap_or_else(|| format!("#{}", it.owner));
				(format!("{}:w{}", g.dir, it.owner), who, icon_of(it), 0)
			} else if weapons {
				(format!("{}:sub", g.dir), "Sub Parts".to_string(), Some(21), 1)
			} else {
				let title = self.kinds.get(&it.kind).cloned().unwrap_or_else(|| format!("Kind {}", it.kind));
				(format!("{}:{}", g.dir, it.kind), title, None, rank(it.kind))
			};
			match groups.iter_mut().find(|gr| gr.0 == key) {
				Some(gr) => gr.3.push(it),
				None => groups.push((key, title, icon, vec![it], place)),
			}
		}
		groups.sort_by_key(|gr| gr.4);
		let set_all = set_all_buttons(ui, &p, if g.tabs[tab] == "Key" { &[0, 1] } else { &[0, 1, ALL_MAX] }, !groups.is_empty());
		if let Some(n) = set_all {
			for gr in &groups {
				for it in &gr.3 {
					let v = set_all_value(n, save::item_limit(g, it), save::item_count(g, d, it.id));
					save::set_item_count(g, d, it.id, v);
				}
			}
		}
		ui.add_space(6.0);
		let cols = ((ui.available_width() / 170.0).floor() as usize).clamp(1, 6);
		let cell_w = ui.available_width() / cols as f32;
		let item = |ui: &mut egui::Ui, d: &mut Vec<u8>, it: &save::Item| {
			let (rect, _) = ui.allocate_exact_size(Vec2::new(cell_w - 8.0, 30.0), Sense::hover());
			let fill = if p.dark { p.surface } else { Color32::from_black_alpha(14) };
			ui.painter().rect_filled(rect, 5, fill);
			let field = Rect::from_min_max(Pos2::new(rect.max.x - 46.0, rect.min.y), rect.max).shrink(1.0);
			let mut n = save::item_count(g, d, it.id);
			let mut fc = ui.new_child(egui::UiBuilder::new().max_rect(field));
			{
				fc.style_mut().visuals.selection.stroke = Stroke::NONE;
				let v = &mut fc.style_mut().visuals.widgets;
				for w in [&mut v.inactive, &mut v.hovered, &mut v.active, &mut v.open] {
					w.bg_stroke = Stroke::NONE;
					w.corner_radius = egui::CornerRadius { nw: 0, sw: 0, ne: 5, se: 5 };
					w.expansion = 0.0;
				}
			}
			if fc.add_sized(field.size(), egui::DragValue::new(&mut n).clamp_existing_to_range(false).range(0..=save::item_limit(g, it)).speed(0.0)).on_hover_cursor(egui::CursorIcon::Text).changed() {
				save::set_item_count(g, d, it.id, n);
			}
			ui.painter().line_segment([Pos2::new(field.min.x, rect.min.y), Pos2::new(field.min.x, rect.max.y)], Stroke::new(1.0_f32, p.div));
			ui.painter().rect_stroke(rect, 5, Stroke::new(1.0_f32, p.div), StrokeKind::Inside);
			let inner = rect.shrink2(Vec2::new(6.0, 0.0));
			let icon_r = Rect::from_min_size(Pos2::new(inner.min.x, inner.center().y - 12.0), Vec2::splat(24.0));
			if let (Some(t), Some(cell)) = (&atlas, icon_of(it)) {
				egui::Image::new(t).uv(atlas_uv(t, cell)).paint_at(ui, icon_r);
			}
			let name_r = Rect::from_min_max(Pos2::new(icon_r.max.x + 8.0, inner.min.y), Pos2::new(field.min.x - 8.0, inner.max.y));
			let mut nc = ui.new_child(egui::UiBuilder::new().max_rect(name_r).layout(egui::Layout::left_to_right(egui::Align::Center)));
			let r = nc.add(egui::Label::new(egui::RichText::new(&it.en).font(f_num(13.5)).color(p.text)).truncate().sense(Sense::click()));
			click_tip(&nc, &r, ("item", it.id), |ui| item_tip(ui, &p, it, &atlas));
		};
		let headers = groups.len() > 1;
		egui::ScrollArea::vertical().id_salt(("items", self.item_tab, g.dir)).auto_shrink([false, false]).show(ui, |ui| {
			for (key, title, gicon, its, _) in &groups {
				let open = !self.collapsed.contains(key);
				if headers {
					ui.add_space(4.0);
					ui.horizontal(|ui| {
						if gicon.is_some() {
							atlas_cell(ui, &atlas, *gicon, 22.0);
						}
						let r = section_head(ui, &p, open, title, its.len());
						if r.clicked() {
							if open {
								self.collapsed.insert(key.clone());
							} else {
								self.collapsed.remove(key);
							}
						}
					});
				}
				if open {
					let gap = ui.spacing().item_spacing;
					ui.spacing_mut().item_spacing = Vec2::new(8.0, 4.0);
					for row in its.chunks(cols) {
						ui.horizontal(|ui| {
							for it in row {
								item(ui, d, it);
							}
						});
					}
					ui.spacing_mut().item_spacing = gap;
				}
			}
		}).middle_scroll(ui);
		if groups.is_empty() {
			ui.label(egui::RichText::new(if self.owned_only { "Nothing in this section (uncheck “In inventory” to add items)" } else { "Nothing found" }).font(f_body(13.0)).color(p.muted));
		}
	}
}

/// Item bonuses from t_item: "ARES +75, SPD +16, MOV +8".
///
/// Прибавки предмета из t_item: «ARES +75, SPD +16, MOV +8».
fn stats_line(stats: &[i32; 16]) -> String {
	save::ITEM_STATS.iter().zip(stats).filter(|(_, v)| **v != 0).map(|((n, _), v)| format!("{n} {}{}", if *v > 0 { "+" } else { "−" }, v.abs())).collect::<Vec<_>>().join(", ")
}

/// Item tooltip: name, the game's (English) description, bonuses.
///
/// Подсказка предмета: название, описание игры (английское), прибавки.
fn item_tip(ui: &mut egui::Ui, p: &Pal, it: &save::Item, atlas: &Option<egui::TextureHandle>) {
	ui.set_max_width(380.0);
	ui.label(egui::RichText::new(&it.en).font(f_semi(13.5)).color(p.text));
	for line in it.desc_en.trim().lines() {
		ui.horizontal_wrapped(|ui| {
			ui.spacing_mut().item_spacing.x = 0.0;
			let mut rest = line;
			while !rest.is_empty() {
				let (text, icon, tail) = match rest.find("<I").and_then(|a| rest[a..].find('>').map(|b| (a, a + b))) {
					Some((a, b)) => (&rest[..a], rest[a + 2..b].parse::<u32>().ok(), &rest[b + 1..]),
					None => (rest, None, ""),
				};
				if !text.is_empty() {
					ui.label(egui::RichText::new(text).font(f_body(12.5)).color(p.text));
				}
				if icon.is_some() {
					atlas_cell(ui, atlas, icon, 16.0);
				}
				rest = tail;
			}
		});
	}
	let st = stats_line(&it.stats);
	let flat: String = it.desc_en.chars().filter(|c| !c.is_whitespace()).collect();
	let in_desc = st.split(", ").all(|s| flat.contains(&s.replace(' ', "")));
	if !st.is_empty() && !in_desc {
		ui.label(egui::RichText::new(st).font(f_semi(12.5)).color(p.text));
	}
}

impl eframe::App for App {
	fn update(&mut self, ctx: &egui::Context, _f: &mut eframe::Frame) {
		relive(&mut self.status, &mut self.status_live);
		fit_min_size(ctx, [960.0, 560.0]);
		theme_frame(ctx, &mut self.pal);
		let p = self.pal;
		let slot = self.sel.and_then(|i| self.slots.get(i)).filter(|_| self.data.is_some()).map_or(String::new(), |s| format!(" — {}", s.name));
		let t = match self.game {
			Some(i) => format!("{} — {}{slot}", title(), GAMES[i].1),
			None => title().into(),
		};
		if t != self.shown_title {
			ctx.send_viewport_cmd(egui::ViewportCommand::Title(t.clone()));
			self.shown_title = t;
		}
		self.global_input(ctx);
		data_warning(ctx, &p);
		egui::CentralPanel::default().frame(egui::Frame::new().fill(p.bg)).show(ctx, |ui| if self.game.is_some() { self.ui(ui, ctx) } else { self.picker(ui, ctx) });
		self.windows(ctx);
		if let Some(s) = self.slot_pick.as_mut()
			&& let Some(r) = slot_pick_window(ctx, &p, s, "The previous save is first copied to the «Backups» folder next to the program.")
		{
			self.slot_pick = None;
			if let Some(n) = r {
				self.save_to(n);
			}
		}
		match show_dialog(ctx, &p, "Save Editor", &mut self.dialog) {
			Some(Act::Overwrite) => self.overwrite(),
			Some(Act::Close) => {
				self.allow_close = true;
				ctx.send_viewport_cmd(egui::ViewportCommand::Close);
			}
			Some(Act::Open(i)) => self.open(i),
			None => {}
		}
	}
	fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
		self.save_settings();
	}
}

/// Window icon (the same as the exe's: icons/calvard_save.ico, drawn from icons/calvard_save.svg).
///
/// Значок окна (тот же, что у exe: icons/calvard_save.ico, нарисован по icons/calvard_save.svg).
fn editor_icon() -> egui::IconData {
	match image::load_from_memory(include_bytes!("icons/calvard_save.png")) {
		Ok(im) => {
			let im = im.to_rgba8();
			egui::IconData { width: im.width(), height: im.height(), rgba: im.into_raw() }
		}
		Err(_) => window_icon(),
	}
}

/// Key made of the game's caption: "Casino Tokens" -> casino_tokens.
///
/// Ключ из подписи игры: «Casino Tokens» → casino_tokens.
fn cli_slug(s: &str) -> String {
	let mut o = String::new();
	for c in s.to_lowercase().chars() {
		if c.is_alphanumeric() {
			o.push(c);
		} else if !o.ends_with('_') {
			o.push('_');
		}
	}
	o.trim_matches('_').to_string()
}

/// The game by the size of the data: 0: Daybreak, 1: Daybreak II, 2: Horizon (the window's numbers).
///
/// Игра по размеру данных: 0 — Daybreak, 1 — Daybreak II, 2 — Horizon (как номера окна).
fn cli_game_of(d: &[u8]) -> usize {
	match d.len() {
		x if x == save::db2::SIZE => 1,
		x if x == save::hz::SIZE => 2,
		_ => 0,
	}
}

fn cli_title(t: &str) -> Option<usize> {
	match t.to_lowercase().replace(['-', ' ', '_'], "").as_str() {
		"daybreak" | "daybreak1" | "db1" | "kuro" | "kuro1" => Some(0),
		"daybreak2" | "daybreakii" | "db2" | "kuro2" => Some(1),
		"horizon" | "hz" | "kai" => Some(2),
		_ => None,
	}
}

/// The window's fields by tab: General (notebook), Party, Items (with DLC), Battle (enemy journal), Achievements, Fishing.
///
/// Поля окна по вкладкам: General (блокнот), Party, Items (с DLC), Battle (журнал врагов), Achievements, Fishing.
fn cli_fields(game: usize, d0: &[u8]) -> Vec<save_cli::Field> {
	use save_cli::{Field, hms, join, list_u32, num, parse_hms, pick, yes, yn};
	use std::rc::Rc;
	let g = profile(game);
	let items = save::items(save::table(g.items_tsv));
	let names = save::names(save::table(g.names_tsv));
	let mons = Rc::new(save::mons(save::table(save::notes(g).mons_tsv)));
	let key = save::notes(g).mons_tsv.trim_end_matches("_mons.tsv");
	let enemies = Rc::new(save::enemies(save::table(&format!("{key}_enemy.tsv"))));
	let achs = Rc::new(save::achs(save::table(save::notes(g).ach_tsv)));
	let dlcs = save::dlcs(save::table(g.dlc_tsv));
	let chr = |c: u32| names.get(&c).map(|n| n.0.clone()).filter(|n| !n.is_empty()).unwrap_or_else(|| format!("#{c}"));
	let mut v = Vec::new();
	const GEN: &str = "General";
	v.push(Field::ro(GEN, "rank", "Office rank (by SP)", move |d| save::office_rank(g, save::total_sp(g, d)).to_string()));
	v.push(Field::rw(GEN, "sp", "SP (the game adds it up from completed quests; can be changed only if there are completed quests)", move |d| save::total_sp(g, d).to_string(), move |d, s| {
		if !save::any_quest_done(g, d) {
			return Err("no completed quests — the window doesn't let you change SP".into());
		}
		let top = g.ranks.last().map_or(9_999, |r| r.1).max(save::total_sp(g, d));
		save::set_total_sp(g, d, num(s, 0, top as u64)? as u32);
		Ok(())
	}));
	for (label, at) in [("Mira", Some(g.mira)), (g.token_name, g.s_token), ("Casino Tokens", g.casino)] {
		if let Some(o) = at {
			v.push(Field::rw(GEN, cli_slug(label), format!("{label} (0…9999999)"), move |d| save::u32_at(d, o).to_string(), move |d, s| {
				save::set_u32(d, o, num(s, 0, 9_999_999)? as u32);
				Ok(())
			}));
		}
	}
	const CMD: [(u32, &str); 5] = [(0, "Very Easy"), (1, "Easy"), (2, "Normal"), (3, "Hard"), (4, "Nightmare")];
	const FLD: [(u32, &str); 3] = [(1, "Easy"), (2, "Normal"), (3, "Hard")];
	v.push(Field::rw(GEN, "difficulty.command", "Command Battle (Very Easy, Easy, Normal, Hard, Nightmare)", move |d| CMD.get(save::difficulty(g, d).0 as usize).map_or("?", |x| x.1).to_string(), move |d, s| {
		let (_, f) = save::difficulty(g, d);
		save::set_difficulty(g, d, pick(s, &CMD)?, f);
		Ok(())
	}));
	v.push(Field::rw(GEN, "difficulty.field", "Field Battle (Easy, Normal, Hard)", move |d| field_battle(save::difficulty(g, d).1).to_string(), move |d, s| {
		let (c, _) = save::difficulty(g, d);
		save::set_difficulty(g, d, c, pick(s, &FLD)?);
		Ok(())
	}));
	v.push(Field::rw(GEN, "ng_plus", "New Game+ (1 / 0)", move |d| yn(save::ng_plus(d)), move |d, s| {
		save::set_ng_plus(d, yes(s)?);
		Ok(())
	}));
	v.push(Field::rw(GEN, "playtime", "Time, H:MM:SS (up to 9999:59:59)", move |d| hms(save::playtime(g, d).max(0.0) as u64), move |d, s| {
		let t = save::playtime(g, d);
		save::set_playtime(g, d, parse_hms(s, 9_999)? as f64 + t.fract());
		Ok(())
	}));
	for (k, nm) in SEPITH.iter().enumerate() {
		let o = g.sepith + 4 * k;
		v.push(Field::rw(GEN, if k < 7 { format!("sepith.{}", cli_slug(nm)) } else { "sepith.mass".into() }, format!("{nm} (0…99999)"), move |d| save::u32_at(d, o).to_string(), move |d, s| {
			save::set_u32(d, o, num(s, 0, 99_999)? as u32);
			Ok(())
		}));
	}
	for (i, nm) in ["Law", "Gray", "Chaos"].iter().enumerate() {
		v.push(Field::ro(GEN, format!("lgc.{}.level", cli_slug(nm)), format!("{nm}: LV"), move |d| save::lgc_level(g, i, save::lgc(g, d, i)).0.to_string()));
		v.push(Field::rw(GEN, format!("lgc.{}", cli_slug(nm)), format!("{nm}: gauge points (Lv3 is the Holo Core Mare form, as in the game)"), move |d| save::lgc(g, d, i).to_string(), move |d, s| {
			let limit = g.lgc_steps[i].last().copied().unwrap_or(99_999_999).max(save::lgc(g, d, i));
			save::set_lgc(g, d, i, num(s, 0, limit as u64)? as u32);
			save::give_mare_form(g, d, i);
			Ok(())
		}));
	}
	const PARTY: &str = "Party";
	let addable: Vec<String> = g.cast.iter().map(|&c| format!("{c} {}{}", chr(c), if save::no_record(g).contains(&c) { " (⚠ no record in the save, the game may crash)" } else { "" })).collect();
	fn movable(g: &'static save::Profile, d: &[u8]) -> (Vec<(u32, u32)>, Vec<save::Seat>, Vec<u32>) {
		let entries = save::lineup_entries(g, d);
		let seats = save::seats(&entries, save::lineup_open(g, d));
		let on = |s: &save::Seat| matches!(s, save::Seat::Attack | save::Seat::Support);
		let list = entries.iter().zip(&seats).filter(|(_, s)| on(s)).chain(entries.iter().zip(&seats).filter(|(_, s)| s.movable() && !on(s))).map(|(e, _)| e.0).collect();
		(entries, seats, list)
	}
	fn placed(seats: &[save::Seat]) -> usize {
		seats.iter().filter(|s| matches!(s, save::Seat::Attack | save::Seat::Support)).count()
	}
	v.push(Field::rw(
		PARTY,
		"lineup",
		format!("party in order — everyone except those in the Guest/Extra seats (lineup.extra), comma-separated numbers (the first {} are in battle, then support; lineup.places — how many of the first ones have seats, the rest are in reserve; those with seats stop being “away from the party”; seats — lineup.seats); Van (0) is always there; can be added: {}", save::db1::LINEUP_ACTIVE, addable.join(", ")),
		move |d| join(&movable(g, d).2),
		move |d, s| {
			let ids = list_u32(s)?;
			let (entries, seats, cur) = movable(g, d);
			if !ids.contains(&0) {
				return Err(VAN_STAYS.into());
			}
			let room = save::db1::LINEUP_MAX - (entries.len() - cur.len());
			if ids.len() > room {
				return Err(format!("no more than {room}"));
			}
			for (k, &c) in ids.iter().enumerate() {
				if ids[..k].contains(&c) {
					return Err(format!("{c} is listed twice"));
				}
				if let Some(seat) = entries.iter().zip(&seats).find(|(e, s)| e.0 == c && !s.movable()).map(|(_, s)| *s) {
					return Err(format!("{c} — {}: in a Guest/Extra seat; remove them from it first (lineup.extra)", seat_word(seat)));
				}
				if !cur.contains(&c) && !g.cast.contains(&c) {
					return Err(format!("{c} — the window doesn't let you add this character"));
				}
				if save::extra_only(g).contains(&c) {
					return Err(format!("{c} — only for the Guest/Extra seats (lineup.extra), as in the window"));
				}
			}
			let unjoined: Vec<(u32, usize)> = save::candidates(g).into_iter().filter(|&(c, k)| !entries.iter().any(|e| e.0 == c) && ids.contains(&c) && save::u32_at(d, save::chr_at(g, k)) == 0).collect();
			let full = save::merge_lineup(&entries, &seats, &ids);
			save::set_lineup(g, d, &full);
			save::set_lineup_placed(g, d, placed(&seats).min(ids.len()));
			let lv = save::u32_at(d, save::chr_at(g, 0)).max(1);
			for (c, k) in unjoined {
				save::join(g, d, c, k, lv);
			}
			Ok(())
		},
	));
	v.push(Field::ro(PARTY, "lineup.seats", "the whole party list as in the game's menu (Party Lineup): number:seat", move |d| {
		let entries = save::lineup_entries(g, d);
		let seats = save::seats(&entries, save::lineup_open(g, d));
		entries.iter().zip(&seats).map(|(e, s)| format!("{}:{}", e.0, seat_word(*s))).collect::<Vec<_>>().join(", ")
	}));
	v.push(Field::rw(
		PARTY,
		"lineup.places",
		"how many of the first ones in lineup have seats (DB2, Horizon; 1–8: up to four in battle, then support; they stop being “away from the party”, as many seats as needed are opened); empty — DB1, everyone has a seat",
		move |d| if g.party_sel.is_some() { placed(&movable(g, d).1).to_string() } else { String::new() },
		move |d, s| {
			if g.party_sel.is_none() {
				return Err("Daybreak has no seat limit — everyone has a seat".into());
			}
			let n = num(s, 1, save::PLACES_MAX as u64)? as usize;
			let (entries, seats, list) = movable(g, d);
			save::set_lineup(g, d, &save::merge_lineup(&entries, &seats, &list));
			save::set_lineup_placed(g, d, n);
			Ok(())
		},
	));
	fn on_extra(g: &'static save::Profile, d: &[u8]) -> Vec<u32> {
		let entries = save::lineup_entries(g, d);
		let seats = save::seats(&entries, save::lineup_open(g, d));
		entries.iter().zip(&seats).filter(|(_, s)| !s.movable()).map(|(e, _)| e.0).collect()
	}
	v.push(Field::rw(
		PARTY,
		"lineup.extra",
		"Guest/Extra seats: guests and those who only walk along with the party, comma-separated numbers; empty — remove; anyone from lineup's “can be added” or from the party can be placed, except Van (0)",
		move |d| join(&on_extra(g, d)),
		move |d, s| {
			let want = if s.trim() == "-" { Vec::new() } else { list_u32(s)? };
			let now = on_extra(g, d);
			let all = save::lineup(g, d);
			for (k, &c) in want.iter().enumerate() {
				if want[..k].contains(&c) {
					return Err(format!("{c} is listed twice"));
				}
				if c == 0 {
					return Err(VAN_STAYS.into());
				}
				if !all.contains(&c) && !g.cast.contains(&c) {
					return Err(format!("{c} — the window doesn't let you add this character"));
				}
			}
			if all.len() + want.iter().filter(|c| !all.contains(c)).count() > save::db1::LINEUP_MAX + now.iter().filter(|c| !want.contains(c)).count() {
				return Err(format!("the party has no more than {} places", save::db1::LINEUP_MAX));
			}
			let left: Vec<u32> = all.into_iter().filter(|c| !now.contains(c) || want.contains(c)).collect();
			save::set_lineup(g, d, &left);
			for &c in want.iter().filter(|c| !now.contains(c)) {
				let (_, seats, list) = movable(g, d);
				let extra = on_extra(g, d);
				let party = Party { list: &list, have: &[c], extra: &extra, places: if g.party_sel.is_some() { placed(&seats) } else { usize::MAX } };
				let from = list.iter().position(|&x| x == c).map_or(LPos::Avail(0), LPos::Line);
				extra_act(g, d, &party, from, Err(5), None);
			}
			Ok(())
		},
	));
	v.push(Field::ro(PARTY, "lineup.open", "how many seats are open (the game's field before the party list, DB2 and Horizon; the game sets it by the story); empty — DB1", move |d| save::lineup_open(g, d).map(|n| n.to_string()).unwrap_or_default()));
	for &(c, k) in g.addable {
		v.push(Field::ro(PARTY, format!("char.{c}.level"), format!("{}: LV (0 — hasn't joined yet)", chr(c)), move |d| save::u32_at(d, save::chr_at(g, k)).to_string()));
	}
	const ITEMS: &str = "Items";
	let mut tab_ids: Vec<Vec<(usize, u32)>> = vec![Vec::new(); g.tabs.len()];
	let mut all_ids: Vec<(usize, u32)> = Vec::new();
	for it in items.iter().filter(|it| !g.hidden.contains(&it.id)) {
		let (id, lim) = (it.id, save::item_limit(g, it));
		if let Some(t) = save::item_tab(g, it) {
			tab_ids[t].push((id, lim));
			all_ids.push((id, lim));
		}
		v.push(Field::rw(ITEMS, format!("item.{id}"), format!("{} (0…{lim})", it.en), move |d| save::item_count(g, d, id).to_string(), move |d, s| {
			save::set_item_count(g, d, id, num(s, 0, lim as u64)? as u32);
			Ok(())
		}));
	}
	for (t, ids) in std::iter::once(("all".to_string(), all_ids)).chain(g.tabs.iter().enumerate().map(|(t, nm)| (cli_slug(nm), std::mem::take(&mut tab_ids[t])))) {
		let key = if t == "all" { "items.all".to_string() } else { format!("items.{t}.all") };
		v.push(Field::act(ITEMS, key, format!("“All N” — {} (a number or max — each item's limit)", if t == "all" { "all items".to_string() } else { format!("the {t} tab") }), move |d, s| {
			let n = all_value(s, 9_999_999)?;
			for &(id, lim) in &ids {
				let v = set_all_value(n, lim, save::item_count(g, d, id));
				save::set_item_count(g, d, id, v);
			}
			Ok(())
		}));
	}
	for pk in &dlcs {
		let (id, items, items2) = (pk.id, pk.items.clone(), pk.items.clone());
		v.push(Field::rw(ITEMS, format!("dlc.{id}"), format!("DLC: {} (1 — received, 0 — not)", pk.en), move |d| yn(save::dlc_received(g, d, id, &items)), move |d, s| {
			save::set_dlc(g, d, id, &items2, yes(s)?);
			Ok(())
		}));
	}
	const BATTLE: &str = "Battle";
	let log_mons = {
		let (mons, enemies, achs) = (mons.clone(), enemies.clone(), achs.clone());
		Rc::new(move |d: &mut Vec<u8>, which: &[usize], on: bool| {
			let before = save::mons_logged_count(g, d, &mons);
			for &i in which {
				let lv = match enemies.get(&mons[i].id) {
					Some(e) if e.level > 0 => e.level.min(u16::MAX as u32) as u16,
					_ => save::area_level(g, d, &mons, mons[i].group),
				};
				save::set_mon_logged(g, d, &mons[i], on, lv);
			}
			save::sync_mons_achs(g, d, &mons, &achs, before);
		})
	};
	for (i, m) in mons.iter().enumerate() {
		let (id, f) = (m.id, log_mons.clone());
		v.push(Field::rw(BATTLE, format!("enemy.{id}"), format!("{} — {} (1 — logged, 0 — not)", m.name, m.group_name), move |d| yn(save::mon_logged(g, d, id)), move |d, s| {
			f(d, &[i], yes(s)?);
			Ok(())
		}));
	}
	{
		let (f, n) = (log_mons.clone(), mons.len());
		v.push(Field::act(BATTLE, "enemies.all", "“Log all” = 1 / “Clear all” = 0", move |d, s| {
			let all: Vec<usize> = (0..n).collect();
			f(d, &all, yes(s)?);
			Ok(())
		}));
	}
	const ACH: &str = "Achievements";
	for a in achs.iter() {
		let (id, kind, goal) = (a.id, a.kind, a.goal);
		v.push(Field::rw(ACH, format!("ach.{id}"), format!("{} — {} (0 — not completed, 1 — completed, 3 — claimed)", a.name, a.cat_name), move |d| save::ach_state(g, d, id).to_string(), move |d, s| {
			let st = num(s, 0, 3)? as u8;
			if st == 2 {
				return Err("0, 1 or 3 is needed".into());
			}
			save::set_ach_state(g, d, id, st);
			if st != 0 && let Some(c) = save::ach_counter(g, d, kind) && c < goal {
				save::set_ach_counter(g, d, kind, goal);
			}
			Ok(())
		}));
	}
	let mut kinds: Vec<u32> = achs.iter().map(|a| a.kind).filter(|&k| save::ach_counter(g, d0, k).is_some()).collect();
	kinds.sort_unstable();
	kinds.dedup();
	for kind in kinds {
		let achs = achs.clone();
		v.push(Field::rw(ACH, format!("counter.{kind}"), "the condition's counter (once it reaches the goal the achievement is completed, as in the window)", move |d| save::ach_counter(g, d, kind).unwrap_or(0).to_string(), move |d, s| {
			let c = num(s, 0, 9_999_999)? as u32;
			save::set_ach_counter(g, d, kind, c);
			for a in achs.iter().filter(|a| a.kind == kind && c >= a.goal) {
				if save::ach_state(g, d, a.id) == 0 {
					save::set_ach_state(g, d, a.id, 1);
				}
			}
			Ok(())
		}));
	}
	if let Some(fs) = save::fishing(g) {
		const FISH: &str = "Fishing";
		let fish = Rc::new(save::fishes(save::table(fs.tsv)));
		let item_name = |id: usize| items.iter().find(|x| x.id == id).map(|x| x.en.clone()).unwrap_or_else(|| format!("#{id}"));
		let edit = {
			let (fish, achs) = (fish.clone(), achs.clone());
			Rc::new(move |d: &mut Vec<u8>, f: &dyn Fn(&mut Vec<u8>)| {
				let before = save::fish_counts(g, fs, d, &fish);
				f(d);
				save::sync_fish(g, fs, d, &fish, &achs, before);
			})
		};
		let whos: Vec<String> = fs.faces.iter().map(|x| format!("{} {}", x.0, x.2)).collect();
		for (i, x) in fish.iter().enumerate() {
			let nm = item_name(x.item);
			let (fi, e) = (fish.clone(), edit.clone());
			v.push(Field::rw(FISH, format!("fish.{i}.caught"), format!("{nm} (1 — caught, 0 — not)"), move |d| yn(save::fish_rec(fs, d, i).1 > 0), move |d, s| {
				let on = yes(s)?;
				e(d, &|d| save::mark_fish(fs, d, i, &fi[i], on));
				Ok(())
			}));
			let (fi, fi2, e) = (fish.clone(), fish.clone(), edit.clone());
			v.push(Field::rw(FISH, format!("fish.{i}.rank_a"), format!("{nm}: rank A (1 — yes, 0 — no)"), move |d| { let (r, c, _) = save::fish_rec(fs, d, i); yn(fi2[i].is_a(r, c)) }, move |d, s| {
				let on = yes(s)?;
				e(d, &|d| save::set_rank_a(fs, d, i, &fi[i], on));
				Ok(())
			}));
			let (fi, e) = (fish.clone(), edit.clone());
			v.push(Field::rw(FISH, format!("fish.{i}.record"), format!("{nm}: record ({:.1}…{:.1})", x.min, x.max), move |d| format!("{:.1}", save::fish_rec(fs, d, i).0), move |d, s| {
				let (rec, cnt, who) = save::fish_rec(fs, d, i);
				let r: f32 = s.trim().replace(',', ".").parse().map_err(|_| format!("“{s}” — a number is needed"))?;
				let cnt = cnt.max(u32::from(r > 0.0));
				let r = if cnt > 0 { r.clamp(fi[i].min, fi[i].max.max(rec)) } else { r };
				e(d, &|d| save::set_fish(fs, d, i, r, cnt, who));
				Ok(())
			}));
			let e = edit.clone();
			v.push(Field::rw(FISH, format!("fish.{i}.count"), format!("{nm}: times caught (0 — not caught)"), move |d| save::fish_rec(fs, d, i).1.to_string(), move |d, s| {
				let (rec, _, who) = save::fish_rec(fs, d, i);
				let n = num(s, 0, 9_999)? as u32;
				e(d, &|d| save::set_fish(fs, d, i, rec, n, who));
				Ok(())
			}));
			let e = edit.clone();
			let wl = whos.join(", ");
			v.push(Field::rw(FISH, format!("fish.{i}.who"), format!("{nm}: whose record ({wl})"), move |d| save::fish_rec(fs, d, i).2.to_string(), move |d, s| {
				let (rec, cnt, _) = save::fish_rec(fs, d, i);
				let w = num(s, 0, u16::MAX as u64)? as u16;
				if w != 0 && !fs.faces.iter().any(|x| x.0 == w) {
					return Err(format!("{w} is not one of the record holders"));
				}
				e(d, &|d| save::set_fish(fs, d, i, rec, cnt, w));
				Ok(())
			}));
		}
		let (fi, e, n) = (fish.clone(), edit.clone(), fish.len());
		v.push(Field::act(FISH, "fish.all", "all fish: 1 — catch, 0 — remove", move |d, s| {
			let on = yes(s)?;
			e(d, &|d| (0..n).for_each(|i| save::mark_fish(fs, d, i, &fi[i], on)));
			Ok(())
		}));
	}
	v
}

/// Name of the Field Battle difficulty by the number in the file (1…3).
///
/// Название сложности Field Battle по числу из файла (1…3).
fn field_battle(f: u32) -> &'static str {
	["Easy", "Normal", "Hard"].get((f as usize).wrapping_sub(1)).copied().unwrap_or("?")
}

fn cli_editor(args: &[String]) -> Option<i32> {
	let user = |p: &Path| if p.is_dir() { p.join("user.dat") } else { p.to_path_buf() };
	let open = |path: &Path, title: Option<&str>| -> Result<save_cli::Slot, String> {
		let d = match title {
			Some(t) => save::read_for(profile(cli_title(t).ok_or_else(|| format!("--title {t}: daybreak, daybreak2 or horizon is needed"))?), &user(path))?,
			None => save::read(&user(path))?,
		};
		let game = cli_game_of(&d);
		let g = profile(game);
		let (c, f) = save::difficulty(g, &d);
		let cn = ["Very Easy", "Easy", "Normal", "Hard", "Nightmare"].get(c as usize).copied().unwrap_or("?");
		let fnm = field_battle(f);
		let head = vec![format!("time {} · Command Battle {cn} · Field Battle {fnm} · party {}", save_cli::hms(save::playtime(g, &d).max(0.0) as u64), save_cli::join(&save::lineup(g, &d)))];
		let fields = cli_fields(game, &d);
		let name = ["Trails through Daybreak", "Trails through Daybreak II", "Trails beyond the Horizon"][game];
		Ok(save_cli::Slot { game: name.into(), data: d, head, fields })
	};
	let list = |dir: Option<&Path>, title: Option<&str>| -> Result<Vec<String>, String> {
		let root = match (dir, title) {
			(Some(d), _) => d.to_path_buf(),
			(None, Some(t)) => PathBuf::from(default_dir(cli_title(t).ok_or_else(|| format!("--title {t}: daybreak, daybreak2 or horizon is needed"))?)),
			(None, None) => return Err("a save folder or --title daybreak / daybreak2 / horizon is needed".into()),
		};
		Ok(read_slots(&root).iter().map(|s| format!("{}\t{}\t{}\t{}\t{}", s.name, s.playtime, s.title, s.sub, s.when)).collect())
	};
	let write = |from: &Path, to: &Path, d: &[u8], _: Option<&str>| -> Result<String, String> {
		if !to.is_dir() && to.extension().is_some() && to.file_name().is_none_or(|n| !n.eq_ignore_ascii_case("user.dat")) {
			let backup = if to.is_file() {
				let b = kiseki_tool::backup::path(&exe_dir().join("Backups"), GAMES[cli_game_of(d)].1, &to.file_stem().unwrap_or_default().to_string_lossy(), ".dat");
				b.parent().map_or(Ok(()), std::fs::create_dir_all).and_then(|()| std::fs::copy(to, &b)).map_err(|e| format!("the backup copy could not be made — nothing was written: {e}"))?;
				b.display().to_string()
			} else {
				String::new()
			};
			save::write(to, &mut d.to_vec())?;
			return Ok(backup);
		}
		let (from_dir, to_dir) = (if from.is_dir() { from.to_path_buf() } else { from.parent().map(Path::to_path_buf).unwrap_or_default() }, if to.is_dir() || to.extension().is_none() { to.to_path_buf() } else { to.parent().map(Path::to_path_buf).unwrap_or_default() });
		let name = to_dir.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
		let backup = if to_dir.join("user.dat").is_file() {
			let b = kiseki_tool::backup::path(&exe_dir().join("Backups"), GAMES[cli_game_of(d)].1, &name, "");
			copy_dir(&to_dir, &b).map_err(|e| format!("the backup copy could not be made — nothing was written: {e}"))?;
			b.display().to_string()
		} else {
			String::new()
		};
		std::fs::create_dir_all(&to_dir).map_err(|e| e.to_string())?;
		let mut d = d.to_vec();
		save::write(&to_dir.join("user.dat"), &mut d)?;
		if to_dir != from_dir {
			for f in ["detail.json", "icon0.png"] {
				if from_dir.join(f).is_file() {
					std::fs::copy(from_dir.join(f), to_dir.join(f)).map_err(|e| e.to_string())?;
				}
			}
		}
		Ok(backup)
	};
	let ed = save_cli::Editor { prog: "Calvard-SaveEditor", games: "Trails through Daybreak, Daybreak II, Trails beyond the Horizon", titles: "daybreak, daybreak2, horizon", open: &open, list: &list, write: &write };
	save_cli::run(&ed, args)
}

fn main() {
	kiseki_tool::crash::install("Calvard-SaveEditor", env!("VER_CALVARDSAVEEDITOR"));
	let args: Vec<String> = std::env::args().skip(1).collect();
	if !args.is_empty() {
		cli_common::attach_console();
		if let Some(code) = cli_editor(&args) {
			std::process::exit(code);
		}
		eprintln!("unknown command {}\n", args[0]);
		cli_editor(&["help".to_string()]);
		std::process::exit(2);
	}
	let opts = eframe::NativeOptions {
		viewport: egui::ViewportBuilder::default().with_title(TITLE).with_inner_size([1360.0, 780.0]).with_min_inner_size([960.0, 560.0]).with_icon(editor_icon()),
		centered: true,
		..Default::default()
	};
	let _ = eframe::run_native(TITLE, opts, Box::new(|cc| Ok(Box::new(App::new(cc)))));
}

/// Slot folder and, for special ones, what it is: save225-234 are autosaves, save235-249 are Clear Data.
///
/// Папка слота и, у особых, что это: save225–234 — автосохранение, save235–249 — Clear Data.
fn slot_label(name: &str) -> String {
	match name.strip_prefix("save").and_then(|n| n.parse::<u32>().ok()) {
		Some(225..=234) => format!("{name} · autosave"),
		Some(235..=249) => format!("{name} · Clear Data"),
		_ => name.to_string(),
	}
}
