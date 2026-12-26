//! The Mac look, this build's own (`[controls] button = "mac"` in a theme): what the shared
//! painters draw instead of Windows 11's shapes. Same places and sizes as every other look, so
//! no window's layout knows of it; the painters in `winui`, `chrome`, `list` and `progress` ask
//! [`on`] and come here. Colours are the theme's (assets/themes/mac.toml).

use egui::{Color32, Painter, Pos2, Rect, Shape, Stroke, StrokeKind, Ui, pos2, vec2};

/// Is the Mac look the one in use?
pub fn on() -> bool {
    crate::theme::current().controls.button == crate::palette::ButtonLook::Mac
}

/// Is it the dark one of its two?
pub fn dark() -> bool {
    on() && crate::theme::dark_surface()
}

/// The interface sizes this look offers, in the percent the settings keep, and the one it calls
/// 100 % (scale.rs): its texts are made for that size, a fifth larger than the other looks'.
pub const SIZES: [u16; 7] = [96, 108, USUAL_SIZE, 132, 150, 180, 210];
pub const USUAL_SIZE: u16 = 120;

/// What stands between two short texts of one line: a gap here, a middle dot in the other looks.
pub fn between() -> &'static str {
    if on() { "   " } else { " · " }
}

/// A push button's corners.
const PUSH: f32 = 5.5;
/// A page's or a panel's corners.
pub const CARD: f32 = 8.0;

/// Two of the screen's pixels on a Retina screen, one on another: a line that is neither blurry
/// nor heavy at any interface size.
pub fn hairline(p: &Painter) -> f32 {
    let ppp = p.pixels_per_point();
    (ppp * 0.8).round().max(1.0) / ppp
}

/// `c` seen through at `a` (0 to 1).
pub fn see_through(c: Color32, a: f32) -> Color32 {
    c.gamma_multiply(a)
}

/// A button-like face in `rc`: `flat` (the accent's) has no edge. Its corners' radius.
pub fn button(p: &Painter, rc: Rect, fill: Color32, edge: Color32, flat: bool, small: bool) -> f32 {
    let radius = if small { 4.0 } else { PUSH }.min((rc.height() / 2.6).floor());
    if !small {
        p.rect_filled(
            rc.translate(vec2(0.0, hairline(p))),
            radius,
            Color32::from_black_alpha(if flat { 26 } else { 15 }),
        );
    }
    p.rect_filled(rc, radius, fill);
    if !flat {
        p.rect_stroke(
            rc,
            radius,
            Stroke::new(hairline(p), edge),
            StrokeKind::Inside,
        );
    }
    radius
}

/// The ring round what has the keyboard: outside it, in the accent, as macOS draws it.
pub fn halo(p: &Painter, rc: Rect, radius: f32) {
    let ink = crate::theme::colors().focus_ring;
    p.rect_stroke(rc, radius, Stroke::new(2.4, ink), StrokeKind::Outside);
    let line = Stroke::new(hairline(p), crate::theme::colors().accent);
    p.rect_stroke(rc, radius, line, StrokeKind::Inside);
}

/// A text box in use: its edge in the accent, the halo round it.
pub fn field_focus(p: &Painter, rc: Rect, radius: f32) {
    halo(p, rc, radius);
}

/// A line with round ends and joins through `points`.
pub fn stroke(p: &Painter, points: &[Pos2], width: f32, ink: Color32) {
    p.add(Shape::line(points.to_vec(), Stroke::new(width, ink)));
    for q in points {
        p.circle_filled(*q, width / 2.0, ink);
    }
}

/// A check box's tick in its 13-point box `rc`.
pub fn tick(p: &Painter, rc: Rect, ink: Color32) {
    let at = |x: f32, y: f32| rc.min + vec2(x, y) * (rc.width() / 13.0);
    stroke(p, &[at(3.5, 6.8), at(5.6, 8.9), at(9.6, 4.3)], 1.5, ink);
}

