use crate::state::{AppState, Claim, CmdResult, CommandError, Running, claim, end_all_runs, end_run, forward_progress, list_running, refuse_if_running, shown};
use portal_core::download::numbered;
use portal_core::instance::{self, Instance, Kind, Listing, ModFile, PackRef};
use portal_core::pack::{self, curseforge, ftb, modrinth};
use portal_core::loader::{self, Loader};
use portal_core::{Error, Paths, auth, discord, gamefiles, gamelog, join as core_join, mods, options, panel, play, settings, worlds};
use serde::Serialize;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager, State};
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_opener::OpenerExt;

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct GameExited {
    pub instance: String,
    pub code: Option<i32>,
}

#[derive(Debug, Serialize)]
pub struct Defaults {
    pub min_memory_mb: u32,
    pub max_memory_mb: u32,
    pub default_memory_mb: u32,
}

fn defaults_value(paths: &Paths) -> Defaults {
    Defaults { min_memory_mb: instance::MIN_MEMORY_MB, max_memory_mb: instance::max_memory_mb(), default_memory_mb: settings::load(paths).memory_mb() }
}

#[tauri::command]
pub async fn defaults(state: State<'_, AppState>) -> CmdResult<Defaults> {
    Ok(defaults_value(&state.paths))
}

fn now_secs() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

fn seconds_played(started_at: u64, now: u64) -> u64 {
    now.saturating_sub(started_at)
}

fn forwarder(app: &AppHandle) -> portal_core::download::ProgressTx {
    let app = app.clone();
    forward_progress(move |p| {
        let _ = app.emit("progress", p);
    })
}

// Works out what to show on a blocking thread; the lock is taken first so the newest state is applied last.
pub fn refresh_presence(app: &AppHandle) {
    let app = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let state = app.state::<AppState>();
        let mut presence = state.presence.lock().unwrap_or_else(|e| e.into_inner());
        let activity = settings::load(&state.paths).discord.then(|| {
            let game = shown(&state.running).and_then(|(id, at)| instance::load(&state.paths, &id).ok().map(|i| discord::activity(&i, at)));
            game.unwrap_or_else(discord::menu)
        });
        presence.set(activity);
    });
}

// Runs on exit and cannot veto it: one small file write per running game, nothing slow.
pub fn record_open_runs(app: &AppHandle) {
    let state = app.state::<AppState>();
    end_all_runs(&state.running, |id, started_at| {
        let _ = instance::record_played(&state.paths, id, started_at, seconds_played(started_at, now_secs()));
    });
}

const TRAY: &str = "portal";

// Hides, never exits: the Discord status, the watch on the game and the play time live in this process.
// Without a tray icon there is no way back to the window while the game runs, so then it stays.
fn hide_window(app: &AppHandle) {
    let Some(window) = app.get_webview_window("main") else { return };
    if app.tray_by_id(TRAY).is_none() {
        let menu = MenuItem::with_id(app, "show", "Show Portal", true, None::<&str>).and_then(|show| Menu::with_items(app, &[&show]));
        let (Ok(menu), Some(icon)) = (menu, app.default_window_icon().cloned()) else { return };
        let tray = TrayIconBuilder::with_id(TRAY)
            .icon(icon)
            .tooltip("Spawnpoint Portal: a game is running")
            .menu(&menu)
            .show_menu_on_left_click(false)
            .on_menu_event(|app, _| show_window(app))
            .on_tray_icon_event(|tray, event| {
                if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = event {
                    show_window(tray.app_handle());
                }
            })
            .build(app);
        if tray.is_err() {
            return;
        }
    }
    let _ = window.hide();
}

// Also when the window was never hidden: then it only loses a tray icon it does not have.
fn show_window(app: &AppHandle) {
    if app.remove_tray_by_id(TRAY).is_none() {
        return;
    }
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
}

