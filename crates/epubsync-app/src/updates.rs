#[cfg(target_os = "macos")]
pub fn start() {
    use objc2::MainThreadMarker;

    let Some(mtm) = MainThreadMarker::new() else {
        return;
    };
    let Some(controller) = sparkle::controller() else {
        return;
    };
    sparkle::add_menu_item(mtm, &controller);
    std::mem::forget(controller);
}

#[cfg(not(target_os = "macos"))]
pub fn start() {}

#[cfg(target_os = "macos")]
mod sparkle {
    use objc2::rc::{Allocated, Retained};
    use objc2::runtime::{AnyClass, AnyObject};
    use objc2::{MainThreadMarker, MainThreadOnly, msg_send, sel};
    use objc2_app_kit::{NSApplication, NSMenuItem};
    use objc2_foundation::{NSBundle, NSString};

    pub fn controller() -> Option<Retained<AnyObject>> {
        let frameworks = NSBundle::mainBundle().privateFrameworksPath()?;
        let path =
            frameworks.stringByAppendingPathComponent(&NSString::from_str("Sparkle.framework"));
        let bundle = NSBundle::bundleWithPath(&path)?;
        if !unsafe { bundle.load() } {
            return None;
        }
        let class = AnyClass::get(c"SPUStandardUpdaterController")?;
        let none: Option<&AnyObject> = None;
        unsafe {
            let allocated: Allocated<AnyObject> = msg_send![class, alloc];
            msg_send![
                allocated,
                initWithStartingUpdater: true,
                updaterDelegate: none,
                userDriverDelegate: none
            ]
        }
    }

    pub fn add_menu_item(mtm: MainThreadMarker, controller: &AnyObject) {
        let app = NSApplication::sharedApplication(mtm);
        let Some(app_menu) = app
            .mainMenu()
            .and_then(|menu| menu.itemAtIndex(0))
            .and_then(|item| item.submenu())
        else {
            return;
        };
        let item = unsafe {
            NSMenuItem::initWithTitle_action_keyEquivalent(
                NSMenuItem::alloc(mtm),
                &NSString::from_str("Check for Updates…"),
                Some(sel!(checkForUpdates:)),
                &NSString::from_str(""),
            )
        };
        unsafe { item.setTarget(Some(controller)) };
        app_menu.insertItem_atIndex(&item, 1);
    }
}
