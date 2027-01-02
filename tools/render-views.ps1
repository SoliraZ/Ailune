<#
.SYNOPSIS
Draws every view into pictures with `ailune --render`, to compare them before and after a change to the interface.

.DESCRIPTION
Nothing is shown on the screen and nothing is installed. One folder for each variant is written under OutDir:
sombre (dark), clair (light), de (dark, German) and ar (dark, Arabic, right to left). The texts that were cut are
listed in OutDir\cut-texts.txt. The pictures show icons and wallpapers of this computer: keep them out of the repository.

.EXAMPLE
powershell -ExecutionPolicy Bypass -File tools\render-views.ps1 -OutDir C:\Temp\before

.EXAMPLE
powershell -ExecutionPolicy Bypass -File tools\render-views.ps1 -OutDir C:\Temp\after -Views home,menu-bar -Variants sombre,ar

.EXAMPLE
powershell -ExecutionPolicy Bypass -File tools\render-views.ps1 -OutDir C:\Temp\blue -Wall C:\Windows\Web\Wallpaper\Windows\img19.jpg
#>
param(
    [Parameter(Mandatory)][string]$OutDir,
    # A program that is already built. Without it, the debug build is made and used.
    [string]$Exe,
    # Only these views. Without it, all of them.
    [string[]]$Views,
    [string[]]$Variants = @('sombre', 'clair', 'de', 'ar'),
    # A picture to stand behind every view, whose colours the views then take.
    [string]$Wall
)
$ErrorActionPreference = 'Stop'
$behind = if ($Wall) { "wall=$((Resolve-Path -LiteralPath $Wall).Path)" }

$settings = [ordered]@{ sombre = @(); clair = @('light'); de = @('de'); ar = @('ar') }

# The names that `pick` in crates/shell/src/render.rs knows. A new view has to be added here.
$pages = 'general look bar islands apps home quick search alerts keys ai feeds privacy about'
$islands = 'status pill apps memory cpu gpu disk network ai github screentime wallpaper desktops showdesktop'
# The other islands open no widget: theirs would be an empty sheet. The tray has its own views, the island alone is empty.
$widgets = 'memory cpu gpu disk network ai github screentime wallpaper'
$pills = 'music music-line music-lyrics music-keys music-long music-short volume louder keyboard caps output light ' +
    'greeting date weather words dot stopwatch timer call next over soon toast download agent agents agent-copilot code'
$menus = 'recent sender tray limits engine system letters start language calendar calendars fonts screens power bar ' +
    'date keyboard drive adapter card bin rest desktops program end reset uninstall'
$others = 'bar bar-squares bar-no-start bar-apart bar-titles bar-lines bar-progress bar-strip bar-windows ' +
    'bar-windows-strip bar-airplane bar-charging bar-saver bar-low bar-quiet tray-bar tray-arrow ' +
    'home player player-lyrics lyrics calendar month notes notes-many notes-open newer ' +
    'start start-small start-large start-list start-folders start-folder start-rename start-new-folder start-insert search ' +
    'code update updating updated stuck about licences find search-settings settings-town settings-pill settings-bar-screen ' +
    'clips clips-large clips-picture clips-pictures clips-search clips-empty shot pill-shot ' +
    'switcher windows media-preview media-paused carried ' +
    'quick quick-drives quick-all tray-quick tray-pins mixer mixer-empty wifi wifi-refreshing wifi-password wifi-forget ' +
    'wifi-joining bluetooth bluetooth-asked vpn vpn-asked vpn-none sound power weather weather-day ' +
    'menu note note-over tip tip-status welcome0 welcome1 welcome2 ' +
    'setup-welcome setup-update setup-same setup-newer setup-installing setup-ready setup-open setup-full setup-held setup-unfinished ' +
    'setup-remove setup-remove-all setup-removing setup-removed setup-removed-all setup-removed-left setup-not-removed setup-not-removed-open setup-not-removed-taskbar'

