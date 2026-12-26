use crate::instances::refresh_presence;
use crate::state::{AppState, CmdResult, CommandError, Kept, PairingView, claim, forget_pairing, safe_url};
use portal_core::auth::{self, DeviceCode, Poll};
use portal_core::join::all_servers;
use portal_core::panel::{self, Panel, Server};
use portal_core::settings::{self, Settings};
use portal_core::skins;
use portal_core::{Error, Result, instance};
use serde::Serialize;
use std::sync::atomic::Ordering;
use tauri::{AppHandle, State};
use tauri_plugin_opener::OpenerExt;

#[derive(Debug, Serialize)]
pub struct PanelServers {
    pub panel: Panel,
    pub servers: Vec<Server>,
    pub error: Option<CommandError>,
}

#[derive(Debug, Serialize)]
pub struct Linked {
    pub panel: Panel,
    pub missing: Vec<String>,
}

fn linked(panel: Panel, abilities: &[String]) -> Linked {
    Linked { panel, missing: panel::missing_abilities(abilities).into_iter().map(String::from).collect() }
}

fn panel_servers(results: Vec<(Panel, Result<Vec<Server>>)>) -> Vec<PanelServers> {
    results
        .into_iter()
        .map(|(panel, r)| match r {
            Ok(servers) => PanelServers { panel, servers, error: None },
            Err(e) => PanelServers { panel, servers: vec![], error: Some(e.into()) },
        })
        .collect()
}

fn open(app: &AppHandle, url: &str) -> CmdResult<()> {
    app.opener().open_url(url, None::<&str>).map_err(|e| CommandError { kind: "other".into(), message: e.to_string() })
}

#[tauri::command]
pub async fn servers(state: State<'_, AppState>) -> CmdResult<Vec<PanelServers>> {
    Ok(panel_servers(all_servers(&state.paths).await?))
}

#[tauri::command]
pub async fn panels(state: State<'_, AppState>) -> CmdResult<Vec<Panel>> {
    Ok(panel::list(&state.paths)?)
}

#[tauri::command]
pub async fn panel_pair_start(state: State<'_, AppState>, address: String, allow_http: bool) -> CmdResult<PairingView> {
    let address = panel::normalize_address(&address, allow_http)?;
    let pairing = panel::pair_start(&address, &panel::device_name(panel::computer_name())).await?;
    let number = state.pairings.fetch_add(1, Ordering::Relaxed) + 1;
    let view = PairingView::new(&address, &pairing, number);
    *state.pairing.lock().unwrap_or_else(|e| e.into_inner()) = Some(Kept { address, pairing, allow_http, number });
    Ok(view)
}

#[tauri::command]
pub async fn open_pairing_page(app: AppHandle, state: State<'_, AppState>) -> CmdResult<()> {
    let url = match &*state.pairing.lock().unwrap_or_else(|e| e.into_inner()) {
        Some(k) => panel::approve_page(&k.address, &k.pairing).0,
        None => return Err(Error::Other("no pairing is running".into()).into()),
    };
    open(&app, &url)
}

#[tauri::command]
pub async fn panel_pair_poll(state: State<'_, AppState>, number: u64) -> CmdResult<Option<Linked>> {
    let Ok(_polling) = claim(&state.busy, "pairing") else { return Ok(None) };
    let (address, pairing, allow_http) = match &*state.pairing.lock().unwrap_or_else(|e| e.into_inner()) {
        Some(k) if k.number == number => (k.address.clone(), k.pairing.clone(), k.allow_http),
        _ => return Err(Error::Other("no pairing is running".into()).into()),
    };
    let Some(granted) = panel::pair_poll(&address, &pairing).await? else { return Ok(None) };
    let added = panel::add(&state.paths, &address, panel::host(&address), &granted.token, allow_http)?;
    forget_pairing(&state.pairing, number);
    Ok(Some(linked(added, &granted.abilities)))
}

#[tauri::command]
pub async fn panel_pair_cancel(state: State<'_, AppState>, number: u64) -> CmdResult<()> {
    forget_pairing(&state.pairing, number);
    Ok(())
}

#[tauri::command]
pub async fn panel_remove(state: State<'_, AppState>, id: String) -> CmdResult<()> {
    Ok(panel::remove(&state.paths, &id)?)
}

#[tauri::command]
pub async fn settings_get(state: State<'_, AppState>) -> CmdResult<Settings> {
    Ok(settings::load(&state.paths))
}

#[tauri::command]
pub async fn settings_set(
    app: AppHandle,
    state: State<'_, AppState>,
    discord: bool,
    hide_while_playing: bool,
    curseforge_panel: Option<String>,
    default_memory_mb: Option<u32>,
) -> CmdResult<Settings> {
    let (min, max) = (instance::MIN_MEMORY_MB, instance::max_memory_mb());
    if default_memory_mb.is_some_and(|mb| !(min..=max).contains(&mb)) {
        return Err(Error::Other(format!("the default memory has to be between {min} MB and the {max} MB this computer has")).into());
    }
    let old = settings::load(&state.paths);
    let new = Settings { discord, hide_while_playing, curseforge_panel, default_memory_mb: default_memory_mb.or(old.default_memory_mb), ..old };
    settings::save(&state.paths, &new)?;
    refresh_presence(&app);
    Ok(new)
}

#[tauri::command]
pub async fn open_page(app: AppHandle, url: String) -> CmdResult<()> {
    open(&app, safe_url(&url)?)
}

