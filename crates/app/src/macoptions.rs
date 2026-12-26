//! The dark Mac look's own Options window (this build's): the pages down the left, one page of
//! rows at the right, a switch, a list, a box or a button at a row's end. The other looks keep the
//! author's tabs (options.rs), which asks [`on`] and comes here for the window's inside; the draft,
//! the dialogs over it and what OK does are the author's.

use std::cell::Cell;

use egui::Color32;

use super::*;
use crate::dialogs::mac::Switch;
use crate::palette::Palette;

/// Is this window the one in use?
pub(super) fn on() -> bool {
    crate::maclook::dark()
}

const WIDE: f32 = 780.0;
const TALL: f32 = 568.0;
/// The window's inside.
pub(super) const SIZE: [f32; 2] = [WIDE, TALL];
/// The pages' column.
const SIDE: f32 = 206.0;
/// Cancel and OK's strip.
const FOOT: f32 = 50.0;
/// A page's margin at its two sides.
const EDGE: f32 = 26.0;
/// A row, and one that belongs to the row above it.
const ROW: f32 = 42.0;
const INNER: f32 = 36.0;
/// A box, a list or a button.
const BOX: f32 = 25.0;
/// Between two of them.
const GAP: f32 = 8.0;
/// A line of a note.
const LINE: f32 = 17.0;

pub(super) const PAGE: Color32 = Color32::from_rgb(0x1f, 0x1f, 0x1f);
const COLUMN: Color32 = Color32::from_rgb(0x18, 0x18, 0x18);
const CHOSEN: Color32 = Color32::from_rgb(0x3a, 0x3a, 0x3a);
const RULE: Color32 = Color32::from_rgb(0x2f, 0x2f, 0x2f);

/// The theme's colours with the controls made for this window's darker page, and the same with a
/// button drawn as a box (the lists to choose from).
struct Tones {
    page: Palette,
    lists: Palette,
}

fn tones() -> &'static Tones {
    thread_local! {
        static MADE: Cell<Option<(&'static Palette, &'static Tones)>> = const { Cell::new(None) };
    }
    let from = crate::theme::colors();
    if let Some((of, made)) = MADE.get()
        && std::ptr::eq(of, from)
    {
        return made;
    }
    let grey = Color32::from_gray;
    let page = Palette {
        etch_shadow: RULE,
        button: grey(0x3e),
        button_border: grey(0x3e),
        button_bottom: grey(0x3e),
        button_hot: grey(0x4a),
        button_pressed: grey(0x34),
        button_disabled: grey(0x2a),
        button_disabled_border: grey(0x2a),
        field: grey(0x2a),
        field_border: grey(0x3e),
        field_bottom: grey(0x3e),
        field_disabled: grey(0x24),
        field_disabled_border: grey(0x30),
        field_readonly: grey(0x24),
        field_readonly_border: grey(0x30),
        ..*from
    };
    let lists = Palette {
        button: page.field,
        button_border: page.field_border,
        button_bottom: page.field_border,
        button_hot: grey(0x33),
        button_pressed: grey(0x26),
        ..page
    };
    // As the themes themselves: made once for each theme used, kept while the program runs.
    let made: &'static Tones = Box::leak(Box::new(Tones { page, lists }));
    MADE.set(Some((from, made)));
    made
}

/// The pages in the column's order, in its three groups: number, icon, name.
fn pages() -> [[(usize, Icon, &'static str); 4]; 3] {
    [
        [
            (0, Icon::PageGeneral, crate::i18n::mark("General")),
            (3, Icon::PageDownloads, crate::i18n::mark("Downloads")),
            (1, Icon::PageFileTypes, crate::i18n::mark("File types")),
            // i18n: Options, a page's name: the folders downloads are saved in
            (2, Icon::PageSaveTo, crate::i18n::mark("Download folders")),
        ],
        [
            (4, Icon::PageConnection, crate::i18n::mark("Connection")),
            (5, Icon::PageProxy, crate::i18n::mark("Proxy")),
            // i18n: Options, a page's name: user names and passwords for sites
            (6, Icon::PageLogins, crate::i18n::mark("Sign-ins")),
            // i18n: Options, a page's name: accounts of debrid services
            (7, Icon::PageLogins, crate::i18n::mark("Debrid accounts")),
        ],
        [
            // i18n: Options, a page's name: extracting downloaded archives, and Link grabber
            (10, Icon::PageArchives, crate::i18n::mark("Extraction")),
            (8, Icon::PageSounds, crate::i18n::mark("Sounds")),
            (9, Icon::PageRegional, crate::i18n::mark("Dates and times")),
            (
                REMOTE_PAGE,
                Icon::PageRemote,
                crate::i18n::mark("Remote control"),
            ),
        ],
    ]
}

/// A page being laid out from its top: rows between `left` and `right`.
struct Page<'a> {
    ui: &'a mut Ui,
    left: f32,
    right: f32,
    y: f32,
    /// Nothing under the last heading yet: the next row has no line above it.
    fresh: bool,
}

impl Page<'_> {
    fn painter(&self) -> egui::Painter {
        self.ui.painter().clone()
    }

    /// A part's title.
    fn heading(&mut self, title: &str) {
        self.heading_line(title);
        self.y += 4.0;
    }

    /// A part's title with its button at the end. The button.
    fn heading_with(&mut self, title: &str, button: &str, enabled: bool) -> egui::Response {
        let line = self.heading_line(title);
        let mut end = line.right();
        let resp = self.button(line, &mut end, button, enabled);
        winui::name(
            &resp,
            &format!("{}: {}", crate::i18n::t(title), crate::i18n::t(button)),
        );
        self.y += 4.0;
        resp
    }

    fn heading_line(&mut self, title: &str) -> Rect {
        self.y += 20.0;
        let line = Rect::from_min_max(pos2(self.left, self.y), pos2(self.right, self.y + BOX));
        let plain = winui::tahoma();
        let font = egui::FontId::new(plain.size * 1.15, winui::tahoma_bold().family);
        winui::text_font(
            &self.painter(),
            font,
            line.left(),
            line.top() + 18.0,
            crate::i18n::t(title),
            LIGHT_TEXT(),
        );
        self.y += BOX;
        self.fresh = true;
        line
    }

    /// The next row, a line over it unless it is the first of its part.
    fn row(&mut self) -> Rect {
        if !self.fresh {
            let p = self.painter();
            winui::etched_h(&p, self.left, self.y - 1.0, self.right - self.left);
        }
        self.place(0.0, ROW)
    }

    /// The next row, one that belongs to the row above it.
    fn inner(&mut self) -> Rect {
        self.place(20.0, INNER)
    }

    fn place(&mut self, from: f32, tall: f32) -> Rect {
        self.fresh = false;
        let row = Rect::from_min_max(
            pos2(self.left + from, self.y),
            pos2(self.right, self.y + tall),
        );
        self.y += tall;
        row
    }

    /// Where a control `w` wide goes in `row`: it ends at `end`, which moves before it.
    fn at(row: Rect, end: &mut f32, w: f32) -> Rect {
        let top = (row.center().y - BOX / 2.0).round();
        let rc = r(Pos2::ZERO, *end - w, top, w, BOX);
        *end -= w + GAP;
        rc
    }

    /// `label` (in the user's language) at `row`'s start, up to `end`.
    fn label(&mut self, row: Rect, label: &str, end: f32) {
        self.say(row, row.left(), label, LIGHT_TEXT(), end);
    }

    fn say(&mut self, row: Rect, x: f32, s: &str, ink: Color32, end: f32) {
        let p = self.painter();
        let base = row.center().y + 3.0;
        winui::fit(
            self.ui,
            &p,
            x,
            base,
            s,
            ink,
            end,
            ("mac-options", s.to_owned()),
        );
    }

    /// `s`, a value, ending at `end` in `row` after the label `after`; whole on hover, and its
    /// menu copies it.
    fn value(&mut self, row: Rect, end: &mut f32, s: &str, ink: Color32, after: &str) {
        let p = self.painter();
        let from = row.left() + winui::text_width(&p, after) + 20.0;
        let base = row.center().y + 3.0;
        let (drawn, cut) = winui::text_right_within(&p, *end, base, s, ink, from);
        if !s.is_empty() {
            winui::copyable(self.ui, drawn, ("mac-value", s.to_owned()), s, cut);
        }
        *end = winui::rect(drawn).left() - GAP;
    }

    /// The button `label` (English) ending at `end` in `row`.
    fn button(&mut self, row: Rect, end: &mut f32, label: &str, enabled: bool) -> egui::Response {
        let w = winui::button_width(&self.painter(), label, 60.0).min(230.0);
        let rc = Self::at(row, end, w);
        let kind = if enabled {
            ButtonKind::Normal
        } else {
            ButtonKind::Disabled
        };
        winui::button_light(self.ui, rc, label, kind, false)
    }

    /// A row whose only control is a button.
    fn button_row(&mut self, label: &str, button: &str) -> bool {
        let label = crate::i18n::t(label);
        let row = self.row();
        let mut end = row.right();
        let resp = self.button(row, &mut end, button, true);
        winui::name(&resp, label);
        self.label(row, label, end);
        resp.clicked()
    }

    /// A row that is on or off.
    fn switch(&mut self, label: &str, on: &mut bool) -> egui::Response {
        let row = self.row();
        Switch::new(crate::i18n::t(label)).show(self.ui, row, on)
    }

    fn inner_switch(&mut self, label: &str, on: &mut bool, enabled: bool) -> egui::Response {
        let row = self.inner();
        Switch::new(crate::i18n::t(label))
            .enabled(enabled)
            .show(self.ui, row, on)
    }

    /// The list `items` (English, or data) ending at `end` in `row`, `at` the one chosen now.
    fn list(
        &mut self,
        row: Rect,
        end: &mut f32,
        items: &[&str],
        icons: &[winui::ItemIcon],
        at: usize,
        id: &str,
    ) -> Option<usize> {
        let p = self.painter();
        let widest = items
            .iter()
            .map(|s| winui::text_width(&p, crate::i18n::t(s)))
            .fold(0.0, f32::max);
        let icon = if icons.is_empty() {
            0.0
        } else {
            winui::ITEM_ICON_ROOM
        };
        let w = (widest + icon + 34.0).ceil().clamp(96.0, 270.0);
        let rc = Self::at(row, end, w);
        crate::theme::within(&tones().lists, || {
            winui::combo_light_icons(self.ui, rc, items, icons, at, true, id)
        })
    }

    /// A row that is a choice from `items`.
    fn list_row(
        &mut self,
        inner: bool,
        label: &str,
        items: &[&str],
        at: usize,
        id: &str,
    ) -> Option<usize> {
        let row = if inner { self.inner() } else { self.row() };
        let label = crate::i18n::t(label);
        let mut end = row.right();
        // First, so that the list is named by it.
        self.label(row, label, row.right() - 104.0);
        self.list(row, &mut end, items, &[], at, id)
    }

    /// A number box ending at `end` in `row`.
    fn number(
        &mut self,
        row: Rect,
        end: &mut f32,
        value: &mut String,
        range: std::ops::RangeInclusive<u64>,
        name: &str,
    ) -> egui::Response {
        let rc = Self::at(row, end, 64.0);
        let (min, max) = (*range.start(), *range.end());
        let resp = winui::spin_box(self.ui, rc, value, min, max, true, name);
        winui::name(&resp, name);
        resp
    }

    /// `unit` ending at `end` in `row`.
    fn unit(&mut self, row: Rect, end: &mut f32, unit: &str) {
        let p = self.painter();
        let unit = crate::i18n::t(unit);
        let w = winui::text_width(&p, unit).ceil();
        text(&p, *end - w, row.center().y + 3.0, unit, LIGHT_TEXT());
        *end -= w + GAP;
    }

    /// A row that asks for a number.
    fn number_row(
        &mut self,
        label: &str,
        value: &mut String,
        range: std::ops::RangeInclusive<u64>,
        unit: Option<&str>,
    ) -> egui::Response {
        let label = crate::i18n::t(label);
        let row = self.row();
        let mut end = row.right();
        if let Some(unit) = unit {
            self.unit(row, &mut end, unit);
        }
        let resp = self.number(row, &mut end, value, range, label);
        self.label(row, label, end);
        resp
    }

    /// A text box `w` wide ending at `end` in `row`; `hint` in it while it is empty.
    fn field(
        &mut self,
        row: Rect,
        end: &mut f32,
        w: f32,
        value: &mut String,
        hint: &str,
        name: &str,
    ) -> egui::Response {
        let rc = Self::at(row, end, w);
        let resp = winui::edit_light(self.ui, rc, value, true, false);
        winui::name(&resp, name);
        if value.is_empty() && !hint.is_empty() && !resp.has_focus() {
            let x = winui::rect(rc).left() + 6.0;
            text(
                &self.painter(),
                x,
                winui::label_beside(rc),
                crate::i18n::t(hint),
                winui::MUTED(),
            );
        }
        resp
    }

    /// Text on the page's whole width, under the rows.
    fn note(&mut self, s: &str, ink: Color32) {
        let p = self.painter();
        let lines = winui::paragraph(&p, self.left, self.y + 19.0, s, ink, self.right, LINE);
        self.y += 14.0 + LINE * lines as f32;
    }

    /// A box of several lines.
    fn area(&mut self, value: &mut String, id: &str, tall: f32) {
        let rc = r(
            Pos2::ZERO,
            self.left,
            self.y + 4.0,
            self.right - self.left,
            tall,
        );
        multiline(self.ui, rc, value, id, true);
        self.y += tall + 8.0;
    }
}

