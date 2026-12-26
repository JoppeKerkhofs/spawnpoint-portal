use reqwest::Client;

use crate::download::{ProgressTx, blocking};
use crate::instance::{self, Instance, PackRef, Source};
use crate::loader::Loader;
use crate::sync::{self, Manual, Wanted};
use crate::{Error, Paths, Result};

pub mod curseforge;
pub mod ftb;
pub mod modrinth;

#[derive(Debug, Clone, Default)]
pub struct PackInstall {
    pub minecraft: String,
    pub loader: Option<Loader>,
    pub files: Vec<Wanted>,
    // What the pack calls itself and this version, where its own files say so.
    pub name: Option<String>,
    pub version_name: Option<String>,
}

// A name out of a pack's files: shown in the window, so never empty and never a wall of text.
pub(crate) fn label(text: Option<String>) -> Option<String> {
    text.map(|t| t.trim().chars().take(80).collect::<String>()).filter(|t| !t.is_empty())
}

pub(crate) use crate::paths::check_id;

pub(crate) fn https_url(url: &str, name: &str) -> Result<String> {
    if !url.starts_with("https://") {
        return Err(Error::Other(format!("the pack lists a download that is not https: {name}")));
    }
    Ok(url.to_string())
}

pub async fn resolve(client: &Client, paths: &Paths, pack: &PackRef) -> Result<PackInstall> {
    match pack.catalogue.as_str() {
        "ftb" => ftb::resolve(client, &pack.project, &pack.version).await,
        "modrinth" => modrinth::resolve(client, paths, &pack.version).await,
        "curseforge" => curseforge::resolve_pack(client, paths, pack).await,
        other => Err(Error::Other(format!("unknown pack catalogue: {other}"))),
    }
}

pub async fn install(
    client: &Client,
    paths: &Paths,
    instance: &mut Instance,
    pack: PackInstall,
    progress: &ProgressTx,
) -> Result<Vec<Manual>> {
    if let Some(l) = &pack.loader {
        crate::loader::check_new(client, &pack.minecraft, l).await?;
    }
    let _lock = instance::lock(&instance.id)?;
    // A pack that changes under a world can break it, so the worlds are copied first.
    let was = instance::load(paths, &instance.id).ok().and_then(|disk| disk.source.pack().cloned());
    if let Some(was) = was.filter(|was| instance.source.pack().is_some_and(|now| now.version != was.version)) {
        let (paths, id) = (paths.clone(), instance.id.clone());
        blocking(move || instance::back_up_worlds(&paths, &id, was.version_name.as_deref().unwrap_or(&was.version))).await?;
    }
    let game = instance::game_dir(paths, &instance.id);
    let (dir, managed, tx) = (game.clone(), instance.managed.clone(), progress.clone());
    let plan = blocking(move || sync::plan_with(&dir, &managed, pack.files, &tx)).await?;
    instance.minecraft = pack.minecraft;
    instance.loader = pack.loader;
    instance::save_synced(paths, instance)?;
    sync::apply(client, paths, instance, plan, progress).await
}

pub async fn install_new(
    client: &Client,
    paths: &Paths,
    name: &str,
    pack: PackRef,
    picture: Option<String>,
    progress: &ProgressTx,
) -> Result<(Instance, Vec<Manual>)> {
    let resolved = resolve(client, paths, &pack).await?;
    let pack = pack.named(&resolved);
    let finish = format!("install version {} of its pack over it to finish", pack.version);
    // Left empty until `install` has planned the sync: empty after a failure means nothing was written.
    let mut instance = instance::create(paths, name, "", None, Source::Pack { pack })?;
    instance.picture = picture.filter(|p| crate::panel::picture(p).is_some());
    install_created(client, paths, instance, resolved, &finish, progress).await
}