#[tauri::command]
pub async fn account_sign_in_start(state: State<'_, AppState>) -> CmdResult<DeviceCode> {
    let code = auth::device_code().await?;
    *state.sign_in.lock().unwrap_or_else(|e| e.into_inner()) = Some(code.clone());
    Ok(code)
}

// The player name once the code has been entered; `None` while Microsoft is still waiting for it.
#[tauri::command]
pub async fn account_sign_in_poll(state: State<'_, AppState>) -> CmdResult<Option<String>> {
    let code = state.sign_in.lock().unwrap_or_else(|e| e.into_inner()).clone();
    let Some(code) = code else { return Err(Error::Other("no sign-in is running".into()).into()) };
    match auth::poll(&code).await? {
        Poll::Pending => Ok(None),
        Poll::SlowDown => {
            tokio::time::sleep(std::time::Duration::from_secs(5)).await;
            Ok(None)
        }
        Poll::Done(tokens) => {
            *state.sign_in.lock().unwrap_or_else(|e| e.into_inner()) = None;
            Ok(Some(auth::finish_sign_in(&state.paths, tokens).await?))
        }
    }
}

#[tauri::command]
pub async fn account_sign_out(state: State<'_, AppState>) -> CmdResult<()> {
    *state.sign_in.lock().unwrap_or_else(|e| e.into_inner()) = None;
    Ok(auth::sign_out(&state.paths)?)
}

#[tauri::command]
pub async fn account_skin(state: State<'_, AppState>) -> CmdResult<auth::Skin> {
    Ok(auth::skin(&state.paths).await?)
}

// `None` hides the cape.
#[tauri::command]
pub async fn account_set_cape(state: State<'_, AppState>, id: Option<String>) -> CmdResult<auth::Skin> {
    Ok(auth::set_cape(&state.paths, id.as_deref()).await?)
}

#[derive(Serialize)]
pub struct Skins {
    pub folder: String,
    pub skins: Vec<skins::Saved>,
}

#[tauri::command]
pub async fn skins_list(state: State<'_, AppState>) -> CmdResult<Skins> {
    Ok(Skins { folder: state.paths.skins().display().to_string(), skins: skins::list(&state.paths)? })
}

// Asks for a PNG and copies it into the skins folder; `None` when no file was chosen.
#[tauri::command]
pub async fn skins_add(app: AppHandle, state: State<'_, AppState>) -> CmdResult<Option<skins::Saved>> {
    use tauri_plugin_dialog::DialogExt;
    let picked = tokio::task::spawn_blocking(move || app.dialog().file().add_filter("Skin", &["png"]).blocking_pick_file())
        .await
        .map_err(|e| Error::Other(e.to_string()))?;
    let Some(file) = picked else { return Ok(None) };
    let file = file.into_path().map_err(|e| Error::Other(e.to_string()))?;
    if std::fs::metadata(&file).map_err(Error::from)?.len() > 1024 * 1024 {
        return Err(Error::Other("a skin is a PNG picture of 64 by 64 pixels".into()).into());
    }
    let png = std::fs::read(&file).map_err(Error::from)?;
    let name: String = file.file_stem().map(|n| n.to_string_lossy().chars().take(40).collect()).unwrap_or_default();
    Ok(Some(skins::add(&state.paths, &png, &name)?))
}

#[tauri::command]
pub async fn skins_update(state: State<'_, AppState>, file: String, name: String, slim: bool) -> CmdResult<skins::Saved> {
    Ok(skins::update(&state.paths, &file, &name, slim)?)
}

#[tauri::command]
pub async fn skins_remove(state: State<'_, AppState>, file: String) -> CmdResult<()> {
    Ok(skins::remove(&state.paths, &file)?)
}

#[tauri::command]
pub async fn skins_wear(state: State<'_, AppState>, file: String) -> CmdResult<auth::Skin> {
    Ok(skins::wear(&state.paths, &file).await?)
}

#[tauri::command]
pub async fn skins_keep_current(state: State<'_, AppState>) -> CmdResult<skins::Saved> {
    Ok(skins::keep_current(&state.paths).await?)
}

#[tauri::command]
pub async fn open_skins_folder(app: AppHandle, state: State<'_, AppState>) -> CmdResult<()> {
    let folder = state.paths.skins();
    std::fs::create_dir_all(&folder).map_err(Error::from)?;
    crate::instances::open_folder(&app, &folder)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn panel(id: &str) -> Panel {
        Panel { id: id.into(), address: format!("https://{id}.example.org"), name: id.into() }
    }

    #[test]
    fn a_linked_panel_reports_the_missing_abilities_and_nothing_else() {
        let l = linked(panel("a"), &["servers:read".to_string()]);
        let json = serde_json::to_value(&l).unwrap();
        assert_eq!(json["missing"], serde_json::json!(["servers:join"]));
        assert_eq!(json.as_object().unwrap().len(), 2);
        assert!(linked(panel("a"), &["servers:read".to_string(), "servers:join".to_string()]).missing.is_empty());
    }

    #[test]
    fn each_panel_keeps_its_place_with_its_servers_or_its_error() {
        let out = panel_servers(vec![
            (panel("a"), Err(Error::Unreachable { panel: "a".into() })),
            (panel("b"), Ok(vec![])),
        ]);
        let json = serde_json::to_value(&out).unwrap();
        assert_eq!(json[0]["panel"]["id"], "a");
        assert_eq!(json[0]["error"], serde_json::json!({ "kind": "unreachable", "message": "panel a: cannot be reached" }));
        assert_eq!(json[1]["panel"]["id"], "b");
        assert!(json[1]["error"].is_null() && json[1]["servers"].as_array().unwrap().is_empty());
    }
}
