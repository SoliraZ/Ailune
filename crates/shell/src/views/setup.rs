//! The screens that install and remove the program. They belong to a window of their own, and are all the same size.
use crate::signs;
use crate::state::*;
use crate::ui::*;
use smooth_compose::{Align, Blend, TextStyle};
use smooth_core::color::{rgb, Color};
use smooth_core::i18n::{pair, together, tr};
use smooth_core::release::Version;
use smooth_core::setup::{Data, Do, Step, Trouble};
use smooth_core::{rect, Rect, APP};

pub const SIZE: (f32, f32) = (520.0, 452.0);
pub const ROUND: f32 = 34.0;
const SIDE: f32 = 30.0;
const BOTTOM: f32 = 24.0;
/// Between two buttons.
const GAP: f32 = 8.0;
const BUTTON: f32 = 44.0;

fn named(text: &str) -> String {
    text.replace("{}", APP)
}
/// What a screen is about.
pub fn title(s: &Step) -> String {
    match s {
        Step::Welcome => APP.into(),
        Step::Update(_) => tr("Update Smooth").into(),
        Step::Same => tr("Smooth is already installed").into(),
        Step::Newer(_) => tr("A newer version is installed").into(),
        Step::Installing => tr("Installing…").into(),
        Step::Ready => tr("Smooth is installed").into(),
        Step::InstallFailed(Trouble::Open) | Step::RemoveFailed(Trouble::Open) => tr("Smooth is still open").into(),
        Step::InstallFailed(Trouble::Copy { .. }) => tr("The file could not be copied").into(),
        Step::InstallFailed(_) => tr("Smooth could not be installed").into(),
        Step::Confirm { .. } => named(tr("Uninstall {}?")),
        Step::Removing => tr("Uninstalling…").into(),
        Step::Removed(_) => tr("Smooth was removed").into(),
        Step::RemoveFailed(_) => tr("Smooth could not be removed").into(),
    }
}
/// What is said under that.
fn sentence(s: &Step) -> String {
    match s {
        Step::Welcome => tr("A new bar for Windows 11, in the colours of your wallpaper.").into(),
        Step::Update(_) => tr("Your settings, notes and lists do not change.").into(),
        Step::Same => tr("Version {} is on this PC. Open it, or install it again.").replace("{}", &together(Version::own().to_string())),
        Step::Newer(_) => tr("Going back to an older version can lose some of your settings.").into(),
        Step::Installing => tr("A few seconds, nothing to do.").into(),
        Step::Ready => tr("It opens right away.").into(),
        Step::InstallFailed(t) | Step::RemoveFailed(t) => match t {
            Trouble::Open => tr("Quit Smooth, then try again."),
            Trouble::Taskbar => tr("The Windows taskbar is not back yet. Wait a moment, then try again."),
            Trouble::Copy { full: true, .. } => tr("Free some space on the disk, then try again."),
            _ => tr("Close whatever may be holding the file, then try again."),
        }
        .into(),
        Step::Confirm { .. } => tr("The program, its shortcut and its automatic start are removed. Your Windows taskbar comes back.").into(),
        Step::Removing => tr("Your Windows taskbar comes back.").into(),
        Step::Removed(_) => tr("Your Windows taskbar is back.").into(),
    }
}
/// What became of the data, and the folder it is still in.
fn kept(d: &Data) -> (&'static str, Option<&str>) {
    match d {
        Data::Kept => (tr("Your settings, notes and lists are kept on this PC."), None),
        Data::Deleted => (tr("Your settings, notes and lists have been deleted."), None),
        Data::Left(folder) => (tr("Some of your settings, notes and lists could not be deleted:"), Some(folder)),
    }
}
/// The two lines of the box that says what went wrong.
fn wrong(s: &Step) -> Option<(String, String)> {
    let (t, unfinished) = match s {
        Step::InstallFailed(t) => (t, tr("The installation did not finish")),
        Step::RemoveFailed(t) => (t, tr("The uninstallation did not finish")),
        _ => return None,
    };
    Some(match t {
        Trouble::Open if matches!(s, Step::InstallFailed(_)) => (tr("The installation has not started").into(), tr("Nothing was changed on this PC.").into()),
        Trouble::Open | Trouble::Taskbar => (unfinished.into(), tr("Nothing was changed on this PC.").into()),
        Trouble::Copy { why, file, .. } => (why.clone(), short(file)),
        Trouble::Other { why, file } => (unfinished.into(), pair(why, short(file))),
    })
}
/// A path from the folder of the user on, which says enough and fits better.
fn short(path: &str) -> String {
    let home = std::env::var("USERPROFILE").unwrap_or_default();
    path.strip_prefix(&home).filter(|_| !home.is_empty()).unwrap_or(path).trim_start_matches('\\').to_string()
}
/// All that a screen says, for those who hear it or see it in a plain window.
pub fn said(s: &Step) -> String {
    let mut all = vec![title(s), sentence(s)];
    match s {
        Step::Update(was) | Step::Newer(was) => all.push(format!("{} → {}", together(was.to_string()), together(Version::own().to_string()))),
        Step::Removed(d) => {
            let (text, folder) = kept(d);
            all.push(text.into());
            all.extend(folder.map(str::to_string));
        }
        _ => {}
    }
    all.extend(wrong(s).into_iter().flat_map(|(a, b)| [a, b]));
    all.join("\n")
}
/// What is written on a button.
pub fn label(s: &Step, d: Do) -> &'static str {
    match (d, s) {
        (Do::Install, Step::Update(_)) => tr("Update now"),
        (Do::Install, Step::Same) => tr("Reinstall"),
        (Do::Install, Step::Newer(_)) => tr("Install the older version"),
        (Do::Install, Step::InstallFailed(_)) | (Do::Remove, Step::RemoveFailed(_)) => tr("Try again"),
        (Do::Install, _) => tr("Install"),
        (Do::Try, _) => tr("Try without installing"),
        (Do::Open, _) => tr("Open"),
        (Do::Keep, _) => tr("Keep my settings, notes and lists"),
        (Do::DeleteAll, _) => tr("Delete everything"),
        (Do::Remove, Step::Confirm { all: true }) => tr("Uninstall and delete everything"),
        (Do::Remove, _) => tr("Uninstall"),
        (Do::Licence, _) => tr("GPL-3.0 licence"),
        (Do::Close, Step::Update(_) | Step::Confirm { .. }) => tr("Cancel"),
        (Do::Close, _) => tr("Close"),
    }
}

