//! The dark Mac look's own two small dialogs (this build's): the question before deleting and the
//! speed limit. The other looks keep the author's (dialogs.rs), which ask [`on`] and come here.

use egui::{FontId, Pos2, Rect, Ui, pos2, vec2};

use super::{ConfirmDelete, Outcome, SpeedChoice, SpeedSettings, delete_warning, question, window};
use crate::winui::{self, ButtonKind, r, text, text_font};

/// Are these dialogs the ones in use?
pub(super) fn on() -> bool {
    crate::maclook::dark()
}

/// A line of text.
const LINE: f32 = 16.0;
/// The room between a dialog's last button and its edge.
const FOOT: f32 = 17.0;

/// A headline's font: heavy, a little larger than the text.
fn headline() -> FontId {
    let plain = winui::tahoma();
    FontId::new(plain.size * 1.08, winui::tahoma_bold().family)
}

/// How many lines `s` takes in `room`.
fn lines(p: &egui::Painter, font: FontId, s: &str, room: f32) -> f32 {
    winui::wrap_lines_font(p, font, s, room).len() as f32
}

/// A row that is on or off: its label at the start, the switch at the end. All of it takes the
/// click.
pub(crate) struct Switch<'a> {
    label: &'a str,
    enabled: bool,
    /// The room kept before the label (an icon's).
    lead: f32,
    /// Where the label ends at the latest, when something stands between it and the switch.
    until: f32,
}

impl<'a> Switch<'a> {
    pub(crate) fn new(label: &'a str) -> Self {
        Switch {
            label,
            enabled: true,
            lead: 0.0,
            until: f32::INFINITY,
        }
    }

    pub(crate) fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    pub(crate) fn lead(mut self, lead: f32) -> Self {
        self.lead = lead;
        self
    }

    pub(crate) fn until(mut self, until: f32) -> Self {
        self.until = until;
        self
    }

    pub(crate) fn show(self, ui: &mut Ui, row: Rect, on: &mut bool) -> egui::Response {
        let label = self.label;
        let p = ui.painter().clone();
        let id = egui::Id::unique((ui.ctx().viewport_id(), "mac-switch", label));
        let sense = if self.enabled {
            egui::Sense::click()
        } else {
            egui::Sense::hover()
        };
        let resp = ui.interact(winui::rect(row), id, sense);
        let resp = winui::enter_is_not_a_click(ui, resp);
        winui::focus_on_press(&resp);
        if resp.clicked() {
            *on = !*on;
        }
        winui::expose(&resp, egui::Role::Switch, label, self.enabled, Some(*on));

        let size = vec2(30.0, 17.0);
        let ink = if self.enabled {
            winui::LIGHT_TEXT()
        } else {
            winui::LIGHT_DISABLED()
        };
        winui::fit(
            ui,
            &p,
            row.left() + self.lead,
            row.center().y + 3.0,
            label,
            ink,
            self.until.min(row.right() - size.x - 10.0),
            ("mac-switch", label),
        );
        let track = winui::rect(Rect::from_min_size(
            pos2(row.right() - size.x, row.center().y - size.y / 2.0),
            size,
        ));
        let far = if crate::phonekit::reduced_motion() {
            f32::from(u8::from(*on))
        } else {
            ui.ctx().animate_bool_with_time(id.with("far"), *on, 0.16)
        };
        let faint = |c: egui::Color32| {
            if self.enabled {
                c
            } else {
                c.gamma_multiply(0.45)
            }
        };
        let c = crate::theme::colors();
        let round = size.y / 2.0;
        p.rect_filled(
            track,
            round,
            faint(c.button_hot.lerp_to_gamma(c.progress_bar, far)),
        );
        let far = if crate::i18n::rtl() { 1.0 - far } else { far };
        let knob = pos2(
            egui::lerp(track.left() + round..=track.right() - round, far),
            track.center().y,
        );
        p.circle_filled(knob, round - 2.0, faint(egui::Color32::WHITE));
        winui::show_focus(ui, &resp, track.expand(2.0));
        resp
    }
}

/// [`Switch`] with nothing but its label.
fn switch(ui: &mut Ui, row: Rect, label: &str, on: &mut bool) {
    Switch::new(label).show(ui, row, on);
}

