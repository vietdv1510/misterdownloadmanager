//! The menu bar icon's panel as the Mac look has it (this build's own), as macOS's own panels up
//! there: a white card a little under the menu bar with no close cross (a click elsewhere, Escape
//! or the icon closes it). One line and the button to the main window; under them each download
//! that runs.

use egui::{Painter, Pos2, Rect, Ui, Vec2, pos2, vec2};

use crate::model::{Item, Status};
use crate::traypanel::{Event, MOST, Row, more};
use crate::winui::{self, ButtonKind, r};

const W: f32 = 288.0;
/// From the panel's edges to what is in it.
const PAD: f32 = 12.0;
const HEAD: f32 = 46.0;
const ROW: f32 = 50.0;
/// Under the last download.
const UNDER: f32 = 6.0;
/// The line that counts the downloads past the last one listed.
const NOTE: f32 = 20.0;
const ICON: f32 = 26.0;
/// Where a download's words begin.
const WORDS: f32 = PAD + ICON + 9.0;
/// A round button's side.
const ROUND: f32 = 21.0;
/// Its corners: the button's in it and the room round that.
const RADIUS: f32 = 13.0;
/// Between the menu bar and the panel, and between it and the screen's sides.
const OFF: f32 = 5.0;

/// The panel's size with `rows` downloads.
pub fn size(rows: usize) -> Vec2 {
    let note = if rows > MOST { NOTE } else { 0.0 };
    let under = if rows == 0 { 0.0 } else { UNDER };
    vec2(W, HEAD + rows.min(MOST) as f32 * ROW + note + under)
}

/// The work area less the room the panel keeps to its edges.
pub fn inside(area: Rect) -> Rect {
    area.shrink(OFF)
}

/// The panel at `o`: `rows` as the panel lists them, `items` the downloads they are of.
pub fn draw(
    ui: &mut Ui,
    p: &Painter,
    o: Pos2,
    items: &[Item],
    rows: &[Row],
    events: &mut Vec<Event>,
) {
    let c = crate::theme::colors();
    let whole = Rect::from_min_size(o, size(rows.len()));
    p.rect_filled(whole, RADIUS, c.menu);
    if crate::maclook::dark() {
        // macOS's shadow alone doesn't part it from what is dark behind it.
        let line = egui::Stroke::new(crate::maclook::hairline(p), c.menu_border);
        p.rect_stroke(whole, RADIUS, line, egui::StrokeKind::Inside);
    }
    // i18n: macOS: the button of the menu bar icon's panel that opens the main window
    let open = crate::i18n::mark("Open the app");
    let wide = winui::button_fit_width(p, open, 78.0, 140.0);
    let at = r(o, W - PAD - wide, (HEAD - 23.0) / 2.0, wide, 23.0);
    ui.push_id(("tray-panel", "open"), |ui| {
        if winui::button(ui, at, open, ButtonKind::Default, false, None).clicked() {
            events.push(Event::OpenMain);
        }
    });
    let base = o.y + winui::baseline_in(0.0, HEAD);
    if rows.is_empty() {
        let none = crate::i18n::t("No downloads are running");
        let stop = o.x + W - PAD - wide - 8.0;
        winui::fit(
            ui,
            p,
            o.x + PAD,
            base,
            none,
            c.text,
            stop,
            ("tray-panel", "none"),
        );
    } else {
        let title = crate::i18n::t("Downloads in progress");
        winui::text_font(
            p,
            winui::tahoma_bold(),
            o.x + PAD,
            base + 1.0,
            title,
            c.text,
        );
    }
    let mut y = HEAD;
    for row in rows.iter().take(MOST) {
        let item = items.iter().find(|i| i.id == row.id);
        draw_row(
            ui,
            p,
            o,
            y,
            row,
            &item.map_or_else(|| row.line.clone(), line),
            events,
        );
        y += ROW;
    }
    if rows.len() > MOST {
        let font = crate::maclook::small_font(false);
        let others = more(rows.len() - MOST);
        winui::text_font(
            p,
            font,
            o.x + WORDS,
            o.y + y + 12.0,
            &others,
            winui::MUTED(),
        );
    }
}

