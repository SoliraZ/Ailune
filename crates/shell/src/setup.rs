//! The window that installs and removes the program: a small program of its own, without the bar. It never touches the
//! Windows taskbar except to bring it back. Where the window cannot be shown, plain boxes of Windows ask the same.
use crate::install;
use crate::overlay::Slot;
use crate::state::*;
use crate::surface::{Cx, Place, Surface};
use crate::ui::{Ctx, Role};
use crate::uia::{self, Ask};
use crate::views::{self, topic};
use crate::win::{self, Button, Ev, Touch};
use smooth_compose::parts::Lens;
use smooth_compose::{Backdrop, Gfx, GlassStyle};
use smooth_core::color::Wall;
use smooth_core::config::{Config, Glass};
use smooth_core::i18n::{self, tr};
use smooth_core::setup::{Data, Do, Step, Trouble};
use smooth_core::{rect, Rect, APP};
use smooth_motion::Motion;
use smooth_platform as os;
use smooth_platform::util::{self, Monitor};
use std::rc::Rc;
use std::sync::mpsc::{channel, Receiver, TryRecvError};
use std::time::{Duration, Instant};
use windows::core::{Interface, Result, HSTRING};
use windows::Win32::Foundation::{CloseHandle, GetLastError, ERROR_ALREADY_EXISTS, HANDLE};
use windows::Win32::System::Threading::{CreateMutexW, OpenMutexW, SYNCHRONIZATION_SYNCHRONIZE};
use windows::Win32::System::WinRT::Composition::ICompositorDesktopInterop;
use windows::Win32::System::WinRT::*;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::UI::Composition::ContainerVisual;
use windows::UI::Composition::Desktop::DesktopWindowTarget;
use windows_numerics::Vector2;

