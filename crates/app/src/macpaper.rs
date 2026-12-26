//! macOS, the Mac look's dark one: the desktop's picture under the sidebar's glass, in place of
//! the windows behind (View → Sidebar follows wallpaper). The picture lies in the main window,
//! moved against it so each part is where the desktop has it; the glass over it is macOS's own
//! (unix.rs `macos_material`), so over the bare desktop both look the same.

#![allow(unsafe_code)]

use objc2::msg_send;
use objc2::rc::Retained;
use objc2::runtime::{AnyClass, AnyObject, Bool};
use objc2_foundation::{NSPoint, NSRect, NSSize, NSString};
use std::cell::RefCell;
use std::ptr::NonNull;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

/// The small copy's width: the glass blurs it, so no more is seen.
const WIDE: isize = 640;
/// The picture's mean light is at least this (of 255), so the sidebar stands out from the page
/// on a black desktop too, and is a plain grey where the picture can't be read.
const FLOOR: f64 = 48.0;
/// How often the desktop's picture is asked for: macOS doesn't say when it changes.
const LOOK_AGAIN: f64 = 3.0;

static WANTED: AtomicBool = AtomicBool::new(false);

/// The setting, each frame.
pub fn want(on: bool) {
    WANTED.store(on, Ordering::Relaxed);
}

/// Whether the sidebar lies on the desktop's picture: only in the dark look.
pub fn wanted() -> bool {
    WANTED.load(Ordering::Relaxed) && crate::theme::dark_surface()
}

/// A desktop picture's file and when it was written.
type File = (String, Option<std::time::SystemTime>);

struct Paper {
    win: *mut AnyObject,
    view: Retained<AnyObject>,
    layer: Retained<AnyObject>,
    size: NSSize,
    file: Option<File>,
}

thread_local!(static PAPER: RefCell<Option<Paper>> = const { RefCell::new(None) });

/// A picture made on a thread of its own, handed to the main one.
struct Made(File, Retained<AnyObject>, NSSize);
// SAFETY: an NSImage nobody else holds; AppKit lets one thread at a time use it.
unsafe impl Send for Made {}
static MADE: Mutex<Option<Made>> = Mutex::new(None);

/// Lay the picture in `under`, window `win`'s background view, below what is added to it next.
///
/// # Safety
/// On the main thread; `win` one of NSApp's windows, `under` its view.
pub unsafe fn lay(win: *mut AnyObject, under: *mut AnyObject) -> bool {
    let (Some(views), Some(layers)) = (AnyClass::get(c"NSView"), AnyClass::get(c"CALayer")) else {
        return false;
    };
    // SAFETY: the caller's; NSView's and CALayer's documented methods with their own types.
    unsafe {
        let bounds: NSRect = msg_send![under, bounds];
        let view: *mut AnyObject = msg_send![views, alloc];
        let view: *mut AnyObject = msg_send![view, initWithFrame: bounds];
        let layer: Option<Retained<AnyObject>> = msg_send![layers, new];
        let (Some(view), Some(layer)) = (Retained::from_raw(view), layer) else {
            return false;
        };
        // NSViewWidthSizable | NSViewHeightSizable.
        let _: () = msg_send![&*view, setAutoresizingMask: 18usize];
        let _: () = msg_send![&*view, setWantsLayer: Bool::YES];
        let base: *mut AnyObject = msg_send![&*view, layer];
        let _: () = msg_send![base, setMasksToBounds: Bool::YES];
        let _: () = msg_send![base, addSublayer: &*layer];
        let _: () = msg_send![under, addSubview: &*view];
        PAPER.set(Some(Paper {
            win,
            view,
            layer,
            size: NSSize::new(16.0, 9.0),
            file: None,
        }));
    }
    watch();
    look();
    true
}

/// Take the picture off again.
pub fn take_off() {
    if let Some(p) = PAPER.take() {
        // SAFETY: on the main thread, where the view was made; NSView's method.
        let _: () = unsafe { msg_send![&*p.view, removeFromSuperview] };
    }
}