/// What is said under a download's bar, in the order it is looked for: its share, its speed, the
/// time left; that it is paused.
fn line(item: &Item) -> String {
    let share = item.fraction().map_or_else(
        || crate::model::size3(item.downloaded),
        |f| crate::i18n::percent(f, 0),
    );
    let mut parts = vec![share];
    if item.live.is_none() {
        parts.insert(0, crate::i18n::t("Paused").to_owned());
    } else {
        parts.push(crate::model::rate(item.rate()));
        let left = item.time_left();
        if !left.is_empty() {
            let said = crate::i18n::tc("extension", "{time} left");
            parts.push(crate::i18n::fmt(said, &[("time", &left)]));
        }
    }
    parts.join(crate::maclook::between())
}

fn draw_row(
    ui: &mut Ui,
    p: &Painter,
    o: Pos2,
    y: f32,
    row: &Row,
    line: &str,
    events: &mut Vec<Event>,
) {
    let c = crate::theme::colors();
    crate::fileicons::paint_at(
        ui,
        p,
        crate::fileicons::Kind::File(&row.name),
        pos2(o.x + PAD, o.y + y + 5.0),
        ICON,
    );
    // The buttons' glyphs, not their round tints, end where the button above them does.
    let cancel_x = W - PAD - ROUND + 5.0;
    let pause_x = cancel_x - ROUND - 1.0;
    let stop = pause_x - 6.0;
    winui::fit(
        ui,
        p,
        o.x + WORDS,
        o.y + y + 13.0,
        &crate::i18n::isolate(&row.name),
        c.text,
        o.x + stop,
        ("tray-panel", "name", row.id),
    );
    let bar = r(o, WORDS, y + 19.5, stop - WORDS, 5.0);
    let share = row.fraction.unwrap_or(0.0).clamp(0.0, 1.0) as f32;
    let stopped = matches!(row.status, Status::Stopped | Status::Error);
    let fill = if stopped {
        c.text_disabled
    } else {
        c.meter_fill
    };
    crate::maclook::progress(p, bar, 0.0, share, fill, winui::rtl());
    let font = crate::maclook::small_font(false);
    let said = winui::ellipsize(p, &font, line, W - PAD - WORDS);
    winui::text_font(p, font, o.x + WORDS, o.y + y + 37.0, &said, winui::MUTED());

    let (label, kind) = crate::progress::pause_button(row.status, row.live, false);
    let can = kind != ButtonKind::Disabled;
    let (glyph, event) = if stopped {
        ("tb-resume", Event::Resume(row.id))
    } else {
        ("tb-stop", Event::Pause(row.id))
    };
    ui.push_id(("tray-panel", "row", row.id), |ui| {
        let at = r(o, pause_x, y + 7.5, ROUND, ROUND);
        let resp = winui::icon_button_light(ui, at, "pause", can, label);
        let icon = Rect::from_center_size(at.center(), vec2(12.0, 12.0));
        crate::themeicons::paint_inked(ui, p, glyph, icon, c.text, can);
        if resp.clicked() {
            events.push(event);
        }
        let at = r(o, cancel_x, y + 7.5, ROUND, ROUND);
        let resp = winui::icon_button_light(ui, at, "cancel", true, "Cancel");
        crate::maclook::cross(p, at.center(), 3.6, c.text);
        if resp.clicked() {
            events.push(Event::Cancel(row.id));
        }
    });
    let whole = r(o, 0.0, y, W, ROW);
    let id = ui.scope_id().with(("tray-panel", "read", row.id));
    let resp = ui.interact(whole, id, egui::Sense::hover());
    let said = format!("{}, {}", row.name, row.line);
    winui::expose(&resp, egui::Role::ListItem, &said, true, None);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Under the menu bar with room between them, over its icon, and off the screen's side.
    #[test]
    fn the_panel_keeps_off_the_menu_bar_and_the_side() {
        let area = inside(Rect::from_min_max(pos2(0.0, 30.0), pos2(1920.0, 1080.0)));
        let place = |x| crate::traypanel::place(Some(pos2(x, 12.0)), size(0), Some(area), None);
        assert_eq!(place(1200.0), pos2(1200.0 - W / 2.0, 30.0 + OFF));
        assert_eq!(place(1900.0), pos2(1920.0 - W - OFF, 30.0 + OFF));
    }
}