impl OptionsDialog {
    /// The window's inside: `Done` on OK, `Closed` on Cancel and Escape.
    pub(super) fn mac_inside(
        &mut self,
        ui: &mut Ui,
        o: Pos2,
        downloads: &std::path::Path,
        modal: bool,
    ) -> Outcome<()> {
        // The title bar in the page's colour, once for each opening.
        #[cfg(target_os = "macos")]
        {
            let opening = crate::dialogs::opening_key(ui.ctx());
            let opened = ui.data(|d| d.get_temp::<u64>(opening)).unwrap_or(0);
            let key = egui::Id::unique("mac-options-bar");
            if ui.data(|d| d.get_temp::<u64>(key)) != Some(opened) {
                if crate::unix::macos_bar(crate::i18n::t("Options"), PAGE) {
                    ui.data_mut(|d| d.insert_temp(key, opened));
                } else {
                    ui.ctx().request_repaint();
                }
            }
        }
        crate::theme::within(&tones().page, || {
            self.mac_side(ui, o);
            self.mac_page(ui, o, downloads);
            self.mac_foot(ui, o, modal)
        })
    }

    /// The pages' column, and under them the settings' export and the help.
    fn mac_side(&mut self, ui: &mut Ui, o: Pos2) {
        const ITEM: f32 = 30.0;
        const FROM: f32 = 10.0;
        const BETWEEN: f32 = 17.0;
        let p = ui.painter().clone();
        let line = |a: Pos2, b: Pos2| {
            let line = Rect::from_two_pos(a, b);
            p.rect_filled(winui::rect(line), 0.0, RULE);
        };
        p.rect_filled(r(o, 0.0, 0.0, SIDE, TALL), 0.0, COLUMN);
        line(o + vec2(SIDE, 0.0), o + vec2(SIDE + 1.0, TALL));
        line(o, o + vec2(WIDE, 1.0));

        let pages = pages();
        let order: Vec<usize> = pages.iter().flatten().map(|(page, ..)| *page).collect();
        let at = order.iter().position(|p| *p == self.page).unwrap_or(0);
        let mut go = winui::tab_keys(ui, order.len(), at).map(|i| order[i]);

        let top = |i: usize| 12.0 + ITEM * i as f32 + BETWEEN * (i / 4) as f32;
        // The mark slides to the page chosen.
        let mark = if crate::phonekit::reduced_motion() {
            top(at)
        } else {
            let key = egui::Id::unique((ui.ctx().viewport_id(), "mac-options-mark"));
            ui.ctx().animate_value_with_time(key, top(at), 0.16)
        };
        p.rect_filled(r(o, FROM, mark, SIDE - 2.0 * FROM, ITEM), 8.0, CHOSEN);

        for (i, (page, icon, name)) in pages.iter().flatten().enumerate() {
            let y = top(i);
            if i > 0 && i % 4 == 0 {
                let y = y - (BETWEEN + 1.0) / 2.0;
                line(o + vec2(20.0, y), o + vec2(SIDE - 20.0, y + 1.0));
            }
            let rc = r(o, FROM, y, SIDE - 2.0 * FROM, ITEM);
            let id = egui::Id::unique((ui.ctx().viewport_id(), "mac-options-page", *page));
            let resp = ui.interact(rc, id, Sense::click());
            winui::focus_on_press(&resp);
            let name = crate::i18n::t(name);
            let chosen = *page == self.page;
            winui::expose(&resp, egui::Role::Tab, name, true, Some(chosen));
            winui::position_in_set(&resp, i, order.len());
            if resp.hovered() && !chosen {
                p.rect_filled(rc, 8.0, Color32::from_white_alpha(10));
            }
            if resp.clicked() {
                go = Some(*page);
            }
            if resp.has_focus() {
                let to = if winui::take_key(ui, egui::Key::ArrowDown) {
                    Some((i + 1).min(order.len() - 1))
                } else if winui::take_key(ui, egui::Key::ArrowUp) {
                    Some(i.saturating_sub(1))
                } else {
                    None
                };
                if let Some(to) = to {
                    go = Some(order[to]);
                    let next =
                        egui::Id::unique((ui.ctx().viewport_id(), "mac-options-page", order[to]));
                    ui.memory_mut(|m| m.request_focus(next));
                }
            }
            icon.image(true)
                .paint_at(ui, r(o, FROM + 9.0, y + 6.5, 17.0, 17.0));
            winui::fit(
                ui,
                &p,
                o.x + FROM + 36.0,
                o.y + y + 18.0,
                name,
                LIGHT_TEXT(),
                o.x + SIDE - FROM - 6.0,
                ("mac-options-name", i),
            );
            if winui::keyboard_in_use(ui.ctx()) {
                winui::show_focus(ui, &resp, rc);
            }
        }
        if let Some(page) = go {
            self.page = page;
        }

        let quiet = |ui: &mut Ui, y: f32, label: &str| {
            let label = crate::i18n::t(label);
            let rc = r(o, FROM, y, SIDE - 2.0 * FROM, 26.0);
            let id = egui::Id::unique((ui.ctx().viewport_id(), "mac-options-foot", label));
            let resp = ui.interact(rc, id, Sense::click());
            winui::focus_on_press(&resp);
            winui::expose(&resp, egui::Role::Button, label, true, None);
            let ink = if resp.hovered() {
                LIGHT_TEXT()
            } else {
                winui::MUTED()
            };
            winui::fit(
                ui,
                &p,
                o.x + FROM + 9.0,
                o.y + y + 17.0,
                label,
                ink,
                o.x + SIDE - FROM,
                ("mac-options-foot", label),
            );
            winui::show_focus(ui, &resp, rc);
            resp.clicked()
        };
        // i18n: Options: opens the window that saves the settings to a file and brings them back
        if quiet(ui, TALL - 62.0, "Export or import settings...") {
            self.sub = Some(Sub::Transfer);
        }
        if quiet(ui, TALL - 36.0, "Help") {
            crate::help::open_page("options.md");
        }
    }

    /// The page chosen, scrolled when it is taller than the window.
    fn mac_page(&mut self, ui: &mut Ui, o: Pos2, downloads: &std::path::Path) {
        let view = Rect::from_min_max(o + vec2(SIDE + 1.0, 1.0), o + vec2(WIDE - 2.0, TALL - FOOT));
        let page = self.page;
        let opening = crate::dialogs::opening_key(ui.ctx());
        let opened = ui.data(|d| d.get_temp::<u64>(opening)).unwrap_or(0);
        let key = egui::Id::unique(("mac-options-scroll", page, opened));
        let tall_key = key.with("tall");
        let tall = ui.data(|d| d.get_temp::<f32>(tall_key)).unwrap_or(0.0);
        let wide = view.width() - crate::scrollbar::THICK;
        let screen = winui::rect(view);
        let mut room = ui.new_child(egui::UiBuilder::new().max_rect(screen));
        room.set_clip_rect(screen.intersect(ui.clip_rect()));
        let now = crate::scale::pane(&mut room, key, vec2(wide, tall), |ui, at| {
            // Where the page is with nothing scrolled, whatever the interface's direction.
            let up = screen.min.y - at.y;
            winui::scrolled(page, up, || {
                let mut page = Page {
                    ui,
                    left: view.left() + EDGE,
                    right: view.right() - EDGE + 2.0,
                    y: at.y + 4.0,
                    fresh: true,
                };
                match self.page {
                    0 => self.mac_general(&mut page),
                    1 => self.mac_file_types(&mut page),
                    2 => self.mac_folders(&mut page, downloads),
                    3 => self.mac_downloads(&mut page),
                    4 => self.mac_connection(&mut page),
                    5 => self.mac_proxy(&mut page),
                    6 => self.mac_logins(&mut page),
                    7 => self.mac_accounts(&mut page),
                    8 => self.mac_sounds(&mut page),
                    10 => self.mac_archives(&mut page),
                    REMOTE_PAGE => self.mac_remote(&mut page),
                    _ => self.mac_regional(&mut page),
                }
                page.y + 16.0 - at.y
            })
        });
        if (now - tall).abs() > 0.5 {
            ui.data_mut(|d| d.insert_temp(tall_key, now));
            ui.ctx().request_repaint();
        }
    }

    fn mac_foot(&mut self, ui: &mut Ui, o: Pos2, modal: bool) -> Outcome<()> {
        let p = ui.painter().clone();
        let top = TALL - FOOT;
        p.rect_filled(r(o, SIDE + 1.0, top, WIDE - SIDE - 1.0, 1.0), 0.0, RULE);
        let answers = winui::buttons_light_right(
            ui,
            o,
            WIDE - 20.0,
            top + 14.0,
            &[("Cancel", ButtonKind::Normal), ("OK", ButtonKind::Default)],
        );
        if modal {
            Outcome::Open
        } else if answers[0].clicked() || winui::escape_pressed(ui) {
            Outcome::Closed
        } else if answers[1].clicked() || winui::enter_pressed(ui) {
            Outcome::Done(())
        } else {
            Outcome::Open
        }
    }

    // ---- pages --------------------------------------------------------------------------

