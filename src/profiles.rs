use crate::protocol::Scene;
use std::{
    collections::BTreeMap,
    fs,
    io::{ErrorKind, Write},
    path::PathBuf,
};
pub type Profiles = BTreeMap<String, Scene>;

pub fn path() -> Result<PathBuf, String> {
    let home = std::env::var_os("HOME").ok_or("Home directory unavailable.")?;
    Ok(PathBuf::from(home).join("Library/Application Support/WhiteWidow/profiles.json"))
}

fn validate(name: &str, scene: &Scene) -> Result<(), String> {
    if name.trim() != name
        || name.is_empty()
        || name.chars().count() > 40
        || name.chars().any(char::is_control)
    {
        return Err("Use a profile name with 1 to 40 visible characters.".into());
    }
    scene.validate()
}

pub fn load() -> Result<Profiles, String> {
    let bytes = match fs::read(path()?) {
        Ok(v) => v,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(Profiles::new()),
        Err(e) => return Err(format!("Could not read profiles. {e}")),
    };
    let profiles: Profiles =
        serde_json::from_slice(&bytes).map_err(|e| format!("Invalid profiles.json. {e}"))?;
    for (name, scene) in &profiles {
        validate(name, scene)?;
    }
    Ok(profiles)
}

pub fn change(name: String, scene: Option<Scene>) -> Result<Profiles, String> {
    let mut profiles = load()?;
    if let Some(scene) = scene {
        validate(&name, &scene)?;
        profiles.insert(name, scene);
    } else if profiles.remove(&name).is_none() {
        return Err("Profile no longer exists.".into());
    }
    write_json(path()?, &profiles)?;
    Ok(profiles)
}

pub fn write_json(file: PathBuf, data: &(impl serde::Serialize + ?Sized)) -> Result<(), String> {
    let write = || -> std::io::Result<()> {
        fs::create_dir_all(file.parent().unwrap())?;
        let temp = file.with_extension(format!("{}.tmp", std::process::id()));
        let mut stream = fs::OpenOptions::new()
            .create_new(true)
            .write(true)
            .open(&temp)?;
        let result = (|| {
            stream.write_all(&serde_json::to_vec_pretty(data)?)?;
            stream.sync_all()?;
            fs::rename(&temp, &file)
        })();
        if result.is_err() {
            let _ = fs::remove_file(temp);
        }
        result
    };
    write().map_err(|e| format!("Could not save settings. {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::protocol::sample;
    #[test]
    fn profile_serde_and_validation() {
        let s = sample();
        assert_eq!(
            s,
            serde_json::from_str(&serde_json::to_string(&s).unwrap()).unwrap()
        );
        for name in ["", "  ", "abc\n", "foo\tbar"] {
            assert!(validate(name, &s).is_err());
        }
        assert!(validate("Нощ / midnight", &s).is_ok());
        let mut bad = serde_json::to_value(s).unwrap();
        bad["effect"] = "arbitrary".into();
        assert!(serde_json::from_value::<Scene>(bad).is_err());
    }
}
