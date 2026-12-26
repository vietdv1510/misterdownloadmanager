//! The dark Mac look's own Download status page (this build's): how far, how fast and how long
//! first, in large figures; where the file comes from and its rename wait in the details. The
//! other looks keep the author's page (progress.rs), which asks [`on`] and comes here.

use egui::{Color32, FontId, Pos2, Rect, Ui, pos2, vec2};
use mdm_engine::Snapshot;

use super::{CARD_LEFT, CARD_RIGHT, Progress, helper_line, spoken_name};
use crate::model::{self, Item, Status, size3};
use crate::winui::{self, text, text_font};

/// Is this page the one in use?
pub(super) fn on() -> bool {
    crate::maclook::dark()
}

/// The page's text column, inside its card.
const LEFT: f32 = 33.0;
const RIGHT: f32 = 516.0;
/// Beside the file's icon.
const NAME: f32 = 77.0;
/// The speed's and the time's columns: fixed, so nothing moves as the figures change.
const SPEED: f32 = 236.0;
const TIME: f32 = 386.0;
/// The figures' baseline, and their captions'.
const FIGURES: f32 = 129.0;
const CAPTIONS: f32 = 149.0;

/// The details' rows, under the buttons: the first one's baseline and their distance.
const ROWS: f32 = 256.0;
const ROW: f32 = 23.0;

/// The interface font, `times` the text's size.
fn font(times: f32, heavy: bool) -> FontId {
    let plain = winui::tahoma();
    let family = if heavy {
        winui::tahoma_bold().family
    } else {
        plain.family
    };
    FontId::new(plain.size * times, family)
}

/// Does the details' second row have something to say (a server, or who downloads it)?
fn has_server(item: &Item) -> bool {
    item.video_helper().is_some() || (item.torrent.is_none() && item.gallery.is_none())
}

/// The details' row the new name is typed in.
fn rename_row(item: &Item) -> f32 {
    if has_server(item) { 3.0 } else { 2.0 }
}

/// The new name's baseline, from the buttons' origin.
pub(super) fn rename_base(item: &Item) -> f32 {
    ROWS + ROW * rename_row(item)
}

/// How much further down the connections (a torrent's pages) start: the rows above them take
/// that room, less what the connections' caption had.
pub(super) fn details_drop(item: &Item) -> f32 {
    if on() {
        rename_base(item) + 24.0 - 249.0
    } else {
        0.0
    }
}

/// `s` at `x`, cut before `right` and whole on hover.
#[allow(clippy::too_many_arguments)]
fn fit(ui: &Ui, font: FontId, x: f32, base: f32, s: &str, ink: Color32, right: f32, key: &str) {
    let p = ui.painter();
    let shown = winui::ellipsize(p, &font, s, right - x);
    let rc = text_font(p, font, x, base, &shown, ink);
    if shown != s {
        winui::full_on_hover(ui, rc, ("mac-progress", key), s);
    }
}

/// A row painted by hand, for a screen reader.
fn spoken(ui: &Ui, item: &Item, label: &str, rc: Rect, value: &str) {
    let resp = ui.interact(
        winui::rect(rc),
        egui::Id::unique(("status-row", item.id, label)),
        egui::Sense::focusable_noninteractive(),
    );
    let name = spoken_name(label, value);
    winui::expose(&resp, egui::Role::Label, &name, true, None);
}