    fn mac_general(&mut self, page: &mut Page) {
        let portable = mdm_ipc::portable_dir().is_some();
        if portable {
            self.s.launch_on_startup = false;
        }
        let tray = crate::tray::available();
        let was_counted = self.s.stats_record;
        let s = &mut self.s;

        // i18n: Options, General: a part's title: what the app itself does
        page.heading("Application");
        let row = page.row();
        // i18n: Options, General, a switch
        Switch::new(crate::i18n::t("Open the app when the computer starts"))
            .enabled(!portable)
            .show(page.ui, row, &mut s.launch_on_startup);
        let row = page.row();
        // i18n: Options, General, a switch: closing the window leaves the app running
        Switch::new(crate::i18n::t(
            "Keep the app running when its window closes",
        ))
        .enabled(tray || !s.tray_icon)
        .show(page.ui, row, &mut s.close_to_tray);
        if s.close_to_tray {
            page.inner_switch(
                // i18n: Options, General, a switch
                "Hide the Dock icon when the window closes",
                &mut s.hide_dock_on_close,
                tray && s.tray_icon,
            );
        }
        self.mac_hotkey(page);
        let row = page.row();
        // i18n: Options, General, a switch: crash reports are sent by themselves
        let label = crate::i18n::t("Send error reports automatically");
        let filed = crate::crashsend::last_issue().filter(|_| self.crash_read);
        let mut end = row.right();
        if let Some(n) = filed {
            end -= 46.0;
            let last = crate::i18n::fmt(
                crate::i18n::t("Last report: #{number}"),
                &[("number", &n.to_string())],
            );
            end -= winui::text_width(&page.painter(), &last);
        }
        let resp = Switch::new(label)
            .enabled(self.crash_read)
            .until(end - GAP)
            .show(page.ui, row, &mut self.crash_send);
        resp.on_hover_text(crate::i18n::t(
            "Checked, a crash, freeze or internal error is reported to MDM's developers by itself: where in MDM's code it happened, and which MDM and system it ran on. Nothing personal. Unchecked, the crash report window offers to send each report from your browser",
        ));
        if let Some(n) = filed {
            let last = crate::i18n::fmt(
                crate::i18n::t("Last report: #{number}"),
                &[("number", &n.to_string())],
            );
            let p = page.painter();
            if winui::link(
                page.ui,
                &p,
                end,
                row.center().y + 3.0,
                &last,
                "crash-last-issue",
            ) {
                crate::launch::open(mdm_crash::auto::issue_url(n));
            }
        }

        let s = &mut self.s;
        // i18n: Options, General: a part's title: the icon in macOS's menu bar
        page.heading("Menu bar");
        page.switch(
            // i18n: Options, General, a switch: the app's icon in macOS's menu bar
            "Show an icon in the menu bar",
            &mut s.tray_icon,
        )
        .on_hover_text(crate::i18n::t(
            "Unchecked, MDM runs without an icon: start MDM again to bring back a closed window",
        ));
        if s.tray_icon {
            page.inner_switch(
                // i18n: Options, General, a switch: a click on the menu bar's icon shows what is downloading
                "Click the icon to see what is downloading",
                &mut s.tray_panel,
                tray,
            );
            page.inner_switch(
                // i18n: Options, General, a switch: Minimize hides the window, the menu bar's icon stays
                "Minimize the window to the menu bar",
                &mut s.minimize_to_tray,
                tray,
            );
        }

        // i18n: Options, General: a part's title: the list of downloads
        page.heading("Download list");
        page.switch(
            // i18n: Options, General, a switch: copying a link offers to download it
            "Offer to download copied links",
            &mut s.clipboard_autostart,
        );
        // i18n: Options, General, a switch: a question comes before a download is deleted
        page.switch("Ask before deleting", &mut s.confirm_delete);
        page.switch(
            // i18n: Options, General, a switch: deleted files don't go to the Trash
            "Delete files for good, not to the Trash",
            &mut s.delete_for_good,
        );
        page.switch(
            // i18n: Options, General, a switch: downloads from a private (incognito) window stay in the list
            "Keep downloads from private windows",
            &mut s.keep_private_downloads,
        )
        .on_hover_text(crate::i18n::t(
            "Checked, downloads from a browser's private window are saved in the list and are still there when MDM restarts; unchecked, they are kept in memory only and are gone when MDM closes. Their cookies are never saved",
        ));
        page.switch("Keep download statistics", &mut s.stats_record)
            .on_hover_text(crate::i18n::t(
                "Checked, each download that finishes, fails or is removed before finishing is counted in Downloads → Statistics: its size, time, site name and outcome, kept on this computer only. Unchecked, nothing is counted",
            ));
        // As the author's page: turned off, whether what was counted so far goes too.
        if was_counted && !s.stats_record {
            self.stats_ask = Some(crate::dialogs::Confirm::new(
                crate::i18n::mark("Download statistics"),
                crate::i18n::t(
                    "New downloads won't be counted any more. Delete the statistics kept so far as well? Yes deletes them when you press OK; No keeps them.",
                )
                .to_owned(),
            ));
        } else if s.stats_record {
            self.delete_stats = false;
        }

        // i18n: Options, General: a part's title: the browsers the app takes downloads from
        let test = page.heading_with("Browsers", "Check the connection...", true);
        for (name, on) in &mut s.browsers {
            let row = page.row();
            Switch::new(name).lead(29.0).show(page.ui, row, on);
            let p = page.painter();
            let at = r(Pos2::ZERO, row.left(), row.top() + 11.0, 20.0, 20.0);
            winui::browser_icon(page.ui, &p, name, None, winui::rect(at), LIGHT_TEXT());
        }
        // i18n: Options, General, a switch
        page.switch("Advanced integration", &mut s.advanced_integration);
        let keys = page.button_row(
            // i18n: Options, General: beside a button: the keys that, held during a click in the browser, keep a download from the app or force it there
            "Keys that prevent or force a download",
            // i18n: Options, General: button: change the keys
            "Change keys...",
        );
        // i18n: Options, General: beside a button: the download button over videos on web pages
        let panels = page.button_row("Download button on web pages", "Edit...");
        if test.clicked() {
            let tester = crate::extension::Tester::new(self.s.advanced_integration);
            self.sub = Some(Sub::Test(tester));
        } else if keys {
            self.sub = Some(Sub::Keys(
                self.s.capture_opened,
                self.s.capture_bypass_key.clone(),
            ));
        } else if panels {
            self.sub = Some(Sub::Panels(
                self.s.video_panel,
                PanelSize::of(&self.s),
                mdm_ipc::capture::clean_video_panel_scale(self.s.video_panel_scale),
                self.s.video_panel_sites.clone(),
                String::new(),
            ));
        }
    }

    /// The shortcut that shows or hides the window: a click on its box, then the keys.
    fn mac_hotkey(&mut self, page: &mut Page) {
        const W: f32 = 140.0;
        let s = &mut self.s;
        let row = page.row();
        let mut end = row.right();
        if (!s.show_hide_hotkey.is_empty() || self.recording_hotkey)
            && page.button(row, &mut end, "Clear", true).clicked()
        {
            s.show_hide_hotkey.clear();
            self.recording_hotkey = false;
        }
        let rc = Page::at(row, &mut end, W);
        // i18n: Options, General: label before the box with the keys that show or hide the window
        let label = crate::i18n::t("Shortcut to show or hide the window");
        let taken = self.hotkey_taken && !self.recording_hotkey && !s.show_hide_hotkey.is_empty();
        if taken {
            let said = crate::i18n::t("This shortcut is already in use");
            page.say(row, row.left(), said, winui::ERROR(), end);
        } else {
            page.label(row, label, end);
        }
        let resp = page
            .ui
            .interact(rc, egui::Id::unique("hotkey-recorder"), Sense::click());
        winui::expose(&resp, egui::Role::Button, label, true, None);
        if resp.clicked() {
            self.recording_hotkey = !self.recording_hotkey;
        }
        if self.recording_hotkey {
            use crate::hotkey::CaptureEvent;
            let caught = page.ui.input(crate::hotkey::capture_from_egui);
            let done = !matches!(caught, CaptureEvent::None);
            match caught {
                CaptureEvent::Recorded(keys) => {
                    s.show_hide_hotkey = keys.canonical();
                    winui::take_key(page.ui, egui::Key::Enter);
                }
                CaptureEvent::Clear => s.show_hide_hotkey.clear(),
                CaptureEvent::Cancel => {}
                CaptureEvent::None => {
                    if page.ui.input(|i| i.pointer.any_pressed()) && !resp.hovered() {
                        self.recording_hotkey = false;
                    }
                }
            }
            if done {
                self.recording_hotkey = false;
                winui::take_key(page.ui, egui::Key::Escape);
            }
        }
        let p = page.painter();
        let radius = winui::control_radius();
        let edge = if self.recording_hotkey {
            winui::accent()
        } else if taken {
            winui::ERROR()
        } else {
            winui::FIELD_EDGE()
        };
        p.rect_filled(rc, radius, winui::FIELD());
        p.rect_stroke(
            rc,
            radius,
            egui::Stroke::new(1.0, edge),
            egui::StrokeKind::Inside,
        );
        let (shown, ink) = if self.recording_hotkey {
            let held = page
                .ui
                .input(|i| crate::hotkey::pending_modifiers_preview(i.modifiers));
            match held {
                Some(keys) => (crate::i18n::ltr(&keys), LIGHT_TEXT()),
                None => (crate::i18n::t("Press keys...").to_owned(), winui::MUTED()),
            }
        } else if s.show_hide_hotkey.is_empty() {
            // i18n: Options, General: in the shortcut's box: there is none yet
            (crate::i18n::t("Not set").to_owned(), winui::MUTED())
        } else {
            let keys = crate::hotkey::Shortcut::parse(&s.show_hide_hotkey).map_or_else(
                || s.show_hide_hotkey.clone(),
                crate::hotkey::Shortcut::display,
            );
            (crate::i18n::ltr(&keys), LIGHT_TEXT())
        };
        let at = winui::rect(rc);
        winui::fit(
            page.ui,
            &p,
            at.left() + 9.0,
            winui::label_beside(rc),
            &shown,
            ink,
            at.right() - 6.0,
            "hotkey-value",
        );
    }

    fn mac_downloads(&mut self, page: &mut Page) {
        let s = &mut self.s;
        // i18n: Options, Downloads: a part's title: the app's windows that open for a download
        page.heading("App windows");
        page.switch(
            // i18n: Options, Downloads, a switch: a window asks where a download goes before it starts
            "Ask before downloading",
            &mut s.show_start_dialog,
        )
        .on_hover_text(crate::i18n::t(
            "Note: These settings don't relate to queue processing",
        ));
        if s.show_start_dialog {
            // i18n: Options, Downloads, a switch: the download runs already while its window asks
            let label = "Download while asking";
            page.inner_switch(label, &mut s.start_immediately, true);
        } else {
            // i18n: Options, Downloads, a switch: downloads are added to the queue without starting
            let label = "Only add it to the queue";
            page.inner_switch(label, &mut s.only_add_to_queue, true);
        }
        // i18n: Options, Downloads, a switch: a window says that a download is complete
        page.switch("Tell me when a download finishes", &mut s.show_complete);
        if let Some(until) = self.snoozed_until {
            let line = snoozed(until);
            let row = page.inner();
            let mut end = row.right();
            if page.button(row, &mut end, "Resume now", true).clicked() {
                self.resume_snooze = true;
                page.ui.ctx().request_repaint();
            }
            page.say(row, row.left(), &line, winui::MUTED(), end);
        }
        page.switch(
            // i18n: Options, Downloads, a switch: no window opens by itself while an app fills the screen
            "Open no window while something is full screen",
            &mut s.hold_popups,
        )
        .on_hover_text(crate::i18n::t(
            "\"Download complete\" and the other windows MDM opens by itself wait while a full-screen game, app or video, a presentation or the locked screen is on, and show when you're back. The windows you open yourself, and links from your browser, always show",
        ));
        // i18n: Options, Downloads: beside a button: the window that shows how far a download is
        if page.button_row("Download progress window", "Edit...") {
            self.sub = Some(Sub::Progress {
                show: s.show_progress,
                minimized: s.show_progress_minimized,
                side_by_side: s.download_windows_side_by_side,
            });
        }

        // i18n: Options, Downloads: a part's title: the download queues
        page.heading("Queue");
        page.switch(
            // i18n: Options, Downloads, a switch: which queue is asked when "Download Later" is pressed
            "Choose a queue on \"Download Later\"",
            &mut s.queue_panel_later,
        );
        page.switch(
            // i18n: Options, Downloads, a switch: which queue is asked when a window with many downloads closes
            "Choose a queue when a batch download window closes",
            &mut s.queue_panel_batch,
        );

        // i18n: Options, Downloads: a part's title
        page.heading("While downloading");
        let same = [
            // i18n: Options, Downloads: what happens to a link already in the list
            crate::i18n::mark("Ask me"),
            // i18n: Options, Downloads: what happens to a link already in the list: its new file's name gets a number
            crate::i18n::mark("Add it, number the file name"),
            // i18n: Options, Downloads: what happens to a link already in the list: the file it made is replaced
            crate::i18n::mark("Add it, replace the old file"),
            // i18n: Options, Downloads: what happens to a link already in the list: the download there goes on, or says that it is complete
            crate::i18n::mark("Resume it, or say it is complete"),
        ];
        let at = usize::from(s.duplicate_action).min(3);
        // i18n: Options, Downloads: label before the choice of what happens to a link already in the list
        let label = "Link already in the list";
        if let Some(i) = page.list_row(false, label, &same, at, "opt-duplicate") {
            s.duplicate_action = i as u8;
        }
        page.switch(
            // i18n: Options, Downloads, a switch: a paused download goes on though the server's file has a new date
            "Resume even if the server's file has a new date",
            &mut s.ignore_mtime,
        );
        page.switch(
            // i18n: Options, Downloads, a switch
            "Quit the app when all downloads finish",
            &mut s.exit_when_all_done,
        )
        .on_hover_text(crate::i18n::t(
            "When a download finishes and nothing else is downloading, waiting in a running queue or waiting for a queue's start time, MDM exits. Torrents that are only sharing don't keep it open, and exiting stops their sharing",
        ));
        let agent = mdm_engine::agent::automatic();
        let was = self.ua_auto;
        page.switch(
            // i18n: Options, Downloads, a switch: the User-Agent sent for links added by hand is the default browser's
            "Choose the User-Agent automatically",
            &mut self.ua_auto,
        )
        .on_hover_text(&agent);
        if self.ua_auto != was {
            // As the author's page: off, the box starts from the automatic one.
            s.user_agent = if self.ua_auto { String::new() } else { agent };
        }
        if !self.ua_auto {
            let row = page.inner();
            let mut end = row.right();
            page.label(row, "User-Agent", row.right() - 380.0);
            page.field(row, &mut end, 370.0, &mut s.user_agent, "", "User-Agent");
        }
    }