/// A group box's outline: round corners, open in its top line from `gap.0` to `gap.1` for its
/// caption.
pub fn group(p: &Painter, rc: Rect, gap: Option<(f32, f32)>, ink: Color32) {
    let line = Stroke::new(hairline(p), ink);
    let rc = rc.shrink(line.width / 2.0);
    let Some((a, b)) = gap else {
        p.rect_stroke(rc, CARD, line, StrokeKind::Middle);
        return;
    };
    let mut path = vec![pos2(b.max(rc.left() + CARD), rc.top())];
    let corner = |path: &mut Vec<Pos2>, centre: Pos2, from: f32| {
        for i in 0..=8 {
            let t = (from + 90.0 * i as f32 / 8.0).to_radians();
            path.push(centre + vec2(t.cos(), t.sin()) * CARD);
        }
    };
    corner(&mut path, pos2(rc.right() - CARD, rc.top() + CARD), -90.0);
    corner(&mut path, pos2(rc.right() - CARD, rc.bottom() - CARD), 0.0);
    corner(&mut path, pos2(rc.left() + CARD, rc.bottom() - CARD), 90.0);
    corner(&mut path, pos2(rc.left() + CARD, rc.top() + CARD), 180.0);
    path.push(pos2(a.max(rc.left() + CARD), rc.top()));
    p.add(Shape::line(path, line));
}

/// The track a segmented control's tabs lie in.
pub fn segments(p: &Painter, rc: Rect) {
    p.rect_filled(rc, 6.5, crate::theme::colors().tab);
}

/// One tab of a segmented control: a white pill when chosen, a tint under the pointer.
pub fn segment(p: &Painter, rc: Rect, chosen: bool, hot: bool) {
    let c = crate::theme::colors();
    if chosen {
        p.rect_filled(
            rc.translate(vec2(0.0, 0.8)),
            5.0,
            Color32::from_black_alpha(20),
        );
        p.rect_filled(rc, 5.0, c.button);
        p.rect_stroke(
            rc,
            5.0,
            Stroke::new(hairline(p), Color32::from_black_alpha(14)),
            StrokeKind::Outside,
        );
    } else if hot {
        p.rect_filled(rc, 5.0, c.tab_hot);
    }
}

/// A tab's label: the chosen one's heavier.
pub fn segment_font(chosen: bool) -> egui::FontId {
    let plain = crate::winui::tahoma();
    if chosen {
        egui::FontId::new(plain.size, crate::winui::tahoma_bold().family)
    } else {
        plain
    }
}

/// The words that aren't the content: the toolbar's, a list's column titles, a pane's caption and
/// foot. A step under the content's size, as Finder has them.
pub fn small_font(heavy: bool) -> egui::FontId {
    let size = crate::theme::font_size(9.6);
    if heavy {
        egui::FontId::new(size, crate::winui::tahoma_bold().family)
    } else {
        egui::FontId::new(size, crate::winui::tahoma().family)
    }
}