/// Follow the window, the desktop's Spaces and the picture itself, from the first time on.
fn watch() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        let note = |center: *mut AnyObject, name: &str, then: fn()| {
            let block = block2::RcBlock::new(move |_: NonNull<AnyObject>| then());
            let name = NSString::from_str(name);
            let none = std::ptr::null_mut::<AnyObject>();
            // SAFETY: NSNotificationCenter's documented method; it copies the block and keeps
            // the observer it returns until the app ends.
            let _: *mut AnyObject = unsafe {
                msg_send![center, addObserverForName: &*name, object: none, queue: none, usingBlock: &*block]
            };
        };
        let (Some(centers), Some(spaces), Some(timers)) = (
            AnyClass::get(c"NSNotificationCenter"),
            AnyClass::get(c"NSWorkspace"),
            AnyClass::get(c"NSTimer"),
        ) else {
            return;
        };
        // SAFETY: documented class methods and getters; the run loop keeps the timer.
        unsafe {
            let own: *mut AnyObject = msg_send![centers, defaultCenter];
            note(own, "NSWindowDidMoveNotification", place);
            note(own, "NSWindowDidResizeNotification", place);
            note(own, "NSWindowDidChangeScreenNotification", look);
            note(own, "NSWindowDidBecomeKeyNotification", look);
            note(own, "NSApplicationDidChangeScreenParametersNotification", look);
            let shared: *mut AnyObject = msg_send![spaces, sharedWorkspace];
            let desk: *mut AnyObject = msg_send![shared, notificationCenter];
            note(desk, "NSWorkspaceActiveSpaceDidChangeNotification", look);
            let again = block2::RcBlock::new(|_: NonNull<AnyObject>| look());
            let _: *mut AnyObject = msg_send![timers, scheduledTimerWithTimeInterval: LOOK_AGAIN, repeats: Bool::YES, block: &*again];
        }
    });
}

/// Move the picture so that it lies on the desktop's own, which fills the window's screen.
fn place() {
    PAPER.with_borrow(|paper| {
        let (Some(p), Some(moves)) = (paper, AnyClass::get(c"CATransaction")) else {
            return;
        };
        // SAFETY: on the main thread (notifications of the main one, its timer and queue); `win`
        // lives as long as the app; documented getters and setters with their own types.
        unsafe {
            let screen: *mut AnyObject = msg_send![p.win, screen];
            if screen.is_null() {
                return;
            }
            let (win, all): (NSRect, NSRect) = (msg_send![p.win, frame], msg_send![screen, frame]);
            let by = (all.size.width / p.size.width).max(all.size.height / p.size.height);
            let (w, h) = (p.size.width * by, p.size.height * by);
            let x = all.origin.x + (all.size.width - w) / 2.0 - win.origin.x;
            let y = all.origin.y + (all.size.height - h) / 2.0 - win.origin.y;
            let _: () = msg_send![moves, begin];
            // At once: a layer slides to its new place by itself otherwise.
            let _: () = msg_send![moves, setDisableActions: Bool::YES];
            let to = NSRect::new(NSPoint::new(x, y), NSSize::new(w, h));
            let _: () = msg_send![&*p.layer, setFrame: to];
            let _: () = msg_send![moves, commit];
        }
    });
}

/// Ask for the desktop's picture, and read it on a thread of its own when it is another one.
fn look() {
    let file = PAPER.with_borrow_mut(|paper| {
        let p = paper.as_mut()?;
        // SAFETY: as in `place`; NSWorkspace's documented methods, the path copied.
        let path = unsafe {
            let screen: *mut AnyObject = msg_send![p.win, screen];
            if screen.is_null() {
                return None;
            }
            let spaces = AnyClass::get(c"NSWorkspace")?;
            let shared: *mut AnyObject = msg_send![spaces, sharedWorkspace];
            let url: *mut AnyObject = msg_send![shared, desktopImageURLForScreen: screen];
            let path: Option<Retained<NSString>> = if url.is_null() {
                None
            } else {
                msg_send![url, path]
            };
            path.map(|p| p.to_string()).unwrap_or_default()
        };
        let written = std::fs::metadata(&path).and_then(|m| m.modified()).ok();
        let file = (path, written);
        if p.file.as_ref() == Some(&file) {
            return None;
        }
        p.file = Some(file.clone());
        Some(file)
    });
    place();
    let Some(file) = file else {
        return;
    };
    std::thread::spawn(move || {
        let Some((image, size)) = small(&file.0) else {
            return;
        };
        *MADE.lock().unwrap_or_else(|e| e.into_inner()) = Some(Made(file, image, size));
        if let Some(queues) = AnyClass::get(c"NSOperationQueue") {
            let block = block2::RcBlock::new(hang);
            // SAFETY: the main queue may be given work from any thread; it copies the block.
            unsafe {
                let main: *mut AnyObject = msg_send![queues, mainQueue];
                let _: () = msg_send![main, addOperationWithBlock: &*block];
            }
        }
    });
}