fn watch(app: AppHandle, paths: Paths, id: String, mut child: std::process::Child) {
    let started_at = now_secs();
    app.state::<AppState>().running.lock().unwrap_or_else(|e| e.into_inner()).insert(id.clone(), started_at);
    refresh_presence(&app);
    if settings::load(&paths).hide_while_playing {
        hide_window(&app);
    }
    tauri::async_runtime::spawn(async move {
        let code = tokio::task::spawn_blocking(move || child.wait()).await.ok().and_then(|r| r.ok()).and_then(|s| s.code());
        let state = app.state::<AppState>();
        end_run(&state.running, &id, || {
            let _ = instance::record_played(&paths, &id, started_at, seconds_played(started_at, now_secs()));
        });
        refresh_presence(&app);
        // Back when the last game stops, also after a crash: the offer of its log must be seen.
        if list_running(&state.running).is_empty() {
            show_window(&app);
        }
        let _ = app.emit("game-exited", GameExited { instance: id, code });
    });
}

#[tauri::command]
pub async fn instances(state: State<'_, AppState>) -> CmdResult<Listing> {
    Ok(instance::list_all(&state.paths)?)
}

#[tauri::command]
pub async fn instance_get(state: State<'_, AppState>, id: String) -> CmdResult<Instance> {
    Ok(instance::load(&state.paths, &id)?)
}

#[tauri::command]
pub async fn instance_mods(state: State<'_, AppState>, id: String, kind: Kind) -> CmdResult<Vec<ModFile>> {
    let inst = instance::load(&state.paths, &id)?;
    Ok(instance::files(&state.paths, &inst, kind)?)
}

#[tauri::command]
pub async fn instance_create(state: State<'_, AppState>, name: String, minecraft: String, loader: Option<String>) -> CmdResult<Instance> {
    let loader = match loader {
        Some(text) => Some(loader::resolve_new(&state.client, &minecraft, &Loader::parse(&text)?).await?),
        None => None,
    };
    Ok(instance::create_manual(&state.paths, &name, &minecraft, loader)?)
}

#[tauri::command]
pub async fn instance_delete(state: State<'_, AppState>, id: String) -> CmdResult<()> {
    let _claim = claim(&state.busy, &id)?;
    refuse_if_running(&state.running, &id)?;
    let paths = state.paths.clone();
    tokio::task::spawn_blocking(move || instance::delete(&paths, &id)).await.map_err(|e| Error::Other(e.to_string()))??;
    Ok(())
}

#[tauri::command]
pub async fn instance_rename(state: State<'_, AppState>, id: String, name: String) -> CmdResult<Instance> {
    Ok(instance::rename(&state.paths, &id, &name)?)
}

#[tauri::command]
pub async fn instance_duplicate(state: State<'_, AppState>, id: String, name: String) -> CmdResult<Instance> {
    let _claim = claim(&state.busy, &id)?;
    refuse_if_running(&state.running, &id)?;
    let paths = state.paths.clone();
    Ok(tokio::task::spawn_blocking(move || instance::duplicate(&paths, &id, &name)).await.map_err(|e| Error::Other(e.to_string()))??)
}

#[tauri::command]
pub async fn instance_set_version(state: State<'_, AppState>, id: String, minecraft: String, loader: Option<String>) -> CmdResult<Instance> {
    let _claim = claim(&state.busy, &id)?;
    refuse_if_running(&state.running, &id)?;
    let loader = match loader {
        Some(text) => Some(loader::resolve_new(&state.client, &minecraft, &Loader::parse(&text)?).await?),
        None => None,
    };
    Ok(instance::set_version(&state.paths, &id, &minecraft, loader)?)
}

#[tauri::command]
pub async fn instance_add_mod(app: AppHandle, state: State<'_, AppState>, id: String, kind: Kind) -> CmdResult<bool> {
    refuse_if_running(&state.running, &id)?;
    let paths = state.paths.clone();
    let added = tokio::task::spawn_blocking(move || -> portal_core::Result<bool> {
        let inst = instance::load(&paths, &id)?;
        let Some(file) = app.dialog().file().add_filter("File", &[&inst.place(kind)?.1[1..]]).blocking_pick_file() else { return Ok(false) };
        let file = file.into_path().map_err(|e| Error::Other(e.to_string()))?;
        instance::add_file(&paths, &inst, kind, &file)?;
        Ok(true)
    })
    .await
    .map_err(|e| Error::Other(e.to_string()))??;
    Ok(added)
}

#[tauri::command]
pub async fn instance_remove_mod(state: State<'_, AppState>, id: String, kind: Kind, name: String) -> CmdResult<()> {
    refuse_if_running(&state.running, &id)?;
    let mut inst = instance::load(&state.paths, &id)?;
    Ok(instance::remove_file(&state.paths, &mut inst, kind, &name)?)
}

