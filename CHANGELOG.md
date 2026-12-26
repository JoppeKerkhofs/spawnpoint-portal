# Changelog

All notable changes to Spawnpoint Portal are listed here, newest first.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the versions follow [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.5.9] - 2026-12-26

### Added

- An instance made from a server gets the shader packs and resource packs that server has, and loses the ones the server takes away. This needs a panel from 1.9.17.

### Fixed

- A shader pack that comes with a CurseForge pack lands in the shaders folder, where it went to the resource packs. This needs a panel from 1.9.19.

### Security

- Every file of a CurseForge pack is checked against its fingerprint after its download, with a panel from 1.9.18.

### Changed

- A file a pack may not download for you opens as the download itself in your browser, where it opened a page with a download button. One button at the top of the list starts all of them, every file says which folder it belongs in, and Check again takes the files it recognises from your Downloads folder and puts them there. A download your browser gave another name, such as one ending in (1), is recognised too. For a CurseForge pack that needs a panel from 1.9.18. The files of an instance you already have follow after its next sync.
- The files a sync left alone because your own are in their place are one closed line on an instance's page that opens into the list, where every file had its own notice. Dismiss hides it until a sync leaves another file alone, and Use the pack’s beside a file deletes yours so the next sync puts the pack’s in its place.

## [0.5.8] - 2026-12-26

### Added

- The Account page has a Memory setting: what Minecraft may use in an instance whose memory you never changed, and in every new one. An instance you gave its own amount keeps it.

### Fixed

- The memory slider of an instance sometimes stood at its lowest point while the field beside it showed the right amount.

## [0.5.7] - 2026-12-26

### Added

- An instance's page has a bar under its name with its modpack: the pack's name, the version it is on, and a link to the pack's page on Modrinth, CurseForge or FTB. The list of instances shows the name and version too. An instance you already have gets them the next time it syncs or its pack is updated.

### Changed

- The memory of an instance is set with a slider and a field in MB, in the bar under its name, up to all the memory your computer has. Before, 10 GB was the most you could pick.
- Minecraft opens in a window of 1280 by 720 instead of its own small 854 by 480.
- Portal opens in a bigger window, and in a smaller one on a screen it wouldn't fit.
- The top of an instance's page keeps Log, the mods folder and Play in sight. Rename, Duplicate, Change version, Remove picture, the screenshots folder, Export and Delete moved into a menu behind the button with three dots.

## [0.5.6] - 2026-12-10

### Added

- The list of servers marks a server with "Update" when it runs another pack, Minecraft or mod loader version than your instance.
- Clicking the notification of a server's update opens Portal on that server.
- The packs of Modrinth and CurseForge can be sorted by relevance, downloads, newest or recently updated when you install one.

### Changed

- The list of packs loads more by itself when you scroll to its end. CurseForge's list no longer stops after its first packs; that needs a panel of version 1.9.15 or newer.

## [0.5.5] - 2026-12-10

### Added

- A notification on your desktop when a server you have an instance for moves to another pack, Minecraft or mod loader version. It comes once per change, while Portal is open, also when its window is minimized.
- A server's page has a button to create its instance, or to update it when the server has moved on, without starting the game.

### Changed

- The list of servers keeps refreshing while Portal's window is minimized.

## [0.5.4] - 2026-12-07

### Fixed

- When a panel refuses something for another reason than the launcher's permissions, Portal shows the panel's own message instead of asking for permissions the launcher already has.

### Security

- The part that reads JSON is updated to a version without two known flaws, one of which let a malformed answer crash Portal.

## [0.5.3] - 2026-12-03

### Added

- With more than one panel linked, the Account page lets you choose the panel CurseForge packs are asked through. Without a choice, each is asked in turn, as before.

## [0.5.2] - 2026-12-03

### Added

- Update all: one button updates every mod of your own that has a newer build.
- A Worlds card on an instance's page: back a world up by hand, bring a copy back, or delete one. A restore keeps the world that was there as a copy, so it can be undone.
- A new instance starts with the keys and settings of the instance you played last, and Copy settings on an instance's page takes them from another one.
- Install a pack also searches FTB and CurseForge. CurseForge packs are asked through a linked panel, version 1.9.12 or newer.
- Another version of an FTB or CurseForge pack from the instance's page, as for a Modrinth pack.
- A server's page has a button to its web map, a Copy button for its address, and says so before a join replaces your pack version.
- Hide Portal while a game runs, on the Account page. Portal keeps running, so the Discord status keeps working, and a tray icon shows the window again.
- Commands for skins, capes, worlds, updating mods, copying settings and searching packs in the `portal` tool.

### Changed

- Copies of worlds made by hand are never removed by a pack update; only the automatic ones are limited to the newest three.

### Fixed

- Joining a server that runs a CurseForge pack stopped at the list of the pack's files.

## [0.5.1] - 2026-12-01

### Added