/// Show the picture that has been read, unless the desktop has another one by now.
fn hang() {
    let Some(Made(file, image, size)) = MADE.lock().unwrap_or_else(|e| e.into_inner()).take()
    else {
        return;
    };
    PAPER.with_borrow_mut(|paper| {
        let Some(p) = paper.as_mut().filter(|p| p.file.as_ref() == Some(&file)) else {
            return;
        };
        p.size = size;
        // SAFETY: on the main thread; a layer takes an NSImage as its contents and keeps it.
        let _: () = unsafe { msg_send![&*p.layer, setContents: &*image] };
    });
    place();
}

/// The picture in file `path`, small and not too dark; a plain grey if it can't be read.
fn small(path: &str) -> Option<(Retained<AnyObject>, NSSize)> {
    use objc2::AllocAnyThread as _;
    use objc2_app_kit::{NSBitmapImageRep, NSDeviceRGBColorSpace, NSGraphicsContext, NSImage};
    let image = NSImage::initWithContentsOfFile(NSImage::alloc(), &NSString::from_str(path));
    let full = image.as_ref().map_or(NSSize::new(16.0, 9.0), |i| i.size());
    if full.width < 1.0 || full.height < 1.0 {
        return None;
    }
    let high = ((WIDE as f64 * full.height / full.width).round() as isize).clamp(1, 4 * WIDE);
    // SAFETY: no planes, so the bitmap owns its pixels: 8-bit RGBA, rows of its own length.
    let rep = unsafe {
        NSBitmapImageRep::initWithBitmapDataPlanes_pixelsWide_pixelsHigh_bitsPerSample_samplesPerPixel_hasAlpha_isPlanar_colorSpaceName_bytesPerRow_bitsPerPixel(
            NSBitmapImageRep::alloc(), std::ptr::null_mut(), WIDE, high, 8, 4, true, false,
            NSDeviceRGBColorSpace, 0, 0,
        )
    }?;
    let size = NSSize::new(WIDE as f64, high as f64);
    if let Some(image) = image {
        let gc = NSGraphicsContext::graphicsContextWithBitmapImageRep(&rep)?;
        NSGraphicsContext::saveGraphicsState_class();
        NSGraphicsContext::setCurrentContext(Some(&gc));
        image.drawInRect(NSRect::new(NSPoint::new(0.0, 0.0), size));
        gc.flushGraphics();
        NSGraphicsContext::restoreGraphicsState_class();
    }
    let (data, len) = (rep.bitmapData(), (rep.bytesPerRow() * high) as usize);
    if data.is_null() {
        return None;
    }
    // SAFETY: the bitmap's own pixels, alive and nobody else's while `rep` is.
    lift(unsafe { std::slice::from_raw_parts_mut(data, len) });
    let made = NSImage::initWithSize(NSImage::alloc(), size);
    made.addRepresentation(&rep);
    // SAFETY: an NSImage is an object.
    Some((unsafe { Retained::cast_unchecked(made) }, size))
}

/// Make RGBA `pixels` opaque, and lighter where their mean is under [`FLOOR`].
fn lift(pixels: &mut [u8]) {
    let (mut sum, mut n) = (0u64, 0u64);
    for p in pixels.as_chunks::<4>().0 {
        sum += u64::from(p[0]) + u64::from(p[1]) + u64::from(p[2]);
        n += 3;
    }
    let mean = sum as f64 / n.max(1) as f64;
    let more = ((FLOOR - mean) / (255.0 - mean).max(1.0)).max(0.0);
    for p in pixels.as_chunks_mut::<4>().0 {
        for c in &mut p[..3] {
            *c = (f64::from(*c) + (255.0 - f64::from(*c)) * more).round() as u8;
        }
        p[3] = 255;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_dark_picture_is_made_lighter() {
        let mut black = [0u8; 16];
        lift(&mut black);
        assert_eq!(black[..4], [48, 48, 48, 255]);
        let mut sky = [94, 76, 62, 255].repeat(4);
        lift(&mut sky);
        assert_eq!(sky[..4], [94, 76, 62, 255]);
    }

    #[test]
    fn a_picture_that_cannot_be_read_is_a_plain_grey() {
        let (_, size) = small("/khong/co/hinh.heic").unwrap();
        assert_eq!((size.width, size.height), (640.0, 360.0));
    }
}