    fn mac_file_types(&mut self, page: &mut Page) {
        let s = &mut self.s;
        // i18n: Options, File types: a part's title over the list of file types taken from the browser
        let types = page.heading_with("Download these file types automatically", "Default", true);
        page.area(&mut s.auto_types, "auto-types", 88.0);
        if types.clicked() {
            s.auto_types = settings::DEFAULT_AUTO_TYPES.into();
        }
        // i18n: Options, File types: a part's title over the list of sites nothing is taken from by itself
        let sites = page.heading_with("Never automatically from these sites", "Default", true);
        page.area(&mut s.excluded_sites, "excluded-sites", 70.0);
        if sites.clicked() {
            s.excluded_sites = settings::DEFAULT_EXCLUDED_SITES.into();
        }
        // i18n: Options, File types: under the list of sites
        page.note(crate::i18n::t("Separate with spaces."), winui::MUTED());
        page.y += 6.0;
        page.fresh = true;
        // i18n: Options, File types: beside a button: web addresses nothing is taken from by itself
        if page.button_row("Addresses never downloaded automatically", "Edit list ...") {
            self.sub = Some(Sub::Addresses(s.excluded_addresses.join("\n")));
        }
        page.number_row(
            // i18n: Options, File types: label before a number of KB
            "Skip files smaller than",
            &mut self.min_kb,
            0..=10_000_000,
            Some("KB"),
        );
    }

    fn mac_folders(&mut self, page: &mut Page, downloads: &std::path::Path) {
        // i18n: Options, Download folders: a part's title
        let new = page.heading_with("Categories", "Add...", true);
        let cats = Category::all();
        self.category = self.category.min(cats.len() - 1);
        let names: Vec<String> = cats.iter().map(|c| c.label().into_owned()).collect();
        let items: Vec<&str> = names.iter().map(String::as_str).collect();
        let icons: Vec<winui::ItemIcon> = cats
            .iter()
            .map(|c| winui::ItemIcon::Shell(c.icon()))
            .collect();

        let row = page.row();
        let mut end = row.right();
        page.label(row, crate::i18n::t("Category"), row.right() - 270.0);
        let edit = page.button(row, &mut end, "Edit...", true);
        let at = self.category;
        if let Some(i) = page.list(row, &mut end, &items, &icons, at, "opt-category") {
            self.commit_cat_dir(downloads);
            self.category = i;
            self.cat_dir = display_dir(&self.s.category_dir(cats[i], downloads));
        }
        if new.clicked() {
            self.commit_cat_dir(downloads);
            self.cat_edit = Some(crate::categories::CategoryDialog::new());
        } else if edit.clicked() {
            self.commit_cat_dir(downloads);
            let cat = cats[self.category];
            let folder = self.s.category_dir(cat, downloads);
            self.cat_edit = Some(crate::categories::CategoryDialog::edit(cat, &folder));
        }

        let cat = cats[self.category];
        let row = page.row();
        let label = crate::i18n::t("File types");
        page.label(row, label, row.right());
        let mut end = row.right();
        page.value(row, &mut end, &cat.types_text(), winui::MUTED(), label);

        // One folder for every download: General's, which only General's row changes.
        let general = cat == Category::General;
        let locked = self.s.one_folder && !general;
        let row = page.row();
        let mut end = row.right();
        // i18n: Options, Download folders: label before a category's folder
        let label = crate::i18n::t("Save in");
        // i18n: button: choose a folder, a file or a program
        let choose = page.button(row, &mut end, "Choose...", !locked);
        let rc = Page::at(row, &mut end, 290.0);
        page.label(row, label, end);
        if locked {
            let mut one = display_dir(&self.s.category_dir(Category::General, downloads));
            winui::edit_light(page.ui, rc, &mut one, false, false);
        } else {
            winui::name(
                &winui::edit_light(page.ui, rc, &mut self.cat_dir, true, false),
                label,
            );
            if choose.clicked() {
                let (title, from) = (label.to_owned(), self.cat_dir.clone());
                winui::start_pick(page.ui.ctx(), "options-category-folder", move || {
                    crate::winui::file_dialog(&title)
                        .set_directory(from)
                        .pick_folder()
                });
            }
        }
        if let Some(dir) = winui::picked(page.ui.ctx(), "options-category-folder")
            && !locked
        {
            self.cat_dir = display_dir(&dir);
        }
        if !locked {
            self.commit_cat_dir(downloads);
        }

        let mut changes = self.s.changes_folder(cat);
        page.switch(
            // i18n: Options, Download folders, a switch: a category's folder becomes the one last chosen for a download
            "Change to the folder chosen last",
            &mut changes,
        );
        if changes != self.s.changes_folder(cat) {
            self.s.set_changes_folder(cat, changes);
        }
        let row = page.row();
        let label = if general {
            // i18n: Options, Download folders, a switch: every category's downloads go to the folder above
            crate::i18n::t("Save every category in this folder").to_owned()
        } else {
            crate::i18n::fmt(
                // i18n: Options, Download folders, a switch: every category's downloads go to one category's folder; {category} is General's name
                crate::i18n::t("Save every category in the folder of {category}"),
                &[("category", &Category::General.shown())],
            )
        };
        Switch::new(&label)
            .show(page.ui, row, &mut self.s.one_folder)
            .on_hover_text(crate::i18n::t(
                "New downloads of every category go to this one folder; their categories still sort the list. A download's folder can still be changed in the window that starts it, and the downloads already in the list stay where they are.",
            ));
        // i18n: Options, Download folders: beside a button; and the button: the categories the app came with, as they were
        if page.button_row("Built-in categories as they were", "Restore...") {
            self.commit_cat_dir(downloads);
            let text = crate::i18n::fmt(
                crate::i18n::t(
                    "Bring back {names} as they were shipped: their names, file types and folders? Your own categories, General and Torrents stay as they are. Downloads already moved to General stay there.",
                ),
                &[("names", &crate::categories::restored_names())],
            );
            self.restore_ask = Some(crate::dialogs::Confirm::new(
                crate::i18n::mark("Restore the built-in categories"),
                text,
            ));
        }

        // i18n: Options, Download folders: a part's title
        page.heading("Downloaded files");
        page.switch(
            // i18n: Options, Download folders, a switch: a file's date is the one the server gives
            "Take the file's date from the server",
            &mut self.s.set_creation_date,
        );
        page.switch(
            // i18n: Options, Download folders, a switch: macOS then checks a program before it first opens
            "Mark files as coming from the internet",
            &mut self.s.mark_downloads,
        )
        .on_hover_text(crate::i18n::t(
            "macOS checks the files marked this way: Gatekeeper before a program first opens. Unticked, no download is marked.",
        ));
    }

    fn mac_connection(&mut self, page: &mut Page) {
        // i18n: Options, Connection: a part's title: how many connections a download has
        page.heading("Number of connections");
        page.number_row(
            // i18n: Options, Connection: label before a number: the most connections one download has
            "At most for each file",
            &mut self.conns,
            1..=u64::from(self.s.connection_limit()),
            None,
        );
        let locked = mdm_engine::download::MAX_CONNECTIONS;
        let was = self.s.many_connections;
        let row = page.row();
        let label = crate::i18n::fmt(
            crate::i18n::t("Allow more than {n} connections"),
            &[("n", &crate::i18n::integer(locked as u64))],
        );
        Switch::new(&label).show(page.ui, row, &mut self.s.many_connections);
        // Locked again: what went beyond comes back to the ceiling, as in the author's page.
        if was && !self.s.many_connections {
            if self.conns.parse::<u32>().is_ok_and(|n| n > locked) {
                self.conns = locked.to_string();
            }
            for (_, n) in &mut self.s.conn_exceptions {
                *n = (*n).min(locked);
            }
        }
        page.number_row(
            // i18n: Options, Connection: label before a number: how many times a failed download starts again by itself
            "Retries when a download fails",
            &mut self.retries,
            0..=u64::from(RETRIES_MAX),
            None,
        )
        .on_hover_text(crate::i18n::t(
            "A download that fails because of the network, a busy or unreachable server or a timeout starts again by itself this many times, a short wait apart, and goes on from where it stopped. It keeps its place in its queue meanwhile. Never for a missing file, a refused password or a full disk. 0: off",
        ));

        // i18n: Options, Connection: a part's title: servers with a number of connections of their own
        let add = page.heading_with("Servers with their own limit", "Add...", true);
        if add.clicked() {
            self.sub = Some(Sub::Exception(None, String::new(), "1".into()));
        }
        let mut gone = None;
        for (i, (server, n)) in self.s.conn_exceptions.iter().enumerate() {
            let server_shown = crate::i18n::ltr(server);
            let row = page.row();
            let mut end = row.right();
            if page.button(row, &mut end, "Remove", true).clicked() {
                gone = Some(i);
            }
            if page.button(row, &mut end, "Edit...", true).clicked() {
                self.sub = Some(Sub::Exception(Some(i), server.clone(), n.to_string()));
            }
            page.value(row, &mut end, &n.to_string(), winui::MUTED(), "");
            page.label(row, &server_shown, end);
        }
        // What the engine learned by itself: it goes by itself too.
        let own = &self.s.conn_exceptions;
        let learned: Vec<&(String, u32)> = self
            .learned
            .iter()
            .filter(|(host, _)| !own.iter().any(|(s, _)| s.eq_ignore_ascii_case(host)))
            .collect();
        for (host, n) in &learned {
            let row = page.row();
            let mut end = row.right();
            let n = crate::i18n::integer(u64::from(*n));
            let n = crate::i18n::fmt(crate::i18n::t("{n} (auto)"), &[("n", &n)]);
            page.value(row, &mut end, &n, winui::MUTED(), "");
            page.label(row, &crate::i18n::ltr(host), end);
        }
        if own.is_empty() && learned.is_empty() {
            // i18n: Options, Connection: in place of the list of servers with their own number of connections
            page.note(crate::i18n::t("No servers yet."), winui::MUTED());
        }
        if let Some(i) = gone {
            self.s.conn_exceptions.remove(i);
        }

        // i18n: Options, Connection: a part's title: how much may be downloaded, and the way out
        page.heading("Data and network");
        page.switch(
            // i18n: Options, Connection, a switch: no more than so many MB in so many hours
            "Limit how much is downloaded",
            &mut self.s.limits_on,
        );
        if self.s.limits_on {
            let row = page.inner();
            let mut end = row.right();
            let names = winui::sentence_names(
                crate::i18n::t(crate::quota::LIMITS_SENTENCE),
                &["mb", "hours"],
            );
            page.unit(row, &mut end, "hours");
            page.number(row, &mut end, &mut self.hours, 1..=999, &names[1]);
            // i18n: Options, Connection: between two number boxes: at most [200] MB in [5] hours
            page.unit(row, &mut end, "MB in");
            page.number(row, &mut end, &mut self.mb, 1..=999_999, &names[0]);
            // i18n: Options, Connection: before two number boxes: at most [200] MB in [5] hours
            page.label(row, crate::i18n::t("At most"), end);
            page.inner_switch(
                // i18n: Options, Connection, a switch: a warning comes before the downloads stop at their limit
                "Warn before the downloads stop",
                &mut self.s.limits_warn,
                true,
            );
        }
        let names = dns_names();
        let items: Vec<&str> = names.iter().map(String::as_str).collect();
        let row = page.row();
        let mut end = row.right();
        page.label(row, "DNS", end);
        if self.s.dns_mode != 0 && page.button(row, &mut end, "Settings...", true).clicked() {
            self.sub = Some(Sub::Dns(DnsEdit::from(&self.s)));
        }
        let at = dns_index(&self.s);
        if let Some(i) = page.list(row, &mut end, &items, &[], at, "opt-dns") {
            set_dns_index(&mut self.s, i);
            if i > 0 {
                self.sub = Some(Sub::Dns(DnsEdit::from(&self.s)));
            }
        }
        // i18n: Options, Connection: beside a button: a User-Agent, headers, a proxy and connections for the sites a rule names
        if page.button_row("Rules for sites", "Edit...") {
            self.sub = Some(Sub::Rules(Box::new(RulesEdit {
                rows: rule_rows(&self.s),
                list: Default::default(),
                editing: None,
            })));
        }
    }

