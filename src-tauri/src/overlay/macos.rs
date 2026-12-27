use super::draw::{draw, Frame};
use crate::settings::Anchor;
use objc2::rc::Retained;
use objc2::MainThreadMarker;
use objc2_app_kit::{
    NSBackingStoreType, NSColor, NSEvent, NSImage, NSImageView, NSPanel, NSScreen,
    NSWindowCollectionBehavior, NSWindowStyleMask,
};
use objc2_foundation::{NSData, NSPoint, NSRect, NSSize};
use std::cell::RefCell;
use tauri::AppHandle;

thread_local! {
    /// macOS windows live on the main thread only.
    static PANEL: RefCell<Option<(Retained<NSPanel>, Retained<NSImageView>)>> = const { RefCell::new(None) };
}

/// Status bar level: above ordinary windows.
const STATUS_LEVEL: isize = 25;

pub struct Window {
    app: AppHandle,
}

impl Window {
    pub fn new(app: &AppHandle) -> Window {
        Window { app: app.clone() }
    }

    pub fn present(&mut self, frame: Frame, anchor: Anchor) {
        let _ = self.app.run_on_main_thread(move || {
            let Some(mtm) = MainThreadMarker::new() else {
                return;
            };
            let Some(screen) = screen(mtm) else { return };
            let scale = screen.backingScaleFactor();
            let map = draw(&frame, scale as f32);
            let Ok(png) = map.encode_png() else { return };
            let size = NSSize::new(map.width() as f64 / scale, map.height() as f64 / scale);

            let area = screen.visibleFrame();
            let (fx, fy) = anchor.factors();
            let free = |total: f64, size: f64| total - size - 2.0 * super::MARGIN;
            let origin = NSPoint::new(
                area.origin.x + super::MARGIN + free(area.size.width, size.width) * fx,
                // The macOS Y axis points up.
                area.origin.y + super::MARGIN + free(area.size.height, size.height) * (1.0 - fy),
            );

            PANEL.with_borrow_mut(|slot| {
                let (panel, view) = slot.get_or_insert_with(|| create(mtm));
                if let Some(image) = NSImage::initWithData(mtm_alloc(), &NSData::with_bytes(&png)) {
                    image.setSize(size);
                    view.setImage(Some(&image));
                }
                panel.setFrame_display(NSRect::new(origin, size), true);
                panel.orderFrontRegardless();
            });
        });
    }
}

impl Drop for Window {
    fn drop(&mut self) {
        let _ = self.app.run_on_main_thread(|| {
            if let Some((panel, _)) = PANEL.take() {
                panel.orderOut(None);
            }
        });
    }
}

fn mtm_alloc() -> objc2::rc::Allocated<NSImage> {
    use objc2::AnyThread;
    NSImage::alloc()
}

fn create(mtm: MainThreadMarker) -> (Retained<NSPanel>, Retained<NSImageView>) {
    use objc2::MainThreadOnly;
    let panel = NSPanel::initWithContentRect_styleMask_backing_defer(
        NSPanel::alloc(mtm),
        NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(1.0, 1.0)),
        NSWindowStyleMask::Borderless | NSWindowStyleMask::NonactivatingPanel,
        NSBackingStoreType::Buffered,
        false,
    );
    // SAFETY: Retained owns the panel, so closing must not release it again.
    unsafe { panel.setReleasedWhenClosed(false) };
    panel.setOpaque(false);
    panel.setBackgroundColor(Some(&NSColor::clearColor()));
    panel.setHasShadow(false);
    panel.setIgnoresMouseEvents(true);
    panel.setHidesOnDeactivate(false);
    panel.setLevel(STATUS_LEVEL);
    panel.setCollectionBehavior(
        NSWindowCollectionBehavior::CanJoinAllSpaces
            | NSWindowCollectionBehavior::FullScreenAuxiliary
            | NSWindowCollectionBehavior::Stationary,
    );
    let view = NSImageView::new(mtm);
    panel.setContentView(Some(&view));
    (panel, view)
}

/// The screen under the cursor.
fn screen(mtm: MainThreadMarker) -> Option<Retained<NSScreen>> {
    let p = NSEvent::mouseLocation();
    NSScreen::screens(mtm)
        .iter()
        .find(|s| {
            let f = s.frame();
            (f.origin.x..f.origin.x + f.size.width).contains(&p.x)
                && (f.origin.y..f.origin.y + f.size.height).contains(&p.y)
        })
        .or_else(|| NSScreen::mainScreen(mtm))
}
