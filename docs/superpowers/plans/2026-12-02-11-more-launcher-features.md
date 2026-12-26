# More for the launcher

**Goal:** seven things the owner asked for on 2 December 2026, after version 0.5.1. Each piece stands on its own, gets a branch and a pull request of its own, and ends with something that runs.

**Where it stands:** all seven pieces are built on the branch `feature/JKER_0.5.2` (launcher 0.5.2), with the panel's side in panel 1.9.12. The owner said to build without answering the open questions, so each piece took the choice this plan suggested; "Built as" under a piece says which. The tests pass; what nobody has looked at in a window yet is in the last column of the table.

## Status

Change this table in the pull request that changes a piece.

| Piece | State | Pull request | Needs the panel | Still to check |
|---|---|---|---|---|
| 1. Update all mods | Built | | No | The button in a window, with two mods that have an update |
| 2. Worlds | Built | | No | The card in a window; a restore of a real world |
| 3. The same settings in a new instance | Built | | No | A first start of a new instance: are the keys there |
| 4. FTB and CurseForge packs in the window | Built | | CurseForge: 1.9.12 | An FTB install from the window; all of CurseForge against a panel on 1.9.12 with a key |
| 5. More on a server's page | Built | | Map: 1.9.12 | The Map button against a panel on 1.9.12 |
| 6. Hide the window while a game runs | Built | | No | By hand: the window hides and returns, the tray icon, the Discord status while hidden; Linux and macOS |
| 7. Skins and capes on the command line | Built | | No | `skin wear` and `cape wear` (the lists were tried) |

Suggested order: 7 and 1 are small and need no decision; then 2, 3 and 6; then 4 and 5, which wait on the panel.

**Not wanted:** a screenshots gallery (the owner, 2 December 2026); the button to the folder stays. Still not wanted from the earlier plan: starting in a singleplayer world, a second Microsoft account, and starting or stopping a server from the launcher.

## Rules for every piece

The rules of `2026-11-25-9-launcher-features.md` hold: logic in `crates/core`, a thin command in `src-tauri/src`, its call in `src/api.ts`, pure decisions in `src/logic/*.ts` with a test, the screen in `src/views` or `src/components`; whatever changes an instance's files refuses while it runs and takes its claim; new fields get `#[serde(default)]`; the command line can do what the window can; `cargo test --workspace`, `npm test`, `npx vue-tsc --noEmit`, then the window.

Added since: every change a player notices gets a line in `CHANGELOG.md`, in the same pull request.

## 1. Update all mods

**What is there.** A mod the player added is already checked against Modrinth: `mods::installed_of` asks `/version_files/update` and sets `Installed.update`, and the instance's page shows an **Update** button on that row (`updatable` in `src/views/InstanceView.vue`). The same code serves resource packs and shaders (`Kind`). A pack's own mods are left alone on purpose (`managed`).

**What is wanted.** One button, **Update all**, on the Mods, Resource packs and Shaders cards when more than one row has an update, with the count. It installs them one after another through `mods::install_of`, reports what failed in the way a single install does (`Outcome.failed`), and leaves the rest updated.

**Where.** A loop over the rows in `InstanceView.vue` is enough; no new core code unless the progress of several installs needs one operation (`withProgress`). On the command line: `portal instance update-mods <id>`.

**Built as.** `mods::update_all` in the core, the command `mods_update_all`, the button when more than one row has an update, and `portal instance update-mods <id>`. Only mods have updates: Modrinth is not asked for a newer resource pack or shader.

**Open.** Whether the instance's row on the Instances page should say that updates wait. That costs a Modrinth call per instance when the page opens; left out.

## 2. Worlds

**What is there.** `instance::back_up_worlds` copies `saves/` to `world-backups/<pack version>` before another version of a pack is installed and keeps the newest three. Nothing in the window shows a world or brings a copy back.

**What is wanted.** A Worlds card on an instance's page:

- the worlds in `saves/`, each with its folder name, when it was last played and its size;
- **Back up** for one world, by hand;
- the copies there are, automatic and by hand, with **Restore** and **Delete**;
- **Delete** for a world, behind a confirmation that names it;
- a button to the saves folder.