#[tauri::command]
pub async fn mods_search(state: State<'_, AppState>, id: String, kind: Kind, query: String, offset: usize) -> CmdResult<mods::Found> {
    let inst = instance::load(&state.paths, &id)?;
    Ok(mods::search_of(&state.client, mods::API, &inst, kind, &query, offset).await?)
}

#[tauri::command]
pub async fn mods_installed(state: State<'_, AppState>, id: String, kind: Kind) -> CmdResult<Vec<mods::Installed>> {
    let inst = instance::load(&state.paths, &id)?;
    Ok(mods::installed_of(&state.client, mods::API, &state.paths, &inst, kind).await?)
}

#[tauri::command]
pub async fn mods_install(app: AppHandle, state: State<'_, AppState>, id: String, kind: Kind, project: String) -> CmdResult<mods::Outcome> {
    let _claim = claim(&state.busy, &id)?;
    refuse_if_running(&state.running, &id)?;
    let inst = instance::load(&state.paths, &id)?;
    Ok(mods::install_of(&state.client, mods::API, &state.paths, &inst, kind, &project, &numbered(vec!["mods"], forwarder(&app))).await?)
}

#[tauri::command]
pub async fn mods_update_all(app: AppHandle, state: State<'_, AppState>, id: String, kind: Kind) -> CmdResult<mods::Outcome> {
    let _claim = claim(&state.busy, &id)?;
    refuse_if_running(&state.running, &id)?;
    let inst = instance::load(&state.paths, &id)?;
    Ok(mods::update_all(&state.client, mods::API, &state.paths, &inst, kind, &numbered(vec!["mods"], forwarder(&app))).await?)
}

// The catalogues a pack is installed from without a server. CurseForge is asked through a linked panel.
#[tauri::command]
pub async fn packs_search(state: State<'_, AppState>, catalogue: String, query: String, sort: String, offset: usize) -> CmdResult<mods::Found> {
    Ok(match catalogue.as_str() {
        "modrinth" => modrinth::search(&state.client, mods::API, &query, &sort, offset).await?,
        // FTB's catalogue has neither an order nor pages.
        "ftb" => ftb::search(&state.client, ftb::API, &query).await?,
        "curseforge" => curseforge::search(&state.paths, &query, &sort, offset).await?,
        other => return Err(Error::Other(format!("unknown pack catalogue: {other}")).into()),
    })
}

#[tauri::command]
pub async fn pack_versions(state: State<'_, AppState>, catalogue: String, project: String, version: String) -> CmdResult<Vec<modrinth::PackVersion>> {
    Ok(match catalogue.as_str() {
        "modrinth" => modrinth::versions(&state.client, mods::API, &project, &version).await?,
        "ftb" => ftb::versions(&state.client, ftb::API, &project).await?,
        "curseforge" => curseforge::versions(&state.paths, &project).await?,
        other => return Err(Error::Other(format!("unknown pack catalogue: {other}")).into()),
    })
}

#[tauri::command]
pub async fn pack_install(
    app: AppHandle,
    state: State<'_, AppState>,
    catalogue: String,
    name: String,
    project: String,
    version: String,
    version_name: Option<String>,
    picture: Option<String>,
) -> CmdResult<Instance> {
    let _claim = claim(&state.busy, &format!("pack:{project}"))?;
    let pack = PackRef { catalogue, project, version, version_name, name: None };
    let progress = numbered(play::SYNC_STAGES.to_vec(), forwarder(&app));
    Ok(pack::install_new(&state.client, &state.paths, &name, pack, picture, &progress).await?.0)
}

async fn pick(app: &AppHandle, save_as: Option<String>) -> CmdResult<Option<std::path::PathBuf>> {
    let app = app.clone();
    let picked = tokio::task::spawn_blocking(move || {
        let dialog = app.dialog().file().add_filter("Modrinth pack", &["mrpack"]);
        match save_as {
            Some(name) => dialog.set_file_name(name).blocking_save_file(),
            None => dialog.blocking_pick_file(),
        }
    })
    .await
    .map_err(|e| Error::Other(e.to_string()))?;
    Ok(match picked {
        Some(file) => Some(file.into_path().map_err(|e| Error::Other(e.to_string()))?),
        None => None,
    })
}

