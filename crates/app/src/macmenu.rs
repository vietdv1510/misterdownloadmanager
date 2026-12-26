//! The Mac look's menus are macOS's own (maclook.rs): a right-click menu or a button's drop-down
//! is an `NSMenu`, and the main window's menu bar is the one at the top of the screen, not a row
//! of the window. Their font, their glass, the room they leave for check marks and their
//! keyboard are the system's. What is in them, and what a choice does, stays chrome.rs's and
//! app.rs's: this turns [`MenuEntry`]s into the lines `unix::native_menu` shows, and a chosen
//! line back into its command. A drop-down list keeps chrome.rs's own window, over its box.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::{Duration, Instant};

use egui::Pos2;

use crate::chrome::{MenuEntry, PopupResult};
use crate::unix::native_menu::{self as native, Key, Line};

/// Whether the menus are macOS's. A test copy off the screen keeps the drawn ones (macOS keeps
/// its own on the screen, over the user's work) unless `MDM_NATIVE_MENUS` asks for these.
pub fn on() -> bool {
    thread_local!(static ASKED: bool = std::env::var_os("MDM_NATIVE_MENUS").is_some());
    crate::maclook::on() && (!crate::offscreen() || ASKED.with(|a| *a))
}

/// `entries` as the lines of an `NSMenu`, each item's tag its place among the items (submenus'
/// too, in reading order) after `from`; the items' labels, in the same order.
fn lines<C>(
    entries: &[MenuEntry<C>],
    hint: &dyn Fn(&C) -> Option<&'static str>,
    labels: &mut Vec<&'static str>,
    from: isize,
) -> Vec<Line> {
    entries
        .iter()
        .map(|e| match e {
            MenuEntry::Sep => Line::Sep,
            MenuEntry::Item(l, c, enabled, checked) | MenuEntry::Radio(l, c, enabled, checked) => {
                let hint = hint(c);
                let text = crate::chrome::plain(crate::i18n::tc("menu", l)).0;
                let tag = from + labels.len() as isize;
                labels.push(l);
                Line::Item {
                    text: match hint {
                        Some(_) => crate::chrome::without_shortcut(&text).to_owned(),
                        None => text,
                    },
                    key: hint.and_then(key),
                    enabled: *enabled,
                    checked: *checked,
                    tag,
                }
            }
            MenuEntry::Sub(l, enabled, children) => Line::Sub {
                text: crate::chrome::plain(crate::i18n::tc("menu", l)).0,
                enabled: *enabled,
                lines: lines(children, hint, labels, from),
            },
        })
        .collect()
}

/// The command of item `n` of `entries` (counted as [`lines`] does), when it is still the one
/// labelled `label` and can be chosen: the menu may have changed since it was shown.
fn command<C: Clone>(entries: &[MenuEntry<C>], n: usize, label: &str) -> Option<C> {
    fn items<'a, C>(entries: &'a [MenuEntry<C>], out: &mut Vec<(&'static str, &'a C, bool)>) {
        for e in entries {
            match e {
                MenuEntry::Item(l, c, on, _) | MenuEntry::Radio(l, c, on, _) => {
                    out.push((l, c, *on))
                }
                MenuEntry::Sub(_, _, children) => items(children, out),
                MenuEntry::Sep => {}
            }
        }
    }
    let mut all = Vec::new();
    items(entries, &mut all);
    all.get(n)
        .filter(|i| i.0 == label)
        .or_else(|| all.iter().find(|i| i.0 == label))
        .filter(|i| i.2)
        .map(|i| i.1.clone())
}

/// A shortcut as chrome.rs writes it ("Ctrl+N", "Shift+Delete"), as an `NSMenuItem` shows it.
fn key(spec: &str) -> Option<Key> {
    let mut k = Key::default();
    let mut rest = spec;
    loop {
        rest = if let Some(r) = rest.strip_prefix("Ctrl+").or(rest.strip_prefix("Cmd+")) {
            k.command = true;
            r
        } else if let Some(r) = rest.strip_prefix("Shift+") {
            k.shift = true;
            r
        } else if let Some(r) = rest.strip_prefix("Alt+") {
            k.option = true;
            r
        } else {
            break;
        };
    }
    k.sign = match rest {
        "Delete" => '\u{8}',
        "Enter" => '\r',
        "Esc" => '\u{1b}',
        "Space" => ' ',
        // NSF1FunctionKey and on.
        f if f.len() > 1 && f.starts_with('F') => char::from_u32(
            0xF703
                + f[1..]
                    .parse::<u32>()
                    .ok()
                    .filter(|n| (1..=20).contains(n))?,
        )?,
        one => {
            let mut c = one.chars();
            c.next()
                .filter(|_| c.next().is_none())?
                .to_ascii_lowercase()
        }
    }
    .to_string();
    Some(k)
}