# File name = view and options.
$all = [ordered]@{}
foreach ($name in -split $others) { $all[$name] = @($name) }
foreach ($name in -split $pages) {
    $all["settings-$name"] = @("settings-$name")
    # Further down the same page. A picture that shows nothing new is dropped.
    foreach ($n in 1..6) { $all["settings-$name-scroll$n"] = @("settings-$name", "scroll=$($n * 500)") }
}
foreach ($name in -split $islands) { $all["island-$name"] = @("island-$name") }
foreach ($name in -split $widgets) { $all["widget-$name"] = @("widget-$name") }
foreach ($name in -split $pills) { $all["pill-$name"] = @("pill-$name") }
foreach ($name in -split $menus) { $all["menu-$name"] = @("menu-$name") }
# The same views under other conditions.
$all['quick-contrast'] = @('quick', 'contrast')
$all['settings-bar-contrast'] = @('settings-bar', 'contrast')
$all['setup-welcome-contrast'] = @('setup-welcome', 'contrast')
$all['setup-remove-all-contrast'] = @('setup-remove-all', 'contrast')
# The glass of a small pill has to stay where it is while a ring shows on it.
foreach ($name in 'rest', 'volume', 'light') {
    foreach ($rest in 'dot', 'greeting') {
        $all["bar-$name-$rest"] = @("bar-$name", "set=pill.at_rest=`"$rest`"")
        $all["bar-$name-$rest-at-top"] = @("bar-$name", "set=pill.at_rest=`"$rest`"", 'set=bar.edge="top"')
    }
}
foreach ($edge in 'top', 'left', 'right') {
    $all["bar-at-$edge"] = @('bar', "set=bar.edge=`"$edge`"")
    $all["home-at-$edge"] = @('bar', 'open=home', "set=bar.edge=`"$edge`"")
}

# `-File` hands a list over as one text with commas.
$Variants = @($Variants -split ',' | Where-Object { $_ })
$Views = @($Views -split ',' | Where-Object { $_ })
$unknown = @($Variants | Where-Object { -not $settings.Contains($_) }) + @($Views | Where-Object { -not $all.Contains($_) })
if ($unknown) { throw "unknown view or variant: $($unknown -join ', ')" }
if (-not $Views) { $Views = @($all.Keys) }

$repository = Split-Path $PSScriptRoot -Parent
$OutDir = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($OutDir)
$OutDir = [IO.Path]::GetFullPath($OutDir).TrimEnd('\')
if ("$OutDir\".StartsWith("$repository\", [StringComparison]::OrdinalIgnoreCase)) { throw 'OutDir has to be outside the repository' }

if (-not $Exe) {
    Push-Location $repository
    try { cargo build -p smooth-shell --locked; if ($LASTEXITCODE) { throw 'the build failed' } }
    finally { Pop-Location }
    # Cargo was run from the repository: a relative folder starts there.
    $target = if (-not $env:CARGO_TARGET_DIR) { Join-Path $repository 'target' }
        elseif ([IO.Path]::IsPathRooted($env:CARGO_TARGET_DIR)) { $env:CARGO_TARGET_DIR }
        else { Join-Path $repository $env:CARGO_TARGET_DIR }
    $Exe = Join-Path $target 'debug\ailune.exe'
}
$Exe = (Resolve-Path -LiteralPath $Exe).Path

$cut = @()
$failed = @()
# What the program writes beside the picture is read below, and is not an error of this script.
$ErrorActionPreference = 'Continue'
[Console]::OutputEncoding = [Text.Encoding]::UTF8
foreach ($variant in $Variants) {
    $folder = Join-Path $OutDir $variant
    New-Item -ItemType Directory -Force $folder -ErrorAction Stop | Out-Null
    foreach ($file in $Views) {
        $view, $options = $all[$file]
        $picture = Join-Path $folder "$file.png"
        if (Test-Path -LiteralPath $picture) { Remove-Item -LiteralPath $picture }
        # Quotes have to be escaped to reach the program. With one option it has to stay a list, or it is handed over letter by letter.
        $options = @(@($options) + $settings[$variant] + $behind | Where-Object { $_ } | ForEach-Object { $_ -replace '"', '\"' })
        $said = @(& $Exe --render $view $picture @options 2>&1 | ForEach-Object { "$_" })
        if ($LASTEXITCODE -or -not (Test-Path -LiteralPath $picture)) { $failed += "$variant/$file $($said -join ' ')" }
        else {
            $hash = (Get-FileHash -LiteralPath $picture).Hash
            if ($file -match '-scroll\d$' -and $hash -eq $above) { Remove-Item -LiteralPath $picture; continue }
            $above = $hash
            $cut += $said | Where-Object { $_ } | ForEach-Object { "$variant/$file $_" }
        }
    }
    Write-Host "$variant done: $(@(Get-ChildItem -LiteralPath $folder -Filter *.png).Count) pictures"
}
# Handed over as a value: an empty pipeline would leave the list of an earlier run in place.
Set-Content -LiteralPath (Join-Path $OutDir 'cut-texts.txt') -Value $cut -Encoding utf8

Write-Host "Written to $OutDir"
Write-Host "$($cut.Count) lines in cut-texts.txt"
if ($failed) {
    $failed | ForEach-Object { Write-Host "FAILED $_" }
    exit 1
}
