//! Whose copy this is, at the foot of the Mac look's sidebar (this build's own): a round picture
//! and a name, both changed in the window a click on them opens. Kept in the data folder's
//! `profile`, apart from the settings.

use std::path::{Path, PathBuf};

use egui::{Color32, Pos2, Rect, Stroke, StrokeKind, Ui, pos2, vec2};
use image::RgbaImage;

use crate::dialogs::{Outcome, window};
use crate::winui::{self, ButtonKind, LIGHT_BG, LIGHT_TEXT, r};

/// The picture's side at the sidebar's foot, and where the words beside it begin after it.
const SIDE: f32 = 30.0;
const GAP: f32 = 8.0;
/// Between it and the window's bottom edge.
const UNDER: f32 = 10.0;
/// What the foot takes of the sidebar.
pub const FOOT: f32 = SIDE + UNDER + 8.0;
/// Where its words begin, from its left edge.
pub const WORDS: f32 = SIDE + GAP;
/// The kept picture's side in pixels.
const KEPT: u32 = 512;
const PICK: &str = "profile-picture";

#[derive(Default)]
pub struct Profile {
    read: bool,
    /// As typed; empty: the Mac account's own.
    name: String,
    face: Face,
    edit: Option<Edit>,
}

/// A picture, and what it was last drawn from at each size.
#[derive(Default, Clone)]
struct Face {
    picture: Option<RgbaImage>,
    drawn: Vec<(u32, egui::TextureHandle)>,
}

struct Edit {
    name: String,
    face: Face,
    /// The file chosen last isn't a picture macOS can read.
    failed: bool,
    focused: bool,
}

fn dir() -> Option<PathBuf> {
    mdm_ipc::data_dir().map(|d| d.join("profile"))
}

fn load(path: &Path) -> Option<RgbaImage> {
    let bytes = std::fs::read(path).ok()?;
    let img = image::load_from_memory_with_format(&bytes, image::ImageFormat::Png).ok()?;
    Some(img.to_rgba8())
}

/// The first letters of the first and the last word of `name`.
fn initials(name: &str) -> String {
    let mut words = name.split_whitespace();
    let first = words.next().and_then(|w| w.chars().next());
    let last = words.next_back().and_then(|w| w.chars().next());
    first
        .into_iter()
        .chain(last)
        .flat_map(char::to_uppercase)
        .collect()
}

/// `typed`, or the Mac account's name where nothing is.
fn shown(typed: &str) -> String {
    match typed.trim() {
        "" => crate::unix::full_name(),
        name => name.to_owned(),
    }
}

impl Face {
    fn new(picture: Option<RgbaImage>) -> Self {
        Face {
            picture,
            drawn: Vec::new(),
        }
    }

    /// Round in `rc` (on screen), the letters of `name` where there is no picture.
    fn paint(&mut self, ui: &Ui, rc: Rect, name: &str) {
        let p = ui.painter();
        let radius = rc.width() / 2.0;
        let Some(picture) = &self.picture else {
            p.circle_filled(rc.center(), radius, winui::MUTED());
            let font = egui::FontId::new(rc.width() * 0.38, winui::tahoma_bold().family);
            let at = egui::Align2::CENTER_CENTER;
            p.text(rc.center(), at, initials(name), font, Color32::WHITE);
            return;
        };
        let px = (rc.width() * p.pixels_per_point()).round().max(1.0) as u32;
        if !self.drawn.iter().any(|(at, _)| *at == px) {
            let small =
                image::imageops::resize(picture, px, px, image::imageops::FilterType::Lanczos3);
            let img = egui::ColorImage::from_rgba_unmultiplied([px as usize; 2], small.as_raw());
            let made = ui
                .ctx()
                .load_texture("profile-picture", img, egui::TextureOptions::LINEAR);
            // Another interface size or screen: only what is drawn now is kept.
            self.drawn = vec![(px, made)];
        }
        egui::Image::from_texture(&self.drawn[0].1)
            .corner_radius(radius)
            .paint_at(ui, rc);
        // A picture as light or as dark as the sidebar keeps its edge on it.
        let edge = if crate::maclook::dark() {
            Color32::from_white_alpha(30)
        } else {
            Color32::from_black_alpha(26)
        };
        let line = Stroke::new(crate::maclook::hairline(p), edge);
        p.rect_stroke(rc, radius, line, StrokeKind::Inside);
    }
}

