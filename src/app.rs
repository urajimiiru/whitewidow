//! Native AppKit window. The only document is the editor embedded in this binary.
//! Work is serialized off the UI thread and replies return via the main dispatch queue.
use crate::api::{Message, Request};
use crate::{hid, macos_keys, profiles, scan, shortcuts};
use dispatch2::DispatchQueue;
use objc2::{
    define_class, msg_send, rc::Retained, runtime::ProtocolObject, sel, DefinedClass,
    MainThreadOnly,
};
use objc2_app_kit::*;
use objc2_foundation::{
    ns_string, MainThreadMarker, NSNotification, NSObject, NSObjectProtocol, NSPoint, NSRect,
    NSSize, NSString,
};
use objc2_web_kit::*;
use serde_json::{json, Value};
use std::cell::OnceCell;
use std::sync::mpsc::{channel, Sender};

thread_local! { static VIEW: OnceCell<Retained<WKWebView>> = const { OnceCell::new() }; }

fn execute(req: Request) -> Result<Value, String> {
    match req {
        Request::Scan => scan(),
        Request::Profiles => Ok(json!(profiles::load()?)),
        Request::Save { name, scene } => Ok(json!(profiles::change(name, Some(scene))?)),
        Request::Delete { name } => Ok(json!(profiles::change(name, None)?)),
        Request::Apply {
            link,
            location,
            scene,
        } => Ok(json!({"confirmed":hid::apply(link,location,&scene)?})),
        Request::Ready => Ok(json!({})),
        Request::Bindings => Ok(json!(shortcuts::load()?)),
        Request::SaveBindings { rules } => {
            shortcuts::save(&rules)?;
            Ok(json!({}))
        }
        Request::Enable { .. } | Request::Disable => {
            Err("Shortcut controls require the main thread.".into())
        }
        Request::Recall { name, link } => {
            let scene = profiles::load()?
                .remove(&name)
                .ok_or("Shortcut profile is missing.")?;
            let devices = hid::scan()?;
            let i = crate::discovery::select(&devices, link)?;
            let confirmed = hid::apply(link, devices[i].location, &scene)?;
            Ok(json!({"confirmed":confirmed,"name":name}))
        }
    }
}

fn reply(id: u32, result: Result<Value, String>) {
    let payload = match result {
        Ok(data) => json!({"id":id,"data":data}),
        Err(error) => json!({"id":id,"error":error}),
    };
    // JSON encoding quotes user-provided profile names, including embedded punctuation.
    let script = format!("window.receive({payload})");
    DispatchQueue::main().exec_async(move || {
        VIEW.with(|cell| {
            if let Some(view) = cell.get() {
                unsafe {
                    view.evaluateJavaScript_completionHandler(&NSString::from_str(&script), None)
                }
            }
        })
    })
}

struct State {
    window: OnceCell<Retained<NSWindow>>,
    tx: Sender<Message>,
    smoke: bool,
}