#[tauri::command]
pub async fn pack_import(app: AppHandle, state: State<'_, AppState>) -> CmdResult<Option<Instance>> {
    let Some(file) = pick(&app, None).await? else { return Ok(None) };
    let _claim = claim(&state.busy, "pack:import")?;
    let name = file.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    let progress = numbered(play::SYNC_STAGES.to_vec(), forwarder(&app));
    Ok(Some(pack::import_file(&state.client, &state.paths, &file, &name, &progress).await?.0))
}

#[tauri::command]
pub async fn instance_export(app: AppHandle, state: State<'_, AppState>, id: String) -> CmdResult<Option<String>> {
    let inst = instance::load(&state.paths, &id)?;
    let Some(file) = pick(&app, Some(format!("{}.mrpack", inst.id))).await? else { return Ok(None) };
    modrinth::export(&state.client, mods::API, &state.paths, &inst, &file).await?;
    Ok(Some(file.to_string_lossy().into_owned()))
}

#[tauri::command]
pub async fn pack_update(app: AppHandle, state: State<'_, AppState>, id: String, version: String, version_name: Option<String>) -> CmdResult<Instance> {
    let _claim = claim(&state.busy, &id)?;
    refuse_if_running(&state.running, &id)?;
    let progress = numbered(play::SYNC_STAGES.to_vec(), forwarder(&app));
    Ok(pack::update(&state.client, &state.paths, &id, &version, version_name, &progress).await?.0)
}

#[tauri::command]
pub async fn instance_copy_settings(state: State<'_, AppState>, id: String, from: String) -> CmdResult<()> {
    let _claim = claim(&state.busy, &id)?;
    refuse_if_running(&state.running, &id)?;
    Ok(options::copy(&state.paths, &from, &id)?)
}

#[tauri::command]
pub async fn worlds_list(state: State<'_, AppState>, id: String) -> CmdResult<worlds::Worlds> {
    let paths = state.paths.clone();
    Ok(tokio::task::spawn_blocking(move || worlds::list(&paths, &id)).await.map_err(|e| Error::Other(e.to_string()))??)
}

// One command for the four changes: each refuses while the game runs and answers with the new list.
#[tauri::command]
pub async fn worlds_change(state: State<'_, AppState>, id: String, action: String, name: String) -> CmdResult<worlds::Worlds> {
    let _claim = claim(&state.busy, &id)?;
    refuse_if_running(&state.running, &id)?;
    let paths = state.paths.clone();
    let work = move || -> portal_core::Result<worlds::Worlds> {
        match action.as_str() {
            "back_up" => worlds::back_up(&paths, &id, &name).map(|_| ())?,
            "restore" => worlds::restore(&paths, &id, &name)?,
            "delete" => worlds::delete(&paths, &id, &name)?,
            "delete_copy" => worlds::delete_copy(&paths, &id, &name)?,
            other => return Err(Error::Other(format!("unknown action {other}"))),
        }
        worlds::list(&paths, &id)
    };
    Ok(tokio::task::spawn_blocking(work).await.map_err(|e| Error::Other(e.to_string()))??)
}

#[tauri::command]
pub async fn instance_set_picture(state: State<'_, AppState>, id: String, picture: Option<String>) -> CmdResult<Instance> {
    Ok(instance::set_picture(&state.paths, &id, picture)?)
}

#[tauri::command]
pub async fn instance_set_java_args(state: State<'_, AppState>, id: String, args: String) -> CmdResult<Instance> {
    Ok(instance::set_java_args(&state.paths, &id, &args)?)
}

#[tauri::command]
pub async fn instance_set_memory(state: State<'_, AppState>, id: String, mb: u32) -> CmdResult<Instance> {
    Ok(instance::set_memory(&state.paths, &id, mb)?)
}

#[tauri::command]
pub async fn instance_drop_own(state: State<'_, AppState>, id: String, path: String) -> CmdResult<Instance> {
    refuse_if_running(&state.running, &id)?;
    Ok(instance::drop_own(&state.paths, &id, &path)?)
}

#[tauri::command]
pub async fn instance_check_manual(app: AppHandle, state: State<'_, AppState>, id: String) -> CmdResult<Instance> {
    Ok(instance::check_manual(&state.paths, &id, app.path().download_dir().ok().as_deref())?)
}

