# Technical details

Keys, options and files, known limits and building. What Ailune does is listed by need in [FEATURES.md](FEATURES.md), and what it sees in
[PRIVACY.md](PRIVACY.md).

## Installing, updating and removing

Needs Windows 11, on x64 or ARM64. It is made on build 26300 and used on others. It is one native program written in Rust, drawn by the
compositor that Windows itself uses.

A window of Ailune asks what you want when you open the downloaded file. Nothing is installed until you click:

- **Install** copies Ailune to your programs, with a shortcut in Start and an entry in *Installed apps*, and opens it. It needs
  no administrator rights. It starts with Windows only if you switch that on.
- **Try without installing** starts it beside your Windows taskbar: nothing is hidden and no keys are taken.

**Updating:** when there is a new version, the pill says so, and *Update now* brings it. Opening a newer file you downloaded
offers the same. Nothing is updated without your click, and your settings are kept.

**Removing:** use *Installed apps* in Windows. A window of Ailune asks first. Your settings, notes and lists are kept unless you
choose *Delete everything*, and a folder you chose yourself with `AILUNE_HOME` is never deleted. Your Windows taskbar comes
back; if it cannot, nothing is removed.

## Keys

| Keys | |
|---|---|
| <kbd>Win</kbd> or <kbd>Ctrl</kbd>+<kbd>Esc</kbd> | Start and search; <kbd>→</kbd> at the end of what you typed reaches the buttons of the chosen result |
| <kbd>Win</kbd>+<kbd>1</kbd>…<kbd>9</kbd> | that app on the bar; with <kbd>Shift</kbd> a new window |
| <kbd>Win</kbd>+<kbd>A</kbd> | quick settings |
| <kbd>Win</kbd>+<kbd>X</kbd>, or a right click on Start | the tools of Windows, a terminal, and shutting down |
| <kbd>Win</kbd>+<kbd>N</kbd> | notifications in the home panel |
| <kbd>Win</kbd>+<kbd>Ctrl</kbd>+<kbd>V</kbd> | volume of each app, and where the sound goes |
| <kbd>Win</kbd>+<kbd>B</kbd> | focus the first notification-area icon in quick settings, or behind the arrow of the tray icons. Use the arrows to choose one and <kbd>Shift</kbd>+<kbd>F10</kbd> or the Menu key to open its menu |
| <kbd>Win</kbd>+<kbd>V</kbd> | what you copied; <kbd>Ctrl</kbd>+<kbd>Enter</kbd> copies it without pasting, <kbd>Ctrl</kbd>+<kbd>P</kbd> keeps it, <kbd>Ctrl</kbd>+<kbd>Tab</kbd> shows only pictures, texts or files |
| <kbd>Alt</kbd>+<kbd>Tab</kbd> | windows |
| wheel over the pill or the status | volume. *Settings → Bar → Mouse wheel over the bar* makes it switch virtual desktops instead, over every island |
| middle click on an app | new window by default. Turn on *Settings → Apps and windows → Middle-click to close an app* to close all its windows instead |
| drag a pinned app in Start | put it where you like; dropped on another app it makes a folder. <kbd>Ctrl</kbd> with an arrow does the same without a mouse |
| <kbd>Shift</kbd>+click on an app | new window |
| wheel over an app | goes through its windows or changes its volume, once *Settings → Apps and windows → Scrolling over an app* says so |
| click on an app with several windows | the next one. *Settings → Apps and windows → Several windows of an app* can show all of them instead, or give each an icon |
| drag a window's preview | move the window there, also to another screen; <kbd>Esc</kbd> puts it back |
| drop a file on an app | the app opens it. Wait instead, and its window comes forward, or its windows to choose from; over *Show desktop* the desktop does |
| drop a program or a shortcut between the apps | it is pinned there |
| right click | menu; <kbd>Shift</kbd>+right click on a notification-area icon to pin it, unpin it or end its program |
| <kbd>Shift</kbd>+*Restart* | restart into the recovery options of Windows |

Each of these can be handed back to Windows in the settings.

<details>
<summary>Tips: panels, several screens, missing windows, tray icons, messages shown twice</summary>

