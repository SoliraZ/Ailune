# Changes in Ailune

What is under a version here becomes the text of its release, and what the program shows before it updates. So it is written for
those who use Ailune: what they will notice, in plain words. What came before Ailune is in [CHANGELOG.md](CHANGELOG.md), the list of
Smooth.

## 0.1.0

The first version of Ailune, made from Smooth 0.7.2.

### New

- The program has its own name, its own settings and its own place among your programs, so it can be installed beside Smooth.
- It updates from the releases of Ailune only.
- Opening the file you downloaded no longer replaces your taskbar at once. A window offers to install Ailune, or to try it beside the
  taskbar. It says so when the same version is there already, or a newer one, and what went wrong if it cannot be installed.
- Removing Ailune has a window too. Your settings, notes and lists are kept unless you choose to delete everything, and the Windows
  taskbar comes back in any case.
- *Settings → About* shows the licences of the program and of everything it is made from, and where to find its source code.
  Each release also carries them as a file, `ailune-licenses.txt`.
- Removing Ailune does not break the status line of Claude Code when you connected Smooth to it afterwards: Smooth gets the line
  you had before back.
- Text, cards, bars and error messages have the colours of the Ailune design.
- Panels and islands take their colours from the wallpaper, each screen from its own, and follow it when it changes. A wallpaper with little or no
  colour gets a dark grey or off-white look.
- What is switched on takes a second colour of the wallpaper when it has one that stands out, such as orange on a purple panel. With a
  wallpaper of one colour it takes that one. A colour you choose yourself, or that of an album cover, still comes first.
- Panels are glass that lets some of what is behind them show, blurred. The tint setting goes from half see-through to nearly
  opaque. In the light theme, very dark colours behind the glass are toned down so that text stays readable, and so are very
  bright ones in the dark with the tint set thinner than usual. The plain background, and panels while Windows saves energy or has transparency off, are nearly opaque.
- What is chosen is cream in the dark and plum in the light.
- What lights up under the pointer, and the frame of the keyboard, have the shape of what you see: the pill without its name.
- Quick settings and the bar have new icons, rounder, filled when something is on. The battery on the bar shows how full it is
  like the one in quick settings, with a bolt while charging and a leaf while saving power.
- In the light theme, an orange or yellow accent fills buttons and tiles with a bright orange and dark writing, with a thin darker
  edge, instead of turning brown.
- Small grey text, accents and warnings are easier to read, in particular in the light theme.
- Softer shadows, and hardly any line around the glass.
- The bar is lower: its islands and the pill at rest are 36 pixels high, and maximised windows get the room.
- On a new installation, app icons on the bar are 18 pixels and closer together. An existing settings file keeps its icon size, 26 if you never changed it; the slider in Settings changes it.
- The Start button has the sign of Ailune, a wing. Squares, your own picture or no button are still there to choose.
- The program has its own icon, three blades of a wing, in place of the letter.
- Numbers on app icons are cream in the dark and plum in the light instead of red.
- Quick settings are redrawn. Wi-Fi, Bluetooth, sound and power have a round sign that turns into a square in the accent when on.
  Brightness and volume are tall bars with their name and percentage. Small tiles have their name below: switches as pills, then
  those that only open something as plain signs. The last row shows the battery, who listens, lock, settings and power. The pages
  behind the tiles and the volume mixer look the same way, a low battery or a failed network carries a red triangle, and a screen
  too low for one column gets two.
- The tiles for dark mode say what they change: "Ailune dark" or "Ailune light" for Ailune alone, "Windows dark" for Windows and the apps.
- On a new installation the bars show their percentage. An existing settings file keeps what it had.

### Repaired, with Smooth 0.7.2

Ailune has all the repairs of that version, more than 160. Those you are most likely to notice:

- A bar at rest no longer keeps the processor busy because of animations that never ended.
- A window chosen on the bar or in Alt+Tab comes to the front, and clicking an app goes through all of its windows.
- Windows and icons that were missing on the bar are found, and the bar stays on the desktop with a full-screen window behind it.
- Maximised windows leave no gap for the hidden taskbar of Windows, nor next to a bar that is right at the edge of the screen.
- The bar waits for the graphics when Windows starts, and comes back after the graphics card was reset.
- Turning the volume over a small pill shows a ring, and the islands beside it stay where they are.
- Volume, brightness, VPNs, Wi-Fi, airplane mode and headsets are right in more cases.
- Reminders come on time, and a notification stays while you point at it.
- Passwords in addresses and private keys are kept out of the clipboard list. The bin under Win+V only clears what the list shows.
- The calculator and the words for timers and appointments make fewer mistakes, in several languages.
- If an update fails, the version you had is put back.
