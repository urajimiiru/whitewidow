//! Optional, user-enabled macOS session shortcuts. The Quartz tap is scoped to
//! the lifetime of the app. It has no supported per-keyboard device identifier.
use crate::{
    api::{Message, Request},
    protocol::Link,
    shortcuts::{self, Action, Chord, Decision, Matcher, Rule, MEDIA},
};
use objc2_app_kit::NSEvent;
use std::{
    cell::RefCell,
    ffi::c_void,
    ptr,
    sync::mpsc::Sender,
    time::{Duration, Instant},
};

type Ref = *mut c_void;
type Handler = unsafe extern "C" fn(Ref, u32, Ref, Ref) -> Ref;
#[link(name = "CoreGraphics", kind = "framework")]
extern "C" {
    fn CGEventTapCreate(
        location: u32,
        placement: u32,
        options: u32,
        mask: u64,
        callback: Handler,
        context: Ref,
    ) -> Ref;
    fn CGEventTapEnable(port: Ref, enable: bool);
    fn CGEventTapIsEnabled(port: Ref) -> bool;
    fn CGEventGetIntegerValueField(event: Ref, field: u32) -> i64;
    fn CGEventGetFlags(event: Ref) -> u64;
    fn CGEventCreateKeyboardEvent(source: Ref, code: u16, down: bool) -> Ref;
    fn CGEventSetFlags(event: Ref, flags: u64);
    fn CGEventTapPostEvent(proxy: Ref, event: Ref);
    fn CGPreflightPostEventAccess() -> bool;
    fn CGRequestPostEventAccess() -> bool;
}
#[link(name = "CoreFoundation", kind = "framework")]
extern "C" {
    static kCFRunLoopCommonModes: Ref;
    fn CFMachPortCreateRunLoopSource(allocator: Ref, port: Ref, order: isize) -> Ref;
    fn CFMachPortInvalidate(port: Ref);
    fn CFRunLoopGetMain() -> Ref;
    fn CFRunLoopAddSource(run: Ref, source: Ref, modes: Ref);
    fn CFRunLoopRemoveSource(run: Ref, source: Ref, modes: Ref);
    fn CFRelease(object: *const c_void);
}

const KEY_DOWN: u32 = 10;
const KEY_UP: u32 = 11;
const SYSTEM_DEFINED: u32 = 14;
const PERMISSION:&str="Allow WhiteWidow in System Settings → Privacy & Security → Accessibility. Reopen the app, then enable shortcuts.";
struct Tap {
    port: Ref,
    source: Ref,
    matcher: Matcher,
    tx: Sender<Message>,
    link: Option<Link>,
    last_profile: Option<Instant>,
}
thread_local! { static ACTIVE:RefCell<Option<Tap>>=const {RefCell::new(None)}; }

impl Drop for Tap {
    fn drop(&mut self) {
        unsafe {
            CGEventTapEnable(self.port, false);
            CFRunLoopRemoveSource(CFRunLoopGetMain(), self.source, kCFRunLoopCommonModes);
            CFMachPortInvalidate(self.port);
            CFRelease(self.source);
            CFRelease(self.port);
        }
    }
}

pub fn disable() {
    ACTIVE.with(|cell| {
        cell.borrow_mut().take();
    });
}
pub fn enabled() -> bool {
    ACTIVE.with(|cell| {
        cell.borrow()
            .as_ref()
            .is_some_and(|tap| unsafe { CGEventTapIsEnabled(tap.port) })
    })
}

