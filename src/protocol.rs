//! BlackWidow V3 Pro extended-matrix lighting. No arbitrary command passthrough.
//! IOKit passes the feature report ID separately, so byte 0 is status.
use serde::{Deserialize, Serialize};
use std::time::Duration;

pub const COLS: usize = 22;
pub const ROWS: usize = 6;
pub type Report = [u8; 90];
pub type Rgb = [u8; 3];

#[derive(Debug, Copy, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Link {
    Usb,
    Receiver,
}

impl Link {
    pub fn transaction(self) -> u8 {
        match self {
            Self::Usb => 0x3f,
            Self::Receiver => 0x9f,
        }
    }
    pub fn delay(self) -> Duration {
        Duration::from_millis(match self {
            Self::Usb => 6,
            Self::Receiver => 10,
        })
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Effect {
    Static,
    Breathe,
    Wave,
    Spectrum,
    Starlight,
    Reactive,
    Gradient,
    Paint,
    Off,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Scene {
    pub effect: Effect,
    pub brightness: u8,
    pub colors: [Rgb; 2],
    pub count: u8,
    pub speed: u8,
    pub direction: u8,
    pub iso: bool,
    pub pixels: Vec<Rgb>,
}

impl Scene {
    pub fn validate(&self) -> Result<(), String> {
        if self.brightness > 100
            || self.count > 2
            || !(1..=3).contains(&self.speed)
            || !(1..=2).contains(&self.direction)
            || self.pixels.len() != ROWS * COLS
        {
            return Err("Invalid lighting settings or keyboard dimensions.".into());
        }
        Ok(())
    }

    pub fn frame(&self) -> Vec<Rgb> {
        if self.effect != Effect::Gradient {
            return self.pixels.clone();
        }
        let [a, b] = self.colors;
        (0..ROWS * COLS)
            .map(|i| {
                let (n, d) = if self.direction == 1 {
                    (i % COLS, COLS - 1)
                } else {
                    (i / COLS, ROWS - 1)
                };
                std::array::from_fn(|c| {
                    ((a[c] as usize * (d - n) + b[c] as usize * n + d / 2) / d) as u8
                })
            })
            .collect()
    }

    pub fn reports(&self, link: Link) -> Result<Vec<Report>, String> {
        self.validate()?;
        use Effect::*;
        let mut out = Vec::with_capacity(8);
        let packet = |cmd, data: &[u8]| encode(link, cmd, data);
        // Hardware brightness can remain at zero unless the stored backlight level is changed.
        // Never write this just because the user dragged a slider. Off preserves this setting.
        if self.effect != Off {
            let level = ((self.brightness as u16 * 255 + 50) / 100) as u8;
            out.push(packet(4, &[1, 5, level]));
        }
        let mut args = vec![0, 5, 0, 0, 0, 0];
        let count = match self.effect {
            Off => 0,
            Static => {
                args[2] = 1;
                1
            }
            Breathe => {
                args[2] = 2;
                args[3] = self.count;
                self.count
            }
            Spectrum => {
                args[2] = 3;
                0
            }
            Wave => {
                args[2] = 4;
                args[3] = self.direction;
                args[4] = 0x28;
                0
            }
            Reactive => {
                args[2] = 5;
                args[4] = self.speed;
                1
            }
            Starlight => {
                args[2] = 7;
                args[4] = self.speed;
                self.count
            }
            Gradient | Paint => {
                for (row, pixels) in self.frame().chunks_exact(COLS).enumerate() {
                    let mut data = vec![0, 0, row as u8, 0, (COLS - 1) as u8];
                    data.extend(pixels.iter().flatten());
                    out.push(packet(3, &data));
                }
                args = vec![0; 12];
                args[1] = 0;
                args[2] = 8;
                0
            }
        };
        args[5] = count;
        for rgb in &self.colors[..count as usize] {
            args.extend(rgb);
        }
        out.push(packet(2, &args));
        Ok(out)
    }
}

fn encode(link: Link, command: u8, data: &[u8]) -> Report {
    let mut r = [0; 90];
    r[1] = link.transaction();
    r[5] = data.len() as u8;
    r[6] = 0x0f;
    r[7] = command;
    r[8..8 + data.len()].copy_from_slice(data);
    r[88] = checksum(&r);
    r
}
fn checksum(r: &Report) -> u8 {
    r[2..88].iter().fold(0, |a, b| a ^ b)
}

pub trait Device {
    fn write(&self, report: &Report) -> Result<(), String>;
    fn read(&self) -> Option<Report>;
}

/// A successful USB transfer alone doesn't confirm that the keyboard accepted an effect.
/// Some firmware exposes writes but no valid reply. Report that case separately.
pub fn send(device: &impl Device, link: Link, scene: &Scene) -> Result<bool, String> {
    let mut confirmed = true;
    for report in scene.reports(link)? {
        device.write(&report)?;
        let mut busy = false;
        for _ in 0..4 {
            std::thread::sleep(link.delay());
            let Some(reply) = device.read() else {
                confirmed = false;
                break;
            };
            if reply[1] != report[1] || reply[6..8] != report[6..8] || reply[88] != checksum(&reply)
            {
                confirmed = false;
                break;
            }
            busy = reply[0] == 1;
            let step = match report[7] {
                4 => "brightness",
                3 => "key colors",
                _ => "effect",
            };
            match reply[0] {
                1 => continue,
                2 => break,
                3 => return Err(format!("The keyboard rejected the {step} command.")),
                4 => {
                    return Err(format!(
                        "The {step} command timed out. Wake the keyboard and retry."
                    ))
                }
                5 => return Err(format!("Firmware does not support this {step} command.")),
                _ => {
                    confirmed = false;
                    break;
                }
            }
        }
        if busy {
            return Err("The keyboard is busy. Close other RGB apps and retry.".into());
        }
    }
    Ok(confirmed)
}

#[cfg(test)]
pub fn sample() -> Scene {
    Scene {
        effect: Effect::Static,
        brightness: 50,
        colors: [[255, 0, 0], [0, 255, 255]],
        count: 2,
        speed: 2,
        direction: 1,
        iso: false,
        pixels: vec![[0, 0, 0]; ROWS * COLS],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::{Cell, RefCell};
    #[test]
    fn exact_usb_static() {
        let v = sample().reports(Link::Usb).unwrap();
        assert_eq!(v.len(), 2);
        assert_eq!(&v[0][..11], &[0, 63, 0, 0, 0, 3, 15, 4, 1, 5, 128]);
        assert_eq!(
            &v[1][..17],
            &[0, 63, 0, 0, 0, 9, 15, 2, 0, 5, 1, 0, 0, 1, 255, 0, 0]
        );
        assert_eq!(v[1][88], 0xfe);
        assert!(v[1][17..88].iter().all(|b| *b == 0));
        assert_eq!(v[1][89], 0);
    }
    #[test]
    fn hardware_arguments() {
        for (effect, expected) in [
            (
                Effect::Breathe,
                vec![0, 5, 2, 2, 0, 2, 255, 0, 0, 0, 255, 255],
            ),
            (Effect::Wave, vec![0, 5, 4, 1, 40, 0]),
            (
                Effect::Starlight,
                vec![0, 5, 7, 0, 2, 2, 255, 0, 0, 0, 255, 255],
            ),
            (Effect::Spectrum, vec![0, 5, 3, 0, 0, 0]),
            (Effect::Reactive, vec![0, 5, 5, 0, 2, 1, 255, 0, 0]),
            (Effect::Off, vec![0, 5, 0, 0, 0, 0]),
        ] {
            let s = Scene { effect, ..sample() };
            let reports = s.reports(Link::Receiver).unwrap();
            assert_eq!(reports.len(), if effect == Effect::Off { 1 } else { 2 });
            let r = reports.last().unwrap();
            assert_eq!(r[1], 0x9f);
            assert_eq!(&r[8..8 + r[5] as usize], expected);
        }
    }
    #[test]
    fn hand_painted_frame() {
        let mut s = Scene {
            effect: Effect::Paint,
            ..sample()
        };
        s.pixels[131] = [34, 56, 78];
        let v = s.reports(Link::Usb).unwrap();
        assert_eq!(v.len(), 8);
        for i in 0..6 {
            assert_eq!(&v[i + 1][5..13], &[71, 15, 3, 0, 0, i as u8, 0, 21]);
        }
        assert_eq!(&v[6][76..79], &[34, 56, 78]);
        assert_eq!(&v[7][5..11], &[12, 15, 2, 0, 0, 8]);
    }
    #[test]
    fn gradient_and_bounds() {
        let mut s = Scene {
            effect: Effect::Gradient,
            ..sample()
        };
        assert_eq!(s.frame()[21], s.colors[1]);
        assert_eq!(s.frame()[22], s.colors[0]);
        s.direction = 2;
        assert_eq!(s.frame()[21], s.colors[0]);
        assert_eq!(s.frame()[110], s.colors[1]);
        s.count = 3;
        assert!(s.reports(Link::Usb).is_err());
        s.count = 0;
        s.pixels.pop();
        assert!(s.reports(Link::Receiver).is_err());
    }
    struct Mock(RefCell<Report>, Cell<u8>, Cell<usize>);
    impl Device for Mock {
        fn write(&self, r: &Report) -> Result<(), String> {
            self.0.replace(*r);
            self.2.set(self.2.get() + 1);
            Ok(())
        }
        fn read(&self) -> Option<Report> {
            let mut r = *self.0.borrow();
            r[0] = self.1.get();
            if r[0] == 1 {
                self.1.set(2)
            }
            if r[0] == 0 {
                return None;
            }
            if r[0] == 9 {
                r[88] ^= 1
            }
            Some(r)
        }
    }
    #[test]
    fn busy_then_success_and_no_duplicate_writes() {
        let d = Mock(RefCell::new([0; 90]), Cell::new(1), Cell::new(0));
        assert_eq!(send(&d, Link::Usb, &sample()), Ok(true));
        assert_eq!(d.2.get(), 2);
    }
    #[test]
    fn refusals_stop_and_unconfirmed_is_distinct() {
        let d = Mock(RefCell::new([0; 90]), Cell::new(5), Cell::new(0));
        assert!(send(&d, Link::Usb, &sample()).is_err());
        assert_eq!(d.2.get(), 1);
        for status in [0, 9] {
            d.1.set(status);
            assert_eq!(send(&d, Link::Usb, &sample()), Ok(false));
        }
    }
}
