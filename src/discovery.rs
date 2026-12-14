use crate::protocol::Link;
use serde::Serialize;

pub const VENDOR: u32 = 0x1532;
pub const USB: u32 = 0x025a;
pub const BLUETOOTH: u32 = 0x025b;
pub const RECEIVER: u32 = 0x025c;

#[derive(Debug, Clone, Copy, Serialize)]
pub struct Collection {
    pub vendor: u32,
    pub product: u32,
    pub page: u32,
    pub usage: u32,
    pub feature: u32,
    pub location: u32,
}

impl Collection {
    fn rank(&self, link: Link) -> Option<u8> {
        if self.vendor != VENDOR || (self.feature != 0 && self.feature < 90) {
            return None;
        }
        match (link, self.product, self.page, self.usage) {
            (Link::Usb, USB, 1, 2) | (Link::Receiver, RECEIVER, 12, 1) => Some(0),
            (Link::Receiver, RECEIVER, 1, 2) if self.feature == 90 => Some(1),
            _ => None,
        }
    }
}

/// Keep selection independent of the order in which the HID manager returns interfaces.
/// A selected link never silently falls back to another keyboard.
pub fn select(devices: &[Collection], link: Link) -> Result<usize, String> {
    let mut choices = devices
        .iter()
        .enumerate()
        .filter_map(|(i, d)| d.rank(link).map(|r| (r, i)))
        .collect::<Vec<_>>();
    choices.sort_unstable();
    match choices.as_slice() {
        [] => Err("No compatible control interface. Connect a USB data cable and rescan.".into()),
        [(r1, _), (r2, _), ..] if r1 == r2 => {
            Err("Multiple matching keyboards. Disconnect the extra one and retry.".into())
        }
        [(_, i), ..] => Ok(*i),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn usb() -> Collection {
        Collection {
            vendor: VENDOR,
            product: USB,
            page: 1,
            usage: 2,
            feature: 90,
            location: 0,
        }
    }
    #[test]
    fn input_collections_bluetooth_and_other_models_are_never_targets() {
        for d in [
            Collection { usage: 6, ..usb() },
            Collection {
                product: BLUETOOTH,
                ..usb()
            },
            Collection {
                vendor: 123,
                ..usb()
            },
            Collection {
                product: 0x024e,
                ..usb()
            },
            Collection {
                feature: 32,
                ..usb()
            },
        ] {
            for link in [Link::Usb, Link::Receiver] {
                assert!(select(&[d], link).is_err());
            }
        }
        assert!(select(&[usb(), usb()], Link::Usb).is_err());
    }
    #[test]
    fn receiver_and_usb_are_separate() {
        let alt = Collection {
            product: RECEIVER,
            ..usb()
        };
        let rx = Collection {
            page: 12,
            usage: 1,
            ..alt
        };
        assert_eq!(select(&[alt, usb(), rx], Link::Receiver), Ok(2));
        assert_eq!(select(&[alt, usb(), rx], Link::Usb), Ok(1));
        assert!(select(&[usb()], Link::Receiver).is_err());
    }
}