pub fn enable(rules: Vec<Rule>, tx: Sender<Message>, link: Option<Link>) -> Result<(), String> {
    shortcuts::validate(&rules)?;
    if rules.is_empty() {
        return Err("Add a shortcut first.".into());
    }
    if link.is_none()
        && rules
            .iter()
            .any(|rule| matches!(rule.action, Action::Profile { .. }))
    {
        return Err("Connect a keyboard and rescan before enabling lighting shortcuts.".into());
    }
    let mut mask = 0;
    for rule in &rules {
        mask |= if rule.trigger.code >= MEDIA {
            1 << SYSTEM_DEFINED
        } else {
            (1 << KEY_DOWN) | (1 << KEY_UP)
        };
    }
    // Main loop only, started exclusively by an explicit Enable action.
    unsafe {
        if !CGPreflightPostEventAccess() && !CGRequestPostEventAccess() {
            return Err(PERMISSION.into());
        }
        let port = CGEventTapCreate(1, 0, 0, mask, filter, ptr::null_mut());
        if port.is_null() {
            return Err(PERMISSION.into());
        }
        let source = CFMachPortCreateRunLoopSource(ptr::null_mut(), port, 0);
        if source.is_null() {
            CFMachPortInvalidate(port);
            CFRelease(port);
            return Err("Could not start the shortcut listener.".into());
        }
        let mut matcher = Matcher::default();
        matcher.rules = rules;
        let tap = Tap {
            port,
            source,
            matcher,
            tx,
            link,
            last_profile: None,
        };
        ACTIVE.with(|cell| cell.replace(Some(tap)));
        CFRunLoopAddSource(CFRunLoopGetMain(), source, kCFRunLoopCommonModes);
        CGEventTapEnable(port, true);
        if !enabled() {
            disable();
            return Err(PERMISSION.into());
        }
    }
    Ok(())
}

// TapPostEvent places the new down/up pair after this filter, avoiding recursive bindings.
unsafe fn output(proxy: Ref, chord: Chord) -> bool {
    let events = [
        CGEventCreateKeyboardEvent(ptr::null_mut(), chord.code, true),
        CGEventCreateKeyboardEvent(ptr::null_mut(), chord.code, false),
    ];
    let valid = events.iter().all(|e| !e.is_null());
    for event in events {
        if valid {
            CGEventSetFlags(event, (chord.mods as u64) << 17);
            CGEventTapPostEvent(proxy, event);
        }
        if !event.is_null() {
            CFRelease(event)
        }
    }
    valid
}

// Only the matching virtual key, modifiers, up/down and repeat bits are used.
// Never read the Unicode string, log events or perform disk/USB work here.
unsafe extern "C" fn filter(proxy: Ref, kind: u32, event: Ref, _: Ref) -> Ref {
    ACTIVE.with(|cell| {
        let Ok(mut state) = cell.try_borrow_mut() else {
            return event;
        };
        let Some(tap) = state.as_mut() else {
            return event;
        };
        if kind == u32::MAX - 1 {
            CGEventTapEnable(tap.port, true);
            return event;
        }
        if kind == u32::MAX || event.is_null() {
            return event;
        }
        let (code, down, repeat) = match kind {
            KEY_DOWN | KEY_UP => (
                CGEventGetIntegerValueField(event, 9) as u16,
                kind == KEY_DOWN,
                CGEventGetIntegerValueField(event, 8) != 0,
            ),
            SYSTEM_DEFINED => {
                let Some(ns) = NSEvent::eventWithCGEvent(&*event.cast()) else {
                    return event;
                };
                if ns.subtype().0 != 8 {
                    return event;
                }
                let Some(data) = shortcuts::media_event(ns.data1() as u32) else {
                    return event;
                };
                data
            }
            _ => return event,
        };
        let mods = ((CGEventGetFlags(event) >> 17) & 15) as u8;
        let consume = match tap.matcher.handle(Chord { code, mods }, down, repeat) {
            Decision::Pass => false,
            Decision::Consume => true,
            Decision::Trigger(Action::Keys { chord }) => output(proxy, chord),
            Decision::Trigger(Action::Profile { name }) => {
                let Some(link) = tap.link else { return event };
                if tap
                    .last_profile
                    .is_some_and(|when| when.elapsed() < Duration::from_millis(180))
                {
                    return ptr::null_mut();
                }
                tap.last_profile = Some(Instant::now());
                tap.tx
                    .send(Message {
                        id: 0,
                        request: Request::Recall { name, link },
                    })
                    .is_ok()
            }
        };
        if consume {
            ptr::null_mut()
        } else {
            event
        }
    })
}
