<p align="center">
  <!-- No space in "prefers-color-scheme:dark" below: GitHub would replace the whole condition, and drop the one on motion. -->
  <picture>
    <source media="(prefers-color-scheme:dark) and (prefers-reduced-motion: reduce)" srcset="docs/images/banner-dark-still.webp">
    <source media="(prefers-reduced-motion: reduce)" srcset="docs/images/banner-light-still.webp">
    <source media="(prefers-color-scheme: dark)" srcset="docs/images/banner-dark.webp">
    <img src="docs/images/banner-light.webp" width="830" alt="Ailune. A new bar for Windows 11, in the colours of your wallpaper.">
  </picture>
</p>

<h3 align="center">A shell for Windows 11: a floating bar of glass islands, and one pill that grows into whatever you need.</h3>

<p align="center">
  <a href="https://github.com/SoliraZ/Ailune/releases"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/images/download-dark.svg"><img src="docs/images/download-light.svg" height="46" alt="Download"></picture></a>
  <a href="CHANGELOG-AILUNE.md"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/images/new-dark.svg"><img src="docs/images/new-light.svg" height="46" alt="What is new"></picture></a>
  <a href="https://github.com/SoliraZ/Ailune/issues"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/images/report-dark.svg"><img src="docs/images/report-light.svg" height="46" alt="Report a problem"></picture></a>
</p>

> [!NOTE]
> **State: 0.1, early.** This is the first version. Not every screen has the design of Ailune yet, and some parts have only been tried with made-up data. See [Known limits](docs/TECHNICAL.md#known-limits).

## What it does

Ailune takes the place of the taskbar, the Start menu, Alt+Tab and the quick settings. It is one native program written in Rust. No browser engine, no background service, no account.

### Colours from your wallpaper

Change your wallpaper, and the glass and the accent follow.

<picture>
  <source media="(prefers-reduced-motion: reduce)" srcset="docs/images/colours-still.webp">
  <img src="docs/images/colours.webp" width="830" alt="The same quick settings over three wallpapers: orange on a colourful one, blue on a misty one, light blue at night.">
</picture>

### Quick settings in one panel

Wi-Fi, Bluetooth, sound, power and brightness. An arrow opens the details.

<picture>
  <source media="(prefers-reduced-motion: reduce)" srcset="docs/images/quick-settings-still.webp">
  <img src="docs/images/quick-settings.webp" width="830" alt="The quick settings, with Wi-Fi, Bluetooth, sound, power and brightness, and their Bluetooth page with five devices.">
</picture>

### Try it before you install it

A window asks what you want, and nothing is installed until you click. Trying leaves your Windows taskbar in place.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/install-dark.webp">
  <img src="docs/images/install-light.webp" width="830" alt="The installation window, with two buttons: Try without installing, and Install.">
</picture>

### Dark and light

| Dark | Light |
|---|---|
| <img src="docs/images/theme-dark.webp" alt="The calendar in the dark theme."> | <img src="docs/images/theme-light.webp" alt="The calendar in the light theme."> |

<sub>The bar, panels and windows in these pictures are drawn by Ailune itself, with made-up data.</sub>

### And also

- **The bar** sits on any edge of every screen, and can hide by itself.
- **The pill** opens into music, timers, calendar, to-dos, notifications and what you copied.
- **Search** for apps, files, sums and the web, **Alt+Tab** with live windows, **screenshots** ready to paste or drag out, and your **AI plan limits** on the bar.
- **Keyboard control**, screen readers and contrast themes.
- **40 languages**, right to left included.

[Everything it does](docs/FEATURES.md), with the shortcuts and the settings.

## Installing

Needs Windows 11, on x64 or ARM64. No administrator rights.

| 1. Download | 2. Open | 3. Choose |
|---|---|---|
| Take `ailune.exe` from the [releases page](https://github.com/SoliraZ/Ailune/releases), or `ailune-arm64.exe` for a PC with an ARM processor. | Double-click the file. If Windows says that it protected your PC, choose *More info*, then *Run anyway*. | **Install**, or **Try without installing**. Your settings are kept when you update. |

> [!IMPORTANT]
> The file is not signed, so Windows may warn you the first time. Run it only if it comes from the releases page above. [How to check your download](docs/TECHNICAL.md#checking-a-download).

**Removing:** use *Installed apps* in Windows. Your Windows taskbar comes back, and your settings are kept unless you choose *Delete everything*. [More on updating and removing](docs/TECHNICAL.md#installing-updating-and-removing).

### If your Windows taskbar is missing

Ailune puts the taskbar back when it quits, crashes or is killed. If all else fails, open PowerShell (<kbd>Win</kbd>+<kbd>R</kbd>, or
<kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>Esc</kbd> and *Run new task*, then type `powershell`) and run:

```
& "$env:LOCALAPPDATA\Programs\Ailune\ailune.exe" --restore
```

> [!WARNING]
> **Do not run Smooth and Ailune at the same time.** Ailune installs beside Smooth and keeps its own settings, but if Smooth is started
> after Ailune and closed last, the Windows taskbar is left hiding itself. To change that back, open the settings of Windows, then
> *Personalization*, *Taskbar*, *Taskbar behaviors*, and switch off *Automatically hide the taskbar*.

## Privacy

There is no telemetry and no account. One thing is on from the start, and can be switched off under *Settings → About*: a few times a day Ailune asks GitHub whether there is a new version. Everything else talks to the network only once you switch it on.

A program in the place of the taskbar sees more than most. [What it sees, and where each thing goes](docs/PRIVACY.md).

## More

- [Everything it does](docs/FEATURES.md): features, shortcuts, settings
- [Technical details](docs/TECHNICAL.md): keys, options and files, known limits, building
- [How it works, and why](docs/DESIGN.md)
- [Contributing](CONTRIBUTING.md)

## Licence and credit

**Ailune is a modified version of [Smooth](https://github.com/fursonek/smooth)**, changed since December 2026. It starts from
Smooth 0.7.2 and goes its own way, mostly in how it looks.

The program is free software under the [GNU GPL, version 3](LICENSE). `motion`, `shapes` and `compose` can be used in anything, under
MIT or Apache 2.0. Weather data by [Open-Meteo](https://open-meteo.com), CC BY 4.0. The signs of quick settings and of the bar
are [Phosphor Icons](https://phosphoricons.com), copyright (c) 2023 Phosphor Icons, under the
[MIT licence](crates/shell/res/phosphor/LICENSE).

Ailune is made from Smooth by the Smooth contributors, under the same licences; their copyright stays theirs. The source of every
release is the one of its tag in this repository.

Ailune is an independent project: not affiliated with or endorsed by the authors of Smooth, nor by Microsoft. Windows is a
trademark of Microsoft.

The licences of everything in the program are in [one file](crates/shell/res/NOTICES.txt), which the program shows under
*Settings → About* and each release carries as `ailune-licenses.txt`.
