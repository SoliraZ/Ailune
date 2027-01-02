# What Ailune does, by need

The list to compare against when a new version of Smooth comes in: see [SYNC.md](SYNC.md). It is sorted by the need a thing
answers, not by its name, so that two ways to the same end stand side by side.

Every change that adds, moves or removes a feature changes this list in the same pull request. Settings are written as
`section.key` in `config.toml` (`crates/core/src/config.rs`). Files are under `crates/`, without `src/`; `core` decides,
`platform` asks Windows, `shell` shows.

## Apps and windows

| Need | What answers it | Trigger | Settings | Files |
|---|---|---|---|---|
| Start or return to an app | Apps island: pins, open apps, recent ones | click, <kbd>Win</kbd>+1…9, drop a program to pin | `bar.pins`, `bar.recent`, `bar.apps_on`, `bar.hidden_apps`, `bar.always_show` | `core/tasks`, `platform/apps`, `platform/wins`, `shell/views/bar` |
| Know what an app is doing | Badges, progress, amber when it wants you | by itself | `bar.badges`, `bar.meters`, `bar.marks`, `alerts.flashing` | `platform/badges`, `core/blink` |
| Choose one of an app's windows | Live previews, peek, drag a preview to move the window | hover, click | `bar.previews`, `bar.peek`, `bar.several`, `bar.titles` | `shell/views/widgets`, `shell/overlay` |
| Reach an app's own shortcuts | Jump lists in the right click menu, profiles | right click | `bar.jumps`, `bar.profiles` | `core/jumps`, `platform/jumps`, `shell/views/menu` |
| Switch between windows | Alt+Tab with filtering and numbers | <kbd>Alt</kbd>+<kbd>Tab</kbd> | `general.alt_tab`, `switcher.*` | `shell/views/switcher`, `core/search` |
| See the desktop | Button in the corner | click | island `show-desktop` | `shell/views/bar` |
| Virtual desktops | Dots or numbers; the shortcuts of Windows | click, wheel | `bar.desktops` | `platform/desks` |
| Stay out of the way of games | The shell steps aside | a game in front | `games.*` | `shell/app` |

## Finding and doing

| Need | What answers it | Trigger | Settings | Files |
|---|---|---|---|---|
| Find an app, file or setting | Start and search | <kbd>Win</kbd>, <kbd>Ctrl</kbd>+<kbd>Esc</kbd> | `search.*`, `general.win_key`, `general.search_key` | `core/search`, `core/start`, `core/applist`, `core/habits`, `platform/files`, `shell/views/start` |
| Calculate | Sums and dates in search | typing | — | `core/calc`, `core/date` |
| Search the web | Chosen engine or own address, short words | typing | `search.engine`, `search.own` | `shell/search` |
| Uninstall an app | From the right click in Start | right click | — | `core/removal` |
| Open the tools of Windows | Menu on Start | <kbd>Win</kbd>+<kbd>X</kbd> | `tools.*` | `shell/views/menu` |

## Things you keep

| Need | What answers it | Trigger | Settings | Files |
|---|---|---|---|---|
| Get back something copied | Clipboard list, pinned items, encrypted on disk; the bin clears what the list shows | <kbd>Win</kbd>+<kbd>V</kbd> | `general.clips_key`, `feeds.clipboard`, `feeds.remember`, `feeds.forget_days`, `feeds.skip_secrets` | `core/stash`, `core/secrets`, `platform/clipboard`, `platform/vault`, `shell/clips` |
| Move files around | Drop on the pill, drag out again | drag | `home.stash` | `shell/drop`, `shell/take` |
| Use a screenshot | Card in the pill, draw on it | taking one | `alerts.shots` | `shell/clips`, `shell/views/clips` |
| Text or link out of a picture | Text recognition, QR code | menu in the list | — | `platform/ocr`, `core/qr` |
| Get a finished download | Waits in the pill | by itself | `alerts.downloads` | `core/downloads`, `platform/downloads` |
| Remember what to do | To-do list | home panel | `home.todo` | `core/store`, `shell/views/home` |

## Time

| Need | What answers it | Trigger | Settings | Files |
|---|---|---|---|---|
| Know the date and time | Clock, second calendar | always | `status.*`, `general.clock`, `general.week`, `general.calendar`, `general.second_calendar` | `core/calendars`, `shell/views/bar` |
| Know what comes next | Events from `.ics` addresses and own ones, reminder, join a call | pill, home panel | `feeds.calendars`, `home.calendar`, `home.remind_minutes` | `core/ics`, `core/quickadd` |
| Time something | Timer, stopwatch, focus and breaks | home panel, search | `home.timer`, `home.focus_minutes`, `home.break_minutes`, `home.timers`, `home.ring` | `shell/views/home` |
| See where the day went | Screen time island | click | island `screen-time` | `core/store`, `shell/views/widgets` |
| Know the weather | Weather and air quality | date island | `weather.*` | `core/feeds`, `platform/place` |

## Sound and music