    fn mac_proxy(&mut self, page: &mut Page) {
        let running = self
            .proxy_test
            .as_ref()
            .is_some_and(|t| t.lock().unwrap().is_none());
        if page.heading_with("Proxy", "Test", !running).clicked() {
            self.mac_test_proxy(page.ui.ctx());
        }
        let said = self.proxy_test.as_ref().map(|t| {
            t.lock()
                .unwrap()
                .clone()
                .unwrap_or_else(|| (crate::i18n::t("Asking...").to_owned(), true))
        });
        if let Some((line, well)) = said {
            let ink = if well { winui::MUTED() } else { winui::ERROR() };
            page.y -= 8.0;
            page.note(&line, ink);
        }

        let s = &mut self.s;
        let (mode_was, box_was) = (s.proxy_mode, s.proxy_from_browser);
        let modes = [
            // i18n: Options, Proxy: no proxy is used
            crate::i18n::mark("None"),
            // i18n: Options, Proxy: the proxy set in the system's settings
            crate::i18n::mark("As the system"),
            // i18n: Options, Proxy: a script (PAC) at an address says which proxy to use
            crate::i18n::mark("From a configuration script"),
            // i18n: Options, Proxy: the proxy typed below
            crate::i18n::mark("Set by hand"),
        ];
        let at = usize::from(s.proxy_mode).min(3);
        // i18n: Options, Proxy: label before the choice of a proxy
        let mode = page.list_row(false, "Use a proxy", &modes, at, "opt-proxy-mode");
        if let Some(i) = mode {
            s.proxy_mode = i as u8;
            tick_manual_protocols(s);
        }
        if s.proxy_mode == 2 {
            let row = page.inner();
            let mut end = row.right();
            let label = crate::i18n::t("Address");
            page.field(row, &mut end, 300.0, &mut s.proxy_script, "", label);
            page.label(row, label, end);
        }
        let kind = s.manual_proxy().map_or(s.proxy_kind, |(kind, _, _)| kind);
        let by_hand = s.proxy_mode == 3;
        if by_hand {
            let row = page.inner();
            let label = crate::i18n::t("Address");
            page.label(row, label, row.right() - 280.0);
            let port = row.right() - 64.0 - GAP;
            page.field(row, &mut port.clone(), 200.0, &mut s.proxy_host, "", label);
            let rc = Page::at(row, &mut row.right(), 64.0);
            let port =
                winui::number_field(page.ui, rc, &mut s.proxy_port, 1, 65535, true, LIGHT_PAGE());
            winui::name(&port, crate::i18n::t("Port"));
            // SOCKS4 has no login.
            if kind.has_login() {
                let row = page.inner();
                // i18n: Options, Proxy: label before two boxes
                page.label(
                    row,
                    crate::i18n::t("Name and password"),
                    row.right() - 280.0,
                );
                const W: f32 = 132.0;
                let first = row.right() - W - GAP;
                let name = crate::i18n::t("UserName");
                page.field(row, &mut first.clone(), W, &mut s.proxy_user, "", name);
                let rc = Page::at(row, &mut row.right(), W);
                let pass =
                    winui::password_light_on(page.ui, rc, &mut s.proxy_pass, true, LIGHT_PAGE());
                winui::name(&pass, crate::i18n::t("Password"));
            }
            let kinds: Vec<&str> = ProxyKind::ALL.iter().map(|k| k.label()).collect();
            let at = ProxyKind::ALL.iter().position(|k| *k == kind).unwrap_or(0);
            if let Some(i) = page.list_row(true, "Type", &kinds, at, "opt-proxy-type") {
                choose_proxy_kind(s, ProxyKind::ALL[i]);
            }
            if kind.is_socks() {
                let mut remote = s
                    .manual_proxy()
                    .map_or(s.proxy_remote_dns, |(_, remote, _)| remote);
                let was = remote;
                let label = "Look up site names through the proxy";
                page.inner_switch(label, &mut remote, true);
                if remote != was {
                    strip_proxy_scheme(s);
                    s.proxy_remote_dns = remote;
                }
            } else {
                let of = [(true, true), (true, false), (false, true)];
                let at = of
                    .iter()
                    .position(|both| *both == (s.proxy_http, s.proxy_https))
                    .unwrap_or(0);
                let items = ["http, https", "http", "https"];
                // i18n: Options, Proxy: label before the kinds of addresses that go through the proxy
                if let Some(i) = page.list_row(true, "Applies to", &items, at, "opt-proxy-for") {
                    (s.proxy_http, s.proxy_https) = of[i];
                }
            }
        }
        page.switch(
            // i18n: Options, Proxy, a switch: a download that failed is tried through the proxy the browser had for it
            "Use the browser's proxy when a download fails",
            &mut s.proxy_from_browser,
        );
        note_proxy_choice(s, mode_was, box_was, mode.is_some());
        self.mac_adapter(page);
        let s = &mut self.s;
        // Through a SOCKS proxy it is always passive: shown so, the setting stays.
        let always = by_hand && kind.is_socks();
        let mut passive = s.ftp_passive || always;
        let row = page.row();
        // i18n: Options, Proxy, a switch
        Switch::new(crate::i18n::t("FTP in passive mode (PASV)"))
            .enabled(!always)
            .show(page.ui, row, &mut passive);
        if !always {
            s.ftp_passive = passive;
        }
    }