/// The dark look's icons: the light one's in thinner lines (what is light on dark looks heavier
/// than it is), a state's colour as light as that theme's own.
pub static DARK_ICONS: std::sync::LazyLock<Vec<(&'static str, String)>> =
    std::sync::LazyLock::new(|| {
        let dark = [
            ("stroke-width=\"1.9\"", "stroke-width=\"1.6\""),
            ("#1b8437", "#57c785"),
            ("#0a6be8", "#8ab4ff"),
            ("#d2281e", "#ff7b72"),
            ("#5c636b", "#989898"),
        ];
        let change = |svg: &str| {
            dark.iter()
                .fold(svg.to_owned(), |svg, (old, new)| svg.replace(old, new))
        };
        // The sidebar's, shown smaller than the toolbar's: as thick as the letters beside them.
        let line = |name: &str| {
            let side = name.starts_with("cat-") || name.starts_with("mac-queue-");
            format!("stroke-width=\"{}\"", if side { 1.7 } else { 1.45 })
        };
        let set = crate::macicons::SET.iter();
        set.map(|(name, svg)| {
            let svg = svg.replace("stroke-width=\"1.8\"", &line(name));
            (*name, change(&svg))
        })
        .collect()
    });

/// The sidebar's letters in the dark look, chosen or not: thinner ones.
fn thin(size: f32) -> egui::FontId {
    #[cfg(target_os = "macos")]
    let family = egui::FontFamily::Name("mac-thin".into());
    #[cfg(not(target_os = "macos"))]
    let family = crate::winui::tahoma().family;
    egui::FontId::new(size, family)
}

/// The Categories pane's rows: a clear step over the content's size, what is clicked most.
pub fn side_font(chosen: bool) -> egui::FontId {
    let size = crate::theme::font_size(11.7);
    if dark() {
        return thin(size);
    }
    if chosen {
        egui::FontId::new(size, crate::winui::tahoma_bold().family)
    } else {
        egui::FontId::new(size, crate::winui::tahoma().family)
    }
}

/// A list's ink: Finder's own steps, a file's name softer than the window's text, and what is
/// said about it (size, dates) grey.
pub fn list_ink(name: bool) -> Color32 {
    if dark() {
        return if name {
            Color32::from_gray(0xe6)
        } else {
            Color32::from_gray(0xa0)
        };
    }
    if name {
        Color32::from_rgb(0x2b, 0x30, 0x36)
    } else {
        Color32::from_rgb(0x6b, 0x72, 0x7a)
    }
}

/// The page under a segmented control, and any panel of content on the window's grey.
pub fn card(p: &Painter, rc: Rect) {
    let c = crate::theme::colors();
    p.rect_filled(rc, CARD, c.tab_page);
    p.rect_stroke(
        rc,
        CARD,
        Stroke::new(hairline(p), c.group_line),
        StrokeKind::Inside,
    );
}

/// Whether the main window is a sidebar and one white page beside it, up into its title bar
/// (unix.rs `macos_page`), in place of cards on the window's grey.
pub fn paged() -> bool {
    on() && !crate::chrome::bar_in_window()
}

/// How far along something is, `from` to `to` of `rc` (on screen): a round bar no thicker than
/// 7 points in the middle of its place.
pub fn progress(p: &Painter, rc: Rect, from: f32, to: f32, fill: Color32, mirrored: bool) {
    let h = rc.height().min(7.0);
    let bar = Rect::from_center_size(rc.center(), vec2(rc.width(), h));
    let r = h / 2.0;
    p.rect_filled(bar, r, crate::theme::colors().meter_track);
    if to <= from {
        return;
    }
    // Never narrower than it is high: the first bytes show as a dot, not a sliver.
    let w = ((to - from) * bar.width()).max(h).min(bar.width());
    let x = (from * bar.width()).min(bar.width() - w);
    let left = if mirrored {
        bar.right() - x - w
    } else {
        bar.left() + x
    };
    p.rect_filled(
        Rect::from_min_size(pos2(left, bar.top()), vec2(w, h)),
        r,
        fill,
    );
}

/// A row's selection or the pointer's tint: round corners, a little in from the row's ends.
pub fn row(p: &Painter, rc: Rect, fill: Color32) {
    p.rect_filled(rc, 5.0, fill);
}

/// A drop-down's chevron, centred at `at`.
pub fn chevron(p: &Painter, at: Pos2, ink: Color32) {
    chevron_to(p, at, true, ink);
}

/// [`chevron`], or one pointing up.
pub fn chevron_to(p: &Painter, at: Pos2, down: bool, ink: Color32) {
    let s = if down { 1.0 } else { -1.0 };
    let points = [vec2(-3.2, -1.5), vec2(0.0, 1.7), vec2(3.2, -1.5)].map(|v| at + v * vec2(1.0, s));
    stroke(p, &points, 1.35, ink);
}

/// A toolbar button's whole name, where its label is shorter to stay on one line.
pub fn tool_name(label: &str) -> String {
    let menu = |l: &str| crate::chrome::plain(crate::i18n::tc("menu", l)).0;
    match label {
        "Delete Completed" => menu("&Delete All Completed"),
        "Delete Missing" => menu("Delete Missing"),
        "Scheduler" => crate::i18n::t("Scheduler").to_owned(),
        "Start Queue" => menu("Start &queue"),
        _ => crate::i18n::tc("toolbar", label).to_owned(),
    }
}

/// A cross, `r` points from its middle `at` to its ends.
pub fn cross(p: &Painter, at: Pos2, r: f32, ink: Color32) {
    stroke(p, &[at + vec2(-r, -r), at + vec2(r, r)], 1.25, ink);
    stroke(p, &[at + vec2(r, -r), at + vec2(-r, r)], 1.25, ink);
}

/// A side pane's caption and its close cross (chrome::side_pane), with no frame: it lies on the
/// window itself. Whether the cross was clicked.
pub fn side_pane(
    ui: &Ui,
    left: f32,
    right: f32,
    top: f32,
    bottom: f32,
    caption: &str,
    key: &str,
) -> bool {
    use crate::winui;
    let p = ui.painter();
    if key != "categories" && paged() {
        // A part of the page, a line between it and the list.
        let line = Stroke::new(hairline(p), page_line());
        p.vline(winui::mx(left - 4.0), top - 2.0..=bottom + 12.0, line);
    } else if key != "categories" {
        // Content of its own (the preview): a card, as the list beside it.
        let rc = Rect::from_min_max(pos2(left, top), pos2(right, bottom + 1.0));
        card(p, winui::rect(rc));
    }
    let ink = winui::MUTED();
    let font = small_font(true);
    let shown = winui::ellipsize(p, &font, caption, right - 26.0 - (left + 9.0));
    let drawn = winui::text_font(p, font, left + 9.0, top + 13.5, &shown, ink);
    if shown != caption {
        winui::full_on_hover(ui, drawn, (key, "caption"), caption);
    }
    let close = winui::rect(Rect::from_min_size(
        pos2(right - 22.0, top + 1.5),
        vec2(17.0, 17.0),
    ));
    let cr = ui
        .interact(
            close,
            egui::Id::unique((key, "close")),
            winui::pointer_only(),
        )
        .on_hover_text(crate::i18n::t("Close"));
    // The Categories': with the pointer on its title only, as the sidebar's own in Finder.
    let title = winui::rect(Rect::from_min_max(pos2(left, top), pos2(right, top + 21.0)));
    if key != "categories" || ui.rect_contains_pointer(title) {
        if let Some(c) = winui::subtle_fill(winui::State::of(&cr, true), crate::theme::colors()) {
            p.rect_filled(close, 5.0, c);
        }
        cross(p, close.center(), 3.0, ink);
    }
    cr.clicked()
}

/// The lines round the main window's page: in the dark look it is darker than the dialogs, and
/// so are they.
pub fn page_line() -> Color32 {
    let c = crate::theme::colors();
    if dark() { c.header_line } else { c.group_line }
}

/// Every other row of the download list, as in Finder.
pub fn stripe() -> Color32 {
    if dark() {
        Color32::from_gray(0x27)
    } else {
        Color32::from_rgb(0xf4, 0xf5, 0xf5)
    }
}

/// The quiet words of the sidebar. In the dark look they are white seen through: what lies
/// behind the glass can be as light as a grey of their own.
pub fn side_muted() -> Color32 {
    if dark() {
        Color32::from_white_alpha(185)
    } else {
        crate::winui::MUTED()
    }
}

/// The dark look's chosen row in the sidebar: a white pill that slides to the row chosen next.
#[derive(Clone, Default)]
struct Slide {
    /// The chosen row, by name, and its pill.
    name: String,
    to: Option<Rect>,
    /// Where it came from, and when it left (egui's time).
    from: f32,
    since: f64,
}

impl Slide {
    const TIME: f64 = 0.25;

    fn id() -> egui::Id {
        egui::Id::unique("mac-tree-pill")
    }

    /// The pill at the time `now`: fast away, slower and slower as it arrives.
    fn at(&self, now: f64) -> Option<Rect> {
        let to = self.to?;
        let left = 1.0 - ((now - self.since) / Self::TIME).clamp(0.0, 1.0) as f32;
        let y = to.top() + (self.from - to.top()) * left.powi(3);
        Some(Rect::from_min_size(pos2(to.left(), y), to.size()))
    }
}

/// Whether the main window is the one in use, its chosen row then in full colour.
fn in_use(ui: &Ui) -> bool {
    crate::test_active() || ui.input(|i| i.viewport().focused) != Some(false)
}

/// What the pill is drawn in, and what is written on it.
const PILL: Color32 = Color32::from_gray(0xf4);
const ON_PILL: Color32 = Color32::from_gray(0x11);

/// Where a row's tint lies in it.
fn tint_of(row: Rect) -> Rect {
    row.shrink2(vec2(2.0, 0.5))
}

/// The dark look's pill, under the sidebar's rows ([`tree_row`] writes on it), on its way to the
/// `chosen` one: its place and its name.
pub fn tree_pill(ui: &Ui, p: &Painter, chosen: Option<(Rect, &str)>) {
    if !dark() {
        return;
    }
    let now = ui.input(|i| i.time);
    let (pill, moving) = ui.data_mut(|d| {
        let slide: &mut Slide = d.get_temp_mut_or_default(Slide::id());
        let to = chosen.map(|(row, _)| tint_of(row));
        if let (Some(to), Some((_, name))) = (to, chosen)
            && slide.name != name
        {
            slide.from = slide.at(now).map_or(to.top(), |at| at.top());
            slide.since = now;
            slide.name = name.to_owned();
        }
        slide.to = to;
        (slide.at(now), now - slide.since < Slide::TIME)
    });
    if let Some(pill) = pill.filter(|_| in_use(ui)) {
        p.rect_filled(pill, 8.0, PILL);
        if moving {
            ui.ctx().request_repaint();
        }
    }
}

/// How far a heading of the sidebar stands off from the row above it.
pub const HEADING_GAP: f32 = 4.0;

/// A row of the sidebar (chrome::categories) in `row` on screen, laid out from `x`, as Finder's:
/// the chosen one white on the accent's blue (on grey, its name heavier, while another window is in
/// use), how many it holds at its end. The icons are in the accent's blue, the queues' grey. A
/// row that opens and shuts is a heading of its group.
pub fn tree_row(
    ui: &Ui,
    p: &Painter,
    row: Rect,
    x: f32,
    r: &crate::chrome::TreeRow<'_>,
    target: bool,
    keys: bool,
) {
    use crate::chrome::IconKey;
    use crate::winui;
    let c = crate::theme::colors();
    let pill = tint_of(row);
    let hot = ui.rect_contains_pointer(row);
    let mid = row.center().y;
    let end = winui::mx(if winui::rtl() {
        pill.left()
    } else {
        pill.right()
    });
    let name = crate::i18n::t(&r.label);
    // The dark look's pill, as far as it is over this row: what it lies under is written once
    // more in its ink, cut to it.
    let on_pill = (dark() && in_use(ui) && !target)
        .then(|| {
            let slide: Option<Slide> = ui.data(|d| d.get_temp(Slide::id()));
            slide?.at(ui.input(|i| i.time))
        })
        .flatten()
        .filter(|at| at.intersects(row))
        .map(|at| p.with_clip_rect(at.intersect(p.clip_rect())));
    if let Some(open) = r.expander {
        let ink = side_muted();
        let font = if dark() {
            thin(crate::theme::font_size(9.6))
        } else {
            small_font(true)
        };
        let left = x + 18.0;
        let shown = winui::ellipsize(p, &font, name, end - 22.0 - left);
        let drawn = winui::text_font(p, font.clone(), left, row.bottom() - 7.5, &shown, ink);
        if let Some(p) = &on_pill {
            winui::text_font(p, font, left, row.bottom() - 7.5, &shown, ON_PILL);
        }
        if shown != name {
            winui::full_on_hover(ui, drawn, ("tree-label", name), name);
        }
        // As in Finder, with the pointer on it; shut, always: it is what says more is there.
        if hot || !open {
            let at = pos2(winui::mx(end - 11.0), row.bottom() - 11.5);
            let fwd = winui::fwd();
            let points = if open {
                [vec2(-3.3, -1.65), vec2(0.0, 1.65), vec2(3.3, -1.65)]
            } else {
                [
                    vec2(-1.65 * fwd, -3.3),
                    vec2(1.65 * fwd, 0.0),
                    vec2(-1.65 * fwd, 3.3),
                ]
            };
            stroke(p, &points.map(|v| at + v), 1.45, ink);
        }
        return;
    }
    let lit = r.selected && in_use(ui) && !target;
    if target {
        p.rect_filled(pill, 6.0, c.selection);
    } else if lit {
        if !dark() {
            p.rect_filled(pill, 6.0, winui::accent());
        }
    } else if r.selected {
        p.rect_filled(pill, 6.0, c.selection_inactive);
    } else if hot {
        p.rect_filled(pill, 6.0, see_through(c.selection_inactive, 0.55));
    }
    let ink = match (target, lit) {
        (true, _) => c.selection_text,
        (_, true) if !dark() => Color32::WHITE,
        _ => c.text,
    };
    let side = if dark() { 14.5 } else { 16.5 };
    let icon = winui::rect(Rect::from_min_size(
        pos2(x + 17.5 + (16.5 - side) / 2.0, mid - side / 2.0),
        vec2(side, side),
    ));
    let one = target || (lit && !dark());
    // The dark look's icons are a shade quieter than their names.
    let quiet = Color32::from_gray(0xe2);
    let blue = if dark() { quiet } else { winui::accent() };
    let grey = if dark() { quiet } else { winui::MUTED() };
    let write_icon = |p: &Painter, blue, grey| match &r.icon {
        IconKey::Themed(need, _)
            if crate::themeicons::paint_inked(ui, p, need, icon, blue, true) => {}
        IconKey::Queue(mark) if icon_in(ui, p, &mark.icon(), icon, grey) => {}
        key => crate::chrome::ShellIcons::paint_rect(ui, p, key, icon),
    };
    if one {
        write_icon(p, ink, ink);
    } else {
        write_icon(p, blue, grey);
    }
    if let Some(p) = &on_pill {
        write_icon(p, ON_PILL, ON_PILL);
    }
    let font = side_font(r.selected);
    // The letters' middle on the row's: `baseline_in` is for the content's size.
    let base =
        winui::baseline_in(row.top(), row.height()) + (font.size - winui::tahoma().size) * 0.35;
    let mut stop = end - 6.0;
    if let Some(n) = r.count {
        let count = crate::i18n::integer(n as u64);
        let font = winui::tahoma();
        let w = winui::text_width_font(p, font.clone(), &count);
        let said = if one { ink } else { side_muted() };
        winui::text_font(p, font.clone(), end - 8.0 - w, base, &count, said);
        if let Some(p) = &on_pill {
            winui::text_font(p, font, end - 8.0 - w, base, &count, ON_PILL);
        }
        stop = end - 14.0 - w;
    }
    let left = x + 41.0;
    let shown = winui::ellipsize(p, &font, name, stop - left);
    let drawn = winui::text_font(p, font.clone(), left, base, &shown, ink);
    if let Some(p) = &on_pill {
        winui::text_font(p, font, left, base, &shown, ON_PILL);
    }
    if shown != name {
        winui::full_on_hover(ui, drawn, ("tree-label", name), name);
    }
    if keys && lit {
        if winui::keyboard_in_use(p.ctx()) {
            let line = Stroke::new(1.2, if dark() { ON_PILL } else { ink });
            p.rect_stroke(pill.shrink(2.0), 4.0, line, StrokeKind::Inside);
        }
    } else if keys {
        winui::focus_ring(p, pill.shrink(2.0));
    }
}

/// A dialog's buttons as macOS places them, in one row between English x `left` and `right`:
/// those of `start` from its left end, those of `end` up to its right one, the window's answer
/// last and Cancel just before it. Each as wide as its label in this language needs. Their
/// (x, width), `start`'s first.
pub fn button_ends(
    p: &Painter,
    start: &[&str],
    end: &[&str],
    left: f32,
    right: f32,
) -> Vec<(f32, f32)> {
    const GAP: f32 = 9.0;
    let wide = |label: &&str| crate::winui::button_fit_width(p, label, 78.0, 200.0);
    let mut x = left;
    let mut at: Vec<(f32, f32)> = start
        .iter()
        .map(|label| {
            let w = wide(label);
            x += w + GAP;
            (x - w - GAP, w)
        })
        .collect();
    let mut x = right + GAP - end.iter().map(|l| wide(l) + GAP).sum::<f32>();
    at.extend(end.iter().map(|label| {
        let w = wide(label);
        x += w + GAP;
        (x - w - GAP, w)
    }));
    at
}

/// The font of a page's title.
pub fn title_font() -> egui::FontId {
    crate::winui::tahoma_bold()
}

/// The box of a list or a table in a dialog, filled with `inside`: a text box's corners and
/// edge. False in every other look, which draws its own.
pub fn list_box(p: &Painter, rc: Rect, inside: Color32) -> bool {
    if !on() {
        return false;
    }
    // A table's rows are a list inside the table's own box: one box for both.
    let ctx = p.ctx();
    let pass = (
        ctx.viewport_id(),
        ctx.cumulative_pass_nr_for(ctx.viewport_id()),
    );
    let key = egui::Id::unique("mac-list-box");
    let last = ctx.data(|d| d.get_temp::<((egui::ViewportId, u64), Rect)>(key));
    if last.is_some_and(|(at, whole)| at == pass && whole.expand(1.5).contains_rect(rc)) {
        return true;
    }
    ctx.data_mut(|d| d.insert_temp(key, (pass, rc)));
    p.rect_filled(rc, 6.5, inside);
    let line = Stroke::new(hairline(p), crate::theme::colors().list_frame);
    p.rect_stroke(rc, 6.5, line, StrokeKind::Inside);
    true
}

/// One of the Mac set's own icons (`mac-<name>`), in the text's ink. False when the look isn't
/// this one or has no such icon.
pub fn icon(ui: &Ui, p: &Painter, name: &str, rc: Rect) -> bool {
    icon_in(ui, p, name, rc, crate::themeicons::ink(true))
}

/// [`icon`] in `ink`.
fn icon_in(ui: &Ui, p: &Painter, name: &str, rc: Rect, ink: Color32) -> bool {
    on() && crate::themeicons::paint_inked(ui, p, &format!("mac-{name}"), rc.shrink(0.5), ink, true)
}

/// Whether the main window lies on macOS's sidebar material (unix.rs `macos_dress`).
pub fn glass() -> bool {
    #[cfg(target_os = "macos")]
    return on() && crate::unix::macos_main_glass();
    #[cfg(not(target_os = "macos"))]
    false
}

/// What the main window is filled with: its colour, or nothing over the material.
pub fn window_fill(solid: Color32) -> Color32 {
    if glass() { Color32::TRANSPARENT } else { solid }
}

/// How much higher the Options pages' content lies than in the classic look: its title is one
/// line with a small icon, so the page's end has the room instead.
pub const PAGE_UP: f32 = 8.0;