#[tauri::command]
pub async fn instance_log(state: State<'_, AppState>, id: String) -> CmdResult<Vec<gamelog::Section>> {
    let inst = instance::load(&state.paths, &id)?;
    let running = state.running.lock().unwrap_or_else(|e| e.into_inner()).get(&inst.id).copied();
    let since = running.or(inst.last_played.as_ref().map(|p| p.started_at)).unwrap_or(0);
    let dir = instance::game_dir(&state.paths, &inst.id);
    Ok(tokio::task::spawn_blocking(move || gamelog::read(&dir, since)).await.map_err(|e| Error::Other(e.to_string()))?)
}

#[tauri::command]
pub async fn instance_launch(app: AppHandle, state: State<'_, AppState>, id: String) -> CmdResult<Instance> {
    let claim = claim(&state.busy, &id)?;
    refuse_if_running(&state.running, &id)?;
    let lock = instance::lock(&id)?;
    let inst = instance::load(&state.paths, &id)?;
    let profile = auth::current_profile(&state.paths).await?;
    let stages = play::launch_stages(inst.loader.as_ref().map(|l| l.kind));
    let progress = numbered(stages, forwarder(&app));
    let (child, _) = play::start_instance(&state.client, &state.paths, &inst, profile, None, inst.memory_mb(&state.paths), &progress).await?;
    watch(app, state.paths.clone(), id, child);
    drop(lock);
    drop(claim);
    Ok(inst)
}

#[derive(Debug, Serialize)]
pub struct Joined {
    pub instance: Instance,
    pub joined: bool,
}

// What a join and a sync both hold: the server, and its instance when there is one, which must not be running.
fn claim_server<'a>(state: &'a AppState, panel_id: &str, slug: &str) -> CmdResult<(Claim<'a>, Option<Claim<'a>>, panel::Panel)> {
    let server = claim(&state.busy, &format!("join:{panel_id}/{slug}"))?;
    let instance = match core_join::find_instance(&state.paths, panel_id, slug)? {
        Some(i) => {
            let held = claim(&state.busy, &i.id)?;
            refuse_if_running(&state.running, &i.id)?;
            Some(held)
        }
        None => None,
    };
    let linked = panel::list(&state.paths)?
        .into_iter()
        .find(|p| p.id == panel_id)
        .ok_or_else(|| Error::Other(format!("no linked panel {panel_id}")))?;
    Ok((server, instance, linked))
}

// Everything a join does before the game starts, and no further: needs no Minecraft account.
#[tauri::command]
pub async fn sync(app: AppHandle, state: State<'_, AppState>, panel_id: String, slug: String) -> CmdResult<Instance> {
    let (_claim, _instance_claim, linked) = claim_server(&state, &panel_id, &slug)?;
    let (instance, _, _) = core_join::sync(&state.client, &state.paths, &linked, &slug, &forwarder(&app)).await?;
    Ok(instance)
}

// `server` is what a click on the notification opens: a panel's id and a server's slug.
#[tauri::command]
pub fn notify(app: AppHandle, title: String, body: String, server: Option<(String, String)>) -> CmdResult<()> {
    use tauri_plugin_notification::NotificationExt;
    let mut note = app.notification().builder().title(title).body(body);
    if let Some((panel, slug)) = server {
        note = note.extra("panel", panel).extra("slug", slug);
    }
    note.show().map_err(|e| CommandError { kind: "other".into(), message: e.to_string() })
}

// A click on a notification brings the window forward and tells it which server the notification was about.
pub fn open_from_notifications(app: &AppHandle) {
    use tauri_plugin_notification::NotificationExt;
    let handle = app.clone();
    let _ = app.notification().on_action(move |action| {
        // While a game runs the window may be hidden behind its tray icon.
        show_window(&handle);
        if let Some(window) = handle.get_webview_window("main") {
            let _ = window.show();
            let _ = window.unminimize();
            let _ = window.set_focus();
        }
        let extra = action.notification().map(|n| n.extra().clone()).unwrap_or_default();
        if let (Some(panel), Some(slug)) = (extra.get("panel").and_then(|v| v.as_str()), extra.get("slug").and_then(|v| v.as_str())) {
            let _ = handle.emit("open-server", (panel, slug));
        }
    });
}

