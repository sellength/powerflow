use std::{ffi::c_void, thread};

use core_foundation::{
    base::TCFType,
    runloop::{kCFRunLoopDefaultMode, CFRunLoop, CFRunLoopSource, CFRunLoopSourceRef},
};

#[link(name = "IOKit", kind = "framework")]
extern "C" {
    fn IOPSNotificationCreateRunLoopSource(
        callback: extern "C" fn(*mut c_void),
        context: *mut c_void,
    ) -> CFRunLoopSourceRef;
}

pub fn spawn_power_source_notification_watcher<F>(on_change: F) -> thread::JoinHandle<()>
where
    F: Fn() + Send + 'static,
{
    thread::Builder::new()
        .name("power-source-notification".to_string())
        .spawn(move || {
            let callback = Box::new(on_change);
            let context = Box::into_raw(callback) as *mut c_void;
            let source_ref =
                unsafe { IOPSNotificationCreateRunLoopSource(power_source_changed::<F>, context) };

            if source_ref.is_null() {
                log::warn!("power source notification run loop source could not be created");
                unsafe {
                    drop(Box::from_raw(context as *mut F));
                }
                return;
            }

            let source = unsafe { CFRunLoopSource::wrap_under_create_rule(source_ref) };
            let run_loop = CFRunLoop::get_current();
            run_loop.add_source(&source, unsafe { kCFRunLoopDefaultMode });
            log::debug!("power source notification watcher started");
            CFRunLoop::run_current();
        })
        .expect("failed to spawn power source notification watcher")
}

extern "C" fn power_source_changed<F>(context: *mut c_void)
where
    F: Fn() + Send + 'static,
{
    if context.is_null() {
        return;
    }

    let callback = unsafe { &*(context as *const F) };
    callback();
}