**How, roughly.** New functions beside `back_up_worlds` in `crates/core/src/instance.rs`: list the worlds, copy one, restore one, delete one. A restore never overwrites: the world that is there is moved to a copy first, so a wrong restore can be undone. Copies made by hand go in a folder of their own (`world-backups/by-hand/<world>-<date>`), outside the keep-three rule, which would otherwise delete them at the next pack update. All of it refuses while the instance runs.

**Built as.** `crates/core/src/worlds.rs` and `src/components/WorldsCard.vue`. Folder names, no limit on copies by hand (the card shows their size), no renaming. A copy by hand is `world-backups/by-hand/<time>/<world>`; `back_up_worlds` skips `by-hand` in its keep-three rule.

**Open.**
- The name of a world as the game shows it sits in `level.dat` (gzipped NBT). The folder name is nearly always the same; use the folder name unless the owner wants the real one, which needs a small NBT reader.
- Whether copies by hand have a limit, or the page only shows how much room they take.
- Renaming a world: it means rewriting `level.dat`. Left out unless asked for.

## 3. The same settings in a new instance

**What is there.** Every instance has its own `options.txt` (keys, video, sound, language). A new instance starts with the game's defaults; `join::skip_onboarding` only writes `onboardAccessibility:false` when there is no file. A pack may bring an `options.txt` of its own (Modrinth overrides, FTB files).

**What is wanted.** A new instance starts with the player's own keys and settings, not the defaults.

**How, roughly.** When an instance is made or first synced and has no `options.txt`, copy the one of the instance played last. A file the pack brought stays: the pack's author chose it. On an instance's page a button **Copy settings from…** with a list of the other instances, for one that already exists; it keeps the old file as `options.txt.portal-backup`, as a sync does for config files.

**Built as.** `crates/core/src/options.rs`: both. `inherit` runs at every start of a game (`play::start_instance`, and in `join` before `skip_onboarding`) and does nothing once there is a file; `copy` is the button in the Game settings card. `resourcePacks` and `incompatibleResourcePacks` are left out, and nothing crosses 1.13 or goes to or from Horizon.

**Open.**
- By itself for every new instance, or only the button. The plan above does both; the owner may want only one.
- The whole file or only some lines. The game ignores lines it does not know, but key bindings changed their form in 1.13 (numbers before, names after), and `resourcePacks:` names packs the new instance may not have. Suggested: copy everything but `resourcePacks` and `incompatibleResourcePacks`, and do not copy across the 1.13 line.
- Mods keep their own settings in `config/` (shader choice, minimap, key bindings of mods). Not in this piece.

## 4. FTB and CurseForge packs in the window

**What is there.** **Install a pack** searches Modrinth only (`packs_search`, `pack_versions`, `pack_install` in `src-tauri/src/instances.rs`). The core installs an FTB pack from its ids without a server (`pack::ftb::resolve`, `portal pack install ftb <pack> <version>`). A CurseForge pack is only installed for a server: `pack::curseforge::resolve` asks the panel for the archive, because CurseForge's API needs a key and the panel holds it.

**What is wanted.** The pack browser offers FTB and CurseForge packs beside Modrinth's: search, pick a version, install as an instance, and later move it to another version as a Modrinth pack can.

**How, roughly.** A choice of source in the browser. FTB: its public API has a search and a pack's versions (`api.feed-the-beast.com`); add those to `pack/ftb.rs` and give the results the shape of `mods::Hit` and `modrinth::PackVersion`, so the window's list does not change. CurseForge: through a linked panel, which needs new addresses there for search and versions.

**Built as.** A choice of Modrinth, FTB or CurseForge in `PackBrowser.vue`. FTB: `pack::ftb::search` and `versions`. CurseForge: the panel's `/curseforge/packs`, `/curseforge/packs/{pack}/versions`, `/curseforge/packs/{pack}` and `/curseforge/files` (`servers:join`, no server), asked through `pack::curseforge::any_panel`: every linked panel in turn until one answers. Without a panel, or with one before 1.9.12, the browser says why. The mods to fetch by hand are only known after the pack's archive is read, so the browser says beforehand that there may be some.

**Open.**
- CurseForge without a panel is not possible without shipping a key in a public repository. Suggested: CurseForge shows only when a panel is linked, and says why otherwise. The owner decides whether that is worth the panel work, or FTB alone is enough for now.
- Mods a CurseForge author forbids launchers to download are already listed to fetch by hand (`instance_check_manual`); the browser must say so before the install, not after.
- Which panel is asked when several are linked.

