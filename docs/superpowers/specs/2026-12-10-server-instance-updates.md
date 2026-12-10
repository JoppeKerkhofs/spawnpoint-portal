# Server instances: a notification when one needs an update, and making one without playing

Two small features for the launcher that belong together: the first says an instance is behind,
the second brings it up to date without starting the game.

# 1. Notify when a server's instance needs an update

## Why

A player finds out at Join that the server moved to a new pack or game version, and then waits
for the install. A desktop notification says so as soon as the launcher sees it, so the update
can be done before they want to play.

## Goals

- A desktop notification when a server the player has an instance for runs something else than
  that instance: another pack version, Minecraft version or loader version.
- It arrives while the launcher is open, also when its window is minimized.
- One notification per server per change, also across restarts of the launcher.

## Non-goals

- Nothing runs while the launcher is closed: no start with Windows, no permanent tray icon.
- A single mod or file changing on a server without a pack is not noticed. Join already fixes that.
- No notification that a server came online.
- No on/off setting in the launcher: the system's own notification settings mute an app.

## Anti-goal

A false alarm. A notification for a server whose instance is already right, or the same one
twice, is worse than a missed one.

## Approaches

- **A. Compare what the server list already carries (chosen).** Each refresh has every server's
  pack version, game version and loader version; compare those with the instance. No new
  requests. Misses loose mod changes.
- **B. Also compare the mods and files.** Ask `client-mods` per server on every refresh and
  hash the mods folder. Catches everything, costs a request per server every two minutes that
  the panel passes on to its node, and needs rules for the player's own mods.

A was chosen by the owner: it covers the big changes, and the small ones are fixed at Join.

## Design

- **What "needs an update" means** (`src/logic/servers.ts`, beside `packBehind`): a pure
  function of an instance and a server.
  - Instance from a pack server: the server's `modpack.version` is known and differs from the
    instance's pack version. The game and loader version follow the pack and are not compared.
  - Otherwise: the server's `game_version` differs from `instance.minecraft`, or its
    `loader.version` differs from the instance's loader version.
  - An unknown value on either side (null) is never a difference.
- **When it is checked:** after every refresh of the shared server list.
- **Minimized counts as open:** `mayPoll` no longer stops for a minimized or hidden window.
  It still stops while a game runs or something is being prepared; the first refresh after
  that catches up.
- **Once per change:** the launcher remembers, per panel and server, what it last told the
  player (the server's pack, game and loader version as one string), in `localStorage` like the
  look. It notifies only when the server needs an update and that string differs from the
  remembered one. A server whose instance is right again is forgotten.
- **The first refresh after starting** notifies too: that is when the player learns of a change
  made while the launcher was closed.
- **The notification:** the official Tauri notification plugin. Title: "Homestead has an
  update". Body, by what differs: "The server now runs pack version 1.3.8. Update the instance on its page, or join.",
  or the same with "Minecraft 26.4" or "Fabric 0.20.1".
- **Clicking it** brings the launcher's window forward on that server.

## Settled while building

- The notification is sent by a command on the Rust side, as dialogs and opened links are: the
  window uses no plugin packages of its own, and no capability is needed.
- An instance of a server without a pack takes the loader version the server reports, so the
  loader is compared when both sides know theirs.
- What a click on the notification does on Windows was not checked.

## Checks

- Tests for the pure function: pack behind, game version behind, loader behind, unknown values,
  no instance, and an instance that is right.
- A test that the same change is told once and a later change again.
- The existing `mayPoll` tests follow the new rule.
- Changelog line under Added, version 0.5.5.

# 2. Make or update a server's instance without playing

## Why

Today the only way to get a server's instance is Join, which also starts Minecraft. A player
who wants the instance ready for later, or wants to look at its mods and settings first, has to
start the game and close it again.

## Goals

- A button on a server's detail page that prepares the server's instance and stops there.
- With no instance yet it reads "Create instance"; with an instance that needs an update (the
  rule of part 1) it reads "Update instance". With an instance that is right it is not shown:
  "Open instance" is already there.

## Non-goals

- Not on the cards of the server list: only on the detail page.
- No choice of what to install: it does exactly what Join does before it starts the game.

## Approaches

- **A. Expose the sync the launcher already has (chosen).** `join::sync` in the core does
  everything Join does up to starting the game, and the command line already offers it as
  `portal sync`. The window gets a command for it and a button. Join and the button can then
  never install different things.
- **B. A flag on the join command to skip the launch.** The same result, but the one command
  then answers two shapes and its callers must tell them apart.

## Design

- **Command:** a `sync` command in `src-tauri/src/instances.rs` beside `join`, calling
  `join::sync` with the same progress events. It answers with the instance.
- **Window:** `syncServer` in `src/logic/servers.ts` beside `joinServer`, through
  `withProgress` under the server's key, so the progress bar and the "something is being
  prepared" state work as for Join and both buttons are disabled meanwhile.
- **Button:** in `ServerView.vue`, secondary, between "Open instance" and Join.
- **Afterwards:** the page stays on the server; "Open instance" appears or stays. When files
  must be fetched by hand (`manual`), the instance is opened, as Join does.
- **The server does not have to run:** Join needs a running server, this does not.
- **Part 1 follows by itself:** after an update the instance is right, so the remembered
  notification is forgotten.

## Checks

- A test beside the `join` command that it prepares the instance and starts nothing, as far as
  the existing tests of `join` allow.
- A test of which label the button gets: none, "Create instance", "Update instance".
- Looked at in the window against a real server: create, then update after the server's pack
  changed.
- Changelog line under Added, in the same version.
