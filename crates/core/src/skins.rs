use std::path::{Path, PathBuf};

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use serde::{Deserialize, Serialize};

use crate::{Error, Paths, Result, auth, http_client};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Saved {
    pub file: String,
    pub name: String,
    #[serde(default)]
    pub slim: bool,
    // The address Mojang gave this skin when it was last worn.
    #[serde(default)]
    pub texture: Option<String>,
    // The picture as a `data:` address for the window; never in the index.
    #[serde(default, skip_deserializing, skip_serializing_if = "String::is_empty")]
    pub picture: String,
}

fn index(paths: &Paths) -> PathBuf {
    paths.skins().join("skins.json")
}

// A name from the window or the index is a file in the skins folder, never a path out of it.
fn file_of(paths: &Paths, file: &str) -> Result<PathBuf> {
    if file.ends_with(".png") && Path::new(file).file_name().is_some_and(|n| n == file) {
        Ok(paths.skins().join(file))
    } else {
        Err(Error::Other(format!("{file} is not a skin in the skins folder")))
    }
}

fn read_skin(path: &Path) -> Option<Vec<u8>> {
    let small = std::fs::metadata(path).is_ok_and(|m| m.len() <= 1024 * 1024);
    std::fs::read(path).ok().filter(|png| small && auth::check_skin(png).is_ok())
}

fn clean(name: &str) -> Result<String> {
    let name = name.trim();
    match name.chars().count() {
        1..=40 => Ok(name.into()),
        _ => Err(Error::Other("a skin's name has 1 to 40 characters".into())),
    }
}

fn write_index(paths: &Paths, skins: &[Saved]) -> Result<()> {
    let plain: Vec<Saved> = skins.iter().map(|s| Saved { picture: String::new(), ..s.clone() }).collect();
    std::fs::create_dir_all(paths.skins())?;
    let tmp = paths.skins().join("skins.json.tmp");
    std::fs::write(&tmp, serde_json::to_vec_pretty(&plain)?)?;
    Ok(std::fs::rename(tmp, index(paths))?)
}

// The folder decides which skins there are: a PNG put there by hand is one, under its file name.
pub fn list(paths: &Paths) -> Result<Vec<Saved>> {
    let mut files: Vec<String> = match std::fs::read_dir(paths.skins()) {
        Ok(dir) => dir.filter_map(|e| e.ok()?.file_name().into_string().ok()).filter(|f| f.ends_with(".png")).collect(),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(vec![]),
        Err(e) => return Err(e.into()),
    };
    files.sort();
    let known: Vec<Saved> = std::fs::read(index(paths)).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
    let mut skins: Vec<Saved> = known.into_iter().filter(|s| files.contains(&s.file)).collect();
    for file in files {
        if !skins.iter().any(|s| s.file == file) {
            skins.push(Saved { name: file.trim_end_matches(".png").into(), file, slim: false, texture: None, picture: String::new() });
        }
    }
    skins.retain_mut(|s| match read_skin(&paths.skins().join(&s.file)) {
        Some(png) => {
            s.picture = format!("data:image/png;base64,{}", STANDARD.encode(png));
            true
        }
        None => false,
    });
    Ok(skins)
}

fn change(paths: &Paths, file: &str, change: impl FnOnce(&mut Saved)) -> Result<Saved> {
    let mut skins = list(paths)?;
    let skin = skins.iter_mut().find(|s| s.file == file).ok_or_else(|| Error::Other(format!("{file} is not a skin in the skins folder")))?;
    change(skin);
    let changed = skin.clone();
    write_index(paths, &skins)?;
    Ok(changed)
}

// Copies the picture into the skins folder, under a file name made from `name`.
pub fn add(paths: &Paths, png: &[u8], name: &str) -> Result<Saved> {
    auth::check_skin(png)?;
    let name = clean(name)?;
    let mut stem: String = name.to_lowercase().chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '-' }).collect();
    stem = stem.split('-').filter(|p| !p.is_empty()).collect::<Vec<_>>().join("-");
    if stem.is_empty() {
        stem = "skin".into();
    }
    std::fs::create_dir_all(paths.skins())?;
    let file = (1..)
        .map(|n| if n == 1 { format!("{stem}.png") } else { format!("{stem}-{n}.png") })
        .find(|f| !paths.skins().join(f).exists())
        .expect("a counter does not end");
    std::fs::write(paths.skins().join(&file), png)?;
    change(paths, &file, |s| s.name = name)
}