## 5. More on a server's page

**What is there.** `ServerView.vue` shows the state, what the server runs, its detail text and who is online. `panel::Server` carries what the panel's API gives a launcher. The panel knows more: it serves a web map per server (BlueMap through Traefik at `/<slug>/`) and checks for newer versions of a pack (`pack_latest`).

**What is wanted.** The page of a server also shows:

- a button to the server's map in the browser, when it has one;
- a note when your instance is behind the server's pack, before you press Join, with what a join will do;
- the address to give a friend, with Copy.

**How, roughly.** The first needs the panel's answer for a server to carry the map's address; the launcher shows only an `https` address and opens it with `open_page`. The second compares the instance's pack version with `Server.modpack` in `src/logic`, with a test. The third is `Server.hostname`, which is there.

**Built as.** The three above. The panel sends `map` with a server (`Server::mapUrl()`); the launcher keeps it only when it is `https`.

**Open.**
- What "broader" means to the owner beyond these three: the server's message of the day, its rules, a list of its mods, when it last restarted. Each is a field the panel has to send; ask before building.
- The panel side is a pull request there with a version of its own, and the launcher must keep working against an older panel (`#[serde(default)]`).

## 6. Hide the window while a game runs

**What is wanted.** A setting on the Account page, off by default: **Hide Portal while a game runs**. The window goes when the game has started and comes back when it stops. The owner wants it only if the Discord status keeps working.

**Why Discord keeps working.** The status is kept by the app's process, not by the window: `refresh_presence` runs from `watch` in `src-tauri/src/instances.rs` and holds the connection in `AppState.presence`. Hiding the window (`WebviewWindow::hide`) leaves the process, the watcher of the game and the play-time record as they are. Closing the app would end all three, so this piece hides and never exits. Check it by hand all the same: the status during a game with the window hidden, and after the window is back.

**How, roughly.** `Settings` gains `hide_while_playing` (`#[serde(default)]`). `watch` hides the main window once the game's process runs and shows it again in the same place where it now emits `game-exited`, also when the game crashed, so the offer of the log is seen. With several games running the window comes back when the last one stops.

**Built as.** `hide_window` and `show_window` in `src-tauri/src/instances.rs`, with a tray icon only while hidden (Tauri's `tray-icon` feature; a click or **Show Portal** brings the window back). When the icon cannot be made the window stays. "Started" is the process, so the window goes a few seconds before the game's shows.

**Open.**
- While hidden there is no way to reach Portal: no taskbar button. If the game hangs, the player must end it to get the window back. A tray icon with **Show Portal** solves that (Tauri's `tray-icon` feature, no new crate), and so does showing the window when Portal is started a second time (needs the single-instance plugin, a new crate: ask the owner). Suggested: the tray icon, only while hidden.
- Whether "started" means the process exists or the game's window is up. The first is what Portal knows today; the game's window appears some seconds later, so Portal would vanish before the game shows.
- Bedrock is started through Windows and not watched; the setting does not apply to it.

## 7. Skins and capes on the command line

**What is there.** `crates/core/src/skins.rs` (`list`, `add`, `update`, `remove`, `wear`, `keep_current`) and `auth::skin`, `auth::set_cape`. The window uses them; `crates/core/src/main.rs` has no command for them, though the README says the tool does what the window does.

**What is wanted.**

    portal skin list
    portal skin add <file.png> [--name <name>] [--slim]
    portal skin rename <file> <name>
    portal skin arms <file> <classic|slim>
    portal skin remove <file>
    portal skin wear <file>
    portal skin keep
    portal cape list
    portal cape wear <id|name|none>

`skin list` marks the one that is worn, `cape list` the one that is on. A cape is named by its id or by its name when only one cape has that name.

**Where.** Arms in the `match` of `main.rs`, as `instance rename` is done, and the lines in the README's command list. No new core code but picking a cape by name, with a test.

**Built as.** Written above, plus `auth::pick_cape`. Found on the way: the launcher read the panel's list of a CurseForge pack's files in the wrong shape (`data` where the panel sends `files`), so a join of a CurseForge server stopped there; fixed in `panel::client_pack_files`.

**Open.** None.
