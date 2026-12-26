use reqwest::Client;
use serde::Deserialize;

use super::modrinth::PackVersion;
use super::{PackInstall, check_id, https_url};
use crate::mods::{Found, Hit};
use crate::download::{Hash, get_ok};
use crate::loader::{Loader, LoaderKind};
use crate::sync::{Origin, Wanted};
use crate::{Error, Result};

#[derive(Deserialize)]
struct Version {
    status: Option<String>,
    message: Option<String>,
    name: Option<String>,
    #[serde(default)]
    targets: Vec<Target>,
    #[serde(default)]
    files: Vec<File>,
}

#[derive(Deserialize)]
struct Target {
    name: String,
    #[serde(rename = "type")]
    kind: String,
    version: String,
}

#[derive(Deserialize)]
struct File {
    path: String,
    name: String,
    #[serde(default)]
    url: String,
    #[serde(default)]
    sha1: String,
    size: Option<u64>,
    #[serde(default)]
    serveronly: bool,
    curseforge: Option<Curseforge>,
}

#[derive(Deserialize)]
struct Curseforge {
    project: String,
    #[serde(default)]
    file: String,
}

fn file_path(path: &str, name: &str) -> String {
    let folder = path.strip_prefix("./").unwrap_or(path).trim_end_matches('/');
    if folder.is_empty() { name.to_string() } else { format!("{folder}/{name}") }
}

pub fn parse(json: &str) -> Result<PackInstall> {
    let v: Version = serde_json::from_str(json)?;
    if v.status.as_deref() == Some("error") {
        return Err(Error::Other(v.message.unwrap_or_else(|| "FTB answered with an error".into())));
    }
    let target = |kind: &str| v.targets.iter().find(|t| t.kind == kind);
    let minecraft = target("game")
        .ok_or_else(|| Error::Other("the FTB pack has no Minecraft version".into()))?
        .version
        .clone();
    let loader = match target("modloader") {
        Some(t) => Some(Loader { kind: LoaderKind::parse(&t.name)?, version: Some(t.version.clone()) }),
        None => None,
    };
    let mut files = Vec::new();
    for f in v.files.into_iter().filter(|f| !f.serveronly) {
        let from = if f.url.is_empty() {
            let page = f.curseforge.filter(|c| check_id(&c.project).is_ok() && check_id(&c.file).is_ok()).map(|c| super::curseforge::download_page(c.project, c.file));
            Origin::Manual { name: f.name.clone(), page: page.unwrap_or_default() }
        } else {
            Origin::Url(https_url(&f.url, &f.name)?)
        };
        let hash = (!f.sha1.is_empty()).then(|| Hash::Sha1(f.sha1));
        files.push(Wanted { path: file_path(&f.path, &f.name), from, hash, size: f.size, force: false });
    }
    Ok(PackInstall { minecraft, loader, files, name: None, version_name: super::label(v.name) })
}

pub const API: &str = "https://api.feed-the-beast.com/v1/modpacks/public/modpack";

#[derive(Deserialize)]
struct Ids {
    #[serde(default)]
    packs: Vec<u64>,
}

#[derive(Deserialize)]
struct Pack {
    status: Option<String>,
    #[serde(default)]
    id: u64,
    #[serde(default)]
    name: String,
    #[serde(default)]
    slug: String,
    #[serde(default)]
    synopsis: String,
    #[serde(default)]
    installs: u64,
    #[serde(default)]
    art: Vec<Art>,
    #[serde(default)]
    authors: Vec<Author>,
    #[serde(default)]
    versions: Vec<Release>,
}

#[derive(Deserialize)]
struct Art {
    #[serde(default)]
    url: String,
    #[serde(default, rename = "type")]
    kind: String,
}

#[derive(Deserialize)]
struct Author {
    #[serde(default)]
    name: String,
}

#[derive(Deserialize)]
struct Release {
    id: u64,
    #[serde(default)]
    name: String,
    #[serde(default, rename = "type")]
    kind: String,
    #[serde(default)]
    targets: Vec<Target>,
}

async fn pack(client: &Client, api: &str, id: &str) -> Result<Pack> {
    check_id(id)?;
    let found: Pack = get_ok(client, &format!("{api}/{id}")).await?.json().await?;
    if found.status.as_deref() == Some("error") || found.id == 0 {
        return Err(Error::Other(format!("FTB has no pack {id}")));
    }
    Ok(found)
}