- A Skins page: keep several skins in Portal, see each as a 3D figure you can turn, and pick which one to wear.
- Add a skin from a PNG file, rename it, choose classic or slim arms, and remove it. A PNG put in the skins folder by hand shows up too.
- Keep it: saves the skin you wear now when it is not among your saved ones.
- A Capes card with the capes your account owns. Picking one shows it on the figure; Wear this cape sends it to Mojang.

### Changed

- The skin moved from the Account page to the Skins page; the Account page has a Change skin button that opens it.
- When Mojang refuses a change because there were too many in a short time, Portal says to wait a minute and no longer blames the internet connection.

## [0.5.0] - 2026-11-27

### Added

- The game log of an instance's last start, and a view of the last crash.
- A browser for Modrinth modpacks: install one from the window and move it to another version.
- Rename an instance, duplicate it, and change its version.
- Java arguments for an instance: your own and the ones its server sets.
- Resource packs and shaders beside an instance's mods, from Modrinth or a zip file.
- A server sync brings the config files the server's owner ticked for players.
- The total time an instance was played, beside its last session.
- A button that opens an instance's screenshots folder.
- A backup of an instance's worlds before another version of its pack is installed.
- Export an instance as a `.mrpack` file and import one from disk.
- Your skin on the Account page, and a new one from a file.
- The window has the Mac's own title bar buttons and builds as an app for macOS. No macOS release yet.

## [0.4.0] - 2026-11-24

### Added

- Portal for Linux, as an AppImage.
- Play Horizon, with mods from its registry.

### Changed

- One installer per system is released.
- The window shows once it is drawn, not blank first.

## [0.3.0] - 2026-11-24

### Added

- Sign in with Microsoft.
- Link a panel by signing in to it.

### Changed

- Starting a game needs a Microsoft sign-in.

### Security

- Updated the `cookie` dependency for RUSTSEC-2026-0594.

## [0.2.2] - 2026-11-22

### Added

- Open a mod's Modrinth page from the mod list.

### Changed

- The servers refresh by themselves.

## [0.2.1] - 2026-11-22

### Added

- A server you join is added to the instance's multiplayer list.

## [0.2.0] - 2026-11-21

### Added

- Start Minecraft Bedrock from the Instances page.

## [0.1.1] - 2026-11-21

### Added

- Snapshots and a choice of loader version when creating an instance.

## [0.1.0] - 2026-11-20

First release, for Windows.

### Added

- Instances for every Minecraft release back to 1.0, with Fabric, NeoForge or Forge, and the Java each version needs.
- Link a server panel with a pairing code, see its servers and who is online, and join one: Portal installs the server's pack and mods first.
- Modpacks, and a browser to search and install mods from Modrinth.
- Pictures for servers, instances and mods.
- The running game as Discord status.
- A standard look, light or dark, and a blocky one, chosen on the Account page.
- An installer, and a check for newer versions that never installs by itself.

[Unreleased]: https://github.com/JoppeKerkhofs/spawnpoint-portal/compare/v0.5.9...HEAD
[0.5.9]: https://github.com/JoppeKerkhofs/spawnpoint-portal/compare/v0.5.8...v0.5.9
[0.5.8]: https://github.com/JoppeKerkhofs/spawnpoint-portal/compare/v0.5.7...v0.5.8
[0.5.7]: https://github.com/JoppeKerkhofs/spawnpoint-portal/compare/v0.5.6...v0.5.7
[0.5.6]: https://github.com/JoppeKerkhofs/spawnpoint-portal/compare/v0.5.5...v0.5.6
[0.5.5]: https://github.com/JoppeKerkhofs/spawnpoint-portal/compare/v0.5.4...v0.5.5
[0.5.4]: https://github.com/JoppeKerkhofs/spawnpoint-portal/compare/v0.5.3...v0.5.4
[0.5.3]: https://github.com/JoppeKerkhofs/spawnpoint-portal/compare/v0.5.2...v0.5.3
[0.5.2]: https://github.com/JoppeKerkhofs/spawnpoint-portal/compare/v0.5.1...v0.5.2
[0.5.1]: https://github.com/JoppeKerkhofs/spawnpoint-portal/compare/v0.5.0...v0.5.1
[0.5.0]: https://github.com/JoppeKerkhofs/spawnpoint-portal/compare/v0.4.0...v0.5.0
[0.4.0]: https://github.com/JoppeKerkhofs/spawnpoint-portal/compare/v0.3.0...v0.4.0
[0.3.0]: https://github.com/JoppeKerkhofs/spawnpoint-portal/compare/v0.2.2...v0.3.0
[0.2.2]: https://github.com/JoppeKerkhofs/spawnpoint-portal/compare/v0.2.1...v0.2.2
[0.2.1]: https://github.com/JoppeKerkhofs/spawnpoint-portal/compare/v0.2.0...v0.2.1
[0.2.0]: https://github.com/JoppeKerkhofs/spawnpoint-portal/compare/v0.1.1...v0.2.0
[0.1.1]: https://github.com/JoppeKerkhofs/spawnpoint-portal/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/JoppeKerkhofs/spawnpoint-portal/releases/tag/v0.1.0