/// The open right-click menu.
struct Shown {
    id: egui::Id,
    /// The last pass that asked for it: one not asked for in the pass before was closed.
    pass: u64,
    /// The main window's frames since it was asked for.
    frames: u32,
    /// Shown: not before the button that opens it is up (macOS takes the pointer's events while
    /// a menu is open, and egui would wait for that release for ever).
    asked: bool,
    labels: Vec<&'static str>,
    /// What macOS answered: the item chosen, or none.
    answer: Rc<Cell<Option<Option<isize>>>>,
}

thread_local! {
    static SHOWN: RefCell<Option<Shown>> = const { RefCell::new(None) };
}

/// [`crate::chrome::popup`] with macOS's menu: its top-left at `at` on the screen (its top-right
/// from right to left). Called every pass while it is open, as that is.
pub fn popup<C: Clone>(
    ctx: &egui::Context,
    id: egui::Id,
    at: Pos2,
    entries: &[MenuEntry<C>],
    hint: &dyn Fn(&C) -> Option<&'static str>,
) -> PopupResult<C> {
    let pass = ctx.cumulative_pass_nr();
    let pressed = ctx.input(|i| i.pointer.any_down());
    SHOWN.with_borrow_mut(|shown| {
        if shown
            .as_ref()
            .is_none_or(|s| s.id != id || s.pass + 1 < pass)
        {
            if shown.is_some() {
                native::cancel();
            }
            *shown = Some(Shown {
                id,
                pass,
                frames: 0,
                asked: false,
                labels: Vec::new(),
                answer: Rc::default(),
            });
        }
        let Some(s) = shown else {
            return PopupResult::Open;
        };
        s.pass = pass;
        s.frames = 0;
        if !s.asked && !pressed {
            s.asked = true;
            let lines = lines(entries, hint, &mut s.labels, 0);
            let (answer, ctx, viewport) = (s.answer.clone(), ctx.clone(), ctx.viewport_id());
            // egui's points are the interface size's; AppKit's are the screen's.
            let at = at * ctx.zoom_factor();
            native::popup(lines, (at.x, at.y), crate::i18n::rtl(), move |choice| {
                answer.set(Some(choice));
                ctx.request_repaint_of(viewport);
                ctx.request_repaint_of(egui::ViewportId::ROOT);
            });
        }
        match s.answer.take() {
            None => PopupResult::Open,
            Some(choice) => {
                let chosen = choice.and_then(|n| {
                    let n = usize::try_from(n).ok()?;
                    command(entries, n, s.labels.get(n)?)
                });
                *shown = None;
                chosen.map_or(PopupResult::Dismissed, PopupResult::Chosen)
            }
        }
    })
}

/// Each of the main window's frames (lib.rs): a menu nothing asks for any more (its window
/// closed under it) is taken off the screen.
pub fn frame(ctx: &egui::Context) {
    SHOWN.with_borrow_mut(|shown| {
        if let Some(s) = shown {
            s.frames += 1;
            if s.frames > 3 {
                native::cancel();
                *shown = None;
            } else if s.frames > 1 {
                ctx.request_repaint();
            }
        }
    });
}

/// The menu bar's last reading.
#[derive(Default)]
struct Bar {
    read: Option<Instant>,
    labels: Vec<Vec<&'static str>>,
}

thread_local! {
    static BAR: RefCell<Bar> = RefCell::default();
}

/// How often what the menu bar shows is read again: its items follow the selection and the
/// downloads.
const BAR_EVERY: Duration = Duration::from_millis(150);
/// The tags of one menu of the bar.
const BAR_MENU: isize = 10_000;