pub fn update(paths: &Paths, file: &str, name: &str, slim: bool) -> Result<Saved> {
    let name = clean(name)?;
    change(paths, file, |s| {
        s.name = name;
        s.slim = slim;
    })
}

pub fn remove(paths: &Paths, file: &str) -> Result<()> {
    std::fs::remove_file(file_of(paths, file)?)?;
    write_index(paths, &list(paths)?)
}

// Makes the saved skin the player's skin at Mojang, and remembers the address it got there.
pub async fn wear(paths: &Paths, file: &str) -> Result<auth::Skin> {
    let saved = change(paths, file, |_| {})?;
    let png = std::fs::read(file_of(paths, file)?)?;
    let worn = auth::set_skin(paths, &png, saved.slim).await?;
    change(paths, file, |s| s.texture = worn.url.clone())?;
    Ok(worn)
}

fn keep(paths: &Paths, png: &[u8], worn: &auth::Skin) -> Result<Saved> {
    let file = add(paths, png, "My skin")?.file;
    change(paths, &file, |s| {
        s.slim = worn.slim;
        s.texture = worn.url.clone();
    })
}

// Saves the skin the player wears now; the address is Mojang's texture host, as `auth::skin` checked.
pub async fn keep_current(paths: &Paths) -> Result<Saved> {
    let worn = auth::skin(paths).await?;
    let url = worn.url.as_deref().ok_or_else(|| Error::Other("you wear Minecraft's default skin; there is nothing to keep".into()))?;
    let png = http_client().get(url).send().await?.error_for_status()?.bytes().await?;
    keep(paths, &png, &worn)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::download::testing::tmp_dir;

    fn png(height: u32) -> Vec<u8> {
        let mut p = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR".to_vec();
        p.extend(64u32.to_be_bytes());
        p.extend(height.to_be_bytes());
        p
    }

    #[test]
    fn skins_are_kept_renamed_and_removed() {
        let dir = tmp_dir();
        let paths = Paths { root: dir.join("home") };
        assert_eq!(list(&paths).unwrap(), vec![]);

        let first = add(&paths, &png(64), " Green hoodie! ").unwrap();
        assert_eq!((first.file.as_str(), first.name.as_str(), first.slim), ("green-hoodie.png", "Green hoodie!", false));
        assert!(first.picture.starts_with("data:image/png;base64,"));
        assert_eq!(add(&paths, &png(32), "Green hoodie").unwrap().file, "green-hoodie-2.png");
        assert_eq!(add(&paths, &png(64), "???").unwrap().file, "skin.png");
        assert!(add(&paths, b"GIF89a", "No skin").is_err() && add(&paths, &png(64), " ").is_err());

        // A file put there by hand is a skin; one that is no skin is not.
        std::fs::write(paths.skins().join("by hand.png"), png(64)).unwrap();
        std::fs::write(paths.skins().join("big.png"), png(128)).unwrap();
        let names: Vec<String> = list(&paths).unwrap().into_iter().map(|s| s.name).collect();
        assert_eq!(names, ["Green hoodie!", "Green hoodie", "???", "by hand"]);

        assert!(update(&paths, "by hand.png", "Knight", true).unwrap().slim);
        assert!(update(&paths, "gone.png", "Knight", true).is_err());
        let worn = auth::Skin { url: Some("https://textures.minecraft.net/texture/abc".into()), slim: true, capes: vec![] };
        let kept = keep(&paths, &png(64), &worn).unwrap();
        assert_eq!((kept.file.as_str(), kept.slim, kept.texture), ("my-skin.png", true, worn.url));
        assert!(!std::fs::read_to_string(index(&paths)).unwrap().contains("picture"));

        remove(&paths, "green-hoodie.png").unwrap();
        for outside in ["../settings.json", "..", "skins.json", "a/b.png"] {
            assert!(remove(&paths, outside).is_err(), "{outside}");
        }
        let left: Vec<String> = list(&paths).unwrap().into_iter().map(|s| s.name).collect();
        assert_eq!(left, ["Green hoodie", "???", "Knight", "My skin"]);
    }
}