// FTB's search answers with numbers only, so each hit is asked for its name and picture.
pub async fn search(client: &Client, api: &str, query: &str) -> Result<Found> {
    // The search needs three letters; without them this lists the most installed packs.
    let url = if query.chars().count() >= 3 { format!("{api}/search/20?term={}", crate::panel::encode(query)) } else { format!("{api}/popular/installs/20") };
    let ids: Ids = get_ok(client, &url).await?.json().await?;
    let asked: Vec<_> = ids
        .packs
        .into_iter()
        .map(|id| {
            let (client, api) = (client.clone(), api.to_string());
            tokio::spawn(async move { pack(&client, &api, &id.to_string()).await })
        })
        .collect();
    let mut hits = Vec::new();
    for one in asked {
        let Ok(Ok(p)) = one.await else { continue };
        let square = p.art.into_iter().find(|a| a.kind == "square").map(|a| a.url);
        hits.push(Hit {
            project_id: p.id.to_string(),
            slug: p.slug,
            title: p.name,
            description: p.synopsis,
            icon: square.filter(|u| crate::panel::picture(u).is_some()),
            downloads: p.installs,
            author: p.authors.into_iter().next().map(|a| a.name).unwrap_or_default(),
        });
    }
    Ok(Found { hits, more: false })
}

// Newest first, each with the Minecraft version and the loader it is made for.
pub async fn versions(client: &Client, api: &str, project: &str) -> Result<Vec<PackVersion>> {
    let named = |targets: &[Target], kind: &str, version: bool| -> Vec<String> {
        targets.iter().filter(|t| t.kind == kind).map(|t| if version { t.version.clone() } else { t.name.clone() }).collect()
    };
    let releases = pack(client, api, project).await?.versions;
    Ok(releases
        .into_iter()
        .rev()
        .map(|v| PackVersion {
            id: v.id.to_string(),
            game_versions: named(&v.targets, "game", true),
            loaders: named(&v.targets, "modloader", false),
            version_type: v.kind.to_lowercase(),
            name: v.name,
        })
        .collect())
}

