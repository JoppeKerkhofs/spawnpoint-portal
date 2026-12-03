use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::Serialize;

use crate::instance::{self, copy_dir, game_dir};
use crate::paths::check_relative;
use crate::{Error, Paths, Result};

// Copies made by hand have a folder of their own: the keep-three rule of a pack update leaves it alone.
pub const BY_HAND: &str = "by-hand";

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct World {
    // The folder in saves/, which is nearly always the name the game shows.
    pub name: String,
    pub bytes: u64,
    pub played_at: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Copy {
    // Its place below world-backups/: "<pack version>/<world>" or "by-hand/<time>/<world>".
    pub id: String,
    pub world: String,
    // The pack version the worlds were played on; none for a copy made by hand.
    pub pack: Option<String>,
    pub bytes: u64,
    pub made_at: u64,
}

#[derive(Debug, Default, PartialEq, Serialize)]
pub struct Worlds {
    pub worlds: Vec<World>,
    pub copies: Vec<Copy>,
}

fn saves(paths: &Paths, id: &str) -> PathBuf {
    game_dir(paths, id).join("saves")
}

fn backups(paths: &Paths, id: &str) -> PathBuf {
    instance::dir(paths, id).join("world-backups")
}

fn secs(t: std::io::Result<SystemTime>) -> u64 {
    t.ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map_or(0, |d| d.as_secs())
}

fn size(dir: &Path) -> u64 {
    let Ok(entries) = std::fs::read_dir(dir) else { return 0 };
    entries.flatten().map(|e| match e.metadata() {
        Ok(m) if m.is_dir() => size(&e.path()),
        Ok(m) => m.len(),
        Err(_) => 0,
    }).sum()
}

fn folders(dir: &Path) -> Vec<String> {
    let Ok(entries) = std::fs::read_dir(dir) else { return Vec::new() };
    let mut names: Vec<String> =
        entries.flatten().filter(|e| e.path().is_dir()).filter_map(|e| e.file_name().into_string().ok()).filter(|n| !n.starts_with('.')).collect();
    names.sort_by_key(|n| n.to_lowercase());
    names
}

// A world's name from the window is one folder, never a path out of saves/.
fn plain(name: &str) -> Result<()> {
    check_relative(name)?;
    if name.contains('/') || name.starts_with('.') {
        return Err(Error::Other(format!("{name:?} is not a world's folder")));
    }
    Ok(())
}

// A copy's id is two folders deep below world-backups/, or three below by-hand.
fn copy_dir_of(paths: &Paths, id: &str, copy: &str) -> Result<(PathBuf, String)> {
    check_relative(copy)?;
    let parts: Vec<&str> = copy.split('/').collect();
    let by_hand = parts[0] == BY_HAND;
    if parts.len() != if by_hand { 3 } else { 2 } || parts.iter().any(|p| p.starts_with('.')) {
        return Err(Error::Other(format!("{copy:?} is not a copy of a world")));
    }
    let dir = backups(paths, id).join(copy);
    if !dir.is_dir() {
        return Err(Error::Other(format!("no copy {copy}")));
    }
    Ok((dir, parts[parts.len() - 1].to_string()))
}

pub fn list(paths: &Paths, id: &str) -> Result<Worlds> {
    instance::load(paths, id)?;
    let saves = saves(paths, id);
    let worlds = folders(&saves)
        .into_iter()
        .map(|name| {
            let dir = saves.join(&name);
            let level = std::fs::metadata(dir.join("level.dat")).or_else(|_| std::fs::metadata(&dir));
            World { bytes: size(&dir), played_at: secs(level.and_then(|m| m.modified())), name }
        })
        .collect();
    let all = backups(paths, id);
    let mut copies = Vec::new();
    for group in folders(&all) {
        let by_hand = group == BY_HAND;
        let sets = if by_hand { folders(&all.join(BY_HAND)).into_iter().map(|t| format!("{BY_HAND}/{t}")).collect() } else { vec![group.clone()] };
        for set in sets {
            for world in folders(&all.join(&set)) {
                let dir = all.join(&set).join(&world);
                let made_at = secs(std::fs::metadata(&dir).and_then(|m| m.modified()));
                copies.push(Copy { id: format!("{set}/{world}"), pack: (!by_hand).then(|| group.clone()), bytes: size(&dir), made_at, world });
            }
        }
    }
    copies.sort_by(|a, b| b.made_at.cmp(&a.made_at).then_with(|| a.id.cmp(&b.id)));
    Ok(Worlds { worlds, copies })
}

fn hand_set(paths: &Paths, id: &str) -> PathBuf {
    let all = backups(paths, id).join(BY_HAND);
    let now = secs(Ok(SystemTime::now()));
    // Two copies in one second each get a folder.
    (now..).map(|t| all.join(t.to_string())).find(|p| !p.exists()).unwrap_or(all)
}

pub fn back_up(paths: &Paths, id: &str, world: &str) -> Result<Copy> {
    plain(world)?;
    let _lock = instance::lock(id)?;
    let from = saves(paths, id).join(world);
    if !from.is_dir() {
        return Err(Error::Other(format!("no world {world}")));
    }
    let set = hand_set(paths, id);
    let to = set.join(world);
    if let Err(e) = copy_dir(&from, &to) {
        let _ = std::fs::remove_dir_all(&set);
        return Err(e.into());
    }
    let id = format!("{BY_HAND}/{}/{world}", set.file_name().unwrap_or_default().to_string_lossy());
    Ok(Copy { id, world: world.into(), pack: None, bytes: size(&to), made_at: secs(Ok(SystemTime::now())) })
}

// Never overwrites: the world that is there moves to a copy by hand first, so a wrong restore can be undone.
pub fn restore(paths: &Paths, id: &str, copy: &str) -> Result<()> {
    let (from, world) = copy_dir_of(paths, id, copy)?;
    let _lock = instance::lock(id)?;
    let to = saves(paths, id).join(&world);
    let aside = to.is_dir().then(|| hand_set(paths, id).join(&world));
    if let Some(aside) = &aside {
        std::fs::create_dir_all(aside.parent().unwrap_or(aside))?;
        std::fs::rename(&to, aside)?;
    }
    if let Err(e) = copy_dir(&from, &to) {
        let _ = std::fs::remove_dir_all(&to);
        if let Some(aside) = &aside {
            let _ = std::fs::rename(aside, &to);
        }
        return Err(e.into());
    }
    Ok(())
}

pub fn delete(paths: &Paths, id: &str, world: &str) -> Result<()> {
    plain(world)?;
    let _lock = instance::lock(id)?;
    Ok(std::fs::remove_dir_all(saves(paths, id).join(world))?)
}

pub fn delete_copy(paths: &Paths, id: &str, copy: &str) -> Result<()> {
    let (dir, _) = copy_dir_of(paths, id, copy)?;
    std::fs::remove_dir_all(&dir)?;
    // The folder of its time or pack version goes with its last world.
    if let Some(set) = dir.parent() {
        let _ = std::fs::remove_dir(set);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::download::testing::tmp_dir;
    use crate::instance::{Source, back_up_worlds, create};

    fn level(paths: &Paths, id: &str, world: &str, text: &str) {
        let file = saves(paths, id).join(world).join("level.dat");
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, text).unwrap();
    }

    fn read(paths: &Paths, world: &str) -> String {
        std::fs::read_to_string(saves(paths, "worlds-a").join(world).join("level.dat")).unwrap()
    }

    #[test]
    fn a_world_is_copied_by_hand_restored_without_loss_and_deleted() {
        let t = tmp_dir();
        let paths = Paths { root: t.join("root") };
        create(&paths, "Worlds A", "1.21.1", None, Source::Manual).unwrap();
        assert_eq!(list(&paths, "worlds-a").unwrap(), Worlds::default());
        level(&paths, "worlds-a", "Home", "day 1");
        level(&paths, "worlds-a", "Test", "x");

        let copy = back_up(&paths, "worlds-a", "Home").unwrap();
        assert!(copy.id.starts_with("by-hand/") && copy.id.ends_with("/Home") && copy.pack.is_none());
        level(&paths, "worlds-a", "Home", "day 2");
        back_up_worlds(&paths, "worlds-a", "1.0").unwrap().unwrap();
        let listed = list(&paths, "worlds-a").unwrap();
        assert_eq!(listed.worlds.iter().map(|w| (w.name.as_str(), w.bytes)).collect::<Vec<_>>(), [("Home", 5), ("Test", 1)]);
        let mut ids: Vec<&str> = listed.copies.iter().map(|c| c.id.as_str()).collect();
        ids.sort();
        assert_eq!(ids, ["1.0/Home", "1.0/Test", copy.id.as_str()]);
        assert_eq!(listed.copies.iter().find(|c| c.id == "1.0/Home").unwrap().pack.as_deref(), Some("1.0"));

        // The world of day 2 is kept as a copy of its own when day 1 comes back.
        restore(&paths, "worlds-a", &copy.id).unwrap();
        assert_eq!(read(&paths, "Home"), "day 1");
        let after = list(&paths, "worlds-a").unwrap();
        let kept = after.copies.iter().find(|c| c.pack.is_none() && c.id != copy.id).unwrap();
        assert_eq!(std::fs::read_to_string(backups(&paths, "worlds-a").join(&kept.id).join("level.dat")).unwrap(), "day 2");

        delete(&paths, "worlds-a", "Home").unwrap();
        restore(&paths, "worlds-a", "1.0/Home").unwrap();
        assert_eq!(read(&paths, "Home"), "day 2");
        delete_copy(&paths, "worlds-a", &copy.id).unwrap();
        delete_copy(&paths, "worlds-a", "1.0/Test").unwrap();
        assert!(list(&paths, "worlds-a").unwrap().copies.iter().all(|c| c.id != copy.id && c.id != "1.0/Test"));
    }

    #[test]
    fn names_never_leave_the_instance_and_a_pack_update_keeps_the_copies_by_hand() {
        let t = tmp_dir();
        let paths = Paths { root: t.join("root") };
        create(&paths, "Worlds B", "1.21.1", None, Source::Manual).unwrap();
        level(&paths, "worlds-b", "Home", "x");
        for bad in ["..", "../w", "a/b", ".part", ""] {
            assert!(back_up(&paths, "worlds-b", bad).is_err(), "{bad}");
            assert!(delete(&paths, "worlds-b", bad).is_err(), "{bad}");
        }
        for bad in ["..", "Home", "by-hand/Home", "1.0/../Home", "by-hand/1/2/Home", "1.0/Missing"] {
            assert!(restore(&paths, "worlds-b", bad).is_err(), "{bad}");
            assert!(delete_copy(&paths, "worlds-b", bad).is_err(), "{bad}");
        }
        let copy = back_up(&paths, "worlds-b", "Home").unwrap();
        for version in ["1", "2", "3", "4"] {
            back_up_worlds(&paths, "worlds-b", version).unwrap();
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        let ids: Vec<String> = list(&paths, "worlds-b").unwrap().copies.into_iter().map(|c| c.id).collect();
        assert_eq!(ids.len(), 4);
        assert!(ids.contains(&copy.id));
    }
}