fn style(size: f32, weight: u16, color: Color, align: Align) -> TextStyle {
    TextStyle { size, weight, align, color, wrap: true }
}

pub fn draw(ui: &mut Ui, s: &Step) {
    let c = ui.c;
    if s.winged() && c.edge.is_none() {
        wing(ui);
    }
    if matches!(s, Step::Installing | Step::Ready | Step::Removing | Step::Removed(_)) {
        centred(ui, s);
    } else {
        // The buttons first: what they leave is for the rest. They come last for the keyboard, as they do on the page.
        let (row, foot) = buttons(ui, s);
        let mut a = ui.p.area().inset(SIDE, SIDE);
        a.h = foot - 12.0 - a.y;
        let size = if *s == Step::Welcome { 72.0 } else { 52.0 };
        logo(ui, rect(a.x, a.y, size, size));
        a.cut_top(size);
        let first = *s == Step::Welcome;
        // A long title goes on below itself.
        let (gap, size, line) = if first { (14.0, 36.0, 44.0) } else { (16.0, 25.0, 34.0) };
        a.cut_top(gap);
        let h = ui.p.lines(&title(s), a, style(size, 600, c.text, Align::Left), line);
        a.cut_top(h + 4.0);
        let narrow = Rect { w: if first { 350.0 } else { a.w }, ..a };
        let h = ui.p.lines(&sentence(s), narrow, style(14.5, 500, c.dim, Align::Left), 21.0);
        a.cut_top(h);
        match s {
            Step::Welcome => {
                a.cut_top(14.0);
                ui.p.lines(tr("Trying leaves your Windows taskbar in place. Once Smooth is installed, it comes back as soon as you quit."), a, style(12.5, 400, c.dim, Align::Left), 17.0);
            }
            Step::Update(was) | Step::Newer(was) => {
                a.cut_top(20.0);
                versions(ui, a, *was);
            }
            Step::Confirm { all } => {
                a.cut_top(16.0);
                for (on, d) in [(!all, Do::Keep), (*all, Do::DeleteAll)] {
                    let h = choice(ui, a, s, d, on);
                    a.cut_top(h + 6.0);
                }
            }
            _ => {
                a.cut_top(20.0);
                if let Some((head, sub)) = wrong(s) {
                    trouble(ui, a, &head, &sub);
                }
            }
        }
        for (r, d) in row {
            button(ui, r, s, d);
        }
    }
    if s.closes() {
        let r = rect(SIZE.0 - 14.0 - 36.0, 14.0, 36.0, 36.0);
        ui.plate(r, 18.0, c.card);
        ui.p.icon(g::CLOSE, r, 16.0, c.text);
        ui.spot(r, tr("Close"), 18.0, Act::Setup(Do::Close));
    }
}