pub async fn resolve(client: &Client, pack: &str, version: &str) -> Result<PackInstall> {
    check_id(pack)?;
    check_id(version)?;
    let url = format!("{API}/{pack}/{version}");
    let body = match get_ok(client, &url).await {
        Err(Error::Status { status: 404, .. }) => {
            return Err(Error::Other(format!("FTB has no pack {pack} version {version}")));
        }
        other => other?.text().await?,
    };
    let mut install = parse(&body)?;
    // The version knows its own name only; the pack's is one more question, and not worth failing over.
    install.name = self::pack(client, API, pack).await.ok().and_then(|p| super::label(Some(p.name)));
    Ok(install)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ftb_pack() {
        let p = parse(include_str!("../../tests/fixtures/ftb-pack-version.json")).unwrap();
        assert_eq!(p.minecraft, "1.21.1");
        assert!(matches!(p.loader.as_ref().unwrap().kind, LoaderKind::NeoForge));
        assert_eq!(p.loader.as_ref().unwrap().version.as_deref(), Some("21.1.265"));
        assert_eq!(p.files.len(), 6); // 7 in the fixture, 1 server-only
        assert!(p.files.iter().any(|f| f.path == "mods/AE2-Things-1.4.2-beta.jar"));
        assert!(p.files.iter().any(|f| f.path == "config/EnderStorage.cfg"));
        assert!(p.files.iter().any(|f| f.path == "options.txt"));
        assert!(p.files.iter().all(|f| !f.path.starts_with("./") && !f.path.starts_with('/')));
        assert_eq!(p.files.iter().filter(|f| matches!(f.from, Origin::Manual { .. })).count(), 1);
        assert!(p.files.iter().all(|f| !f.path.contains("server-only-helper")));
        let manual = p.files.iter().find_map(|f| match &f.from {
            Origin::Manual { name, page } => Some((name.as_str(), page.as_str())),
            _ => None,
        });
        assert_eq!(manual, Some(("Manual-Mod-1.0.jar", "https://www.curseforge.com/api/v1/mods/609977/files/5637783/download")));
        assert!(p.files.iter().all(|f| matches!(f.hash, Some(Hash::Sha1(_)))));
    }

    #[tokio::test]
    async fn a_search_looks_each_pack_up_and_versions_come_newest_first() {
        use crate::download::testing::serve_routes;
        let pack = br#"{"status":"success","id":100,"name":"FTB StoneBlock 3","slug":"ftb-stoneblock-3","synopsis":"Rocks","installs":7,
            "art":[{"url":"https://cdn.feed-the-beast.com/blob/splash.png","type":"splash"},{"url":"https://cdn.feed-the-beast.com/blob/logo.png","type":"square"}],
            "authors":[{"name":"FTB Team"}],
            "versions":[{"id":1,"name":"1.0.0","type":"Release","targets":[{"name":"minecraft","type":"game","version":"1.18.2"},{"name":"forge","type":"modloader","version":"40.2.34"}]},
                        {"id":2,"name":"1.1.0","type":"Beta","targets":[]}]}"#;
        let route = |key: &'static str, status: u16, body: &[u8]| (key, status, body.to_vec(), String::new());
        let (api, _, heads) = serve_routes(vec![
            route("GET /search/20?term=stone%20block", 200, br#"{"status":"success","packs":[100,404]}"#),
            route("GET /popular/installs/20", 200, br#"{"status":"success","packs":[100]}"#),
            route("GET /100", 200, pack),
            route("GET /404", 200, br#"{"status":"error","message":"Modpack not found"}"#),
        ])
        .await;
        let client = crate::http_client();
        let found = search(&client, &api, "stone block").await.unwrap();
        let view: Vec<_> = found.hits.iter().map(|h| (h.project_id.as_str(), h.slug.as_str(), h.title.as_str(), h.author.as_str(), h.icon.as_deref(), h.downloads)).collect();
        assert_eq!(view, [("100", "ftb-stoneblock-3", "FTB StoneBlock 3", "FTB Team", Some("https://cdn.feed-the-beast.com/blob/logo.png"), 7)]);
        assert_eq!(search(&client, &api, "st").await.unwrap().hits.len(), 1);
        assert!(heads.lock().unwrap().iter().any(|h| h.starts_with("GET /popular/installs/20")));

        let list = versions(&client, &api, "100").await.unwrap();
        let view: Vec<_> = list.iter().map(|v| (v.id.as_str(), v.name.as_str(), v.version_type.as_str(), v.game_versions.join(","), v.loaders.join(","))).collect();
        assert_eq!(view, [("2", "1.1.0", "beta", String::new(), String::new()), ("1", "1.0.0", "release", "1.18.2".into(), "forge".into())]);
        assert!(versions(&client, &api, "404").await.is_err());
        assert!(versions(&client, &api, "../x").await.is_err());
    }

    #[test]
    fn an_api_error_is_reported() {
        let err = parse(r#"{"status":"error","message":"Modpack not found"}"#).unwrap_err();
        assert!(err.to_string().contains("Modpack not found"));
    }

    #[test]
    fn a_plain_http_download_is_refused() {
        let json = r#"{"status":"success","targets":[{"name":"minecraft","type":"game","version":"1.21.1"}],
            "files":[{"path":"./mods","name":"a.jar","url":"http://x/a.jar","sha1":"","size":1}]}"#;
        assert!(parse(json).unwrap_err().to_string().contains("not https: a.jar"));
    }

    #[test]
    fn file_paths_are_normalised() {
        assert_eq!(file_path("./", "options.txt"), "options.txt");
        assert_eq!(file_path("./mods/", "a.jar"), "mods/a.jar");
        assert_eq!(file_path("./mods", "a.jar"), "mods/a.jar");
        assert_eq!(file_path("config/sub", "a.cfg"), "config/sub/a.cfg");
    }

    #[test]
    fn a_bad_curseforge_project_leaves_the_page_empty() {
        let json = r#"{"status":"success","targets":[{"name":"minecraft","type":"game","version":"1.21.1"}],
            "files":[{"path":"./mods","name":"a.jar","url":"","sha1":"","size":1,"curseforge":{"project":"1/../x?y"}}]}"#;
        let p = parse(json).unwrap();
        assert!(matches!(&p.files[0].from, Origin::Manual { page, .. } if page.is_empty()));
    }

    #[tokio::test]
    async fn bad_ids_fail_before_a_request() {
        let c = crate::http_client();
        assert!(resolve(&c, "126/../x", "1").await.is_err());
        assert!(resolve(&c, "126", "").await.is_err());
    }
}