| Need | What answers it | Trigger | Settings | Files |
|---|---|---|---|---|
| Control what plays | Pill, player, controls on previews, lyrics | hover, click | `home.media`, `home.new_songs`, `pill.music`, `pill.player`, `pill.lyrics`, `look.album_colour` | `platform/media`, `core/lyrics` |
| Set the volume | Wheel over the pill (a line, or a ring in a small pill), volume per app, output | wheel, <kbd>Win</kbd>+<kbd>Ctrl</kbd>+<kbd>V</kbd> | `general.media_keys`, `quick.chime`, `bar.wheel` | `platform/audio`, `core/bubble`, `core/wheel` |
| Know who is listening or watching | Microphone, camera, shared screen | by itself | `alerts.quiet_shared` | `platform/privacy` |

## Telling and not disturbing

| Need | What answers it | Trigger | Settings | Files |
|---|---|---|---|---|
| Read notifications | Pill, card in a corner, home panel | <kbd>Win</kbd>+<kbd>N</kbd> | `alerts.*`, `home.notifications` | `platform/notify`, `core/toast`, `core/banner`, `shell/views/note` |
| Copy a login code | Offered in the pill | by itself | `alerts.codes` | `core/codes` |
| Be left alone | Do not disturb, quiet apps, focus | quick tile, right click | `alerts.do_not_disturb`, `alerts.muted`, `alerts.no_flash` | `core/hush` |
| Know when an agent needs you | T3 Code, Copilot, OpenCode sessions | by itself | `alerts.agents`, `alerts.copilot`, `alerts.opencode` | `core/agents`, `core/copilot`, `platform/agents`, `platform/copilot`, `platform/opencode` |

## The computer

| Need | What answers it | Trigger | Settings | Files |
|---|---|---|---|---|
| Switch common things | Quick settings tiles: network, Bluetooth, sound, power, VPN, quiet, focus, theme, screenshot, colour picker, night light, dark mode, airplane, hotspot, battery saver, microphones, cast, project, accessibility | <kbd>Win</kbd>+<kbd>A</kbd> | `quick.tiles`, `quick.percent` | `platform/net`, `platform/vpn`, `platform/hotspot`, `platform/night`, `platform/power`, `platform/headset`, `core/night`, `shell/views/quick`, `shell/pick` |
| Eject a drive | Line in quick settings | plugging in | `quick.drives` | `platform/drives` |
| Reach other programs' tray icons | Quick settings, pinned on the bar (several of one program, too), arrow | <kbd>Win</kbd>+<kbd>B</kbd> | `bar.tray_*`, `bar.by_tray` | `platform/tray`, `core/tray_menu` |
| Watch the load | Memory, processor, graphics, disk, network islands | click | `bar.meters`, `bar.disk`, `bar.drive`, `bar.gpu`, `bar.card`, `bar.adapter`, `bar.bits` | `platform/stats`, `platform/gpu`, `platform/counters`, `core/stats`, `core/gpu`, `core/flow` |
| Change the keyboard language | Island by the status | click, wheel | `status.keyboard`, `status.keyboard_pill` | `platform/keyboard`, `core/keyboard` |

## Outside the computer

| Need | What answers it | Trigger | Settings | Files |
|---|---|---|---|---|
| Watch AI plan limits | Island and panel; own file or address | click | `ai.*` | `core/usage`, `platform/ask`, `shell/ask`, `shell/views/marks`, `shell/install` (status line) |
| See GitHub activity | Island | click | `feeds.github` | `core/feeds`, `shell/views/widgets` |

## Looks and place

| Need | What answers it | Trigger | Settings | Files |
|---|---|---|---|---|
| Choose where things are | Four edges, order, left and right ends, per screen | drag, settings | `bar.edge`, `bar.order`, `bar.left`, `bar.right`, `bar.screens`, `bar.all_screens`, `bar.locked` | `core/layout`, `shell/layout` |
| Get more of the screen | Hiding bar, reserved room, floating panels | pointer at the edge | `bar.hide`, `bar.reserve_space`, `bar.floating_panels`, `bar.distance` | `shell/overlay`, `shell/input` |
| Make it look and move the way you like | Theme, glass, colours from the wallpaper, motion | settings | `look.*`, `bar.backing`, `bar.magnify`, `bar.icon_size` | `shapes`, `motion`, `compose` |
| Change the wallpaper | Island and panel | click | island `wallpaper` | `platform/wallpaper`, `shell/views/widgets` |
| Read it in your language | 40 languages, right to left | — | `general.language` | `core/i18n`, `core/lang` |

## The program itself

| Need | What answers it | Trigger | Settings | Files |
|---|---|---|---|---|
| Never lose the taskbar | Saved state and a guard process | by itself, `--restore` | `general.replace_taskbar` | `platform/taskbar`, `shell/guard` |
| Install and remove | A window that copies to programs, updates an older copy, or removes it | the downloaded file, settings, `--install`, `--uninstall` | — | `core/setup`, `shell/setup`, `shell/views/setup`, `shell/site`, `shell/install` |
| Stay up to date | Releases of this repository | pill, About | `general.updates` | `core/release`, `shell/update` |
| Set it up | Welcome, settings, search in settings, a file for another PC | first run | `general.welcomed` | `shell/views/welcome`, `shell/views/settings` |

## Files it keeps

In `%LOCALAPPDATA%\Ailune`: `config.toml`, `taskbar.txt`, `update.json`, `timer.json`, `claude.json`, `claude-line.txt`,
`todos.json`, `events.json`, `screen.json`, `crash.txt`, and the folders `calendars` and `stash`. A new feature must not reuse
one of these names for something else.