Turn on *Settings → Bar → Floating panels* to open Start, search, quick settings and other panels above the bar without moving its icons.
If the bar is at the top, panels open below it. Turn the switch off to let the islands expand again.

To show the bar on the main monitor alone, turn off *Settings → Bar → On every screen*. With a bar on every screen, *Open apps* below it chooses
whether each shows all open apps or only those with a window on that screen. With several monitors, *Settings for* at the top of the pages *Bar*
and *Islands* chooses one of them: whether it has a bar, when that hides, and which islands are left out there.

Turn on *Settings → Islands → Show desktop* for a button in the corner that works like <kbd>Win</kbd>+<kbd>D</kbd>.
Click it to show the desktop and click again to bring your windows back. Drag it along the bar to move it.

*Settings → Islands → Virtual desktops* shows them as dots or numbers. Click one to go there, or the one you are on for Task View. The wheel
goes to the next, and a right click opens a menu to add or close one.

If an open window is missing from the bar and Alt+Tab, look under *Settings → Apps and windows → Always show*. Apps that ask to be left out are listed
there, and so are overlays that let clicks through. Switch one on to see its windows.

To keep a notification-area icon on the bar, open quick settings and drag it there, or choose *Pin icons* beside *In the background*.
You can also use *Settings → Islands → Tray icons*, where icons you never need can be hidden. Pinned icons appear together while their
apps are running. Drag them to change their order or to take one off the bar, and the rim of the group to move it. When space runs out,
select the count to see the rest in quick settings. If a click on an app that only runs in the notification area starts a second one, choose
*Open by its tray icon* in its menu on the bar. Switch on *An arrow for the other tray icons* there to open all that are not pinned
in a small panel at the bar instead.

If a message shows twice, as a banner of Windows and in the pill, choose one of them under *Settings → Notifications*. To keep the pill,
switch on *Hide the banners of Windows*. To keep the banners, set *Show new ones* to *Off*. If you turn off the banners of an app in Windows itself,
leave its notifications in the notification center on: Ailune reads them there.

A right click on a message, in the pill or in the home panel, keeps its app quiet from then on. If it only said that a window or an icon flashes, that
alone can be ignored. *Settings → Notifications* lists both.

</details>

## Your taskbar always comes back

Replacing a part of the system is only acceptable if it can never leave you without one.

- What the taskbar was like is written down **before** it is hidden.
- A second, tiny process waits for the first. When Ailune quits, crashes or is killed, even together with its process tree, that one
  puts the taskbar back. After a crash it also starts Ailune again, unless it had been running for less than a minute, or after three crashes close together.
- No system file is touched, nothing is injected into other programs, no administrator rights are needed.
- If all else fails, open PowerShell (<kbd>Win</kbd>+<kbd>R</kbd>, or <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>Esc</kbd> and *Run new task*, then type
  `powershell`) and run `& "$env:LOCALAPPDATA\Programs\Ailune\ailune.exe" --restore`.

## Options and files

```
ailune.exe              the installed copy starts; any other copy offers to install it
ailune.exe --run        starts a copy that is not installed, without installing it
ailune.exe --try        beside the Windows taskbar, no keys taken
ailune.exe --quit       ends the running copy
ailune.exe --restore    brings the Windows taskbar back
ailune.exe --install    installs this copy
ailune.exe --uninstall  asks, then removes the installed copy and what it added elsewhere
```

The installed copy is in `%LOCALAPPDATA%\Programs\Ailune`. Settings, to-dos and the rest live in `%LOCALAPPDATA%\Ailune`; `config.toml` can be edited by hand, and a change counts as soon
as the file is saved. *Settings → Privacy* writes the settings into a file for another PC, and reads them from one.

## Checking a download