async fn install_created(
    client: &Client,
    paths: &Paths,
    mut instance: Instance,
    resolved: PackInstall,
    finish: &str,
    progress: &ProgressTx,
) -> Result<(Instance, Vec<Manual>)> {
    match install(client, paths, &mut instance, resolved, progress).await {
        Ok(manual) => Ok((instance, manual)),
        Err(e) if instance.minecraft.is_empty() => {
            let _ = instance::delete(paths, &instance.id);
            Err(e)
        }
        Err(e) => Err(Error::Other(format!("{e}; the instance {} is incomplete, {finish}", instance.id))),
    }
}

// A .mrpack from disk becomes an instance of the player's own: there is no pack to update it from.
pub async fn import_file(client: &Client, paths: &Paths, archive: &std::path::Path, name: &str, progress: &ProgressTx) -> Result<(Instance, Vec<Manual>)> {
    let file = archive.to_path_buf();
    let resolved = blocking(move || modrinth::read_mrpack(&file)).await?;
    let instance = instance::create(paths, name, "", None, Source::Manual)?;
    install_created(client, paths, instance, resolved, "delete it and import the file again", progress).await
}

pub async fn update(
    client: &Client,
    paths: &Paths,
    id: &str,
    version: &str,
    version_name: Option<String>,
    progress: &ProgressTx,
) -> Result<(Instance, Vec<Manual>)> {
    let mut instance = instance::load(paths, id)?;
    let Source::Pack { pack } = &instance.source else {
        return Err(Error::Other(format!("instance {id} was not installed from a pack")));
    };
    let pack = PackRef { version: version.into(), version_name, ..pack.clone() };
    let resolved = resolve(client, paths, &pack).await?;
    instance.source = Source::Pack { pack: pack.named(&resolved) };
    let manual = install(client, paths, &mut instance, resolved, progress).await?;
    Ok((instance, manual))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::download::testing::tmp_dir;
    use crate::instance::{ManagedFile, create};
    use crate::sync::Origin;

    #[test]
    fn ids() {
        for ok in ["126", "uEkz53eA", "a-b_c.d", "1.2.3"] {
            assert!(check_id(ok).is_ok(), "{ok}");
        }
        for bad in ["", ".", "..", "...", "a/b", "1?x", "a b", "a:b"] {
            assert!(check_id(bad).is_err(), "{bad}");
        }
    }

    #[tokio::test]
    async fn a_refused_pack_leaves_the_instance_alone() {
        let t = tmp_dir();
        let paths = Paths { root: t.join("root") };
        let mut inst = create(&paths, "P", "1.21.1", Some(Loader::parse("fabric:0.1").unwrap()), Source::Manual).unwrap();
        inst.managed.push(ManagedFile { path: "mods/a.jar".into(), sha1: "x".into() });
        instance::save(&paths, &inst).unwrap();
        let bad = Wanted { path: "../x".into(), from: Origin::Bytes(vec![]), hash: None, size: None, force: false };
        let pack = PackInstall { minecraft: "1.20.1".into(), files: vec![bad], ..Default::default() };
        let (tx, _rx) = tokio::sync::mpsc::unbounded_channel();
        assert!(install(&crate::http_client(), &paths, &mut inst, pack, &tx).await.is_err());
        let saved = instance::load(&paths, "p").unwrap();
        assert_eq!(saved.minecraft, "1.21.1");
        assert_eq!(saved, inst);
        assert_eq!(saved.loader, Some(Loader::parse("fabric:0.1").unwrap()));
        assert_eq!(saved.managed.len(), 1);
    }

    #[tokio::test]
    async fn another_pack_version_copies_the_worlds_first_and_the_same_one_does_not() {
        let t = tmp_dir();
        let paths = Paths { root: t.join("root") };
        let pack = |version: &str| Source::Pack { pack: PackRef { catalogue: "modrinth".into(), project: "p".into(), version: version.into(), version_name: None, name: None } };
        let mut inst = create(&paths, "W", "1.21.1", None, pack("v1")).unwrap();
        let level = instance::game_dir(&paths, "w").join("saves/Home/level.dat");
        std::fs::create_dir_all(level.parent().unwrap()).unwrap();
        std::fs::write(&level, "world").unwrap();
        let backups = paths.instances().join("w/world-backups");
        let (tx, _rx) = tokio::sync::mpsc::unbounded_channel();
        let same = || PackInstall { minecraft: "1.21.1".into(), ..Default::default() };

        install(&crate::http_client(), &paths, &mut inst, same(), &tx).await.unwrap();
        assert!(!backups.exists());

        inst.source = pack("v2");
        install(&crate::http_client(), &paths, &mut inst, same(), &tx).await.unwrap();
        assert_eq!(std::fs::read(backups.join("v1/Home/level.dat")).unwrap(), b"world");
    }

    #[tokio::test]
    async fn an_exported_instance_comes_back_from_its_file() {
        let t = tmp_dir();
        let paths = Paths { root: t.join("root") };
        let inst = create(&paths, "Mine", "1.21.1", None, Source::Manual).unwrap();
        let game = instance::game_dir(&paths, &inst.id);
        for (path, bytes) in [("config/a/b.toml", "x=1"), ("resourcepacks/own.zip", "zip"), ("saves/Home/level.dat", "world"), ("logs/latest.log", "log")] {
            std::fs::create_dir_all(game.join(path).parent().unwrap()).unwrap();
            std::fs::write(game.join(path), bytes).unwrap();
        }
        let (api, _) = crate::download::testing::serve(200, b"{}").await;
        let file = t.join("mine.mrpack");
        modrinth::export(&crate::http_client(), &api, &paths, &inst, &file).await.unwrap();

        let (tx, _rx) = tokio::sync::mpsc::unbounded_channel();
        let (back, manual) = import_file(&crate::http_client(), &paths, &file, "Back", &tx).await.unwrap();
        let game = instance::game_dir(&paths, &back.id);
        assert_eq!((back.minecraft.as_str(), back.source.clone(), manual.len()), ("1.21.1", Source::Manual, 0));
        assert_eq!(std::fs::read(game.join("config/a/b.toml")).unwrap(), b"x=1");
        assert_eq!(std::fs::read(game.join("resourcepacks/own.zip")).unwrap(), b"zip");
        assert!(!game.join("saves").exists() && !game.join("logs").exists());
    }

    #[tokio::test]
    async fn a_forge_pack_is_checked_before_anything_is_written() {
        let t = tmp_dir();
        let paths = Paths { root: t.join("root") };
        let mut inst = create(&paths, "F", "", None, Source::Manual).unwrap();
        let before = std::fs::read(paths.instances().join("f/instance.json")).unwrap();
        let forge = Some(Loader::parse("forge:7.8.1.738").unwrap());
        let pack = PackInstall { minecraft: "1.5.2".into(), loader: forge, ..Default::default() };
        let dead = reqwest::Client::builder().proxy(reqwest::Proxy::all("http://127.0.0.1:1").unwrap()).build().unwrap();
        let (tx, _rx) = tokio::sync::mpsc::unbounded_channel();
        assert!(install(&dead, &paths, &mut inst, pack, &tx).await.is_err());
        assert_eq!((inst.minecraft.as_str(), inst.loader.clone()), ("", None));
        assert_eq!(std::fs::read(paths.instances().join("f/instance.json")).unwrap(), before);
    }

    #[tokio::test]
    async fn a_locked_instance_is_not_synced() {
        let t = tmp_dir();
        let paths = Paths { root: t.join("root") };
        let mut inst = create(&paths, "L", "1.21.1", None, Source::Manual).unwrap();
        let before = std::fs::read(paths.instances().join("l/instance.json")).unwrap();
        let _held = instance::lock(&inst.id).unwrap();
        let pack = PackInstall { minecraft: "1.20.1".into(), ..Default::default() };
        let (tx, _rx) = tokio::sync::mpsc::unbounded_channel();
        let r = install(&crate::http_client(), &paths, &mut inst, pack, &tx).await;
        assert!(matches!(r, Err(Error::Busy(_))));
        assert_eq!(std::fs::read(paths.instances().join("l/instance.json")).unwrap(), before);
    }
}