define_class!(
    #[unsafe(super=NSObject)]
    #[thread_kind=MainThreadOnly]
    #[ivars=State]
    struct Delegate;

    unsafe impl NSObjectProtocol for Delegate {}
    unsafe impl NSApplicationDelegate for Delegate {
        #[unsafe(method(applicationDidFinishLaunching:))]
        fn launched(&self, _: &NSNotification) {
            let mtm = self.mtm();
            let app = NSApplication::sharedApplication(mtm);
            menus(&app, mtm);
            // The window and the embedded view live on the main thread until the app quits.
            unsafe {
                app.setAppearance(
                    NSAppearance::appearanceNamed(NSAppearanceNameDarkAqua).as_deref(),
                );
                let bounds = NSRect::new(NSPoint::new(0., 0.), NSSize::new(1030., 756.));
                let style = NSWindowStyleMask::Titled
                    | NSWindowStyleMask::Closable
                    | NSWindowStyleMask::Miniaturizable
                    | NSWindowStyleMask::Resizable;
                let window = NSWindow::initWithContentRect_styleMask_backing_defer(
                    NSWindow::alloc(mtm),
                    bounds,
                    style,
                    NSBackingStoreType::Buffered,
                    false,
                );
                window.setReleasedWhenClosed(false);
                window.setContentMinSize(NSSize::new(820., 610.));
                window.setTitle(ns_string!("WhiteWidow"));
                let config = WKWebViewConfiguration::new(mtm);
                config.userContentController().addScriptMessageHandler_name(
                    ProtocolObject::from_ref(self),
                    ns_string!("widow"),
                );
                let view =
                    WKWebView::initWithFrame_configuration(WKWebView::alloc(mtm), bounds, &config);
                view.setNavigationDelegate(Some(ProtocolObject::from_ref(self)));
                window.setContentView(Some(&view));
                let html = include_str!("../ui/index.html")
                    .replace("/*STYLES*/", include_str!("../ui/style.css"))
                    .replace("/*EDITOR*/", include_str!("../ui/editor.js"))
                    .replace("/*CONTROLS*/", include_str!("../ui/controls.js"));
                let _ = view.loadHTMLString_baseURL(&NSString::from_str(&html), None);
                VIEW.with(|cell| cell.set(view).unwrap());
                window.center();
                window.makeKeyAndOrderFront(None);
                self.ivars().window.set(window).unwrap();
                #[allow(deprecated)]
                app.activateIgnoringOtherApps(true);
            }
        }

        #[unsafe(method(applicationShouldTerminateAfterLastWindowClosed:))]
        fn close(&self, _: &NSApplication) -> bool {
            true
        }
    }

    unsafe impl WKNavigationDelegate for Delegate {
        #[unsafe(method(webView:decidePolicyForNavigationAction:decisionHandler:))]
        unsafe fn policy(
            &self,
            _: &WKWebView,
            action: &WKNavigationAction,
            callback: &block2::DynBlock<dyn Fn(WKNavigationActionPolicy)>,
        ) {
            let address = action.request().URL().and_then(|u| u.absoluteString());
            let allow = address.is_some_and(|url| url.to_string() == "about:blank");
            callback.call((if allow {
                WKNavigationActionPolicy::Allow
            } else {
                WKNavigationActionPolicy::Cancel
            },));
        }
    }

    unsafe impl WKScriptMessageHandler for Delegate {
        #[unsafe(method(userContentController:didReceiveScriptMessage:))]
        unsafe fn message(&self, _: &WKUserContentController, msg: &WKScriptMessage) {
            if !msg.frameInfo().isMainFrame() {
                return;
            }
            let Ok(body) = msg.body().downcast::<NSString>() else {
                return;
            };
            let raw = body.to_string();
            if raw.len() > 65536 {
                return;
            }
            match serde_json::from_str::<Message>(&raw) {
                Ok(message) => {
                    let id = message.id;
                    if self.ivars().smoke {
                        if matches!(message.request, Request::Ready) {
                            reply(id, Ok(json!({})));
                        } else if matches!(message.request, Request::Scan) {
                            println!("WhiteWidow editor and native bridge ready.");
                            std::process::exit(0);
                        }
                        return;
                    }
                    match message.request {
                        Request::Enable { rules, link } => {
                            reply(
                                id,
                                macos_keys::enable(rules, self.ivars().tx.clone(), link)
                                    .map(|_| json!({})),
                            );
                            return;
                        }
                        Request::Disable => {
                            macos_keys::disable();
                            reply(id, Ok(json!({})));
                            return;
                        }
                        _ => (),
                    }
                    if self.ivars().tx.send(message).is_err() {
                        reply(id, Err("Restart WhiteWidow to reconnect.".into()))
                    }
                }
                Err(e) => {
                    if let Ok(value) = serde_json::from_str::<Value>(&raw) {
                        if let Some(id) = value["id"].as_u64() {
                            reply(id as u32, Err(format!("Invalid editor request. {e}")))
                        }
                    }
                }
            }
        }
    }
);

fn menus(app: &NSApplication, mtm: MainThreadMarker) {
    let bar = NSMenu::new(mtm);
    for (name, items) in [
        (
            "WhiteWidow",
            vec![
                ("Hide WhiteWidow", sel!(hide:), "h"),
                ("Quit WhiteWidow", sel!(terminate:), "q"),
            ],
        ),
        (
            "Edit",
            vec![
                ("Undo", sel!(undo:), "z"),
                ("Redo", sel!(redo:), "Z"),
                ("Cut", sel!(cut:), "x"),
                ("Copy", sel!(copy:), "c"),
                ("Paste", sel!(paste:), "v"),
                ("Select All", sel!(selectAll:), "a"),
            ],
        ),
        (
            "Window",
            vec![
                ("Minimize", sel!(performMiniaturize:), "m"),
                ("Close", sel!(performClose:), "w"),
            ],
        ),
    ] {
        let root = NSMenuItem::new(mtm);
        bar.addItem(&root);
        let menu = NSMenu::initWithTitle(NSMenu::alloc(mtm), &NSString::from_str(name));
        for (label, action, key) in items {
            unsafe {
                menu.addItemWithTitle_action_keyEquivalent(
                    &NSString::from_str(label),
                    Some(action),
                    &NSString::from_str(key),
                );
            }
        }
        root.setSubmenu(Some(&menu));
    }
    app.setMainMenu(Some(&bar));
}

pub fn run(smoke: bool) {
    let mtm = MainThreadMarker::new().expect("AppKit needs the main thread");
    let app = NSApplication::sharedApplication(mtm);
    let (tx, rx) = channel::<Message>();
    std::thread::spawn(move || {
        for message in rx {
            reply(message.id, execute(message.request));
        }
    });
    let state = State {
        window: OnceCell::new(),
        tx,
        smoke,
    };
    let obj = Delegate::alloc(mtm).set_ivars(state);
    let delegate: Retained<Delegate> = unsafe { msg_send![super(obj), init] };
    app.setDelegate(Some(ProtocolObject::from_ref(&*delegate)));
    app.setActivationPolicy(NSApplicationActivationPolicy::Regular);
    if smoke {
        std::thread::spawn(|| {
            std::thread::sleep(std::time::Duration::from_secs(30));
            eprintln!("Timed out waiting for the editor.");
            std::process::exit(1)
        });
    }
    app.run();
    if smoke {
        std::process::exit(1)
    }
}