impl Profile {
    /// The picture and the name at the sidebar's foot, `lines` more lines of words under the
    /// name; `left` and `right` are the sidebar's rows'. A click opens the window that changes
    /// them.
    pub fn foot(&mut self, ui: &Ui, left: f32, right: f32, bottom: f32, more: f32) {
        if !self.read {
            self.read = true;
            if let Some(dir) = dir() {
                self.name = std::fs::read_to_string(dir.join("name.txt")).unwrap_or_default();
                self.face = Face::new(load(&dir.join("picture.png")));
            }
        }
        let p = ui.painter();
        let name = shown(&self.name);
        let top = bottom - UNDER - SIDE - more;
        let pill = winui::rect(Rect::from_min_max(
            pos2(left, top - 5.0),
            pos2(right, bottom - UNDER + 5.0),
        ));
        let id = egui::Id::unique("profile");
        let resp = ui.interact(pill, id, egui::Sense::CLICK);
        winui::expose(&resp, egui::Role::Button, &name, true, None);
        if ui.rect_contains_pointer(pill) {
            let hot = crate::theme::colors().selection_inactive;
            p.rect_filled(pill, 6.0, crate::maclook::see_through(hot, 0.55));
        }
        let x = left + 6.0;
        let at = Rect::from_min_size(pos2(x, top), vec2(SIDE, SIDE));
        self.face.paint(ui, winui::rect(at), &name);
        let font = crate::maclook::side_font(true);
        let from = x + WORDS;
        let cut = winui::ellipsize(p, &font, &name, right - 6.0 - from);
        let ink = crate::theme::colors().text;
        winui::text_font(p, font, from, top + 12.0, &cut, ink);
        if resp.clicked() && self.edit.is_none() {
            self.edit = Some(Edit {
                name,
                face: self.face.clone(),
                failed: false,
                focused: false,
            });
        }
    }

    /// The window that changes them, while it is open.
    pub fn show(&mut self, ctx: &egui::Context) {
        let Some(edit) = &mut self.edit else {
            return;
        };
        // i18n: macOS: title of the small window with the user's own picture and name
        let title = crate::i18n::mark("Picture and name");
        match window(
            ctx,
            "profile",
            title,
            [380.0, 150.0],
            false,
            LIGHT_BG(),
            |ui, o| edit.body(ui, o),
        ) {
            Outcome::Open => {}
            Outcome::Closed => self.edit = None,
            Outcome::Done(()) => {
                if let Some(edit) = self.edit.take() {
                    self.name = edit.name.trim().to_owned();
                    self.face = edit.face;
                    if let Err(e) = self.save() {
                        tracing::warn!("picture and name: {e}");
                    }
                }
            }
        }
    }

    fn save(&self) -> Result<(), Box<dyn std::error::Error>> {
        let dir = dir().ok_or("no data folder")?;
        std::fs::create_dir_all(&dir)?;
        // Each written beside the one before, then put in its place: never half of one.
        let new = dir.join("saving");
        std::fs::write(&new, &self.name)?;
        std::fs::rename(&new, dir.join("name.txt"))?;
        let kept = dir.join("picture.png");
        match &self.face.picture {
            Some(picture) => {
                picture.save_with_format(&new, image::ImageFormat::Png)?;
                std::fs::rename(&new, &kept)?;
            }
            None if kept.exists() => std::fs::remove_file(&kept)?,
            None => {}
        }
        Ok(())
    }
}

/// The picture in the file `from`, square, written in the data folder: read on the thread that
/// asked for the file. `from` itself where macOS can't read it.
fn take(from: PathBuf) -> PathBuf {
    let made = || {
        let picture = RgbaImage::from_raw(KEPT, KEPT, crate::unix::photo(&from, KEPT)?)?;
        let to = dir()?.join("new.png");
        std::fs::create_dir_all(to.parent()?).ok()?;
        picture
            .save_with_format(&to, image::ImageFormat::Png)
            .ok()?;
        Some(to)
    };
    made().unwrap_or(from)
}

