# WhiteWidow

An independent macOS lighting editor and shortcut utility for the **Razer BlackWidow V3 Pro**. Built in Rust with AppKit, a bundled WebKit editor, IOKit HID feature reports and optional Quartz shortcuts. No Synapse, account, network service, kernel extension or background installation. Requires macOS 13 or later.

## Install

1. Open [WhiteWidow builds](https://github.com/urajimiiru/whitewidow/actions/workflows/macos.yml) while signed in to GitHub. Select a successful main build and download **WhiteWidow-universal** under Artifacts.
2. Unpack the artifact and the enclosed `WhiteWidow-macOS.zip`. Move `WhiteWidow.app` to Applications. The same app contains Apple Silicon and Intel binaries.
3. The app is ad-hoc signed. Apple has not notarized it. If macOS blocks launch, review [Apple's guidance](https://support.apple.com/en-us/102445) or build it locally below.
4. Use a USB data cable first. Close any other RGB controllers. Open WhiteWidow, click the refresh icon and check for **USB connected**. If device access is denied, check **System Settings → Privacy & Security → Input Monitoring** for WhiteWidow, then quit and reopen the app.
5. For a first test, choose **Static**, set an obvious color at 50% brightness, and click **Apply to keyboard**. The question mark shows the matching HID interfaces and troubleshooting help.

| Connection | Behavior |
| --- | --- |
| USB cable · `1532:025A` | Preferred. Uses the control collection on usage page 1, usage 2. |
| HyperSpeed receiver · `1532:025C` | Experimental. Select 2.4 GHz and wake the keyboard. Receiver detection alone cannot prove the keyboard is awake. |
| Bluetooth · `1532:025B` | No lighting commands. Use the cable or receiver. |

The tests exercise the macOS window, controller logic and simulated device responses. Physical keyboard behavior, firmware differences, wireless control and media-key routing still need testing on hardware.

## Lighting

**Presets** offers ten combinations using the keyboard's own effects. Prism wave and Undertow use opposite wave directions. Ion trail and Ember trail use reactive key fading, where firmware supports it. Polar night and Solar flare alternate two colors. Orion and Fireflies use Starlight. Color wheel cycles the spectrum and Candlelight is a warm static color.

- Click a preset or effect to preview it. No hardware commands are sent during editing. The preview approximates firmware timing and simulates presses for Reactive. Starlight and Reactive availability can vary by firmware.
- **Gradient** and **Per-key** each send a single six-row color layout. Select ANSI or ISO, click or drag to paint, Option-click to sample, and use Undo to reverse a stroke. The ISO mapping and legends are approximate. Use the physical positions for regional layouts.
- **Save profile** stores a named design locally. Choosing a profile replaces your preview. Click **Apply to keyboard** to send it.
- Applying an effect also saves its brightness on the keyboard. **Off** preserves the previous brightness. USB delivery and device acknowledgement are reported separately.
- There is no continuous animation stream. You can quit after applying built-in lighting. Sleep, switching transports or a power cycle may reset it. Reapply the saved profile if needed.

## Shortcuts and extra controls

Choose **Shortcuts**, pick a trigger, select **Mac shortcut** or **Lighting profile**, then **Add shortcut**. Save a lighting profile before assigning it. Modifier buttons are Control, Option, Shift and Command. Try these mappings individually.

| Trigger | Action |
| --- | --- |
| Wheel click | Command + Space for Spotlight |
| Option + wheel up | Command + = to zoom in |
| Option + wheel down | Command + − to zoom out |
| Play / pause | Your saved reading profile |
| Control + Option + 1 | Your saved gaming profile |

**Enable shortcuts** starts an optional session-wide event filter and may ask for Accessibility permission. It can replace matching key events from **all keyboards** on this Mac, including a laptop keyboard or another device that produces media controls. Use modifiers to leave ordinary volume controls available. No key history or text is recorded. Ordinary typing keys require Command, Option or Control as part of the trigger.

- Keep WhiteWidow running for shortcuts. Use Command + H or minimize the window. Closing the window quits. Bindings are saved but remain inactive until enabled each launch. Disable shortcuts to edit them.
- Media buttons and wheel directions map to standard macOS media events. Print Screen, Scroll Lock and Pause often arrive as F13–F15. Keyboard layouts, firmware-only Fn operations, secure input or other apps may prevent a match. Key labels use US physical positions.
- Lighting shortcuts target the connection selected when enabling. Disable and re-enable after switching connections. Shortcut changes take effect on the keyboard without overwriting unsaved edits in the preview.
- Saved profiles and shortcuts live in `~/Library/Application Support/WhiteWidow/`. Shortcut rules execute individual key combinations or load a named profile. They cannot run shell commands.

## Build from source

Install the Xcode Command Line Tools and a current stable Rust toolchain. From a checkout on macOS, run

```sh
cargo test --locked
bash packaging/build.sh
open dist/WhiteWidow.app
```

For a universal build, install both targets and use

```sh
rustup target add aarch64-apple-darwin x86_64-apple-darwin
bash packaging/build.sh --universal
```

The build produces a signed app bundle and a zip under `dist/`. The GitHub workflow verifies both architectures and the ad-hoc signature, launches the bundled editor, checks a JavaScript/Rust round trip and exercises read-only device discovery. Run the optional editor integration tests with Python Playwright and its WebKit browser installed.

```sh
python3 -m playwright install webkit
python3 tests/editor.py
```

## Command line

```sh
ww=/Applications/WhiteWidow.app/Contents/MacOS/whitewidow
"$ww" --diagnose
"$ww" --profiles
"$ww" --apply "Reading" usb
"$ww" --apply "Reading" receiver
```

Diagnostics only enumerate interfaces. The CLI reports a nonzero exit code for failures and unconfirmed writes. Terminal may require separate permission to access the keyboard.

## Protocol references

The controller implements the extended-matrix HID format using the [OpenRazer keyboard driver](https://github.com/openrazer/openrazer/blob/master/driver/razerkbd_driver.c), [effect definitions](https://github.com/openrazer/openrazer/blob/master/driver/razerchromacommon.c), [OpenRGB](https://gitlab.com/CalcProgrammer1/OpenRGB) and [Nicolas Martignole's macOS findings](https://github.com/nicmarti/open-razor-rgb-4-mac) as references. It sends 90-byte reports with a separate report ID of zero. It uses transaction ID 0x3F for USB and 0x9F for the experimental receiver. The app only opens a selected lighting collection and never seizes the keyboard.

WhiteWidow is independent of Razer. Product names belong to their respective owners.