    /// One request through what the page says now, beside the window (the author's
    /// `proxy_test_row`).
    fn mac_test_proxy(&mut self, ctx: &egui::Context) {
        let slot = std::sync::Arc::new(std::sync::Mutex::new(None));
        self.proxy_test = Some(slot.clone());
        let adapters = self.adapters_now();
        let opts = mdm_engine::Options {
            dns: self.s.dns(),
            route: mdm_engine::net::route_for(&self.s.net_adapter, &adapters),
            ..mdm_tools::net(self.s.proxy())
        };
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let line = match proxy_probe(&opts) {
                Ok((took, ip)) => {
                    let ms = crate::i18n::integer(took.as_millis() as u64);
                    let said = crate::i18n::fmt(
                        crate::i18n::t("Answered in {ms} ms. The internet sees {ip}."),
                        &[("ms", &ms), ("ip", &ip)],
                    );
                    (said, true)
                }
                Err(why) => (why, false),
            };
            *slot.lock().unwrap() = Some(line);
            ctx.request_repaint();
        });
    }

    /// The adapter every connection goes through, and what it does when one is chosen.
    fn mac_adapter(&mut self, page: &mut Page) {
        use mdm_engine::Route;
        let adapters = self.adapters_now();
        let away = |name: &str| {
            crate::i18n::fmt(
                crate::i18n::t("{adapter} (not connected)"),
                &[("adapter", &name)],
            )
        };
        let chosen = self.s.net_adapter.trim().to_owned();
        let mut values = vec![String::new()];
        // i18n: Options, Proxy: the first choice of network: the system picks one for each connection
        let mut names = vec![crate::i18n::t("The system chooses").to_owned()];
        for a in &adapters {
            let v4 = a.v4.first().map(|ip| ip.to_string());
            let ip = v4.or(a.v6.first().map(|ip| ip.to_string()));
            values.push(a.name.clone());
            names.push(match ip {
                Some(ip) => format!("{} \u{2014} {ip}", a.name),
                None => away(&a.name),
            });
        }
        if !chosen.is_empty() && !values.iter().any(|v| v.eq_ignore_ascii_case(&chosen)) {
            values.push(chosen.clone());
            names.push(away(&chosen));
        }
        let at = values
            .iter()
            .position(|v| v.eq_ignore_ascii_case(&chosen))
            .unwrap_or(0);
        let items: Vec<&str> = names.iter().map(String::as_str).collect();
        // i18n: Options, Proxy: label before the choice of a network adapter (Wi-Fi, a VPN's)
        let label = "Network used for downloads";
        if let Some(i) = page.list_row(false, label, &items, at, "opt-adapter") {
            self.s.net_adapter = values[i].clone();
        }
        let (said, ink) = match mdm_engine::net::route_for(&self.s.net_adapter, &adapters) {
            Route::Any => return,
            Route::Down { label } => (
                crate::i18n::fmt(
                    crate::i18n::t(
                        "{adapter} is not connected: nothing is downloaded until it is back.",
                    ),
                    &[("adapter", &label)],
                ),
                winui::ERROR(),
            ),
            Route::Bound(b) => {
                let ip = b.v4.map(|v| v.to_string()).or(b.v6.map(|v| v.to_string()));
                (
                    crate::i18n::fmt(
                        crate::i18n::t("Every connection goes through it, from {ip}."),
                        &[("ip", &crate::i18n::ltr(&ip.unwrap_or_default()))],
                    ),
                    winui::MUTED(),
                )
            }
        };
        let row = page.inner();
        page.say(row, row.left(), &said, ink, row.right());
    }

    fn mac_logins(&mut self, page: &mut Page) {
        // i18n: Options, Sign-ins: a part's title: the user names and passwords the app gives to sites
        let add = page.heading_with("Names and passwords for sites", "Add...", true);
        if add.clicked() {
            let none = String::new;
            self.sub = Some(Sub::Login(None, none(), none(), none()));
        }
        if self.s.site_logins.is_empty() {
            // i18n: Options, Sign-ins: in place of the list of sites with a user name and a password
            page.note(crate::i18n::t("No sites yet."), winui::MUTED());
        }
        let mut gone = None;
        for (i, (site, user, pass)) in self.s.site_logins.iter().enumerate() {
            let row = page.row();
            let mut end = row.right();
            if page.button(row, &mut end, "Remove", true).clicked() {
                gone = Some(i);
            }
            if page.button(row, &mut end, "Edit...", true).clicked() {
                self.sub = Some(Sub::Login(
                    Some(i),
                    site.clone(),
                    user.clone(),
                    pass.clone(),
                ));
            }
            page.value(row, &mut end, user, winui::MUTED(), "");
            page.label(row, site, end);
        }
        if let Some(i) = gone {
            self.s.site_logins.remove(i);
        }

        // i18n: Options, Sign-ins: a part's title: sites that play videos
        page.heading("Video sites");
        self.mac_cookies(page);
        page.switch("Use my yt-dlp config file", &mut self.s.ytdlp_config)
            .on_hover_text(crate::i18n::t(
                "yt-dlp also reads its own config files (on Windows %APPDATA%\\yt-dlp\\config.txt, on Linux and macOS ~/.config/yt-dlp/config). Most of what MDM chooses, the folder, the name and the quality, still wins, but options there that skip or filter videos apply too.",
            ));
        // i18n: Options, Sign-ins: beside a button; and the button: sites whose certificate the user chose to trust
        if page.button_row("Trusted certificates", "Show...") {
            self.sub = Some(Sub::Certs(Default::default()));
        }
    }

    /// Whose cookies sign in to video sites: nobody's, a browser's, or a file's.
    fn mac_cookies(&mut self, page: &mut Page) {
        const FILE: &str = crate::settings::VIDEO_COOKIES_FILE;
        let browsers = mdm_tools::proc::cookie_browsers();
        let mut names = vec![crate::i18n::t("Off").to_owned()];
        names.extend(browsers.iter().map(|b| {
            crate::i18n::fmt(
                // i18n: Options, Sign-ins: the cookies of a browser are used; {browser} is its name
                crate::i18n::t("From {browser}"),
                &[("browser", &crate::videodlg::browser_label(b))],
            )
        }));
        // i18n: Options, Sign-ins: the cookies of a file are used
        names.push(crate::i18n::t("From a file").to_owned());
        let s = &mut self.s;
        let at = if s.video_cookies.is_empty() {
            0
        } else if s.video_cookies == FILE {
            names.len() - 1
        } else {
            self.cookie_browser.min(browsers.len() - 1) + 1
        };
        let items: Vec<&str> = names.iter().map(String::as_str).collect();
        // i18n: Options, Sign-ins: label before the choice of whose cookies sign in to video sites
        if let Some(i) = page.list_row(false, "Take cookies", &items, at, "opt-cookie-browser") {
            if i == 0 {
                s.video_cookies.clear();
            } else if i == names.len() - 1 {
                s.video_cookies = FILE.to_owned();
            } else {
                self.cookie_browser = i - 1;
                self.cookie_browser_chosen = true;
                s.video_cookies = browsers[i - 1].to_owned();
            }
        }
        if s.video_cookies.is_empty() {
            return;
        }
        let from_file = s.video_cookies == FILE;
        let row = page.inner();
        let mut end = row.right();
        let pick = page.button(row, &mut end, "Choose...", true).clicked();
        if from_file {
            // i18n: Options, Sign-ins: label before the cookie file's place
            let label = crate::i18n::t("Cookie file");
            page.field(row, &mut end, 230.0, &mut s.video_cookies_file, "", label)
                .on_hover_text(crate::i18n::t(
                    "A cookie file you exported from your browser (cookies.txt, or a JSON export). MDM only reads it, again each time, and gives each video's site only that site's cookies. Used when the browser's extension didn't pass the page's own.",
                ));
            page.label(row, label, end);
        } else {
            // i18n: Options, Sign-ins: label before a browser profile's name or folder
            let label = crate::i18n::t("Profile");
            let value = &mut s.video_cookies_profile;
            page.field(row, &mut end, 230.0, value, "Default", label)
                .on_hover_text(crate::i18n::t(
                    "A profile's name or its folder. Empty: the profile used last. For a browser built on Chromium that isn't listed (Helium, Thorium...), choose Chromium and its profile's folder.",
                ));
            page.label(row, label, end);
        }
        let ctx = page.ui.ctx().clone();
        if pick && from_file {
            let title = crate::i18n::t("Choose the cookie file").to_owned();
            let kinds = crate::i18n::t("Cookie files").to_owned();
            let all = crate::i18n::t("All files").to_owned();
            winui::start_pick(&ctx, "options-cookie-file", move || {
                crate::winui::file_dialog(&title)
                    .add_filter(kinds, &["txt", "json"])
                    .add_filter(all, &["*"])
                    .pick_file()
            });
        } else if pick {
            let title = crate::i18n::t("Choose the profile's folder").to_owned();
            winui::start_pick(&ctx, "options-cookie-profile", move || {
                crate::winui::file_dialog(&title).pick_folder()
            });
        }
        if let Some(dir) = winui::picked(&ctx, "options-cookie-profile") {
            s.video_cookies_profile = dir.display().to_string();
        }
        if let Some(path) = winui::picked(&ctx, "options-cookie-file") {
            s.video_cookies_file = path.display().to_string();
        }
        let (said, ink) = if from_file && s.video_cookies_file.trim().is_empty() {
            (
                "Choose the cookie file: until then, no cookies are used.",
                winui::ERROR(),
            )
        } else {
            (
                "Read on this computer only, and sent only to the video's site.",
                winui::MUTED(),
            )
        };
        let row = page.inner();
        page.say(row, row.left(), crate::i18n::t(said), ink, row.right());
    }

    fn mac_accounts(&mut self, page: &mut Page) {
        let vault = crate::secrets::vault();
        let add = page.heading_with("Accounts", "Add...", true);
        if add.clicked() {
            self.sub = Some(Sub::Account(AccountEdit::default()));
        }
        let accounts = &mut self.s.debrid_accounts;
        if accounts.is_empty() {
            // i18n: Options, Debrid accounts: in place of the list of accounts
            page.note(crate::i18n::t("No accounts added."), winui::MUTED());
            page.fresh = true;
        }
        let (mut gone, mut swap) = (None, None);
        let last = accounts.len().saturating_sub(1);
        for (i, a) in accounts.iter().enumerate() {
            let row = page.row();
            let mut end = row.right();
            if page.button(row, &mut end, "Remove", true).clicked() {
                gone = Some(i);
            }
            // They are asked in the list's order.
            if last > 0 {
                if page.button(row, &mut end, "Down", i < last).clicked() {
                    swap = Some((i, i + 1));
                }
                if page.button(row, &mut end, "Up", i > 0).clicked() {
                    swap = Some((i, i - 1));
                }
            }
            let (state, ink) = if a.account().is_none() {
                let locked = vault.unread(&format!("debrid/{}", a.id))
                    && vault.kept() == crate::secrets::Kept::Locked;
                let said = if locked {
                    crate::i18n::t("in the locked keyring")
                } else {
                    crate::i18n::t("signed out: sign in again")
                };
                (said.to_owned(), winui::ERROR())
            } else {
                (a.state.clone(), winui::MUTED())
            };
            let who = if a.user.is_empty() {
                a.service.name().to_owned()
            } else {
                format!("{} ({})", a.service.name(), a.user)
            };
            page.value(row, &mut end, &state, ink, &who);
            page.label(row, &who, end);
        }
        if let Some(i) = gone {
            accounts.remove(i);
        } else if let Some((i, j)) = swap {
            accounts.swap(i, j);
        }

        let s = &mut self.s;
        page.switch(
            // i18n: Options, Debrid accounts, a switch
            "Download supported links through the accounts",
            &mut s.debrid_on,
        );
        let row = page.row();
        // i18n: Options, Debrid accounts, a switch: the service downloads them, no connection to peers
        Switch::new(crate::i18n::t(
            "Send torrents and magnets to the first account",
        ))
        .enabled(s.debrid_on)
        .show(page.ui, row, &mut s.debrid_torrents);
        let kept = vault.kept();
        if kept == crate::secrets::Kept::Looking {
            page.ui
                .ctx()
                .request_repaint_after(std::time::Duration::from_millis(200));
        }
        // i18n: Options, Debrid accounts: what the accounts are for; the feature is new; the services suspend shared accounts
        let mut about = crate::i18n::t(
            "A debrid service downloads from file hosts with your own paid account. Use only your own: a shared account can be suspended. This is still being tried out.",
        )
        .to_owned();
        if let Some(kept) = kept_text(kept) {
            about = format!("{about} {}", crate::i18n::t(kept));
        }
        page.note(&about, winui::MUTED());
    }

    fn mac_archives(&mut self, page: &mut Page) {
        let s = &mut self.s;
        // i18n: Options, Extraction: a part's title: ZIP, 7Z, RAR and so on
        page.heading("Archive files");
        page.switch(
            // i18n: Options, Extraction, a switch: archives are extracted when their download completes
            "Extract when the download finishes",
            &mut s.extract_auto,
        );
        let into = [
            // i18n: Options, Extraction: where extracted files go: a folder of their own when there are several
            crate::i18n::mark("Own folder for several files"),
            // i18n: Options, Extraction: where extracted files go
            crate::i18n::mark("Always in its own folder"),
            // i18n: Options, Extraction: where extracted files go
            crate::i18n::mark("Beside the archive"),
        ];
        let at = usize::from(s.extract_subfolder).min(2);
        // i18n: Options, Extraction: label before the choice of where extracted files go
        let label = "Put the files";
        if let Some(i) = page.list_row(false, label, &into, at, "opt-extract-into") {
            s.extract_subfolder = i as u8;
        }
        page.switch(
            // i18n: Options, Extraction, a switch: an archive goes to the Trash once it is extracted
            "Move the archive to the Trash once extracted",
            &mut s.extract_delete,
        );
        let row = page.row();
        // Before the switch.
        let mut end = row.right() - 30.0 - 12.0;
        let boxes = end - winui::text_width(&page.painter(), "GB") - 2.0 * GAP - 64.0;
        // i18n: Options, Extraction, a switch, before a number of GB: archives are tested when their download completes
        let label = crate::i18n::t("Test when the download finishes, up to");
        Switch::new(label)
            .until(boxes)
            .show(page.ui, row, &mut s.test_archives);
        page.unit(row, &mut end, "GB");
        let max = u64::from(TEST_GB_MAX);
        page.number(row, &mut end, &mut self.test_gb, 1..=max, label);

        let row = page.row();
        let mut end = row.right();
        // i18n: Options, Extraction: beside a button: the passwords tried on an archive
        let label = crate::i18n::t("Passwords for archives");
        let edit = page.button(row, &mut end, "Edit...", true);
        winui::name(&edit, label);
        if edit.clicked() {
            self.sub = Some(Sub::Passwords(s.archive_passwords.clone()));
        }
        let saved = s.archive_password_list().len() as u64;
        if saved > 0 {
            let said = crate::i18n::tn(saved, "{n} saved", "{n} saved");
            page.value(row, &mut end, &said, winui::MUTED(), label);
        }
        page.label(row, label, end);
        self.mac_seven_zip(page);

        let s = &mut self.s;
        // i18n: Options, Extraction: a part's title: Link grabber, which takes a page's links
        page.heading("Links from a page");
        page.switch(
            // i18n: Options, Extraction, a switch: Link grabber asks each link's name and size as it is added
            "Look up name and size when links are added",
            &mut s.grabber_check,
        );
        page.switch("Hide web pages", &mut s.grabber_hide_pages);
        page.switch(
            // i18n: Options, Extraction, a switch: Click'n'Load is a button some link sites have
            "Accept Click'n'Load from web pages",
            &mut s.cnl_on,
        );
        page.number_row(
            // i18n: Options, Extraction: label before a number of levels: how deep a folder on a server is read
            "Subfolders, at most",
            &mut self.folder_depth,
            0..=u64::from(mdm_engine::folder::MAX_DEPTH),
            // i18n: Options, Extraction: after a number: levels of subfolders
            Some("levels"),
        );
        let row = page.row();
        let mut end = row.right();
        // i18n: Options, Extraction: label before a box of file types (ISO ZIP)
        let label = crate::i18n::t("Only these file types");
        // i18n: in an empty box of file types: every type is taken
        page.field(row, &mut end, 190.0, &mut s.grabber_types, "All types", label)
            .on_hover_text(crate::i18n::t(
                "Only a folder's files of these types, written as on the File types page (ISO ZIP R0*). Empty: every type.",
            ));
        page.label(row, label, end);
    }

    /// The program that extracts 7z and RAR archives: found by itself, or chosen.
    fn mac_seven_zip(&mut self, page: &mut Page) {
        let s = &mut self.s;
        let checked = self
            .checking_7zip
            .as_ref()
            .and_then(|slot| slot.lock().unwrap().take());
        if let Some((exe, is_7zip)) = checked {
            self.checking_7zip = None;
            self.not_7zip = !is_7zip;
            if is_7zip {
                s.seven_zip_path = exe.display().to_string();
                self.seven_zip = Some(exe);
                self.seven_zip_chosen = true;
                self.own_7zip = None;
            }
        }
        let own = !s.seven_zip_path.is_empty();
        // i18n: Options, Extraction: label: the program that extracts 7z and RAR archives
        let label = crate::i18n::t("Program for 7z and RAR");
        let row = page.row();
        let mut end = row.right();
        // i18n: Options, Extraction: buttons: take the program found by itself again; choose another
        let button = if own { "Find it for me" } else { "Change..." };
        let free = self.checking_7zip.is_none();
        let change = page.button(row, &mut end, button, free);
        winui::name(&change, label);
        let hatch = self.hatch_zip.as_ref().filter(|_| s.extract_in_place);
        let (said, whole, ink) = match (hatch, &self.seven_zip) {
            _ if self.not_7zip => (
                // i18n: Options, Extraction, in red: the program chosen isn't 7-Zip's
                crate::i18n::t("That isn't 7-Zip").to_owned(),
                None,
                winui::ERROR(),
            ),
            (Some(exe), _) => ("HatchZip".to_owned(), Some(exe), winui::MUTED()),
            (None, Some(exe)) => ("7-Zip".to_owned(), Some(exe), winui::MUTED()),
            (None, None) => (
                // i18n: Options, Extraction, in red: 7-Zip isn't on this computer
                crate::i18n::t("Not installed").to_owned(),
                None,
                winui::ERROR(),
            ),
        };
        let whole = whole.map(|exe| exe.display().to_string());
        if let Some(whole) = &whole {
            page.ui
                .interact(
                    winui::rect(row),
                    egui::Id::unique("mac-seven-zip"),
                    Sense::hover(),
                )
                .on_hover_text(whole);
        }
        page.value(row, &mut end, &said, ink, label);
        page.label(row, label, end);
        if change.clicked() {
            self.not_7zip = false;
            if own {
                s.seven_zip_path.clear();
                self.seven_zip_chosen = true;
                let (tx, rx) = std::sync::mpsc::channel();
                crate::launch::spawn("options: 7-Zip", move || {
                    let _ = tx.send(crate::extractq::seven_zip_for(""));
                });
                self.own_7zip = Some(rx);
            } else {
                let title = crate::i18n::fmt(crate::i18n::t("Choose {name}"), &[("name", "7-Zip")]);
                winui::start_pick(page.ui.ctx(), "options-7zip", move || {
                    crate::winui::file_dialog(&title).pick_file()
                });
            }
        }
        if let Some(exe) = winui::picked(page.ui.ctx(), "options-7zip") {
            let slot: Checked7zip = Default::default();
            let (out, wake) = (slot.clone(), page.ui.ctx().clone());
            std::thread::spawn(move || {
                let is_7zip = crate::extractq::is_7zip(&exe);
                *out.lock().unwrap() = Some((exe, is_7zip));
                wake.request_repaint();
            });
            self.checking_7zip = Some(slot);
        }
        if self.hatch_zip.is_some() {
            page.switch(
                "Extract in place with HatchZip: only the files need room",
                &mut s.extract_in_place,
            );
        }
    }

    fn mac_sounds(&mut self, page: &mut Page) {
        // i18n: Options, Sounds: a part's title: the sounds the app makes
        page.heading("Alerts");
        let events = [
            // i18n: Options, Sounds: an event with a sound: a download is complete
            crate::i18n::mark("A download finished"),
            // i18n: Options, Sounds: an event with a sound: a download stopped with an error
            crate::i18n::mark("A download failed"),
            // i18n: Options, Sounds: an event with a sound
            crate::i18n::mark("Queue started"),
            // i18n: Options, Sounds: an event with a sound
            crate::i18n::mark("Queue stopped or finished"),
        ];
        for (i, event) in events.iter().enumerate() {
            let event = crate::i18n::t(event);
            let (on, file) = &mut self.s.sounds[i];
            let row = page.row();
            let mut end = row.right();
            let mut pick = false;
            if *on {
                let name = std::path::Path::new(file.as_str())
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned());
                let p = page.painter();
                let play = winui::button_width(&p, "Play", 60.0);
                // i18n: Options, Sounds: button: choose the sound's file
                let label = name.as_deref().unwrap_or("Choose a file...");
                let choose = winui::button_width(&p, label, 60.0).min(230.0);
                end -= 30.0 + 12.0 + choose + GAP;
                if name.is_some() {
                    end -= play + GAP;
                }
            } else {
                end -= 30.0;
            }
            let was = *on;
            Switch::new(event)
                .until(end)
                .show(page.ui, row, on)
                .on_hover_text(file.as_str());
            if was {
                let mut end = row.right() - 30.0 - 12.0;
                let name = std::path::Path::new(file.as_str())
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned());
                let label = name.as_deref().unwrap_or("Choose a file...");
                pick = page.button(row, &mut end, label, true).clicked();
                if name.is_some() && page.button(row, &mut end, "Play", true).clicked() {
                    play_sound(file);
                }
            }
            // Turned on without a sound yet: which one.
            pick |= *on && !was && file.is_empty();
            let key = format!("sound-{i}");
            if pick {
                let title = event.to_owned();
                let kind = crate::i18n::t("Sounds").to_owned();
                winui::start_pick(page.ui.ctx(), &key, move || {
                    crate::winui::file_dialog(&title)
                        .add_filter(kind, &["wav"])
                        .pick_file()
                });
            }
            if let Some(path) = winui::picked(page.ui.ctx(), &key) {
                (*on, *file) = (true, path.display().to_string());
            }
        }

        // i18n: Options, Sounds: a part's title: the sound of videos that come in several languages
        page.heading("Sound of videos");
        let codes = crate::videodlg::sound_language_choices(&self.s.video_sound_language);
        let mut names = vec![crate::i18n::t("Each video's original").to_owned()];
        names.extend(
            codes
                .iter()
                .map(|c| crate::videodlg::sound_language_name(c, false)),
        );
        let items: Vec<&str> = names.iter().map(String::as_str).collect();
        let at = codes
            .iter()
            .position(|c| c.eq_ignore_ascii_case(self.s.video_sound_language.trim()))
            .map_or(0, |i| i + 1);
        // i18n: Options, Sounds: label before the choice of the language a video's sound comes in
        if let Some(i) = page.list_row(false, "Language", &items, at, "opt-sound-language") {
            self.s.video_sound_language = match i {
                0 => String::new(),
                i => codes[i - 1].clone(),
            };
        }
    }

    fn mac_regional(&mut self, page: &mut Page) {
        let reg = &mut self.s.regional;
        page.heading("Dates and times");
        let ways = [
            // i18n: Options, Dates and times: written as the system writes them
            crate::i18n::mark("As the system"),
            // i18n: Options, Dates and times: written the way chosen below
            crate::i18n::mark("My own way"),
        ];
        let at = usize::from(reg.custom);
        // i18n: Options, Dates and times: label before the choice of how they are written
        if let Some(i) = page.list_row(false, "Write them", &ways, at, "regional-way") {
            reg.custom = i == 1;
        }
        if reg.custom {
            let orders = ["Day, month, year", "Month, day, year", "Year, month, day"];
            let at = match reg.order {
                DateOrder::Dmy => 0,
                DateOrder::Mdy => 1,
                DateOrder::Ymd => 2,
            };
            // i18n: Options, Dates and times: label before the choice of a date's order
            if let Some(i) = page.list_row(true, "Date order", &orders, at, "regional-order") {
                reg.order = [DateOrder::Dmy, DateOrder::Mdy, DateOrder::Ymd][i];
            }
            let clocks = ["12-hour (9:41 PM)", "24-hour (21:41)"];
            let at = usize::from(reg.clock24);
            // i18n: Options, Dates and times: label before the choice of a 12- or 24-hour clock
            if let Some(i) = page.list_row(true, "Clock", &clocks, at, "regional-clock") {
                reg.clock24 = i == 1;
            }
            let days = ["Sunday", "Monday", "Saturday"];
            let at = match reg.week_start {
                1 => 1,
                6 => 2,
                _ => 0,
            };
            // i18n: Options, Dates and times: label before the choice of the week's first day
            if let Some(i) = page.list_row(true, "Week starts on", &days, at, "regional-week") {
                reg.week_start = [0, 1, 6][i];
            }
        }
        let now = crate::clock::now().naive_local();
        let sample = crate::regional::format_with(crate::regional::effective(reg), now);
        let row = page.row();
        // i18n: Options, Dates and times: label before a date and a time written the chosen way
        let label = crate::i18n::t("Example");
        page.label(row, label, row.right());
        let mut end = row.right();
        page.value(
            row,
            &mut end,
            &crate::i18n::ltr(&sample),
            winui::MUTED(),
            label,
        );

        // i18n: Options, Dates and times: a part's title: how download speeds are written
        page.heading("Download speed");
        page.switch(
            // i18n: Options, Dates and times, a switch: speeds in Mbit/s instead of MB/s
            "Show speeds in Mbit per second",
            &mut self.s.speed_bits,
        );
    }

    fn mac_remote(&mut self, page: &mut Page) {
        use mdm_remote::Status;
        page.heading("Remote control");
        page.switch(
            // i18n: Options, Remote control, a switch
            "Let other devices on the network control the app",
            &mut self.s.remote_on,
        );
        if self.s.remote_on {
            let adapters = self.adapters_now();
            let chosen = self.s.remote_listen.trim().to_owned();
            let mut values = vec![String::new(), mdm_remote::addrs::THIS_COMPUTER.to_owned()];
            let mut names = vec![
                // i18n: Options, Remote control: other devices reach the app at each address this computer has on the network
                crate::i18n::t("Every address on the network").to_owned(),
                // i18n: Options, Remote control: no other device reaches the app
                crate::i18n::t("This computer only").to_owned(),
            ];
            for a in &adapters {
                let v4 = a.v4.iter().map(|v| v.to_string());
                for ip in v4.chain(a.v6.iter().map(|v| v.to_string())) {
                    names.push(format!("{} \u{2014} {ip}", a.name));
                    values.push(ip);
                }
            }
            if !values.contains(&chosen) {
                names.push(crate::i18n::fmt(
                    crate::i18n::t("{adapter} (not connected)"),
                    &[("adapter", &chosen)],
                ));
                values.push(chosen.clone());
            }
            let at = values.iter().position(|v| *v == chosen).unwrap_or(0);
            let items: Vec<&str> = names.iter().map(String::as_str).collect();
            if let Some(i) = page.list_row(true, "Address", &items, at, "opt-remote-at") {
                self.s.remote_listen = values[i].clone();
            }
            let row = page.inner();
            let mut end = row.right();
            let label = crate::i18n::t("Port");
            page.number(row, &mut end, &mut self.port, 1024..=65535, label);
            page.label(row, label, end);
        }

        // What it does now: as saved, or that OK changes it.
        let changed = self.remote_config() != crate::remote::config(&self.from);
        let status = self.remote.as_ref().map(|r| r.status());
        let (said, well) = match status {
            _ if changed => (
                crate::i18n::t("The changes apply when you click OK.").to_owned(),
                true,
            ),
            None | Some(Status::Off) => (String::new(), true),
            // i18n: Options, Remote control: under it, the address to open on the other device
            Some(Status::Listening(_)) => (
                crate::i18n::t("On. Open this address on the other device:").to_owned(),
                true,
            ),
            Some(Status::NoAddress) => (
                crate::i18n::t("No local network now: it starts when the computer joins one.")
                    .to_owned(),
                false,
            ),
            Some(Status::PortInUse(port)) => (
                crate::i18n::fmt(
                    crate::i18n::t("Port {port} is used by another program: choose another."),
                    &[("port", &port.to_string())],
                ),
                false,
            ),
            Some(Status::Failed(why)) => (
                crate::i18n::fmt(
                    crate::i18n::t("It could not start: {error}"),
                    &[("error", &why)],
                ),
                false,
            ),
        };
        if !said.is_empty() {
            let row = page.inner();
            let ink = if well { winui::MUTED() } else { winui::ERROR() };
            page.say(row, row.left(), &said, ink, row.right());
        }
        let urls = self.remote.as_ref().map(|r| r.urls()).unwrap_or_default();
        if !changed && let Some(url) = urls.first() {
            let row = page.inner();
            let rc = r(Pos2::ZERO, row.left(), row.top() + 3.0, row.width(), BOX);
            readonly_ltr(page.ui, rc, url);
        }
        if let Some(print) = self.remote.as_ref().and_then(|r| r.fingerprint()) {
            let row = page.inner();
            let said = crate::i18n::fmt(
                crate::i18n::t("Certificate (SHA-256): {fingerprint}"),
                &[("fingerprint", &crate::i18n::ltr(&print))],
            );
            page.say(row, row.left(), &said, winui::MUTED(), row.right());
        }

        // i18n: Options, Remote control: a part's title: the devices that may control the app; and its button
        let title = "Paired devices";
        let on = self.s.remote_on;
        let pair = page.heading_with(title, "Pair...", on);
        let pair = winui::why_disabled(pair, !on, "Turn on the remote control first.");
        if pair.clicked() && on {
            self.pair();
        }
        let devices = self
            .remote
            .as_ref()
            .map(|r| r.devices())
            .unwrap_or_default();
        if devices.is_empty() {
            // i18n: Options, Remote control: in place of the list of paired devices
            page.note(crate::i18n::t("No devices yet."), winui::MUTED());
        }
        for d in &devices {
            let row = page.row();
            let mut end = row.right();
            let remove = page.button(row, &mut end, "Remove", true).clicked();
            let seen = crate::clock::local_at(d.seen)
                .map(|t| crate::regional::short_date_time(t.naive_local()))
                .unwrap_or_default();
            page.value(row, &mut end, &seen, winui::MUTED(), &d.name);
            page.label(row, &d.name, end);
            // At once, not on OK: a lost phone is refused from its next request on.
            if remove && let Some(r) = &self.remote {
                r.remove(&d.id);
            }
        }

        // i18n: Options, Remote control: a part's title
        page.heading("Other connections");
        // i18n: Options, Remote control: beside a button; and the button: opens the settings
        if page.button_row("Send downloads to another device", "Set up...") {
            self.sub = Some(Sub::SendTo(Box::default()));
        }
        let (mut state, well) = self.aria2_state_line();
        let running = self.aria2.as_ref().map(|a| a.status());
        if matches!(running, None | Some(mdm_aria2::Status::Off)) && !self.aria2_changed() {
            state = crate::i18n::t("Off").to_owned();
        }
        let row = page.row();
        let mut end = row.right();
        let label = "aria2 RPC";
        let set_up = page.button(row, &mut end, "Set up...", true);
        winui::name(&set_up, label);
        let ink = if well { winui::MUTED() } else { winui::ERROR() };
        page.value(row, &mut end, &state, ink, label);
        page.label(row, label, end);
        if set_up.clicked() {
            self.sub = Some(Sub::Aria2);
        }
    }
}