#[tauri::command]
pub async fn join(app: AppHandle, state: State<'_, AppState>, panel_id: String, slug: String) -> CmdResult<Joined> {
    let (_claim, _instance_claim, linked) = claim_server(&state, &panel_id, &slug)?;
    let profile = auth::current_profile(&state.paths).await?;
    let (child, instance, _, joined) = core_join::join(&state.client, &state.paths, &linked, &slug, profile, &forwarder(&app)).await?;
    watch(app, state.paths.clone(), instance.id.clone(), child);
    Ok(Joined { instance, joined })
}

#[tauri::command]
pub async fn running(state: State<'_, AppState>) -> CmdResult<Vec<Running>> {
    Ok(list_running(&state.running))
}

#[tauri::command]
pub async fn minecraft_versions(state: State<'_, AppState>) -> CmdResult<Vec<gamefiles::Choice>> {
    Ok(gamefiles::supported_versions(&gamefiles::manifest(&state.client).await?))
}

#[tauri::command]
pub async fn loader_versions(state: State<'_, AppState>, minecraft: String, loader: String) -> CmdResult<Vec<String>> {
    Ok(loader::versions(&state.client, &minecraft, loader::LoaderKind::parse(&loader)?).await?)
}

#[tauri::command]
pub async fn bedrock_installed() -> CmdResult<Option<String>> {
    Ok(tokio::task::spawn_blocking(portal_core::bedrock::installed).await.map_err(|e| Error::Other(e.to_string()))?)
}

#[tauri::command]
pub async fn bedrock_start() -> CmdResult<()> {
    Ok(portal_core::bedrock::start()?)
}

pub fn open_folder(app: &AppHandle, path: &Path) -> CmdResult<()> {
    app.opener().open_path(path.to_string_lossy(), None::<&str>).map_err(|e| CommandError { kind: "other".into(), message: e.to_string() })
}

#[tauri::command]
pub async fn open_mods_folder(app: AppHandle, state: State<'_, AppState>, id: String, kind: Kind) -> CmdResult<()> {
    let inst = instance::load(&state.paths, &id)?;
    let mods = instance::game_dir(&state.paths, &inst.id).join(inst.place(kind)?.0);
    std::fs::create_dir_all(&mods).map_err(Error::from)?;
    open_folder(&app, &mods)
}

// A folder of the game the player may open: "screenshots" or "saves".
#[tauri::command]
pub async fn open_game_folder(app: AppHandle, state: State<'_, AppState>, id: String, folder: String) -> CmdResult<()> {
    if !["screenshots", "saves"].contains(&folder.as_str()) {
        return Err(Error::Other(format!("{folder} is not a folder Portal opens")).into());
    }
    let inst = instance::load(&state.paths, &id)?;
    let dir = instance::game_dir(&state.paths, &inst.id).join(folder);
    std::fs::create_dir_all(&dir).map_err(Error::from)?;
    open_folder(&app, &dir)
}

#[tauri::command]
pub async fn open_instance_folder(app: AppHandle, state: State<'_, AppState>, id: String) -> CmdResult<()> {
    open_folder(&app, &instance::folder(&state.paths, &id)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_come_from_the_core() {
        let paths = Paths { root: std::env::temp_dir().join(format!("portal-defaults-{}", std::process::id())) };
        let v = serde_json::to_value(defaults_value(&paths)).unwrap();
        assert_eq!(v, serde_json::json!({ "min_memory_mb": 1024, "max_memory_mb": instance::max_memory_mb(), "default_memory_mb": 4096 }));
        settings::save(&paths, &settings::Settings { default_memory_mb: Some(2048), ..Default::default() }).unwrap();
        assert_eq!(defaults_value(&paths).default_memory_mb, 2048);
        let _ = std::fs::remove_dir_all(&paths.root);
    }

    #[test]
    fn seconds_played_never_goes_below_zero() {
        assert_eq!(seconds_played(100, 160), 60);
        assert_eq!(seconds_played(200, 100), 0);
    }

    #[test]
    fn game_exited_has_instance_and_code_only() {
        let v = serde_json::to_value(GameExited { instance: "atm10".into(), code: Some(0) }).unwrap();
        assert_eq!(v, serde_json::json!({ "instance": "atm10", "code": 0 }));
    }
}