impl ConfirmDelete {
    /// What goes, whether its file goes too, then the answer at the right.
    pub(super) fn mac_show(&mut self, ctx: &egui::Context) -> Outcome<(bool, bool)> {
        const WIDE: f32 = 380.0;
        const LEFT: f32 = 18.0;
        const TEXT: f32 = 68.0;
        const ROOM: f32 = WIDE - LEFT - TEXT;

        let n = self.ids.len() as u64;
        let (ask, about, files);
        if n == 1 {
            ask = crate::i18n::fmt(
                // i18n: the question before deleting one download; {name} is its file's name
                crate::i18n::t("Delete \"{name}\"?"),
                &[("name", &crate::i18n::isolate(&self.name))],
            );
            about = if self.unfinished {
                // i18n: under the question before deleting a download that is not finished
                crate::i18n::t("It is not complete and will be taken off the download list.")
            } else {
                // i18n: under the question before deleting one download
                crate::i18n::t("It will be taken off the download list.")
            };
            // i18n: check box in the question before deleting one download: its file goes from the disk as well
            files = crate::i18n::t("Delete the file as well").to_owned();
        } else {
            let count = crate::i18n::integer(n);
            ask = crate::i18n::fmt(
                // i18n: the question before deleting several downloads
                &crate::i18n::tn(
                    n,
                    "Delete the {n} chosen download?",
                    "Delete the {n} chosen downloads?",
                ),
                &[("n", &count)],
            );
            // i18n: under the question before deleting several downloads
            about = crate::i18n::t("They will be taken off the download list.");
            files = crate::i18n::fmt(
                // i18n: check box in the question before deleting several downloads: their files go from the disk as well
                &crate::i18n::tn(
                    n,
                    "Delete the {n} file as well",
                    "Delete the {n} files as well",
                ),
                &[("n", &count)],
            );
        }
        // Where the finished files go: to the Trash, or (in red) for good.
        let binned = self.binned.min(self.finished);
        let good = self.finished - binned;
        let mut notes = Vec::new();
        if self.files && binned > 0 {
            let to_bin = crate::i18n::fmt(
                // i18n: under the ticked check box "Delete the file as well": the finished files go to the Trash
                &crate::i18n::tn(
                    binned,
                    "{n} file will go to the Trash.",
                    "{n} files will go to the Trash.",
                ),
                &[("n", &crate::i18n::integer(binned))],
            );
            notes.push((to_bin, winui::MUTED()));
        }
        if self.files && good > 0 {
            notes.push((delete_warning(good, 0, self.for_good), winui::ERROR()));
        }

        let measure = ctx.layer_painter(egui::LayerId::background());
        let said = lines(&measure, headline(), &ask, ROOM);
        let more = lines(&measure, winui::tahoma(), about, ROOM);
        let noted: f32 = notes
            .iter()
            .map(|(s, _)| lines(&measure, winui::tahoma(), s, ROOM - 16.0))
            .sum();
        let check = 25.0 + LINE * (said + more);
        let foot = check + 13.0 + LINE * noted + if noted > 0.0 { 6.0 } else { 0.0 } + 18.0;

        question(
            ctx,
            "confirm-delete",
            // i18n: window title: the question before deleting downloads
            "Delete downloads",
            [WIDE, foot + 21.0 + FOOT],
            false,
            winui::LIGHT_BG(),
            |ui, o| {
                let p = ui.painter().clone();
                let kind = crate::fileicons::Kind::File(if n == 1 { &self.name } else { "" });
                crate::fileicons::paint_at(ui, &p, kind, o + vec2(LEFT, 10.0), 38.0);
                let mut base = o.y + 25.0;
                for line in winui::wrap_lines_font(&p, headline(), &ask, ROOM) {
                    text_font(&p, headline(), o.x + TEXT, base, &line, winui::LIGHT_TEXT());
                    base += LINE;
                }
                let right = o.x + TEXT + ROOM;
                winui::paragraph(
                    &p,
                    o.x + TEXT,
                    base + 1.0,
                    about,
                    winui::MUTED(),
                    right,
                    LINE,
                );

                let at = o + vec2(TEXT, check);
                winui::checkbox_light(ui, at, &mut self.files, &files, true);
                let mut base = at.y + 10.0 + LINE + 2.0;
                for (note, ink) in &notes {
                    let x = at.x + 16.0;
                    let took = winui::paragraph(&p, x, base, note, *ink, right, LINE);
                    base += LINE * took as f32;
                }

                winui::checkbox_light(
                    ui,
                    o + vec2(LEFT, foot + 3.0),
                    &mut self.dont_show,
                    "Don't ask again",
                    true,
                );
                let answers = winui::buttons_light_right(
                    ui,
                    o,
                    WIDE - LEFT,
                    foot,
                    &[
                        ("Cancel", ButtonKind::Normal),
                        ("Delete", ButtonKind::Default),
                    ],
                );
                if answers[0].clicked() || winui::escape_pressed(ui) {
                    Outcome::Closed
                } else if answers[1].clicked() || winui::enter_pressed(ui) {
                    Outcome::Done((self.files, self.dont_show))
                } else {
                    Outcome::Open
                }
            },
        )
    }
}