fn centred(ui: &mut Ui, s: &Step) {
    let c = ui.c;
    let mut a = ui.p.area().inset(SIDE, 0.0);
    a.cut_top(104.0);
    logo(ui, a.cut_top(96.0).center(96.0, 96.0));
    a.cut_top(22.0);
    let h = ui.p.lines(&title(s), a, style(25.0, 600, c.text, Align::Center), 34.0);
    a.cut_top(h + 4.0);
    let words = style(14.5, 500, c.dim, Align::Center);
    let h = ui.p.lines(&sentence(s), a, words, 21.0);
    a.cut_top(h);
    match s {
        Step::Installing | Step::Removing => {
            a.cut_top(26.0);
            let r = a.cut_top(6.0).center(220.0, 6.0);
            ui.p.fill(r, 3.0, if c.edge.is_some() { c.track } else { c.raised });
            ui.out.passing = Some(r);
            let spot = ui.spot(r, &title(s), 3.0, Act::None);
            (spot.role, spot.glow, spot.value) = (Role::Progress, None, UNKNOWN);
        }
        Step::Ready => {
            a.cut_top(22.0);
            let r = a.cut_top(42.0).center(42.0, 42.0);
            ui.lit(r, 14.0);
            ui.p.icon(signs::solid(g::CHECK), r, 18.0, c.on_accent);
        }
        Step::Removed(d) => {
            let (text, folder) = kept(d);
            let h = ui.p.lines(text, a, words, 21.0);
            a.cut_top(h);
            if let Some(folder) = folder {
                ui.p.lines(folder, rect(a.x, a.y, a.w, 34.0), style(12.5, 400, c.dim, Align::Center), 17.0);
            }
            let w = ui.p.measure(label(s, Do::Close), 14.0, 600) + 60.0;
            button(ui, rect((SIZE.0 - w) / 2.0, SIZE.1 - BOTTOM - BUTTON, w, BUTTON), s, Do::Close);
        }
        _ => {}
    }
}

/// Where the buttons go, and where what belongs to them begins. With them, on the first screen, the version and the
/// licence. In some languages the words are so long that these go above the buttons, or the buttons above each other.
fn buttons(ui: &mut Ui, s: &Step) -> (Vec<(Rect, Do)>, f32) {
    let (left, right, floor) = (SIDE, SIZE.0 - SIDE, SIZE.1 - BOTTOM);
    let wide = |d: Do| (ui.p.measure(label(s, d), 14.0, 600) + if s.main() == Some(d) { 60.0 } else { 44.0 }).ceil();
    // From the last one on, as they stand at the end of the line.
    let all: Vec<(Do, f32)> = s.main().into_iter().chain(s.second()).map(|d| (d, wide(d))).collect();
    let total = all.iter().map(|b| b.1 + GAP).sum::<f32>() - GAP;
    let mut out = vec![];
    let mut top = floor - BUTTON;
    if total <= right - left {
        let mut x = right;
        for (d, w) in all {
            x -= w;
            out.push((rect(x, top, w, BUTTON), d));
            x -= GAP;
        }
        // In the order one reads them.
        out.reverse();
    } else {
        top = floor - all.len() as f32 * (BUTTON + GAP) + GAP;
        for (i, (d, _)) in all.into_iter().enumerate() {
            out.push((rect(left, top + i as f32 * (BUTTON + GAP), right - left, BUTTON), d));
        }
    }
    if *s != Step::Welcome {
        return (out, top);
    }
    let c = ui.c;
    let (version, licence) = (format!("{} {}", tr("Version"), together(Version::own().to_string())), label(s, Do::Licence));
    let w = |t: &str| ui.p.measure(t, 12.0, 400).ceil() + 1.0;
    let (one, two) = (w(&version), w(licence));
    // Beside the buttons if there is room, or above them in one line.
    let (at, under) = if one.max(two) + 16.0 <= right - left - total {
        let y = top + (BUTTON - 34.0) / 2.0;
        (rect(left, y, one, 17.0), rect(left, y + 17.0, two, 17.0))
    } else {
        top -= 12.0 + 17.0;
        (rect(left, top, one, 17.0), rect(left + one + 16.0, top, two, 17.0))
    };
    ui.text(&version, at, 12.0, 400, c.dim);
    ui.text(licence, under, 12.0, 400, c.dim);
    ui.p.fill(rect(under.x, under.bottom() - 1.5, under.w - 1.0, 1.0), 0.0, c.dim);
    // A little lower than the words, so that the frame of the keyboard stays clear of the version above.
    ui.spot(rect(under.x, under.y + 4.5, under.w, under.h - 2.0), licence, 5.0, Act::Setup(Do::Licence));
    (out, top)
}