/// Until when "Download complete" is snoozed, as the author's page says it.
fn snoozed(until: crate::finish::Until) -> String {
    use chrono::Timelike;
    match until {
        crate::finish::Until::At(t) => {
            let at = crate::clock::local_at(t)
                .map(|t| crate::regional::clock_time(t.hour(), t.minute()))
                .unwrap_or_default();
            crate::i18n::fmt(
                crate::i18n::t("Download complete is snoozed until {time}"),
                &[("time", &crate::i18n::ltr(&at))],
            )
        }
        crate::finish::Until::Restart => {
            crate::i18n::t("Download complete is snoozed until MDM restarts").to_owned()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Event, Key, Modifiers};

    fn dialog(settings: &Settings, page: usize) -> OptionsDialog {
        crate::theme::set_here(Some("mac-dark"));
        assert!(on());
        OptionsDialog::new(settings, std::path::Path::new("."), Vec::new()).on_page(page)
    }

    /// One frame of the window, with `events` in it.
    fn frame(
        ctx: &egui::Context,
        dlg: &mut OptionsDialog,
        events: Vec<Event>,
    ) -> Outcome<Settings> {
        let input = egui::RawInput {
            events,
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(WIDE, TALL))),
            ..Default::default()
        };
        let mut said = Outcome::Open;
        let mut out = ctx.run_ui(input, |ui| {
            said = dlg.show(ui.ctx(), std::path::Path::new("."));
        });
        out.textures_delta.clear();
        said
    }

    fn key(key: Key) -> Vec<Event> {
        vec![Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        }]
    }

    /// Turns the switch `label` by the keyboard.
    fn turn(ctx: &egui::Context, dlg: &mut OptionsDialog, label: &str) {
        for _ in 0..2 {
            frame(ctx, dlg, Vec::new());
        }
        let id = egui::Id::unique((egui::ViewportId::ROOT, "mac-switch", label));
        assert!(ctx.read_response(id).is_some(), "{label} is shown");
        ctx.memory_mut(|m| m.request_focus(id));
        frame(ctx, dlg, Vec::new());
        frame(ctx, dlg, key(Key::Space));
        frame(ctx, dlg, Vec::new());
    }

    /// Every switch of every page is its own setting, as OK takes it.
    #[test]
    fn each_switch_changes_its_own_setting_alone() {
        type Of = fn(&mut Settings) -> &mut bool;
        let all: &[(usize, &str, Of)] = &[
            (0, "Keep the app running when its window closes", |s| {
                &mut s.close_to_tray
            }),
            (0, "Show an icon in the menu bar", |s| &mut s.tray_icon),
            (0, "Offer to download copied links", |s| {
                &mut s.clipboard_autostart
            }),
            (0, "Ask before deleting", |s| &mut s.confirm_delete),
            (0, "Delete files for good, not to the Trash", |s| {
                &mut s.delete_for_good
            }),
            (0, "Keep downloads from private windows", |s| {
                &mut s.keep_private_downloads
            }),
            (0, "Advanced integration", |s| &mut s.advanced_integration),
            (3, "Ask before downloading", |s| &mut s.show_start_dialog),
            (3, "Tell me when a download finishes", |s| {
                &mut s.show_complete
            }),
            (3, "Open no window while something is full screen", |s| {
                &mut s.hold_popups
            }),
            (3, "Choose a queue on \"Download Later\"", |s| {
                &mut s.queue_panel_later
            }),
            (
                3,
                "Choose a queue when a batch download window closes",
                |s| &mut s.queue_panel_batch,
            ),
            (3, "Resume even if the server's file has a new date", |s| {
                &mut s.ignore_mtime
            }),
            (3, "Quit the app when all downloads finish", |s| {
                &mut s.exit_when_all_done
            }),
            (2, "Save every category in this folder", |s| {
                &mut s.one_folder
            }),
            (2, "Take the file's date from the server", |s| {
                &mut s.set_creation_date
            }),
            (2, "Mark files as coming from the internet", |s| {
                &mut s.mark_downloads
            }),
            (4, "Allow more than 32 connections", |s| {
                &mut s.many_connections
            }),
            (4, "Limit how much is downloaded", |s| &mut s.limits_on),
            (5, "FTP in passive mode (PASV)", |s| &mut s.ftp_passive),
            (6, "Use my yt-dlp config file", |s| &mut s.ytdlp_config),
            (7, "Download supported links through the accounts", |s| {
                &mut s.debrid_on
            }),
            (10, "Extract when the download finishes", |s| {
                &mut s.extract_auto
            }),
            (10, "Move the archive to the Trash once extracted", |s| {
                &mut s.extract_delete
            }),
            (10, "Test when the download finishes, up to", |s| {
                &mut s.test_archives
            }),
            (10, "Look up name and size when links are added", |s| {
                &mut s.grabber_check
            }),
            (10, "Hide web pages", |s| &mut s.grabber_hide_pages),
            (10, "Accept Click'n'Load from web pages", |s| &mut s.cnl_on),
            (9, "Show speeds in Mbit per second", |s| &mut s.speed_bits),
            (
                REMOTE_PAGE,
                "Let other devices on the network control the app",
                |s| &mut s.remote_on,
            ),
        ];
        let settings = Settings::default();
        for (page, label, of) in all {
            let ctx = egui::Context::default();
            let mut dlg = dialog(&settings, *page);
            let mut want = dlg.resolved();
            turn(&ctx, &mut dlg, label);
            let on = of(&mut want);
            *on = !*on;
            let Outcome::Done(got) = frame(&ctx, &mut dlg, key(Key::Enter)) else {
                panic!("{label}: Enter is OK");
            };
            let as_text = |s: &Settings| serde_json::to_string(s).unwrap();
            assert_eq!(as_text(&got), as_text(&want), "{label}");
        }
    }

    /// Escape drops what was changed, on every page.
    #[test]
    fn escape_closes_every_page() {
        for page in 0..=REMOTE_PAGE {
            let ctx = egui::Context::default();
            let mut dlg = dialog(&Settings::default(), page);
            for _ in 0..2 {
                assert!(matches!(frame(&ctx, &mut dlg, Vec::new()), Outcome::Open));
            }
            let said = frame(&ctx, &mut dlg, key(Key::Escape));
            assert!(matches!(said, Outcome::Closed), "page {page}");
        }
    }

    /// A box keeps the keys while the wheel scrolls the page under it.
    #[test]
    fn a_box_keeps_the_keys_while_its_page_scrolls() {
        let settings = Settings {
            user_agent: "Mine/1.0".to_owned(),
            ..Default::default()
        };
        let ctx = egui::Context::default();
        let mut dlg = dialog(&settings, 3);
        for _ in 0..3 {
            frame(&ctx, &mut dlg, Vec::new());
        }
        let in_a_box = |ctx: &egui::Context| {
            ctx.memory(|m| m.focused())
                .filter(|id| egui::text_edit::TextEditState::load(ctx, *id).is_some())
        };
        let mut at = None;
        for _ in 0..60 {
            frame(&ctx, &mut dlg, key(Key::Tab));
            frame(&ctx, &mut dlg, Vec::new());
            at = in_a_box(&ctx);
            if at.is_some() {
                break;
            }
        }
        let at = at.expect("Tab reaches the User-Agent's box");
        let place = |ctx: &egui::Context| ctx.read_response(at).map(|r| r.rect.min.y);
        for _ in 0..3 {
            frame(&ctx, &mut dlg, Vec::new());
        }
        let was = place(&ctx).expect("the box is on the page");
        let over = Event::PointerMoved(pos2(SIDE + 60.0, 200.0));
        let wheel = Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            source: egui::MouseWheelSource::Unknown,
            delta: vec2(0.0, 24.0),
            phase: egui::TouchPhase::Move,
            modifiers: Modifiers::NONE,
        };
        frame(&ctx, &mut dlg, vec![over, wheel]);
        for _ in 0..3 {
            frame(&ctx, &mut dlg, Vec::new());
        }
        let now = place(&ctx).expect("the box is still the same one");
        assert!(now > was, "the page moved: {was} to {now}");
        assert_eq!(in_a_box(&ctx), Some(at), "the box kept the keys");
        frame(&ctx, &mut dlg, vec![Event::Text("X".to_owned())]);
        assert!(dlg.s.user_agent.contains('X'), "{}", dlg.s.user_agent);
    }
}
