use std::path::PathBuf;

use crate::instance::{self, Instance};
use crate::{Error, Paths, Result};

// Lines that name packs another instance may not have.
const LEFT_OUT: [&str; 2] = ["resourcePacks:", "incompatibleResourcePacks:"];

fn file(paths: &Paths, id: &str) -> PathBuf {
    instance::game_dir(paths, id).join("options.txt")
}

// Key bindings are numbers before 1.13 and names from it on, so a file never crosses that line.
// ponytail: a snapshot's id ("17w43a") counts as new; read the version's release time if that bites.
fn named_keys(minecraft: &str) -> bool {
    let mut parts = minecraft.split('.');
    let minor = |m: &str| m.chars().take_while(char::is_ascii_digit).collect::<String>().parse::<u32>().ok();
    match (parts.next(), parts.next().and_then(minor)) {
        (Some("1"), Some(minor)) => minor >= 13,
        _ => true,
    }
}

fn carried(text: &str) -> String {
    text.lines().filter(|l| !LEFT_OUT.iter().any(|p| l.starts_with(p))).map(|l| format!("{l}\n")).collect()
}

fn fits(from: &Instance, to: &Instance) -> bool {
    !from.is_horizon() && !to.is_horizon() && named_keys(&from.minecraft) == named_keys(&to.minecraft)
}

// The player asked for it: the settings that are there are kept beside the new ones.
pub fn copy(paths: &Paths, from: &str, to: &str) -> Result<()> {
    let (source, target) = (instance::load(paths, from)?, instance::load(paths, to)?);
    if from == to {
        return Err(Error::Other("pick another instance to copy the settings from".into()));
    }
    if !fits(&source, &target) {
        return Err(Error::Other(format!(
            "the settings of {} do not fit {}: key bindings changed their form in Minecraft 1.13, and Horizon keeps its own",
            source.name, target.name
        )));
    }
    let text = std::fs::read_to_string(file(paths, from))
        .map_err(|_| Error::Other(format!("{} has no settings yet: start it once and close the game", source.name)))?;
    let _lock = instance::lock(to)?;
    let mine = file(paths, to);
    if mine.exists() {
        std::fs::copy(&mine, mine.with_file_name("options.txt.portal-backup"))?;
    }
    std::fs::create_dir_all(instance::game_dir(paths, to))?;
    Ok(std::fs::write(mine, carried(&text))?)
}

// An instance without settings starts with those of the instance played last, not the game's defaults.
// A file a pack brought is there already, and stays.
pub fn inherit(paths: &Paths, instance: &Instance) -> Result<()> {
    let mine = file(paths, &instance.id);
    if mine.exists() {
        return Ok(());
    }
    let last = instance::list(paths)?
        .into_iter()
        .filter(|i| i.id != instance.id && fits(i, instance) && file(paths, &i.id).is_file())
        .filter_map(|i| Some((i.last_played.as_ref()?.started_at, i.id)))
        .max();
    if let Some((_, from)) = last {
        std::fs::create_dir_all(instance::game_dir(paths, &instance.id))?;
        std::fs::write(mine, carried(&std::fs::read_to_string(file(paths, &from))?))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::download::testing::tmp_dir;
    use crate::instance::{create_manual, record_played};

    fn put(paths: &Paths, id: &str, text: &str) {
        std::fs::create_dir_all(instance::game_dir(paths, id)).unwrap();
        std::fs::write(file(paths, id), text).unwrap();
    }

    fn read(paths: &Paths, id: &str) -> Option<String> {
        std::fs::read_to_string(file(paths, id)).ok()
    }

    #[test]
    fn which_versions_name_their_keys() {
        for old in ["1.12.2", "1.7.10", "1.0", "1.12-pre3"] {
            assert!(!named_keys(old), "{old}");
        }
        for new in ["1.13", "1.21.1", "1.20-rc1", "26.1", "24w10a"] {
            assert!(named_keys(new), "{new}");
        }
    }

    #[test]
    fn a_new_instance_takes_the_settings_of_the_one_played_last_and_a_file_that_is_there_stays() {
        let t = tmp_dir();
        let paths = Paths { root: t.join("root") };
        for (name, version) in [("Opt Old", "1.12.2"), ("Opt A", "1.20.1"), ("Opt B", "1.21.1"), ("Opt New", "1.21.4"), ("Opt Pack", "1.21.4")] {
            create_manual(&paths, name, version, None).unwrap();
        }
        put(&paths, "opt-old", "key_key.jump:57\n");
        put(&paths, "opt-a", "fov:0.5\n");
        put(&paths, "opt-b", "fov:1.0\nresourcePacks:[\"file/x.zip\"]\nincompatibleResourcePacks:[]\nkey_key.jump:key.keyboard.space\n");
        put(&paths, "opt-pack", "from:pack\n");
        record_played(&paths, "opt-old", 300, 10).unwrap();
        record_played(&paths, "opt-a", 100, 10).unwrap();
        record_played(&paths, "opt-b", 200, 10).unwrap();

        for id in ["opt-new", "opt-pack"] {
            inherit(&paths, &instance::load(&paths, id).unwrap()).unwrap();
        }
        assert_eq!(read(&paths, "opt-new").unwrap(), "fov:1.0\nkey_key.jump:key.keyboard.space\n");
        assert_eq!(read(&paths, "opt-pack").unwrap(), "from:pack\n");
    }

    #[test]
    fn a_copy_by_hand_keeps_the_old_file_and_refuses_what_does_not_fit() {
        let t = tmp_dir();
        let paths = Paths { root: t.join("root") };
        for (name, version) in [("Cp Old", "1.12.2"), ("Cp A", "1.20.1"), ("Cp B", "1.21.1"), ("Cp Empty", "1.21.1")] {
            create_manual(&paths, name, version, None).unwrap();
        }
        put(&paths, "cp-old", "key_key.jump:57\n");
        put(&paths, "cp-a", "fov:0.5\nresourcePacks:[]\n");
        put(&paths, "cp-b", "fov:1.0\n");

        copy(&paths, "cp-a", "cp-b").unwrap();
        assert_eq!(read(&paths, "cp-b").unwrap(), "fov:0.5\n");
        assert_eq!(std::fs::read_to_string(file(&paths, "cp-b").with_file_name("options.txt.portal-backup")).unwrap(), "fov:1.0\n");
        assert!(copy(&paths, "cp-old", "cp-b").unwrap_err().to_string().contains("1.13"));
        assert!(copy(&paths, "cp-empty", "cp-b").unwrap_err().to_string().contains("no settings yet"));
        assert!(copy(&paths, "cp-b", "cp-b").is_err());
        assert_eq!(read(&paths, "cp-b").unwrap(), "fov:0.5\n");
    }
}