impl Edit {
    fn body(&mut self, ui: &mut Ui, o: Pos2) -> Outcome<()> {
        let p = ui.painter().clone();
        let name = shown(&self.name);
        self.face.paint(ui, r(o, 20.0, 20.0, 72.0, 72.0), &name);
        let label = crate::i18n::t("Name:");
        winui::text(&p, o.x + 112.0, o.y + 35.0, label, LIGHT_TEXT());
        let from = 112.0 + winui::text_width(&p, label) + 8.0;
        let at = r(o, from, 21.0, 360.0 - from, 23.0);
        let name_box = winui::edit_light(ui, at, &mut self.name, true, false);
        if !self.focused {
            name_box.request_focus();
            self.focused = true;
        }
        // i18n: macOS: button in the window with the user's own picture and name: opens a picture file
        let choose = crate::i18n::mark("Choose picture...");
        let wide = winui::button_width(&p, choose, 73.0);
        let at = r(o, from, 56.0, wide, 21.0);
        if winui::button_light(ui, at, choose, ButtonKind::Normal, false).clicked() {
            // i18n: macOS: title of the system's window that opens the user's own picture
            let title = crate::i18n::t("Choose picture").to_owned();
            winui::start_pick(ui.ctx(), PICK, move || {
                let kinds = [
                    "jpg", "jpeg", "png", "heic", "heif", "webp", "gif", "tif", "tiff", "bmp",
                ];
                winui::file_dialog(&title)
                    .add_filter(&title, &kinds)
                    .pick_file()
                    .map(take)
            });
        }
        if self.face.picture.is_some() {
            // i18n: macOS: button in the window with the user's own picture and name: goes back to their initials
            let remove = crate::i18n::mark("Remove picture");
            let at = r(
                o,
                from + wide + 8.0,
                56.0,
                winui::button_width(&p, remove, 73.0),
                21.0,
            );
            if winui::button_light(ui, at, remove, ButtonKind::Normal, false).clicked() {
                self.face = Face::default();
            }
        }
        if let Some(path) = winui::picked(ui.ctx(), PICK) {
            let ours = dir().is_some_and(|d| path == d.join("new.png"));
            let picture = ours.then(|| load(&path)).flatten();
            self.failed = picture.is_none();
            if picture.is_some() {
                self.face = Face::new(picture);
            }
            if ours {
                let _ = std::fs::remove_file(&path);
            }
        }
        if self.failed {
            // i18n: macOS: in the window with the user's own picture and name: the file chosen isn't a picture
            let why = crate::i18n::t("This file can't be read as a picture");
            let (x, y) = (o.x + from, o.y + 95.0);
            winui::fit(ui, &p, x, y, why, winui::ERROR(), o.x + 360.0, "not-read");
        }
        let ok = winui::button_light(
            ui,
            r(o, 287.0, 113.0, 73.0, 21.0),
            "OK",
            ButtonKind::Default,
            false,
        );
        let cancel = winui::button_light(
            ui,
            r(o, 206.0, 113.0, 73.0, 21.0),
            "Cancel",
            ButtonKind::Normal,
            false,
        );
        if cancel.clicked() || winui::escape_pressed(ui) {
            Outcome::Closed
        } else if ok.clicked() || winui::enter_pressed(ui) {
            Outcome::Done(())
        } else {
            Outcome::Open
        }
    }
}

#[cfg(test)]
mod tests {
    use super::initials;

    #[test]
    fn the_letters_are_the_first_and_the_last_words() {
        assert_eq!(initials("Đỗ Lan"), "ĐL");
        assert_eq!(initials("  ada king lovelace "), "AL");
        assert_eq!(initials("Ánh"), "Á");
        assert_eq!(initials(""), "");
    }

    /// A wide picture's middle square, on white; not a picture: nothing.
    #[test]
    fn a_picture_keeps_its_middle() {
        let dir = std::env::temp_dir().join(format!("mdm-profile-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let wide = image::RgbaImage::from_fn(300, 100, |x, _| match x / 100 {
            0 => image::Rgba([255, 0, 0, 255]),
            1 => image::Rgba([0, 0, 0, 0]),
            _ => image::Rgba([0, 0, 255, 255]),
        });
        let file = dir.join("wide.png");
        wide.save(&file).unwrap();
        let got = crate::unix::photo(&file, 50).unwrap();
        assert_eq!(got.len(), 50 * 50 * 4);
        let at = |x: usize, y: usize| &got[(y * 50 + x) * 4..][..4];
        assert_eq!(at(25, 25), [255; 4]);
        assert_eq!(at(3, 25), [255; 4]);
        assert_eq!(at(46, 25), [255; 4]);
        std::fs::write(&file, "text").unwrap();
        assert!(crate::unix::photo(&file, 50).is_none());
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