**If Microsoft Defender calls it a trojan**, first check that your file is the published one. In PowerShell, this should print the sum
that the [release page](https://github.com/SoliraZ/Ailune/releases) shows next to the file:

```
(Get-FileHash .\ailune.exe -Algorithm SHA256).Hash
```

If it differs, do not run the file. If it is the same, you have the published file, and Microsoft can look at it again: send it as
a [suspected false alarm](https://www.microsoft.com/wdsi/filesubmission), with the name Defender gave. Names that end in `!ml` come from
machine learning and not from a known virus, but only Microsoft can take the detection back. Please leave Defender switched on.

Each release also carries a proof that GitHub built it from the source of its tag:
`gh attestation verify ailune.exe -R SoliraZ/Ailune`.

## Several accounts of Claude Code

If you keep them apart with `CLAUDE_CONFIG_DIR`, each account shows up on its own, named after its folder: `.claude-work` is *Claude work*.
Ailune connects one folder by itself. For the others, copy the `statusLine` part of that `settings.json` into theirs. Claude Code inside
WSL can use the same command, with the path of Linux and `WSLENV=CLAUDE_CONFIG_DIR` in front of it.

## Limits from anywhere

*Settings → AI limits → Something else* takes the path of a JSON file or an `https://` address. Whatever can write this
can put a limit on the bar:

```json
{
  "name": "Budget",
  "windows": [{ "label": "Tokens", "used": 40, "of": 200, "resets_at": "2027-02-01", "minutes": 43200 }]
}
```

`used` is a percentage unless there is an `of`. `resets_at` is a date or Unix seconds, `minutes` is how long the limit runs; both
may be left out. For several accounts, give a list of these, or `{"accounts": [...]}`. The file is read again as soon as it changes, an address every five minutes.

Where you pay by use there is no share, only what is left. Give that instead, or next to the windows:

```json
[
  { "name": "API", "balance": 12.40, "currency": "USD" },
  { "name": "Work", "maker": "Claude", "windows": [{ "label": "Spending", "used": 250, "of": 1000, "currency": "USD" }] }
]
```

`currency` is a code of three letters, or a word such as `credits`. `maker` names the service an account belongs to, so that accounts of one
service stand together. What [DeepSeek](https://api-docs.deepseek.com/api/get-user-balance/) and
[OpenRouter](https://openrouter.ai/docs/api/api-reference/credits/get-remaining-credits) answer to a question for the balance is understood as
it is: a script that asks them every now and then and saves the answer is enough. The key stays with that script; Ailune has no place for one,
and it does not belong into an address either. What `agy usage --json` of Antigravity prints is understood in the same way. Ailune does not start
that one, because Google does not want other programs to.

## Known limits

- Do not run Smooth and Ailune at the same time. If Smooth is started after Ailune and closed last, the Windows taskbar is left
  hiding itself. To change that back, open the settings of Windows, then *Personalization*, *Taskbar*, *Taskbar behaviors*, and
  switch off *Automatically hide the taskbar*.
- Virtual desktops and Win+Tab stay with Windows. The island for them presses its shortcuts, which does nothing while a program that runs as
  administrator is in front.
- Night light has no public interface. Its tile switches it as long as Windows writes it down the way it does today, and
  otherwise opens the page Windows has for it. Casting has none either, so that tile always opens the page.
- While a program that runs as administrator is in front, Windows keeps its keys from normal programs, and some games do the same. The Start
  menu of Windows may be seen there for a moment before the one of Ailune takes its place, and Alt+Tab is the one of Windows.
- Some parts have only been tested with made-up data, because the computer they were written on does not have the hardware:
  battery, laptop brightness, joining a Wi-Fi network.
- Touch screens have been tried on one computer only. Not tried at all: input method editors, games in exclusive full screen.

## Building and changing it

To build it, get [Rust](https://rustup.rs) and the Visual C++ build tools of Visual Studio, and run `cargo build --release`; the
program is then `target\release\ailune.exe`. Start it with `--try` while you work on it.

| | |
|---|---|
| [`crates/motion`](../crates/motion) | springs that can be interrupted at any moment |
| [`crates/shapes`](../crates/shapes) | colours, palettes from a wallpaper, rectangles |
| [`crates/compose`](../crates/compose) | glass, shadows, text and springs on the Windows compositor |
| [`crates/core`](../crates/core) | everything decided without asking Windows; fully unit-tested |
| [`crates/platform`](../crates/platform) | windows, sound, media, notifications, network, taskbar |
| [`crates/shell`](../crates/shell) | the program |

[docs/DESIGN.md](DESIGN.md) explains how it works and why. [CONTRIBUTING.md](../CONTRIBUTING.md) says how to change it. A better word or another language is
[a small change](../CONTRIBUTING.md#languages).
