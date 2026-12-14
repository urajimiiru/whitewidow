//! User-selected Mac virtual key codes and four modifier bits (Shift, Control, Option, Command).
//! Consumer controls are separated from keyboard virtual key codes by MEDIA.
use crate::profiles;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
pub const MEDIA: u16 = 256;

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(deny_unknown_fields)]
pub struct Chord {
    pub code: u16,
    pub mods: u8,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(tag = "kind", rename_all = "lowercase", deny_unknown_fields)]
pub enum Action {
    Keys { chord: Chord },
    Profile { name: String },
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rule {
    pub trigger: Chord,
    pub action: Action,
}

fn special(code: u16) -> bool {
    matches!(code, 64 | 65 | 67 | 69 | 71 | 75 | 76 | 78..=92 | 96..=101 | 103 | 105..=107 | 109 | 111 | 113..=126)
}
fn key(code: u16) -> bool {
    matches!(code, 0..=51 | 53 | 93..=95) || special(code)
}
fn media(code: u16) -> bool {
    matches!(code, 256 | 257 | 263 | 272..=274)
}

pub fn validate(rules: &[Rule]) -> Result<(), String> {
    if rules.len() > 48 {
        return Err("Use up to 48 shortcuts.".into());
    }
    let mut used = HashSet::new();
    for rule in rules {
        let c = rule.trigger;
        if !(key(c.code) || media(c.code)) || c.mods > 15 {
            return Err("Choose a supported trigger.".into());
        }
        if !special(c.code) && !media(c.code) && c.mods & 14 == 0 {
            return Err("Add Command, Option or Control to a typing key.".into());
        }
        if !used.insert(c) {
            return Err("Each trigger can have only one action.".into());
        }
        match &rule.action {
            Action::Keys { chord } if !key(chord.code) || chord.mods > 15 || chord == &c => {
                return Err("Choose a different Mac shortcut.".into())
            }
            Action::Profile { name } if name.is_empty() || name.chars().count() > 40 => {
                return Err("Choose a saved profile.".into())
            }
            _ => (),
        }
    }
    Ok(())
}

pub fn load() -> Result<Vec<Rule>, String> {
    let file = profiles::path()?.with_file_name("shortcuts.json");
    let bytes = match std::fs::read(file) {
        Ok(bytes) => bytes,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(vec![]),
        Err(e) => return Err(e.to_string()),
    };
    let rules: Vec<Rule> =
        serde_json::from_slice(&bytes).map_err(|e| format!("Invalid shortcuts.json. {e}"))?;
    validate(&rules)?;
    Ok(rules)
}
pub fn save(rules: &[Rule]) -> Result<(), String> {
    validate(rules)?;
    profiles::write_json(profiles::path()?.with_file_name("shortcuts.json"), rules)
}

// macOS reports transport controls with either Next/Previous or Fast/Rewind.
pub fn media_event(data: u32) -> Option<(u16, bool, bool)> {
    let code = match data >> 16 {
        n @ (0 | 1 | 7 | 16..=18) => n,
        19 => 17,
        20 => 18,
        _ => return None,
    };
    let down = match data >> 8 & 255 {
        10 => true,
        11 => false,
        _ => return None,
    };
    Some((MEDIA + code as u16, down, data & 1 != 0))
}

#[derive(Default)]
pub struct Matcher {
    pub rules: Vec<Rule>,
    pressed: HashSet<u16>,
}
#[derive(Debug, PartialEq)]
pub enum Decision {
    Pass,
    Consume,
    Trigger(Action),
}
impl Matcher {
    // Only track keys consumed by explicit bindings, so key-up is swallowed even if
    // a modifier was released first. Unmatched events have no retained state.
    pub fn handle(&mut self, c: Chord, down: bool, repeat: bool) -> Decision {
        if !down {
            return if self.pressed.remove(&c.code) {
                Decision::Consume
            } else {
                Decision::Pass
            };
        }
        if repeat && c.code < MEDIA {
            return if self.pressed.contains(&c.code) {
                Decision::Consume
            } else {
                Decision::Pass
            };
        }
        let Some(rule) = self.rules.iter().find(|r| r.trigger == c) else {
            return Decision::Pass;
        };
        self.pressed.insert(c.code);
        if repeat && (c.code > MEDIA + 1 || matches!(rule.action, Action::Profile { .. })) {
            return Decision::Consume;
        }
        Decision::Trigger(rule.action.clone())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn rule(code: u16, mods: u8) -> Rule {
        Rule {
            trigger: Chord { code, mods },
            action: Action::Keys {
                chord: Chord { code: 8, mods: 8 },
            },
        }
    }
    #[test]
    fn wheel_click_and_track_codes() {
        for (code, target) in [
            (0, 256),
            (1, 257),
            (7, 263),
            (16, 272),
            (19, 273),
            (20, 274),
        ] {
            assert_eq!(media_event(code << 16 | 0xa00), Some((target, true, false)));
            assert_eq!(
                media_event(code << 16 | 0xb00),
                Some((target, false, false))
            );
        }
        assert_eq!(media_event(2 << 16 | 0xa00), None);
    }
    #[test]
    fn unbound_typing_and_key_up() {
        let mut m = Matcher::default();
        m.rules.push(rule(0, 8));
        let a = Chord { code: 0, mods: 0 };
        let cmd_a = Chord { mods: 8, ..a };
        assert_eq!(m.handle(a, true, false), Decision::Pass);
        assert!(m.pressed.is_empty());
        assert!(matches!(m.handle(cmd_a, true, false), Decision::Trigger(_)));
        assert_eq!(m.handle(cmd_a, true, true), Decision::Consume);
        assert_eq!(m.handle(a, false, false), Decision::Consume);
        assert_eq!(m.handle(a, false, false), Decision::Pass);
    }
    #[test]
    fn protected_and_duplicate_triggers() {
        for r in [
            rule(0, 0),
            rule(4, 1),
            rule(8, 8),
            rule(600, 0),
            rule(7, 16),
        ] {
            assert!(validate(&[r]).is_err());
        }
        assert!(validate(&[rule(257, 0), rule(257, 0)]).is_err());
        assert!(validate(&[rule(257, 0), rule(105, 0), rule(1, 9)]).is_ok());
    }
}