/// The menu bar at the top of the screen: `titles`, and `menu(i)` what is in each. Returns the
/// command chosen there since the last call. Each frame, the main window shown or not.
pub fn bar<C: Clone>(
    ctx: &egui::Context,
    titles: &[&'static str],
    menu: &dyn Fn(usize) -> Vec<MenuEntry<C>>,
    hint: &dyn Fn(&C) -> Option<&'static str>,
) -> Option<C> {
    if !on() {
        BAR.with_borrow_mut(|b| {
            if b.read.take().is_some() {
                native::set_bar(None, || {});
            }
        });
        return None;
    }
    let chosen = native::bar_choice().and_then(|tag| {
        let (i, n) = (
            usize::try_from(tag / BAR_MENU).ok()?,
            usize::try_from(tag % BAR_MENU).ok()?,
        );
        let label = BAR.with_borrow(|b| b.labels.get(i)?.get(n).copied())?;
        command(&menu(i), n, label)
    });
    BAR.with_borrow_mut(|b| {
        if let Some(wait) = b
            .read
            .and_then(|at| BAR_EVERY.checked_sub(at.elapsed()))
            .filter(|_| chosen.is_none())
        {
            ctx.request_repaint_after(wait + Duration::from_millis(5));
            return;
        }
        b.read = Some(Instant::now());
        b.labels.clear();
        let menus = titles
            .iter()
            .enumerate()
            .map(|(i, title)| {
                let mut labels = Vec::new();
                let lines = lines(&menu(i), hint, &mut labels, i as isize * BAR_MENU);
                b.labels.push(labels);
                let title = crate::chrome::plain(crate::i18n::tc("menubar", title)).0;
                (title, lines)
            })
            .collect();
        // The app's own menu repeats two items of these.
        let tag = |label: &str| {
            b.labels.iter().enumerate().find_map(|(i, all)| {
                let n = all.iter().position(|l| *l == label)?;
                Some(i as isize * BAR_MENU + n as isize)
            })
        };
        let menu_text = |label: &str| crate::chrome::plain(crate::i18n::tc("menu", label)).0;
        let own = |label: &str| (menu_text(label), tag(label).unwrap_or(-1));
        let app = native::AppMenu {
            about: own("&About Mister Download Manager"),
            options: own("&Options"),
            // i18n: macOS: the app's own menu in the menu bar: the submenu of what other apps offer to do (macOS's own word)
            services: crate::i18n::tc("menu", "Services").to_owned(),
            // i18n: macOS: the app's own menu in the menu bar: hides all of the app's windows (macOS's own words)
            hide: crate::i18n::tc("menu", "Hide Mister Download Manager").to_owned(),
            // i18n: macOS: the app's own menu in the menu bar: hides the other apps' windows (macOS's own words)
            hide_others: crate::i18n::tc("menu", "Hide others").to_owned(),
            show_all: crate::i18n::t("Show all").to_owned(),
            quit: menu_text("&Exit"),
        };
        let ctx = ctx.clone();
        native::set_bar(Some(native::Bar { app, menus }), move || {
            ctx.request_repaint_of(egui::ViewportId::ROOT);
        });
    });
    chosen
}

/// One button of the toolbar in the title bar.
pub struct Tool<C> {
    /// Its icon in the Mac set (macicons.rs), which also tells it from the others.
    pub icon: &'static str,
    /// Its whole name, in the language in use.
    pub name: String,
    pub enabled: bool,
    pub does: Does<C>,
}

/// What a [`Tool`] does when it is pressed.
pub enum Does<C> {
    Run(C),
    /// Opens a menu; an arrow says so, and the button stands alone.
    Menu(Vec<MenuEntry<C>>),
    /// Opens a menu, beside other buttons.
    More(Vec<MenuEntry<C>>),
    /// Gives its place to a search field, which says this while it is empty: the command is to
    /// call [`native_toolbar::begin_search`](crate::unix::native_toolbar::begin_search).
    Field(C, &'static str),
}

/// The tags of one button of the toolbar: its menu's items, and the button's own the last.
const TOOL: isize = 1000;

thread_local! {
    /// The labels of each button's menu, as last shown.
    static TOOL_LABELS: RefCell<Vec<Vec<&'static str>>> = const { RefCell::new(Vec::new()) };
}

/// The toolbar in the main window's title bar, macOS's own: `groups` of buttons at its trailing
/// end, the window's title starting `title_at` (points) from its side; None takes it away.
/// Returns the command chosen there since the last call. Each frame.
pub fn toolbar<C: Clone>(
    groups: Option<Vec<Vec<Tool<C>>>>,
    title_at: f32,
    hint: &dyn Fn(&C) -> Option<&'static str>,
) -> Option<C> {
    let Some(groups) = groups else {
        crate::unix::native_toolbar::set(None, 0.0);
        return None;
    };
    let chosen = native::tool_choice().and_then(|tag| {
        let (i, n) = (
            usize::try_from(tag / TOOL).ok()?,
            usize::try_from(tag % TOOL).ok()?,
        );
        let tool = groups.iter().flatten().nth(i).filter(|t| t.enabled)?;
        match &tool.does {
            // Its own tag only: one AppKit made up is no button's.
            Does::Run(c) | Does::Field(c, _) => (n as isize == TOOL - 1).then(|| c.clone()),
            Does::Menu(entries) | Does::More(entries) => {
                let label = TOOL_LABELS.with_borrow(|l| l.get(i)?.get(n).copied())?;
                command(entries, n, label)
            }
        }
    });
    let mut labels = Vec::new();
    let mut button = |tool: &Tool<C>| {
        let from = labels.len() as isize * TOOL;
        let mut own = Vec::new();
        let menu = match &tool.does {
            Does::Run(_) | Does::Field(..) => Vec::new(),
            Does::Menu(entries) | Does::More(entries) => lines(entries, hint, &mut own, from),
        };
        labels.push(own);
        crate::unix::native_toolbar::Button {
            id: tool.icon,
            svg: svg(tool.icon),
            name: tool.name.clone(),
            enabled: tool.enabled,
            tag: from + TOOL - 1,
            menu,
            arrow: matches!(tool.does, Does::Menu(_)),
            field: match tool.does {
                Does::Field(_, hint) => Some(hint),
                _ => None,
            },
        }
    };
    let groups: Vec<Vec<_>> = groups
        .iter()
        .map(|g| g.iter().map(&mut button).collect())
        .collect();
    crate::unix::native_toolbar::set(Some(&groups), title_at);
    TOOL_LABELS.set(labels);
    chosen
}

/// The SVG of the Mac set's icon `need`.
fn svg(need: &str) -> &'static str {
    let is = |n: &str| n.strip_suffix("-symbolic.svg") == Some(need);
    if crate::maclook::dark() {
        let mut set = crate::maclook::DARK_ICONS.iter();
        return set.find(|(n, _)| is(n)).map_or("", |(_, svg)| svg);
    }
    let mut set = crate::macicons::SET.iter();
    set.find(|(n, _)| is(n)).map_or("", |(_, svg)| svg)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn menu() -> Vec<MenuEntry<u8>> {
        vec![
            MenuEntry::Item("&Open", 1, true, false),
            MenuEntry::Sep,
            MenuEntry::Sub(
                "&Send to",
                true,
                vec![
                    MenuEntry::Item("A", 2, true, false),
                    MenuEntry::Item("B", 3, false, true),
                ],
            ),
            MenuEntry::Item("Find (Ctrl-F)", 4, true, false),
        ]
    }

    #[test]
    fn a_chosen_line_is_its_own_command_again() {
        let mut labels = Vec::new();
        let all = lines(&menu(), &|c| (*c == 4).then_some("Ctrl+F"), &mut labels, 20);
        assert_eq!(labels, ["&Open", "A", "B", "Find (Ctrl-F)"]);
        let Line::Item { text, key, tag, .. } = &all[3] else {
            panic!("{all:?}");
        };
        assert_eq!((text.as_str(), *tag), ("Find", 23));
        assert_eq!(key.as_ref().map(|k| k.sign.as_str()), Some("f"));
        assert_eq!(command(&menu(), 0, "&Open"), Some(1));
        assert_eq!(command(&menu(), 3, "Find (Ctrl-F)"), Some(4));
        // Greyed since, moved since, gone since.
        assert_eq!(command(&menu(), 2, "B"), None);
        assert_eq!(command(&menu(), 0, "A"), Some(2));
        assert_eq!(command(&menu(), 0, "Gone"), None);
    }

    #[test]
    fn shortcuts_are_the_menu_items_own() {
        let k = |s: &str| key(s).map(|k| (k.sign, k.command, k.shift, k.option));
        assert_eq!(k("Ctrl+N"), Some(("n".into(), true, false, false)));
        assert_eq!(
            k("Shift+Delete"),
            Some(("\u{8}".into(), false, true, false))
        );
        assert_eq!(k("Alt+Enter"), Some(("\r".into(), false, false, true)));
        assert_eq!(k("F3"), Some(("\u{f706}".into(), false, false, false)));
        assert_eq!(k("Ctrl+0"), Some(("0".into(), true, false, false)));
        assert_eq!(k("Type a name"), None);
    }
}