impl SpeedSettings {
    /// A row for each setting, its value at the right; the shared limit's own rows only while it
    /// is on.
    pub(super) fn mac_show(&mut self, ctx: &egui::Context) -> Outcome<SpeedChoice> {
        const WIDE: f32 = 400.0;
        const LEFT: f32 = 20.0;
        const RIGHT: f32 = WIDE - LEFT;
        const ROW: f32 = 38.0;
        const INNER: f32 = 34.0;

        // i18n: Speed limit window, the note under its rows
        let note = crate::i18n::t(
            "Too low a limit can make the server break the connection. A file that can't be resumed then starts over.",
        );
        let measure = ctx.layer_painter(egui::LayerId::background());
        let noted = lines(&measure, winui::tahoma(), note, RIGHT - LEFT);
        let inner = if self.global_on {
            2.0 * INNER + 4.0
        } else {
            0.0
        };
        let rows = 2.0 + 3.0 * ROW + inner;
        let foot = rows + 24.0 + LINE * (noted - 1.0) + 20.0;

        window(
            ctx,
            "speed-settings",
            // i18n: window title: how fast downloads may go
            "Speed limit",
            [WIDE, foot + 21.0 + FOOT],
            false,
            winui::LIGHT_BG(),
            |ui, o| {
                let p = ui.painter().clone();
                let row = |from: f32, top: f32, h: f32| {
                    Rect::from_min_max(
                        o + vec2(from, 2.0 + top),
                        pos2(o.x + RIGHT, o.y + 2.0 + top + h),
                    )
                };
                let line = |y: f32| winui::etched_h(&p, o.x + LEFT, o.y + 2.0 + y, RIGHT - LEFT);

                // i18n: Speed limit window: a number of kilobytes per second follows
                let each = crate::i18n::t("Highest speed for each file");
                speed(ui, row(LEFT, 0.0, ROW), each, &mut self.kb);
                line(ROW);
                switch(
                    ui,
                    row(LEFT, ROW, ROW),
                    // i18n: Speed limit window, a switch: the limit for each file is on whenever the app starts
                    crate::i18n::t("Turn the limit on whenever the app opens"),
                    &mut self.on_startup,
                );
                line(2.0 * ROW);
                switch(
                    ui,
                    row(LEFT, 2.0 * ROW, ROW),
                    // i18n: Speed limit window, a switch: one limit that all downloads share
                    crate::i18n::t("One limit for all downloads"),
                    &mut self.global_on,
                );
                // As the window was laid out: the click above shows them in the next frame.
                if inner > 0.0 {
                    // i18n: Speed limit window: a number of kilobytes per second follows, shared by all downloads
                    let all = crate::i18n::t("Speed for all of them");
                    let at = row(LEFT + 16.0, 3.0 * ROW, INNER);
                    speed(ui, at, all, &mut self.global_kb);
                    switch(
                        ui,
                        row(LEFT + 16.0, 3.0 * ROW + INNER, INNER),
                        crate::i18n::t("Only while I'm using the computer"),
                        &mut self.only_active,
                    );
                }
                line(3.0 * ROW + inner);
                winui::paragraph(
                    &p,
                    o.x + LEFT,
                    o.y + rows + 24.0,
                    note,
                    winui::MUTED(),
                    o.x + RIGHT,
                    LINE,
                );

                let answers = winui::buttons_light_right(
                    ui,
                    o,
                    RIGHT,
                    foot,
                    &[("Cancel", ButtonKind::Normal), ("OK", ButtonKind::Default)],
                );
                if answers[0].clicked() || winui::escape_pressed(ui) {
                    Outcome::Closed
                } else if answers[1].clicked() || winui::enter_pressed(ui) {
                    Outcome::Done(SpeedChoice {
                        kb: winui::number_in(&self.kb, 1, 9_999_999),
                        on_startup: self.on_startup,
                        global_on: self.global_on,
                        global_kb: winui::number_in(&self.global_kb, 1, 9_999_999),
                        only_active: self.only_active,
                    })
                } else {
                    Outcome::Open
                }
            },
        )
    }
}