fn button(ui: &mut Ui, r: Rect, s: &Step, d: Do) {
    let c = ui.c;
    let main = s.main() == Some(d);
    let q = if main { 16.0 } else { 22.0 };
    if main {
        ui.p.fill(r, q, c.chosen);
    } else {
        ui.plate(r, q, c.raised);
    }
    ui.center(label(s, d), r.inset(8.0, 0.0), 14.0, 600, if main { c.on_chosen } else { c.text });
    ui.spot(r, label(s, d), q, Act::Setup(d));
}

/// Two versions and an arrow between them: what is here, and what would be.
fn versions(ui: &Ui, mut a: Rect, was: Version) {
    let c = ui.c;
    let mut row = a.cut_top(34.0);
    for (i, v) in [was, Version::own()].into_iter().enumerate() {
        let (text, weight) = (together(v.to_string()), [500, 600][i]);
        if i == 1 {
            row.cut_left(12.0);
            ui.p.icon(g::ONWARD, row.cut_left(16.0), 15.0, c.text);
            row.cut_left(12.0);
        }
        let r = row.cut_left((ui.p.measure(&text, 13.5, weight) + 30.0).ceil());
        ui.plate(r, 17.0, [c.card, c.raised][i]);
        ui.center(&text, r, 13.5, weight, c.text);
    }
}

/// Two lines beside a sign, one below the other. Returns how high they are.
fn two(ui: &Ui, r: Rect, head: &str, sub: &str) -> f32 {
    let c = ui.c;
    let h = ui.p.lines(head, r, style(13.5, 600, c.text, Align::Left), 20.0);
    h + ui.p.lines(sub, rect(r.x, r.y + h, r.w, r.h - h), style(12.5, 400, c.dim, Align::Left), 18.0)
}
fn two_high(ui: &Ui, w: f32, head: &str, sub: &str) -> f32 {
    ui.p.lines_high(head, 13.5, 600, w, 20.0) + ui.p.lines_high(sub, 12.5, 400, w, 18.0)
}
/// What is not harmless has this outline.
fn alert(ui: &Ui, r: Rect) {
    ui.p.stroke(r, 22.0, if ui.c.edge.is_some() { 2.0 } else { 1.5 }, ui.c.alert);
}

/// One of the two answers about the settings, notes and lists. Returns how high it is.
fn choice(ui: &mut Ui, a: Rect, s: &Step, d: Do, on: bool) -> f32 {
    let c = ui.c;
    let (head, sub) = match d {
        Do::Keep => (label(s, d), tr("You will find them again if you reinstall Smooth.")),
        _ => (label(s, d), tr("Settings, notes and lists are erased. This is final.")),
    };
    let warns = on && d == Do::DeleteAll;
    // The words stand where they are, whether the sign is there or not.
    let w = a.w - 50.0 - if d == Do::DeleteAll { 54.0 } else { 16.0 };
    let h = two_high(ui, w, head, sub) + 24.0;
    let r = rect(a.x, a.y, a.w, h);
    ui.plate(r, 22.0, if on { c.raised } else { c.card });
    if warns {
        alert(ui, r);
        ui.p.icon(signs::solid(g::WARNING), rect(r.right() - 16.0 - 28.0, r.cy() - 14.0, 28.0, 28.0), 25.0, c.alert);
    }
    let dot = rect(r.x + 16.0, r.cy() - 10.0, 20.0, 20.0);
    if on {
        ui.p.fill(dot, 7.0, c.chosen);
        ui.p.icon(signs::solid(g::CHECK), dot, 11.0, c.on_chosen);
    } else {
        ui.p.stroke(dot, 10.0, 1.5, c.dim);
    }
    two(ui, rect(r.x + 50.0, r.y + 12.0, w, h - 24.0), head, sub);
    let spot = ui.spot(r, head, 22.0, Act::Setup(d));
    (spot.role, spot.detail) = (Role::Radio(on), sub.into());
    h
}