/// What the buttons do. A test has its own, which touch nothing.
pub struct Ops {
    pub install: fn() -> std::result::Result<(), Trouble>,
    pub uninstall: fn(bool) -> std::result::Result<Data, Trouble>,
    /// Start the installed copy.
    pub open: fn() -> Result<()>,
    pub try_out: fn() -> Result<()>,
    pub licence: fn(),
    /// Take away what is left of the program once it has ended.
    pub vanish: fn(),
    /// Start the copy again that had to leave.
    pub come_back: fn(),
    pub failed: fn(&windows::core::Error),
}
pub static REAL: Ops = Ops {
    install: install::install,
    uninstall: install::uninstall,
    open: install::open,
    try_out: install::try_out,
    licence: || {
        util::open("https://github.com/SoliraZ/Ailune/blob/main/LICENSE");
    },
    vanish: install::vanish,
    come_back: install::come_back,
    failed: install::failed,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Work {
    Install,
    Remove { all: bool },
}
impl Work {
    /// Do it, and say which screen comes of it.
    fn done(self, ops: &Ops) -> Step {
        match self {
            Work::Install => (ops.install)().map_or_else(Step::InstallFailed, |_| Step::Ready),
            Work::Remove { all } => (ops.uninstall)(all).map_or_else(Step::RemoveFailed, Step::Removed),
        }
    }
    fn under_way(self) -> Step {
        match self {
            Work::Install => Step::Installing,
            Work::Remove { .. } => Step::Removing,
        }
    }
    /// It ended without a word, which only a fault in the program does.
    fn broken(self) -> Step {
        /// What Windows calls a fault in the program itself.
        const ERROR_INTERNAL_ERROR: i32 = 1359;
        let t = Trouble::other(&std::io::Error::from_raw_os_error(ERROR_INTERNAL_ERROR), crate::site::EXE.into());
        match self {
            Work::Install => Step::InstallFailed(t),
            Work::Remove { .. } => Step::RemoveFailed(t),
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
enum Next {
    Stay,
    Work(Work),
    Close,
}

/// Which screen it is at, and what was answered on the way.
struct Course {
    ops: &'static Ops,
    step: Step,
    /// The settings, notes and lists are to go too. Kept for another try.
    all: bool,
    /// What is being done, and who tells when it is.
    work: Option<(Work, Receiver<Step>)>,
}
impl Course {
    fn new(ops: &'static Ops, step: Step) -> Course {
        Course { ops, step, all: false, work: None }
    }
    fn press(&mut self, d: Do) -> Next {
        let started = |r: Result<()>| match r {
            Ok(()) => Next::Close,
            Err(e) => {
                (self.ops.failed)(&e);
                Next::Stay
            }
        };
        match d {
            Do::Install => Next::Work(Work::Install),
            Do::Remove => Next::Work(Work::Remove { all: self.all }),
            Do::Open => started((self.ops.open)()),
            Do::Try => started((self.ops.try_out)()),
            Do::Keep | Do::DeleteAll => {
                self.all = d == Do::DeleteAll;
                self.step = Step::Confirm { all: self.all };
                Next::Stay
            }
            Do::Licence => {
                (self.ops.licence)();
                Next::Stay
            }
            Do::Close => Next::Close,
        }
    }
    /// What is left to do when the last window has closed.
    fn leave(&self) {
        if matches!(self.step, Step::Removed(_)) {
            // The program is gone but for the file that runs this.
            (self.ops.vanish)();
        } else if self.step.undone() {
            (self.ops.come_back)();
        }
    }
}

/// The one that may install or remove now. Two of them would work against each other, on the same files. It ends with the
/// process at the latest.
struct Only(HANDLE);
impl Only {
    fn take(name: &str) -> Option<Only> {
        unsafe {
            let m = CreateMutexW(None, false, &HSTRING::from(name)).ok()?;
            let first = GetLastError() != ERROR_ALREADY_EXISTS;
            let only = Only(m);
            first.then_some(only)
        }
    }
    fn taken(name: &str) -> bool {
        unsafe { OpenMutexW(SYNCHRONIZATION_SYNCHRONIZE, false, &HSTRING::from(name)).map(|m| CloseHandle(m)).is_ok() }
    }
}
impl Drop for Only {
    fn drop(&mut self) {
        let _ = unsafe { CloseHandle(self.0) };
    }
}
/// The program has one place for each user, whatever folder its data is in.
const ONLY: &str = "Local\\AiluneSetup";
/// Whether somebody is installing or removing the program now.
pub fn busy() -> bool {
    Only::taken(ONLY)
}

/// Show the window and come back when it has closed.
pub fn start(step: Step) {
    // Held until everything is done, without a window too.
    let Some(_only) = Only::take(ONLY) else {
        // Its window takes a moment to come, and where plain boxes ask there is none.
        let since = Instant::now();
        while busy() && since.elapsed() < Duration::from_secs(3) {
            if let Some(h) = win::setup_there() {
                return util::foreground(util::hwnd(h));
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        return;
    };
    let mut course = Course::new(&REAL, step);
    if let Err(e) = on_stage(&mut course) {
        eprintln!("no window: {e}");
        boxes(&mut course, &ask);
    }
    course.leave();
}

// The plain boxes.

fn ask(text: &str, how: MESSAGEBOX_STYLE) -> MESSAGEBOX_RESULT {
    let way = if i18n::rtl() { MB_RTLREADING | MB_RIGHT } else { Default::default() };
    unsafe { MessageBoxW(None, &HSTRING::from(text), &HSTRING::from(APP), how | way | MB_SETFOREGROUND) }
}
/// Go on from where the course is, one question after the other.
fn boxes(c: &mut Course, ask: &dyn Fn(&str, MESSAGEBOX_STYLE) -> MESSAGEBOX_RESULT) {
    // What the window began goes on without it.
    if let Some((work, rx)) = c.work.take() {
        c.step = rx.recv().unwrap_or_else(|_| work.broken());
    }
    loop {
        let (said, main) = (views::setup::said(&c.step), c.step.main());
        let agreed = match &c.step {
            Step::Installing | Step::Removing => true,
            Step::Ready => {
                c.press(Do::Open);
                return;
            }
            Step::Removed(_) => {
                ask(&said, MB_OK | MB_ICONINFORMATION);
                return;
            }
            Step::InstallFailed(_) | Step::RemoveFailed(_) => ask(&said, MB_RETRYCANCEL | MB_ICONWARNING) == IDRETRY,
            s => {
                let means = main.map_or("", |d| views::setup::label(s, d));
                ask(&format!("{said}\n\nOK: {means}"), MB_OKCANCEL | MB_ICONQUESTION) == IDOK
            }
        };
        if !agreed {
            return;
        }
        if matches!(c.step, Step::Confirm { .. }) {
            // No is what Enter says.
            let gone = format!("{}?\n\n{}", tr("Delete everything"), tr("Settings, notes and lists are erased. This is final."));
            c.all = ask(&gone, MB_YESNO | MB_ICONWARNING | MB_DEFBUTTON2) == IDYES;
        }
        let d = main.unwrap_or(if c.step == Step::Removing { Do::Remove } else { Do::Install });
        match c.press(d) {
            Next::Work(w) => c.step = w.done(c.ops),
            Next::Stay => {}
            Next::Close => return,
        }
    }
}

// The window.

fn on_stage(c: &mut Course) -> Result<()> {
    unsafe { RoInitialize(RO_INIT_SINGLETHREADED)? };
    // Animations need it for as long as the thread runs.
    let _queue =
        unsafe { CreateDispatcherQueueController(DispatcherQueueOptions { dwSize: size_of::<DispatcherQueueOptions>() as u32, threadType: DQTYPE_THREAD_CURRENT, apartmentType: DQTAT_COM_STA })? };
    win::register()?;
    let gfx = Gfx::new()?;
    let (x, y) = util::cursor();
    let all = util::monitors();
    let at = util::monitor_at(x, y);
    let m = all.iter().find(|m| m.id == at).or(all.iter().find(|m| m.primary)).cloned().ok_or_else(windows::core::Error::empty)?;
    let mut play = Play::new(Stage::open(gfx, Config::load(&crate::app::file("config.toml")), m, &c.step)?, c);
    play.open();
    let done = play.main_loop();
    drop(play);
    smooth_compose::let_go();
    done
}

/// Room for the shadow on every side.
const MARGIN: f32 = 64.0;
/// Without this one the screen that says it is under way would only flash.
const SOON: Duration = Duration::from_millis(300);
/// How long the good news stays before the installed copy starts, and then until that one is there.
const READ: Duration = Duration::from_millis(900);
const HANDS_OVER: Duration = Duration::from_millis(400);
/// A key that is still held from opening the program, or from the screen before, is not meant for this one.
const CALM: Duration = Duration::from_millis(350);

/// What is seen: two windows, and one piece of glass in them.
struct Stage {
    gfx: Rc<Gfx>,
    st: State,
    motion: Motion,
    lens: Lens,
    _target: DesktopWindowTarget,
    root: ContainerVisual,
    surface: Surface,
    m: Monitor,
    scale: f32,
    /// The upper left corner of `show`, in pixels of the desktop.
    at: (i32, i32),
    show: isize,
    input: isize,
}
impl Drop for Stage {
    fn drop(&mut self) {
        uia::forget(self.input);
        win::destroy(self.show);
        win::destroy(self.input);
    }
}

/// Where the glass is, in units of the interface.
fn glass() -> Rect {
    let (w, h) = views::setup::SIZE;
    rect(MARGIN, MARGIN, w, h)
}
fn whole(scale: f32) -> (i32, i32) {
    let (w, h) = views::setup::SIZE;
    (((w + MARGIN * 2.0) * scale).ceil() as i32, ((h + MARGIN * 2.0) * scale).ceil() as i32)
}
/// As large as everything of Ailune on that screen, as long as it fits there.
fn fitting(m: &Monitor, size: f32) -> f32 {
    let (w, h) = views::setup::SIZE;
    (m.scale * size / 100.0).min((m.w as f32 - 16.0) / w).min((m.h as f32 - 64.0) / h)
}

/// Colours, language and motion as the program has them: from its own settings, if there are any, and from Windows.
fn looks(gfx: &Gfx, st: &mut State, m: &Monitor) {
    st.look = util::system_look();
    st.contrast = util::contrast();
    // The language belongs to the whole program, and with it to all tests that run at the same time.
    if !cfg!(test) {
        i18n::set_language(i18n::resolve(&st.cfg.general.language, st.look.language));
    }
    gfx.shared.set_locale(i18n::tag(), util::zero_digit(i18n::language_code()).unwrap_or(i18n::zero()));
    st.rtl = i18n::rtl();
    let (tx, rx) = channel();
    let (x, y, k) = (m.x + m.w / 2, m.y + m.h / 2, 480.0 / m.w.max(m.h).max(1) as f32);
    let (w, h) = (((m.w as f32 * k) as u32).max(1), ((m.h as f32 * k) as u32).max(1));
    util::thread("wallpaper", move || {
        let p = os::wallpaper::pixels(&os::wallpaper::current(x, y), w, h);
        let _ = tx.send(Wall::of(&p.rgba(), p.w as usize));
    });
    // One on a drive that sleeps is not worth waiting for.
    if let Ok(wall) = rx.recv_timeout(Duration::from_millis(600)) {
        st.hues = vec![(m.id, wall)];
    }
    let (dark, picked) = st.chosen_colours();
    st.colour(dark, picked);
}
fn style(gfx: &Rc<Gfx>, st: &State, scale: f32) -> Result<GlassStyle> {
    let live = util::live_glass() && !st.opaque() && st.contrast.is_none() && st.cfg.look.glass == Glass::Live;
    GlassStyle::new(gfx, if live { Backdrop::Live } else { Backdrop::Solid }, scale, crate::overlay::shadow(st), (0.0, 1.0))
}
fn context(m: &Monitor) -> Ctx {
    let (w, h) = views::setup::SIZE;
    Ctx { apps: 0, monitor: m.id, w: w + MARGIN * 2.0, h: h + MARGIN * 2.0 }
}

impl Stage {
    /// Everything is made, and nothing is shown yet.
    fn open(gfx: Rc<Gfx>, cfg: Config, m: Monitor, step: &Step) -> Result<Stage> {
        gfx.shared.set_family(&cfg.look.font);
        let mut st = State::new(cfg, util::system_look());
        looks(&gfx, &mut st, &m);
        let scale = fitting(&m, st.cfg.general.size);
        let (w, h) = whole(scale);
        let at = (m.x + (m.w - w) / 2, m.y + (m.h - h) / 2);
        let (show, input) = win::setup(over(at, scale), (at.0, at.1, w, h))?;
        let made = || -> Result<Stage> {
            let c = &gfx.compositor;
            let target = unsafe { c.cast::<ICompositorDesktopInterop>()?.CreateDesktopWindowTarget(util::hwnd(show), false)? };
            let root = c.CreateContainerVisual()?;
            root.SetRelativeSizeAdjustment(Vector2 { X: 1.0, Y: 1.0 })?;
            target.SetRoot(&root)?;
            let (motion, lens) = (st.motion(), Lens::new(&gfx)?);
            let surface = {
                let cx = Cx { gfx: &gfx, st: &st, motion, ctx: context(&m), scale, lens: &lens };
                Surface::new(&cx, &style(&gfx, &st, scale)?, (w as f32, h as f32), &What::Setup(step.clone()), glass(), (0.5, 0.5))?
            };
            root.Children()?.InsertAtTop(&surface.glass.root)?;
            Ok(Stage { gfx: gfx.clone(), st, motion, lens, _target: target, root, surface, m, scale, at, show, input })
        };
        let s = made().inspect_err(|_| {
            win::destroy(show);
            win::destroy(input);
        })?;
        s.cut();
        Ok(s)
    }
    /// The window that hears the mouse is as round as the glass.
    fn cut(&self) {
        let (x, y, w, h) = over(self.at, self.scale);
        let q = views::radius(&self.st, &What::Setup(Step::Welcome), views::setup::SIZE) * self.scale;
        win::region(self.input, (x, y), &[(x, y, x + w, y + h, q as i32)]);
    }
    fn with<T>(&mut self, does: impl FnOnce(&Cx, &mut Surface) -> T) -> T {
        let cx = Cx { gfx: &self.gfx, st: &self.st, motion: self.motion, ctx: context(&self.m), scale: self.scale, lens: &self.lens };
        does(&cx, &mut self.surface)
    }
    fn show(&mut self, step: &Step) -> Result<()> {
        self.with(|cx, s| s.update(cx, &What::Setup(step.clone()), glass(), topic::VIEW, cx.motion.panel()))
    }
    fn place(&mut self, at: (i32, i32)) {
        self.at = at;
        let ((w, h), (x, y, iw, ih)) = (whole(self.scale), over(at, self.scale));
        win::place(self.input, x, y, iw, ih);
        win::place(self.show, at.0, at.1, w, h);
    }
    /// The screen, its scale, the colours or the graphics are others now: make the glass anew, where it is.
    fn renew(&mut self, step: &Step) -> Result<()> {
        self.gfx.recover();
        let (w, h) = whole(self.scale);
        let middle = (self.at.0 + w / 2, self.at.1 + h / 2);
        let id = util::monitor_at(middle.0, middle.1);
        if let Some(m) = util::monitors().into_iter().find(|m| m.id == id) {
            self.m = m;
        }
        looks(&self.gfx, &mut self.st, &self.m);
        self.motion = self.st.motion();
        self.scale = fitting(&self.m, self.st.cfg.general.size);
        let ((w, h), m) = (whole(self.scale), &self.m);
        // Never beyond the edge of the screen, where nobody could reach it.
        let room = (MARGIN * self.scale) as i32;
        let held = |v: i32, from: i32, space: i32, size: i32| v.clamp(from - room, (from + space - size + room).max(from - room));
        self.place((held(middle.0 - w / 2, m.x, m.w, w), held(middle.1 - h / 2, m.y, m.h, h)));
        self.cut();
        let style = style(&self.gfx, &self.st, self.scale)?;
        let next = self.with(|cx, _| Surface::new(cx, &style, (w as f32, h as f32), &What::Setup(step.clone()), glass(), (0.5, 0.5)))?;
        self.root.Children()?.InsertAtTop(&next.glass.root)?;
        next.glass.show()?;
        let was = std::mem::replace(&mut self.surface, next);
        self.root.Children()?.Remove(&was.glass.root)
    }
    /// A point of the desktop on the page.
    fn local(&self, x: i32, y: i32) -> Option<(f32, f32)> {
        self.surface.local((x - self.at.0) as f32 / self.scale, (y - self.at.1) as f32 / self.scale)
    }
    fn hit(&self, x: i32, y: i32) -> Option<Place> {
        let (x, y) = self.local(x, y)?;
        self.surface.page.hit(x, y).filter(|p| self.does(*p).is_some())
    }
    fn does(&self, p: Place) -> Option<Do> {
        match self.surface.page.spot(p)?.act {
            Act::Setup(d) => Some(d),
            _ => None,
        }
    }
    fn find(&self, d: Do) -> Option<Place> {
        self.surface.page.order().into_iter().find(|p| self.does(*p) == Some(d))
    }
    fn radio(&self, p: Place) -> bool {
        self.surface.page.spot(p).is_some_and(|s| matches!(s.role, Role::Radio(_)))
    }
}
/// The window that hears the mouse: exactly the glass, in pixels of the desktop.
fn over(at: (i32, i32), scale: f32) -> (i32, i32, i32, i32) {
    let r = crate::surface::px(glass(), scale);
    (at.0 + r.x as i32, at.1 + r.y as i32, r.w as i32, r.h as i32)
}

enum Grab {
    None,
    /// Pressed on a place; it counts when let go there.
    Press(Place),
    /// The window goes with the pointer: how far its corner is from it.
    Window(i32, i32),
}

/// The running window.
struct Play<'a> {
    stage: Stage,
    course: &'a mut Course,
    /// Where the keyboard is, and whether that shows. Only who uses it wants to see the frame.
    focus: Option<Place>,
    keys: bool,
    hover: Option<Place>,
    grab: Grab,
    /// When the screen came.
    since: Instant,
    /// When to show that it is under way, to start the installed copy, and to make everything anew.
    tells: Option<Instant>,
    opens: Option<Instant>,
    renews: Option<Instant>,
    /// It is fading out until then.
    leaves: Option<Instant>,
    quit: bool,
}
impl Play<'_> {
    fn new(stage: Stage, course: &mut Course) -> Play<'_> {
        let mut p = Play { stage, course, focus: None, keys: false, hover: None, grab: Grab::None, since: Instant::now(), tells: None, opens: None, renews: None, leaves: None, quit: false };
        p.settle_focus();
        p
    }
    fn open(&mut self) {
        let s = &mut self.stage;
        let _ = s.with(|cx, s| s.unfold(cx, None));
        win::visible(s.input, true);
        win::visible(s.show, true);
        win::focus(s.input);
        self.tell();
        match self.course.step {
            // Asked for on the command line: there is no button to wait for.
            Step::Installing => self.begin(Work::Install),
            Step::Removing => self.begin(Work::Remove { all: self.course.all }),
            _ => {}
        }
    }
    fn begin(&mut self, work: Work) {
        if self.course.work.is_some() {
            return;
        }
        let (tx, rx) = channel();
        let (ops, input) = (self.course.ops, self.stage.input);
        // Not one of `util::thread`: shortcuts want a thread of the other kind, which the work asks for itself.
        let r = std::thread::Builder::new().name("setup".into()).spawn(move || {
            let _ = tx.send(work.done(ops));
            win::nudge(input);
        });
        if r.is_err() {
            return self.go(work.broken());
        }
        self.course.work = Some((work, rx));
        self.tells = Some(Instant::now() + SOON);
        self.point(None);
    }
    /// Whether the buttons do something now.
    fn listens(&self) -> bool {
        self.course.work.is_none() && self.leaves.is_none() && self.opens.is_none()
    }
    fn go(&mut self, step: Step) {
        self.course.step = step;
        self.since = Instant::now();
        self.tells = None;
        if self.course.step == Step::Ready {
            self.opens = Some(Instant::now() + READ);
        }
        self.show();
    }
    fn show(&mut self) {
        (self.hover, self.grab) = (None, Grab::None);
        if self.stage.show(&self.course.step).is_err() {
            self.renews = Some(Instant::now());
        }
        self.settle_focus();
        self.tell();
    }
    /// Whoever hears the screen is told what is on it now.
    fn tell(&self) {
        self.publish();
        uia::announce_in(self.stage.input, &views::setup::said(&self.course.step));
        if let Some(p) = self.focus {
            uia::focused_in(self.stage.input, Slot::Sheet, p);
        }
    }
    fn publish(&self) {
        let s = &self.stage;
        uia::publish_in(s.input, s.at, &s.st, Slot::Sheet, &s.surface, s.scale, self.focus);
    }

    fn settle_focus(&mut self) {
        // After an answer it stays on that one, elsewhere it begins at the main button.
        let chosen = match self.course.step {
            Step::Confirm { all } if self.focus.is_some_and(|p| self.stage.radio(p)) => self.stage.find(if all { Do::DeleteAll } else { Do::Keep }),
            _ => None,
        };
        self.focus = chosen.or_else(|| self.course.step.main().and_then(|d| self.stage.find(d)));
        self.frame();
    }
    fn frame(&mut self) {
        let p = self.focus.filter(|_| self.keys);
        let _ = self.stage.with(|cx, s| {
            let what = s.what.clone();
            s.page.focus(cx, &what, p)
        });
    }
    fn focus_on(&mut self, p: Place) {
        (self.focus, self.keys) = (Some(p), true);
        self.frame();
        self.publish();
        uia::focused_in(self.stage.input, Slot::Sheet, p);
    }
    fn step(&mut self, by: isize) {
        let all: Vec<Place> = self.stage.surface.page.order().into_iter().filter(|p| self.stage.does(*p).is_some()).collect();
        if all.is_empty() {
            return;
        }
        let now = self.focus.and_then(|f| all.iter().position(|p| *p == f));
        // The first key only shows where the keyboard is.
        let next = match now {
            Some(i) if !self.keys => i,
            Some(i) => (i as isize + by).rem_euclid(all.len() as isize) as usize,
            None => 0,
        };
        self.focus_on(all[next]);
    }

    fn act(&mut self, d: Do) {
        if !self.listens() {
            return;
        }
        let before = self.course.step.clone();
        match self.course.press(d) {
            Next::Work(w) => self.begin(w),
            Next::Close => self.close(),
            Next::Stay if before != self.course.step => self.show(),
            Next::Stay => {}
        }
    }
    fn close(&mut self) {
        if self.leaves.is_none() {
            let m = self.stage.motion;
            let _ = self.stage.surface.fold(m, None);
            self.leaves = Some(Instant::now() + m.content_out());
        }
    }

    fn key(&mut self, k: VIRTUAL_KEY) {
        if !self.listens() {
            return;
        }
        let on_radio = self.focus.filter(|p| self.stage.radio(*p));
        let forward = |k| (k == VK_DOWN) || (k == if self.stage.st.rtl { VK_LEFT } else { VK_RIGHT });
        match k {
            VK_ESCAPE if self.course.step.closes() => self.close(),
            VK_RETURN | VK_SPACE if self.since.elapsed() < CALM => {}
            VK_RETURN => {
                let there = self.focus.filter(|_| on_radio.is_none()).and_then(|p| self.stage.does(p));
                if let Some(d) = there.or(self.course.step.main()) {
                    self.act(d);
                }
            }
            VK_SPACE => {
                if let Some(d) = self.focus.and_then(|p| self.stage.does(p)) {
                    self.keys = true;
                    self.act(d);
                }
            }
            VK_TAB => self.step(if win::held(VK_SHIFT) { -1 } else { 1 }),
            // Between two answers an arrow also gives the answer, as everywhere in Windows.
            VK_UP | VK_DOWN | VK_LEFT | VK_RIGHT if on_radio.is_some() && self.keys => {
                let other = if self.course.step == (Step::Confirm { all: true }) { Do::Keep } else { Do::DeleteAll };
                self.act(other);
            }
            VK_UP | VK_DOWN | VK_LEFT | VK_RIGHT => self.step(if forward(k) { 1 } else { -1 }),
            _ => {}
        }
    }

    fn point(&mut self, p: Option<Place>) {
        if self.hover != p {
            self.hover = p;
            let _ = self.stage.with(|cx, s| s.page.hover(cx, p));
        }
    }
    fn squeeze(&mut self, p: Place, at: Option<(f32, f32)>) {
        let _ = self.stage.with(|cx, s| s.page.press(cx, p, at));
    }
    fn moved(&mut self, x: i32, y: i32) {
        match self.grab {
            Grab::Window(dx, dy) => self.stage.place((x - dx, y - dy)),
            _ => {
                let hit = self.stage.hit(x, y).filter(|_| self.listens());
                self.point(hit);
            }
        }
    }
    fn pressed(&mut self, x: i32, y: i32) {
        if self.keys {
            self.keys = false;
            self.frame();
        }
        let hit = self.stage.hit(x, y);
        match hit {
            Some(p) if self.listens() => {
                self.point(hit);
                self.squeeze(p, self.stage.local(x, y));
                self.grab = Grab::Press(p);
            }
            // It has no title bar: any place without a button is one.
            None => self.grab = Grab::Window(x - self.stage.at.0, y - self.stage.at.1),
            _ => return,
        }
        win::capture(Some(self.stage.input));
    }
    fn released(&mut self, x: i32, y: i32) {
        // Letting go of the mouse tells of it, and that is no longer news then.
        let was = std::mem::replace(&mut self.grab, Grab::None);
        win::capture(None);
        match was {
            Grab::Press(p) => {
                self.squeeze(p, None);
                if let Some(d) = self.stage.does(p).filter(|_| self.stage.hit(x, y) == Some(p)) {
                    self.focus = Some(p);
                    self.act(d);
                }
            }
            // It may be on another screen now, or partly on none.
            Grab::Window(..) => self.renew_soon(0),
            Grab::None => {}
        }
    }
    fn lost(&mut self) {
        match std::mem::replace(&mut self.grab, Grab::None) {
            Grab::Press(p) => self.squeeze(p, None),
            Grab::Window(..) => self.renew_soon(0),
            Grab::None => {}
        }
    }
    fn renew_soon(&mut self, ms: u64) {
        let (s, k) = (&self.stage, fitting(&self.stage.m, self.stage.st.cfg.general.size));
        let (w, h) = whole(k);
        let m = &s.m;
        let (x, y, iw, ih) = over(s.at, s.scale);
        // Moved about on its own screen, it is fine as it is.
        let fits = util::monitor_at(s.at.0 + w / 2, s.at.1 + h / 2) == m.id && x >= m.x && y >= m.y && x + iw <= m.x + m.w && y + ih <= m.y + m.h;
        if ms > 0 || !fits {
            self.renews = Some(Instant::now() + Duration::from_millis(ms));
        } else {
            self.publish();
        }
    }

    fn event(&mut self, e: Ev) {
        let ours = self.stage.input;
        match e {
            Ev::Move(h, x, y) if h == ours => self.moved(x, y),
            Ev::Leave(h) if h == ours => self.point(None),
            Ev::Press(h, Button::Left, x, y) if h == ours => self.pressed(x, y),
            Ev::Release(h, Button::Left, x, y) if h == ours => self.released(x, y),
            Ev::Lost if !win::captured() => self.lost(),
            Ev::Touch(h, t, x, y) if h == ours => match t {
                Touch::Down => self.pressed(x, y),
                Touch::Move => self.moved(x, y),
                Touch::Up => {
                    self.released(x, y);
                    self.point(None);
                }
                Touch::Lost => {
                    self.lost();
                    self.point(None);
                }
            },
            Ev::Key(k) => self.key(VIRTUAL_KEY(k)),
            Ev::Close(_) if self.listens() && self.course.step.closes() => self.close(),
            Ev::Settings(_) | Ev::Display | Ev::Resumed => self.renew_soon(150),
            Ev::Ask(h, id, what) if h == ours => self.asked(id, what),
            _ => {}
        }
    }
    fn asked(&mut self, id: usize, what: Ask) {
        let Some((Slot::Sheet, p)) = uia::decode(id) else { return };
        let Some(d) = self.stage.does(p).filter(|_| self.listens()) else { return };
        match what {
            Ask::Press => {
                self.focus = Some(p);
                self.act(d);
            }
            Ask::Focus => self.focus_on(p),
            _ => {}
        }
    }

    /// What was waited for. Returns when to look again. An error: there is no window to go on with.
    fn tick(&mut self, now: Instant) -> Result<Option<Instant>> {
        if let Some((work, rx)) = &self.course.work {
            let done = match rx.try_recv() {
                Ok(step) => Some(step),
                Err(TryRecvError::Disconnected) => Some(work.broken()),
                Err(TryRecvError::Empty) => None,
            };
            if let Some(step) = done {
                self.course.work = None;
                self.go(step);
            } else if self.tells.take_if(|t| *t <= now).is_some() && self.course.step != work.under_way() {
                self.course.step = work.under_way();
                self.show();
            }
        }
        if self.renews.take_if(|t| *t <= now && !matches!(self.grab, Grab::Window(..))).is_some() {
            self.stage.renew(&self.course.step)?;
            (self.hover, self.grab) = (None, Grab::None);
            self.settle_focus();
            self.publish();
        }
        if self.opens.is_some_and(|t| t <= now) && self.leaves.is_none() {
            if let Err(e) = (self.course.ops.open)() {
                (self.course.ops.failed)(&e);
            }
            // It takes a moment to come, and nothing is to be seen in between.
            self.leaves = Some(now + HANDS_OVER);
        }
        if self.leaves.is_some_and(|t| t <= now) {
            self.quit = true;
        }
        let waits = [self.tells, self.opens.filter(|_| self.leaves.is_none()), self.leaves, self.renews.filter(|_| !matches!(self.grab, Grab::Window(..)))];
        Ok(waits.into_iter().flatten().chain(self.stage.surface.tick(now)).chain(smooth_compose::rest(now)).min())
    }
    fn main_loop(&mut self) -> Result<()> {
        loop {
            let next = self.tick(Instant::now())?;
            if self.quit {
                return Ok(());
            }
            // As in the program itself: waiting in any other way leaves the changes of the compositor lying around.
            unsafe {
                let mut m = MSG::default();
                if next.is_none_or(|t| t > Instant::now()) {
                    let ms = next.map_or(60_000, |t| t.saturating_duration_since(Instant::now()).as_millis().min(60_000) as u32 + 1);
                    SetTimer(Some(util::hwnd(self.stage.input)), 1, ms, None);
                    if !GetMessageW(&mut m, None, 0, 0).as_bool() {
                        return Ok(());
                    }
                    let _ = TranslateMessage(&m);
                    DispatchMessageW(&m);
                }
                while PeekMessageW(&mut m, None, 0, 0, PM_REMOVE).as_bool() {
                    if m.message == WM_QUIT {
                        return Ok(());
                    }
                    let _ = TranslateMessage(&m);
                    DispatchMessageW(&m);
                }
            }
            while let Some(e) = win::next() {
                if matches!(e, Ev::Ending) && matches!(self.course.step, Step::Removed(_)) {
                    // Windows ends us before the window is closed.
                    return Ok(());
                }
                self.event(e);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::tests::Easel;
    use std::cell::RefCell;
    use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};
    use windows::Win32::Foundation::{LPARAM, WPARAM};

    /// Operations that only count how often they were asked for.
    macro_rules! counted {
        ($name:ident, $install:expr, $uninstall:expr) => {
            mod $name {
                use super::*;
                pub static INSTALLS: AtomicUsize = AtomicUsize::new(0);
                pub static REMOVES: AtomicUsize = AtomicUsize::new(0);
                pub static OPENS: AtomicUsize = AtomicUsize::new(0);
                pub static GOES: AtomicUsize = AtomicUsize::new(0);
                pub static RETURNS: AtomicUsize = AtomicUsize::new(0);
                pub static OPS: Ops = Ops {
                    install: || $install(INSTALLS.fetch_add(1, SeqCst)),
                    uninstall: |all| $uninstall(REMOVES.fetch_add(1, SeqCst), all),
                    open: || {
                        OPENS.fetch_add(1, SeqCst);
                        Ok(())
                    },
                    try_out: || Ok(()),
                    licence: || {},
                    vanish: || {
                        GOES.fetch_add(1, SeqCst);
                    },
                    come_back: || {
                        RETURNS.fetch_add(1, SeqCst);
                    },
                    failed: |_| {},
                };
            }
        };
    }
    fn fine(_: usize) -> std::result::Result<(), Trouble> {
        Ok(())
    }
    fn gone(_: usize, all: bool) -> std::result::Result<Data, Trouble> {
        Ok(if all { Data::Deleted } else { Data::Kept })
    }

    /// Answers in turn, and what was asked.
    fn asked(c: &mut Course, answers: &[MESSAGEBOX_RESULT]) -> Vec<(String, MESSAGEBOX_STYLE)> {
        let (all, left) = (RefCell::new(vec![]), RefCell::new(answers.iter()));
        boxes(c, &|text, how| {
            all.borrow_mut().push((text.to_string(), how));
            *left.borrow_mut().next().expect("no more questions")
        });
        assert!(left.borrow_mut().next().is_none());
        all.into_inner()
    }

    counted!(held, |n| if n == 0 { Err(Trouble::Open) } else { Ok(()) }, gone);
    #[test]
    fn without_a_window_the_boxes_install() {
        let mut c = Course::new(&held::OPS, Step::Welcome);
        assert!(asked(&mut c, &[IDCANCEL]).len() == 1 && held::INSTALLS.load(SeqCst) == 0);
        let all = asked(&mut c, &[IDOK, IDRETRY]);
        assert!(all[1].0.contains("Ailune is still open"), "{}", all[1].0);
        assert_eq!((held::INSTALLS.load(SeqCst), held::OPENS.load(SeqCst)), (2, 1));
    }
    #[test]
    fn only_one_installs_or_removes_at_a_time() {
        let name = format!("Local\\AiluneSetup-test-{}", std::process::id());
        assert!(!Only::taken(&name));
        let first = Only::take(&name).unwrap();
        // A second one that looks does not keep it for longer.
        assert!(Only::take(&name).is_none() && Only::take(&name).is_none() && Only::taken(&name));
        drop(first);
        assert!(!Only::taken(&name) && Only::take(&name).is_some());
    }
    counted!(back, |_| Err(Trouble::Open), |_, _| Err(Trouble::Taskbar));
    #[test]
    fn a_copy_that_left_for_nothing_comes_back_when_the_window_closes() {
        let mut c = Course::new(&back::OPS, Step::Welcome);
        c.leave();
        assert_eq!(back::RETURNS.load(SeqCst), 0, "nobody had to leave");
        asked(&mut c, &[IDOK, IDCANCEL]);
        assert_eq!(back::RETURNS.load(SeqCst), 0, "not while it can still be tried again");
        c.leave();
        assert_eq!(back::RETURNS.load(SeqCst), 1);
        let mut c = Course::new(&back::OPS, Step::Confirm { all: true });
        asked(&mut c, &[IDOK, IDYES, IDCANCEL]);
        c.leave();
        assert_eq!((back::RETURNS.load(SeqCst), back::GOES.load(SeqCst)), (2, 0), "Windows was without its taskbar: nothing was removed");
    }
    counted!(older, fine, gone);
    #[test]
    fn without_a_window_ok_never_goes_back_to_an_older_version() {
        let mut c = Course::new(&older::OPS, Step::Newer(smooth_core::release::Version(9, 0, 0)));
        asked(&mut c, &[IDOK]);
        assert_eq!((older::INSTALLS.load(SeqCst), older::OPENS.load(SeqCst)), (0, 1));
    }
    counted!(plain, fine, gone);
    #[test]
    fn without_a_window_the_data_goes_only_after_a_yes() {
        let mut c = Course::new(&plain::OPS, Step::Confirm { all: false });
        asked(&mut c, &[IDCANCEL]);
        c.leave();
        assert_eq!((plain::REMOVES.load(SeqCst), plain::GOES.load(SeqCst)), (0, 0));
        // Anything but yes, as when the box was closed.
        let all = asked(&mut c, &[IDOK, IDCANCEL, IDOK]);
        assert!(all[1].1.contains(MB_DEFBUTTON2) && c.step == Step::Removed(Data::Kept));
        c.leave();
        assert_eq!(plain::GOES.load(SeqCst), 1, "the file goes once the last box is closed");
        c.step = Step::Confirm { all: false };
        asked(&mut c, &[IDOK, IDYES, IDOK]);
        assert_eq!(c.step, Step::Removed(Data::Deleted));
    }
    counted!(late, fine, gone);
    #[test]
    fn what_the_window_began_is_waited_for() {
        let mut c = Course::new(&late::OPS, Step::Confirm { all: true });
        let (tx, rx) = channel();
        c.work = Some((Work::Remove { all: true }, rx));
        tx.send(Step::Removed(Data::Deleted)).unwrap();
        asked(&mut c, &[IDOK]);
        assert_eq!(late::REMOVES.load(SeqCst), 0, "not a second time");
        // A fault says so, and can be tried again.
        let (tx, rx) = channel();
        drop(tx);
        c.work = Some((Work::Install, rx));
        asked(&mut c, &[IDCANCEL]);
        assert!(matches!(c.step, Step::InstallFailed(Trouble::Other { .. })));
    }

    fn stage(easel: &Easel, step: &Step) -> Stage {
        // All tests share the class.
        static ONCE: std::sync::Once = std::sync::Once::new();
        ONCE.call_once(|| win::register().unwrap());
        let m = util::monitors().into_iter().next().unwrap();
        Stage::open(easel.gfx.clone(), Config::default(), m, step).unwrap()
    }
    /// Until the work is done and its screen is there.
    fn wait(p: &mut Play) {
        let since = Instant::now();
        while p.course.work.is_some() {
            assert!(since.elapsed() < Duration::from_secs(20));
            p.tick(Instant::now()).unwrap();
            std::thread::sleep(Duration::from_millis(5));
        }
    }
    fn calm(p: &mut Play) {
        p.since = Instant::now() - CALM;
    }
    fn on(p: &Play) -> Option<Do> {
        p.focus.and_then(|f| p.stage.does(f))
    }

    counted!(shown, |n| if n == 0 { Err(Trouble::Open) } else { Ok(()) }, gone);
    #[test]
    fn the_window_installs_with_the_keyboard_alone() {
        let easel = Easel::new();
        let mut c = Course::new(&shown::OPS, Step::Welcome);
        let mut p = Play::new(stage(&easel, &Step::Welcome), &mut c);
        assert_eq!(on(&p), Some(Do::Install));
        // Still held from opening the file.
        p.key(VK_RETURN);
        assert!(p.course.work.is_none());
        calm(&mut p);
        p.key(VK_TAB);
        assert!(p.keys && on(&p) == Some(Do::Install), "the first one only shows where it is");
        let mut seen = vec![];
        for _ in 0..4 {
            p.key(VK_TAB);
            seen.push(on(&p).unwrap());
        }
        for d in [Do::Install, Do::Try, Do::Licence, Do::Close] {
            assert!(seen.contains(&d), "{d:?} in {seen:?}");
        }
        p.key(VK_RETURN);
        // Nothing can be pressed twice, and nothing closes it now.
        p.key(VK_RETURN);
        p.key(VK_ESCAPE);
        p.event(Ev::Close(p.stage.input));
        assert!(p.leaves.is_none());
        wait(&mut p);
        assert_eq!((p.course.step.clone(), shown::INSTALLS.load(SeqCst)), (Step::InstallFailed(Trouble::Open), 1));
        calm(&mut p);
        p.key(VK_RETURN);
        wait(&mut p);
        assert_eq!(p.course.step, Step::Ready);
        p.key(VK_ESCAPE);
        assert!(p.leaves.is_none());
        p.tick(Instant::now() + READ).unwrap();
        assert_eq!(shown::OPENS.load(SeqCst), 1);
        p.tick(Instant::now() + READ + HANDS_OVER).unwrap();
        assert!(p.quit && shown::OPENS.load(SeqCst) == 1);
    }
    counted!(pressed, fine, gone);
    #[test]
    fn a_key_that_is_held_answers_once() {
        let easel = Easel::new();
        let mut c = Course::new(&pressed::OPS, Step::Confirm { all: false });
        let mut p = Play::new(stage(&easel, &Step::Confirm { all: false }), &mut c);
        calm(&mut p);
        let mut down = |k: VIRTUAL_KEY, was: isize| {
            while win::next().is_some() {}
            unsafe { SendMessageW(util::hwnd(p.stage.input), WM_KEYDOWN, Some(WPARAM(k.0 as usize)), Some(LPARAM(1 | was << 30))) };
            let all: Vec<u16> = std::iter::from_fn(win::next).filter_map(|e| if let Ev::Key(k) = e { Some(k) } else { None }).collect();
            all.into_iter().for_each(|k| p.key(VIRTUAL_KEY(k)));
            (p.course.work.is_some(), p.leaves.is_some())
        };
        // Held since before the window came, however long ago that is.
        for k in [VK_RETURN, VK_SPACE, VK_ESCAPE] {
            assert_eq!(down(k, 1), (false, false), "{k:?}");
        }
        assert_eq!(down(VK_RETURN, 0), (true, false), "a new press counts");
        wait(&mut p);
        calm(&mut p);
        assert_eq!(p.course.step, Step::Removed(Data::Kept));
    }
    counted!(answers, fine, |n, all| if n == 0 { Err(Trouble::Open) } else { gone(n, all) });
    #[test]
    fn the_window_remembers_what_was_to_be_deleted() {
        let easel = Easel::new();
        let mut c = Course::new(&answers::OPS, Step::Confirm { all: false });
        let mut p = Play::new(stage(&easel, &Step::Confirm { all: false }), &mut c);
        let all = p.stage.find(Do::DeleteAll).unwrap();
        let (r, s) = (p.stage.surface.page.place(all).unwrap(), p.stage.scale);
        let (x, y) = (p.stage.at.0 + ((MARGIN + r.cx()) * s) as i32, p.stage.at.1 + ((MARGIN + r.cy()) * s) as i32);
        p.pressed(x, y);
        p.released(x, y);
        assert_eq!(p.course.step, Step::Confirm { all: true });
        // The arrows give the other answer, and the frame goes with it.
        p.keys = true;
        p.key(VK_DOWN);
        assert_eq!((p.course.step.clone(), on(&p)), (Step::Confirm { all: false }, Some(Do::Keep)));
        p.key(VK_UP);
        calm(&mut p);
        p.key(VK_RETURN);
        wait(&mut p);
        assert_eq!(p.course.step, Step::RemoveFailed(Trouble::Open));
        calm(&mut p);
        p.key(VK_RETURN);
        wait(&mut p);
        assert_eq!(p.course.step, Step::Removed(Data::Deleted));
        p.key(VK_ESCAPE);
        assert!(p.leaves.is_some());
    }
    counted!(moved, fine, gone);
    #[test]
    fn the_window_stays_whole_when_the_looks_change() {
        let easel = Easel::new();
        let mut c = Course::new(&moved::OPS, Step::Welcome);
        let mut p = Play::new(stage(&easel, &Step::Welcome), &mut c);
        // Pulled by an empty place, far out of the screen.
        let (x, y) = (p.stage.at.0 + ((MARGIN + 260.0) * p.stage.scale) as i32, p.stage.at.1 + ((MARGIN + 12.0) * p.stage.scale) as i32);
        p.pressed(x, y);
        assert!(matches!(p.grab, Grab::Window(..)));
        p.moved(x - 20_000, y - 20_000);
        p.released(x - 20_000, y - 20_000);
        p.tick(Instant::now()).unwrap();
        let (x, y, w, h) = win::bounds(p.stage.input).unwrap();
        let m = util::monitors().into_iter().find(|m| m.id == p.stage.m.id).unwrap();
        assert!(x >= m.x && y >= m.y && x + w <= m.x + m.w && y + h <= m.y + m.h, "{x} {y} {w} {h}");
        assert_eq!(on(&p), Some(Do::Install));
    }
}