/// A row that asks for a speed: `label` at its start, the box and its unit at its end.
fn speed(ui: &mut Ui, row: Rect, label: &str, value: &mut String) {
    let p = ui.painter().clone();
    let ink = winui::LIGHT_TEXT();
    let base = row.center().y + 3.0;
    let unit = crate::i18n::t("KBytes/sec");
    let unit_x = row.right() - winui::text_width(&p, unit).ceil();
    text(&p, row.left(), base, label, ink);
    text(&p, unit_x, base, unit, ink);
    let at = r(
        Pos2::ZERO,
        unit_x - 8.0 - 64.0,
        row.center().y - 11.5,
        64.0,
        23.0,
    );
    let resp = winui::number_field(ui, at, value, 1, 9_999_999, true, winui::LIGHT_BG());
    winui::name(&resp, label);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One frame of `show`, with `key` pressed in it.
    fn frame<T>(
        ctx: &egui::Context,
        key: Option<egui::Key>,
        mut show: impl FnMut(&egui::Context) -> Outcome<T>,
    ) -> Outcome<T> {
        let events = key
            .map(|key| egui::Event::Key {
                key,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            })
            .into_iter()
            .collect();
        let input = egui::RawInput {
            events,
            ..Default::default()
        };
        let mut said = Outcome::Open;
        let mut out = ctx.run_ui(input, |ui| said = show(ui.ctx()));
        out.textures_delta.clear();
        said
    }

    fn question_of(ids: Vec<u64>, files: bool, finished: u64) -> ConfirmDelete {
        crate::theme::set_here(Some("mac-dark"));
        assert!(on());
        ConfirmDelete::new(ids, "Report.pdf".to_owned(), None, files, finished)
    }

    /// Enter deletes and Escape doesn't, as in the author's question.
    #[test]
    fn delete_answers_enter_and_escape() {
        for (key, deletes) in [(egui::Key::Enter, true), (egui::Key::Escape, false)] {
            let ctx = egui::Context::default();
            let mut dlg = question_of(vec![1, 2], true, 2);
            assert!(matches!(frame(&ctx, None, |c| dlg.show(c)), Outcome::Open));
            match frame(&ctx, Some(key), |c| dlg.show(c)) {
                Outcome::Done((files, dont_ask)) => {
                    assert!(deletes && files && !dont_ask);
                }
                Outcome::Closed => assert!(!deletes),
                Outcome::Open => panic!("{key:?} did nothing"),
            }
        }
    }

    /// The switches turn by the keyboard; the shared limit's rows come with it, and OK takes
    /// what they say.
    #[test]
    fn the_speed_limits_switches_are_what_ok_takes() {
        crate::theme::set_here(Some("mac-dark"));
        let ctx = egui::Context::default();
        let settings = crate::settings::Settings {
            limiter_on_startup: false,
            global_limit_on: false,
            global_only_active: false,
            ..Default::default()
        };
        let mut dlg = SpeedSettings::new(&settings);
        for _ in 0..2 {
            assert!(matches!(frame(&ctx, None, |c| dlg.show(c)), Outcome::Open));
        }
        for label in [
            "One limit for all downloads",
            "Only while I'm using the computer",
        ] {
            let id = egui::Id::unique((egui::ViewportId::ROOT, "mac-switch", label));
            assert!(ctx.read_response(id).is_some(), "{label} is shown");
            ctx.memory_mut(|m| m.request_focus(id));
            frame(&ctx, None, |c| dlg.show(c));
            frame(&ctx, Some(egui::Key::Space), |c| dlg.show(c));
            frame(&ctx, None, |c| dlg.show(c));
        }
        let Outcome::Done(choice) = frame(&ctx, Some(egui::Key::Enter), |c| dlg.show(c)) else {
            panic!("Enter is OK");
        };
        assert!(choice.global_on && choice.only_active && !choice.on_startup);
        assert_eq!(choice.kb, settings.speed_limit_kb);
        assert_eq!(choice.global_kb, settings.global_limit_kb);
    }
}