fn trouble(ui: &Ui, a: Rect, head: &str, sub: &str) {
    let w = a.w - 60.0 - 16.0;
    let h = (two_high(ui, w, head, sub) + 28.0).min(a.h);
    let r = rect(a.x, a.y, a.w, h);
    ui.p.fill(r, 22.0, if ui.c.edge.is_some() { ui.c.solid } else { ui.c.card });
    alert(ui, r);
    ui.p.icon(signs::solid(g::WARNING), rect(r.x + 16.0, r.cy() - 15.0, 30.0, 30.0), 26.0, ui.c.alert);
    two(ui, rect(r.x + 60.0, r.y + 14.0, w, h - 28.0), head, sub);
}

/// The blades of the wing, from the one behind to the one in front, and where each ends.
const BLADES: [(&str, (f32, f32)); 3] = [
    ("M17 77.500C38 72 54 69 71 65C60 79 38 84 17 77.500Z", (71.0, 65.0)),
    ("M17 77C36 58 58 48 81 43.500C74 62 48 74 17 77Z", (81.0, 43.0)),
    ("M17 77C20 44 46 23 84 19C80 41 52 55 17 77Z", (84.0, 19.0)),
];
/// Where all of them begin.
const ROOT: (f32, f32) = (17.0, 77.0);

/// The wing alone, large and hardly there, running out of the window.
fn wing(ui: &Ui) {
    let c = if ui.c.dark { rgb(0xf0e2ff) } else { rgb(0x6b3fc4) };
    let radius = super::radius(ui.st, &What::Setup(Step::Welcome), SIZE);
    ui.p.within_round(ui.p.area(), radius, || {
        for (d, tip) in BLADES {
            ui.p.figure(d, rect(70.0, -150.0, 640.0, 640.0), true, Some(&Blend { stops: &[(0.0, c.alpha(0.0)), (1.0, c.alpha(0.2))], from: ROOT, to: tip }), None);
        }
    });
}

/// The sign of the program in its square, in its own colours and the same in every language.
pub fn logo(ui: &Ui, r: Rect) {
    const SQUARE: &str = "M50 0H72C90 0 100 10 100 28V72C100 90 90 100 72 100H28C10 100 0 90 0 72V28C0 10 10 0 28 0Z";
    let white = |a: f32| Color::WHITE.alpha(a);
    let (top, bottom) = ((50.0, 0.0), (50.0, 100.0));
    let ground = Blend { stops: &[(0.0, rgb(0x2b1f4d)), (1.0, rgb(0x120c24))], from: top, to: bottom };
    let rim = Blend { stops: &[(0.0, white(0.3)), (0.5, white(0.045)), (1.0, white(0.105))], from: top, to: bottom };
    let shine = Blend { stops: &[(0.0, white(0.9)), (1.0, white(0.1))], from: (80.0, 20.0), to: (20.0, 77.0) };
    // Half of the line is cut off with what lies outside.
    ui.p.figure(SQUARE, r, false, Some(&ground), None);
    ui.p.within_figure(SQUARE, r, || ui.p.figure(SQUARE, r, false, None, Some((1.3, &rim))));
    for ((d, tip), [from, to]) in BLADES.into_iter().zip([[0xa8527c, 0xf2b9a6], [0x7a4aa8, 0xd9b8ee], [0x8d6fd0, 0xf7ecff]]) {
        let fill = Blend { stops: &[(0.0, rgb(from).alpha(0.5)), (1.0, rgb(to).alpha(0.98))], from: ROOT, to: tip };
        ui.p.figure(d, r, false, Some(&fill), Some((0.5, &shine)));
    }
}
