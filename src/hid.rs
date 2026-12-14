//! Synchronous feature reports on a background worker. We never register an input
//! callback, seize the keyboard, or open the manager's other collections.
use crate::discovery::{select, Collection, BLUETOOTH, RECEIVER, USB, VENDOR};
use crate::protocol::{send, Device, Link, Report, Scene};
use objc2_foundation::{NSDictionary, NSNumber, NSString};
use std::ffi::c_void;
use std::ptr;

type Ref = *const c_void;
const FEATURE: u32 = 2;

#[link(name = "IOKit", kind = "framework")]
extern "C" {
    fn IOHIDManagerCreate(allocator: Ref, options: u32) -> Ref;
    fn IOHIDManagerSetDeviceMatching(manager: Ref, dict: Ref);
    fn IOHIDManagerCopyDevices(manager: Ref) -> Ref;
    fn IOHIDDeviceGetProperty(device: Ref, key: Ref) -> Ref;
    fn IOHIDDeviceOpen(device: Ref, options: u32) -> i32;
    fn IOHIDDeviceClose(device: Ref, options: u32) -> i32;
    fn IOHIDDeviceSetReport(
        device: Ref,
        kind: u32,
        id: isize,
        report: *const u8,
        len: isize,
    ) -> i32;
    fn IOHIDDeviceGetReport(
        device: Ref,
        kind: u32,
        id: isize,
        report: *mut u8,
        len: *mut isize,
    ) -> i32;
}
#[link(name = "CoreFoundation", kind = "framework")]
extern "C" {
    fn CFSetGetCount(set: Ref) -> isize;
    fn CFSetGetValues(set: Ref, values: *mut Ref);
    fn CFRelease(object: Ref);
    fn CFNumberGetValue(number: Ref, kind: isize, value: *mut i64) -> u8;
    fn CFNumberGetTypeID() -> usize;
    fn CFGetTypeID(object: Ref) -> usize;
}

// Only wrap non-null objects returned by Create and Copy functions.
struct Owned(Ref);
impl Drop for Owned {
    fn drop(&mut self) {
        unsafe { CFRelease(self.0) }
    }
}
struct Open(Ref);
impl Drop for Open {
    fn drop(&mut self) {
        unsafe {
            IOHIDDeviceClose(self.0, 0);
        }
    }
}

fn check(result: i32, action: &str) -> Result<(), String> {
    let hint = match result as u32 {
        0 => return Ok(()),
        0xe00002e2 | 0xe00002c1 => {
            "Allow WhiteWidow in Privacy & Security → Input Monitoring and reopen it."
        }
        0xe00002c5 => "Another app owns the device. Quit other lighting apps and retry.",
        _ => "Wake the keyboard, check the cable or receiver and rescan.",
    };
    Err(format!("{action} failed (0x{result:08x}). {hint}"))
}
impl Device for Open {
    fn write(&self, report: &Report) -> Result<(), String> {
        // Report ID 0 is an argument, not a byte prefixed to the 90-byte buffer.
        check(
            unsafe { IOHIDDeviceSetReport(self.0, FEATURE, 0, report.as_ptr(), 90) },
            "Lighting write",
        )
    }
    fn read(&self) -> Option<Report> {
        let mut bytes = [0u8; 90];
        let mut len = 90;
        let result =
            unsafe { IOHIDDeviceGetReport(self.0, FEATURE, 0, bytes.as_mut_ptr(), &mut len) };
        (result == 0 && len == 90).then_some(bytes)
    }
}

/// Keep the copied set (and thus its device references) alive for the entire transaction.
fn with_devices<T>(
    f: impl FnOnce(&[Collection], &[Ref]) -> Result<T, String>,
) -> Result<T, String> {
    objc2::rc::autoreleasepool(|_| unsafe {
        let handle = IOHIDManagerCreate(ptr::null(), 0);
        if handle.is_null() {
            return Err("macOS could not start the HID manager.".into());
        }
        let manager = Owned(handle);
        // NSDictionary/NSString/NSNumber are toll-free bridged CoreFoundation types.
        let key = NSString::from_str("VendorID");
        let value = NSNumber::new_u32(VENDOR);
        let filter = NSDictionary::from_slices(&[&*key], &[&*value]);
        IOHIDManagerSetDeviceMatching(manager.0, (&*filter as *const NSDictionary<_, _>).cast());
        let set = IOHIDManagerCopyDevices(manager.0);
        if set.is_null() {
            return f(&[], &[]);
        }
        let owned = Owned(set);
        let mut handles = vec![ptr::null(); CFSetGetCount(owned.0) as usize];
        CFSetGetValues(owned.0, handles.as_mut_ptr());
        let mut devices = Vec::new();
        let mut matching = Vec::new();
        for handle in handles {
            let number = |name: &str| {
                let key = NSString::from_str(name);
                let n = IOHIDDeviceGetProperty(handle, (&*key as *const NSString).cast());
                let mut out = 0i64;
                // kCFNumberSInt64Type = 4
                if !n.is_null()
                    && CFGetTypeID(n) == CFNumberGetTypeID()
                    && CFNumberGetValue(n, 4, &mut out) != 0
                {
                    out as u32
                } else {
                    0
                }
            };
            let vendor = number("VendorID");
            let product = number("ProductID");
            if vendor != VENDOR || !matches!(product, USB | RECEIVER | BLUETOOTH) {
                continue;
            }
            devices.push(Collection {
                vendor,
                product,
                page: number("PrimaryUsagePage"),
                usage: number("PrimaryUsage"),
                feature: number("MaxFeatureReportSize"),
                location: number("LocationID"),
            });
            matching.push(handle);
        }
        f(&devices, &matching)
    })
}

pub fn scan() -> Result<Vec<Collection>, String> {
    with_devices(|devices, _| Ok(devices.to_vec()))
}

pub fn apply(link: Link, location: u32, scene: &Scene) -> Result<bool, String> {
    scene.validate()?;
    with_devices(|devices, handles| {
        let i = select(devices, link)?;
        if devices[i].location != location {
            return Err("The connection changed. Rescan before applying.".into());
        }
        check(
            unsafe { IOHIDDeviceOpen(handles[i], 0) },
            "Opening the keyboard",
        )?;
        let device = Open(handles[i]);
        send(&device, link, scene)
    })
}