impl Progress {
    /// The page: the file and what happens to it, then the three figures.
    pub(super) fn mac_status(
        &mut self,
        ui: &mut Ui,
        o: Pos2,
        item: &Item,
        snap: Option<&Snapshot>,
        frac: Option<f64>,
    ) {
        let p = ui.painter().clone();
        let (figures, explained) = self.figures(item, snap, frac, false);
        let value = |i: usize| figures.get(i).map_or("", |f| f.1.as_str());
        let (left, right) = (o.x + LEFT, o.x + RIGHT);

        crate::fileicons::paint_at(
            ui,
            &p,
            crate::fileicons::Kind::File(&item.file_name),
            pos2(left, o.y + 43.0),
            34.0,
        );
        let name = winui::ellipsize_middle(&p, &font(1.0, true), &item.file_name, RIGHT - NAME);
        let rc = text_font(
            &p,
            font(1.0, true),
            o.x + NAME,
            o.y + 57.0,
            &name,
            winui::TEXT(),
        );
        winui::copyable(ui, rc, "name", &item.file_name, name != item.file_name);

        self.mac_state(ui, o, item, value(0));

        if explained {
            // A site's page instead of the file: the reason says more than the figures.
            winui::paragraph_until(
                ui,
                &p,
                left,
                o.y + 99.0,
                &crate::i18n::sentence_start(item.error.as_deref().unwrap_or_default()),
                winui::TEXT(),
                right,
                o.y + 166.0,
                16.0,
            );
            return;
        }

        // How far: a whole percentage, cut as the window's title cuts it; without a size, how
        // much has come.
        let size = item.size.map_or(String::new(), size3);
        let come = size3(item.downloaded);
        let waiting = item.video_start().is_some() && item.downloaded == 0;
        let (big, under) = match frac {
            _ if waiting => ("–".to_owned(), String::new()),
            Some(f) => (
                crate::i18n::percent((f * 100.0).floor() / 100.0, 0),
                format!("{come} / {size}"),
            ),
            None => (come, crate::i18n::t("Downloaded").to_owned()),
        };
        let ink = if waiting {
            winui::MUTED()
        } else {
            winui::TEXT()
        };
        let column = o.x + SPEED - 12.0;
        fit(
            ui,
            font(2.5, true),
            left,
            o.y + FIGURES,
            &big,
            ink,
            column,
            "far",
        );
        fit(
            ui,
            font(1.0, false),
            left,
            o.y + CAPTIONS,
            &under,
            winui::MUTED(),
            column,
            "size",
        );
        let cell = |a: f32, b: f32| {
            Rect::from_min_max(pos2(a, o.y + 100.0), pos2(b, o.y + CAPTIONS + 5.0))
        };
        spoken(
            ui,
            item,
            crate::i18n::t("Downloaded"),
            cell(left, column),
            &format!("{big}, {under}"),
        );

        // How fast and how long: only while it downloads.
        if item.status != Status::Downloading || item.past_last_byte() || waiting {
            return;
        }
        let rate = model::rate(item.rate());
        let columns = [
            (
                SPEED,
                TIME - 12.0,
                crate::i18n::tc("column", "Transfer rate"),
                rate.as_str(),
            ),
            (
                TIME,
                RIGHT,
                crate::i18n::tc("column", "Time left"),
                value(4),
            ),
        ];
        for (a, b, label, value) in columns {
            let (a, b) = (o.x + a, o.x + b);
            let (shown, ink) = if value.is_empty() {
                ("–", winui::MUTED())
            } else {
                (value, winui::TEXT())
            };
            fit(
                ui,
                font(1.45, false),
                a,
                o.y + FIGURES,
                shown,
                ink,
                b,
                label,
            );
            fit(
                ui,
                font(1.0, false),
                a,
                o.y + CAPTIONS,
                label,
                winui::MUTED(),
                b,
                "caption",
            );
            spoken(ui, item, label, cell(a, b), value);
        }
    }

    /// Under the name: what the download does, or why it failed; the limit that holds it back.
    fn mac_state(&mut self, ui: &mut Ui, o: Pos2, item: &Item, state: &str) {
        let p = ui.painter().clone();
        let (x, right, base) = (o.x + NAME, o.x + RIGHT, o.y + 74.0);
        let failed = item.status == Status::Error;
        let ink = if failed {
            crate::theme::colors().error
        } else {
            winui::MUTED()
        };
        let width = winui::text_width(&p, state).ceil();
        // A long reason goes on in a second line.
        if x + width > right {
            let lines =
                winui::paragraph_until(ui, &p, x, base, state, ink, right, base + 21.0, 16.0);
            let rc = Rect::from_min_max(
                pos2(x, base - 12.0),
                pos2(right, base + 16.0 * lines.saturating_sub(1) as f32 + 4.0),
            );
            winui::copyable(ui, winui::rect(rc), "Status", state, false);
            return;
        }
        self.texts.keep(ui, ("Status", item.id));
        let label = Some(crate::i18n::t("Status"));
        winui::select_fit_named(
            ui,
            x,
            base,
            state,
            ink,
            right,
            false,
            label,
            ("Status", item.id),
        );
        let mut after = x + width + 12.0;
        if item.video_start().is_some() {
            let at = Rect::from_center_size(pos2(after, base - 4.0), vec2(10.0, 10.0));
            crate::torrentdlg::spinner(ui, winui::rect(at).center(), 5.0);
            after += 14.0;
        }
        if item.status == Status::Downloading
            && let Some(limit) = self.limit
        {
            let tip = limit.tip();
            fit(
                ui,
                font(1.0, false),
                after,
                base,
                &tip,
                winui::MUTED(),
                right,
                "limit",
            );
        }
    }

