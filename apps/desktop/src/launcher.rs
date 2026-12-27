//! Native launcher and task switcher integration.
use iced::{Size, window};

pub fn settings() -> window::Settings {
    window::Settings {
        size: Size::new(1140., 760.),
        min_size: Some(Size::new(480., 460.)),
        #[cfg(not(target_os = "macos"))]
        icon: window_icon(),
        #[cfg(target_os = "linux")]
        platform_specific: window::settings::PlatformSpecific {
            application_id: "org.russy.desktop".into(),
            ..Default::default()
        },
        ..Default::default()
    }
}

#[cfg(any(not(target_os = "macos"), test))]
fn window_icon() -> Option<window::Icon> {
    let image = image::load_from_memory(include_bytes!("../assets/russy.png"))
        .ok()?
        .into_rgba8();
    let (w, h) = image.dimensions();
    window::icon::from_rgba(image.into_raw(), w, h).ok()
}

// A packaged app gets its Dock icon from Info.plist. Winit ignores the
// window icon on macOS, so set it on NSApplication for Cargo launches.
#[cfg(target_os = "macos")]
pub fn dock_icon() {
    use objc2::{AnyThread, MainThreadMarker, rc::autoreleasepool};
    use objc2_app_kit::{NSApplication, NSImage};
    use objc2_foundation::{NSBundle, NSData};
    autoreleasepool(|_| {
        let Some(main) = MainThreadMarker::new() else {
            return;
        };
        if NSBundle::mainBundle().bundleIdentifier().is_some() {
            return;
        }
        let data = NSData::with_bytes(include_bytes!("../assets/russy.icns"));
        if let Some(image) = NSImage::initWithData(NSImage::alloc(), &data) {
            let application = NSApplication::sharedApplication(main);
            // SAFETY: called on the main thread with a live, non-null NSImage.
            unsafe { application.setApplicationIconImage(Some(&image)) };
        }
    });
}

#[test]
fn png_is_a_valid_native_window_icon() {
    assert!(window_icon().is_some());
}