    /// The details' first rows, under the buttons: the address, the server, whether it can go
    /// on after a stop, the name it takes once finished.
    pub(super) fn mac_details(
        &mut self,
        ui: &mut Ui,
        o: Pos2,
        item: &Item,
        snap: Option<&Snapshot>,
    ) {
        let p = ui.painter().clone();
        let (left, right) = (o.x + CARD_LEFT, o.x + CARD_RIGHT);
        let labels = [
            crate::i18n::t("Address"),
            crate::i18n::t("Server"),
            crate::i18n::t("Resume capability"),
            crate::i18n::t("Rename"),
        ];
        let widest = labels
            .iter()
            .map(|l| winui::text_width(&p, l))
            .fold(0.0, f32::max);
        let column = CARD_LEFT + widest.ceil() + 14.0;
        let row = |n: f32| o.y + ROWS + ROW * n;

        text(&p, left, row(0.0), labels[0], winui::MUTED());
        self.texts.keep(ui, ("url", item.id));
        winui::select_fit_named(
            ui,
            o.x + column,
            row(0.0),
            item.file_address().as_str(),
            winui::TEXT(),
            right,
            true,
            Some(labels[0]),
            ("url", item.id),
        );
        if let Some(why) = item.video_helper() {
            self.texts.keep(ui, ("helper", item.id));
            let why = helper_line(&why);
            let key = ("helper", item.id);
            winui::select_fit_named(
                ui,
                left,
                row(1.0),
                &why,
                winui::TEXT(),
                right,
                false,
                None,
                key,
            );
        } else if has_server(item) {
            let seen = snap
                .and_then(|s| s.server.as_ref())
                .map(crate::whereis::Seen::from)
                .or_else(|| item.server.clone());
            text(&p, left, row(1.0), labels[1], winui::MUTED());
            let id = format!("progress-{}", item.id);
            crate::whereis::line(ui, o.x + column, row(1.0), right, seen.as_ref(), &id);
        }
        let resume = rename_row(item) - 1.0;
        let (word, ink) = match item.resumable {
            Some(true) => (crate::i18n::t("Yes"), winui::TEXT()),
            Some(false) => (crate::i18n::t("No"), winui::TEXT()),
            None => ("–", winui::MUTED()),
        };
        text(&p, left, row(resume), labels[2], winui::MUTED());
        text(&p, o.x + column, row(resume), word, ink);
        let rc = Rect::from_min_max(
            pos2(left, row(resume) - 12.0),
            pos2(right, row(resume) + 4.0),
        );
        spoken(ui, item, labels[2], rc, word);
        self.rename_row(ui, &p, o, column, item);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A stream's hundreds of pieces fill the bar with its blue; a few connections keep their
    /// starts' marks.
    #[test]
    fn a_stream_of_many_pieces_fills_the_bar_in_its_colour() {
        crate::theme::set_here(Some("mac-dark"));
        let ctx = egui::Context::default();
        let size = 354_000u64;
        let mut item = Item::new(
            7,
            "https://example.com/a.mp4".parse().unwrap(),
            std::path::PathBuf::from("a.mp4"),
            crate::model::Category::General,
        );
        item.size = Some(size);
        let (done, start) = {
            let s = &crate::theme::colors().segments;
            (
                super::super::shade(&s.done, 6, 13),
                super::super::shade(&s.start, 6, 13),
            )
        };
        for (pieces, marked) in [(354u64, false), (8, true)] {
            let each = size / pieces;
            let segments: Vec<(u64, f64)> = (0..pieces).map(|i| (i * each, each as f64)).collect();
            let shapes = crate::pixels::shapes_at(&ctx, 1.0, |ui| {
                super::super::segment_bar(ui.painter(), Pos2::ZERO, &item, &segments);
            });
            let drawn = crate::pixels::drawn(&shapes, 1.0);
            let row: Vec<Color32> = (30..500).map(|x| drawn[&(x, 256)]).collect();
            assert!(row.contains(&done), "{pieces} pieces: blue");
            assert_eq!(row.contains(&start), marked, "{pieces} pieces: marks");
            assert!(
                row.iter().all(|c| *c == done || *c == start),
                "{pieces} pieces: no gap"
            );
        }
    }
}
