//! The places the program takes on a computer once it is installed: its file, its shortcut, what Windows knows about it
//! and its data. Everything is counted from paths that are handed in, so a test has a site of its own and never comes
//! near the real one.
use crate::update;
use smooth_core::release::Version;
use smooth_core::setup::{Data, Found, Trouble};
use smooth_core::{store, APP};
use smooth_platform::util;
use std::io::{Error, ErrorKind};
use std::path::{Path, PathBuf};
use std::time::Duration;
use windows::Win32::System::Registry::HKEY_CURRENT_USER;

pub const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
/// Task Manager's switch for it.
pub const APPROVED: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run";
/// What *Installed apps* in Windows shows.
pub const REMOVE: &str = r"Software\Microsoft\Windows\CurrentVersion\Uninstall\Ailune";
pub const EXE: &str = "ailune.exe";

/// The part of the registry that belongs to the user.
pub trait Registry {
    fn text(&self, path: &str, name: &str) -> Option<String>;
    fn set_text(&self, path: &str, name: &str, value: &str) -> windows::core::Result<()>;
    fn set_number(&self, path: &str, name: &str, value: u32) -> windows::core::Result<()>;
    fn delete(&self, path: &str, name: &str);
    fn delete_tree(&self, path: &str);
}
pub struct OfUser;
impl Registry for OfUser {
    fn text(&self, path: &str, name: &str) -> Option<String> {
        util::reg_text(HKEY_CURRENT_USER, path, name)
    }
    fn set_text(&self, path: &str, name: &str, value: &str) -> windows::core::Result<()> {
        util::reg_set_text(HKEY_CURRENT_USER, path, name, value)
    }
    fn set_number(&self, path: &str, name: &str, value: u32) -> windows::core::Result<()> {
        util::reg_set_u32(HKEY_CURRENT_USER, path, name, value)
    }
    fn delete(&self, path: &str, name: &str) {
        util::reg_delete(HKEY_CURRENT_USER, path, name);
    }
    fn delete_tree(&self, path: &str) {
        util::reg_delete_tree(HKEY_CURRENT_USER, path);
    }
}

pub struct Site<'a> {
    /// The folder of the program.
    pub home: PathBuf,
    pub shortcut: PathBuf,
    /// The folder of the settings, notes and lists.
    pub data: PathBuf,
    /// The user has named that folder themselves. It may hold more than our files, and is theirs to delete.
    pub chosen: bool,
    pub registry: &'a dyn Registry,
    /// Writes a shortcut: where, and to which program.
    pub link: &'a dyn Fn(&Path, &Path) -> windows::core::Result<()>,
    /// Asks the running copy to leave, and says whether it has.
    pub stop: &'a dyn Fn() -> bool,
    /// Gives Windows its taskbar back, and says whether it has it.
    pub give_back: &'a dyn Fn() -> bool,
}

/// Whether both are the same file. Windows starts a program by whatever spelling it was asked for.
pub fn same(a: &Path, b: &Path) -> bool {
    a == b || a.canonicalize().is_ok_and(|a| b.canonicalize().is_ok_and(|b| a == b))
}
fn said(e: windows::core::Error) -> Error {
    Error::other(e.message())
}

impl Site<'_> {
    pub fn exe(&self) -> PathBuf {
        self.home.join(EXE)
    }
    /// Without the folder Windows names for it, the rest of a path means something else wherever the program is started.
    pub fn sound(&self) -> bool {
        self.home.is_absolute() && self.shortcut.is_absolute()
    }
    fn nowhere(&self) -> Trouble {
        /// What Windows calls a path that leads nowhere.
        const ERROR_PATH_NOT_FOUND: i32 = 3;
        let wrong = if self.home.is_absolute() { self.shortcut.clone() } else { self.exe() };
        Trouble::other(&Error::from_raw_os_error(ERROR_PATH_NOT_FOUND), wrong.display().to_string())
    }
    /// What is installed here now.
    pub fn found(&self) -> Found {
        let exe = self.exe();
        if !self.sound() || !exe.is_file() {
            return Found::Nothing;
        }
        let told = || self.registry.text(REMOVE, "DisplayVersion").and_then(|v| Version::parse(&v));
        util::file_version(&exe).or_else(told).map_or(Found::Unknown, Found::Version)
    }
    /// What Windows shows about it.
    pub fn register(&self, version: &str) -> windows::core::Result<()> {
        let (exe, home) = (self.exe(), self.home.to_string_lossy());
        let path = exe.to_string_lossy();
        for (k, v) in [
            ("DisplayName", APP),
            ("DisplayVersion", version),
            ("Publisher", "Ailune contributors"),
            ("DisplayIcon", &path),
            ("InstallLocation", &home),
            ("UninstallString", &format!("\"{path}\" --uninstall")),
        ] {
            self.registry.set_text(REMOVE, k, v)?;
        }
        let size = exe.metadata().map_or(0, |m| m.len() / 1024) as u32;
        [("EstimatedSize", size), ("NoModify", 1), ("NoRepair", 1)].into_iter().try_for_each(|(k, v)| self.registry.set_number(REMOVE, k, v))
    }

    /// Copy `from` here, with a shortcut and an entry in *Installed apps*.
    pub fn install(&self, from: &Path, version: &str) -> Result<(), Trouble> {
        if !self.sound() {
            return Err(self.nowhere());
        }
        let to = self.exe();
        if !same(from, &to) {
            let trouble = |e: Error| Trouble::copy(&e, to.display().to_string());
            std::fs::create_dir_all(&self.home).map_err(trouble)?;
            let brought = update::bring(from, &to).map_err(trouble)?;
            if !(self.stop)() {
                let _ = std::fs::remove_file(brought);
                return Err(Trouble::Open);
            }
            update::settle(&brought, &to).map_err(trouble)?;
        }
        (self.link)(&self.shortcut, &to).map_err(|e| Trouble::other(&said(e), self.shortcut.display().to_string()))?;
        let entered = self.register(version).and_then(|_| match self.registry.text(RUN, APP) {
            // From now on Windows starts the installed copy, not the downloaded one.
            Some(_) => self.registry.set_text(RUN, APP, &format!("\"{}\"", to.display())),
            None => Ok(()),
        });
        entered.map_err(|e| Trouble::other(&said(e), format!("HKEY_CURRENT_USER\\{REMOVE}")))
    }

    /// Undo all of it, and say what became of the data. `all`: that goes too. `first` runs once it is sure that something
    /// will be removed. `running`: the program that does this is the installed one, whose file can only go after it has
    /// ended. The entry in *Installed apps* goes last: if something fails, it can be tried again there.
    pub fn remove(&self, all: bool, running: bool, first: &dyn Fn()) -> Result<Data, Trouble> {
        let stopped = (self.stop)();
        // Whatever comes of the rest. What the taskbar was like is noted with the data, so that has to wait for it.
        let back = (self.give_back)();
        if !stopped {
            return Err(Trouble::Open);
        }
        if !back {
            return Err(Trouble::Taskbar);
        }
        if !self.sound() {
            return Err(self.nowhere());
        }
        first();
        for path in [APPROVED, RUN] {
            self.registry.delete(path, APP);
        }
        if self.registry.text(RUN, APP).is_some() {
            return Err(Trouble::other(&ErrorKind::PermissionDenied.into(), format!("HKEY_CURRENT_USER\\{RUN}")));
        }
        gone(&self.shortcut).map_err(|e| Trouble::other(&e, self.shortcut.display().to_string()))?;
        let exe = self.exe();
        update::clean_beside(&exe);
        if !running {
            gone(&exe).map_err(|e| Trouble::other(&e, exe.display().to_string()))?;
            // Only goes if nothing else is in it.
            let _ = std::fs::remove_dir(&self.home);
        }
        let data = self.part_with_data(all);
        self.registry.delete_tree(REMOVE);
        Ok(data)
    }

    fn part_with_data(&self, all: bool) -> Data {
        let left = || Data::Left(self.data.display().to_string());
        match all {
            true if self.chosen || !self.ours() => left(),
            true => erase(&self.data).map_or_else(|_| left(), |_| Data::Deleted),
            false => {
                if !self.chosen && self.ours() && self.data.exists() {
                    store::forget(&self.data);
                }
                Data::Kept
            }
        }
    }
    /// The folder is the one this program makes, and nothing of the program or of anybody else is meant by it.
    fn ours(&self) -> bool {
        self.data.is_absolute() && self.data.file_name().is_some_and(|n| n == APP) && !self.home.starts_with(&self.data) && !self.data.starts_with(&self.home)
    }
}

/// Delete a file. That it is not there is fine, and a guard that is about to end is waited for.
fn gone(file: &Path) -> std::io::Result<()> {
    patiently(|| match std::fs::remove_file(file) {
        Err(e) if e.kind() != ErrorKind::NotFound => Err(e),
        _ => Ok(()),
    })
}
/// Delete a folder with all that is in it. A link or a junction inside goes, and what it leads to stays. A folder that is
/// itself one is left alone: somebody has put its files elsewhere, and that place is not ours to clear.
fn erase(dir: &Path) -> std::io::Result<()> {
    match dir.symlink_metadata() {
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(e),
        Ok(m) if !m.file_type().is_dir() => return Err(ErrorKind::NotADirectory.into()),
        Ok(_) => {}
    }
    patiently(|| match std::fs::remove_dir_all(dir) {
        Err(e) if e.kind() != ErrorKind::NotFound => Err(e),
        _ => Ok(()),
    })
}
fn patiently(mut does: impl FnMut() -> std::io::Result<()>) -> std::io::Result<()> {
    for _ in 0..if cfg!(test) { 2 } else { 20 } {
        if does().is_ok() {
            return Ok(());
        }
        std::thread::sleep(Duration::from_millis(250));
    }
    does()
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use std::cell::{Cell, RefCell};
    use std::collections::BTreeMap;
    use std::process::Command;

    /// A registry that only the test knows.
    #[derive(Default)]
    pub struct Made(RefCell<BTreeMap<(String, String), String>>);
    impl Registry for Made {
        fn text(&self, path: &str, name: &str) -> Option<String> {
            self.0.borrow().get(&(path.into(), name.into())).cloned()
        }
        fn set_text(&self, path: &str, name: &str, value: &str) -> windows::core::Result<()> {
            self.0.borrow_mut().insert((path.into(), name.into()), value.into());
            Ok(())
        }
        fn set_number(&self, path: &str, name: &str, value: u32) -> windows::core::Result<()> {
            self.set_text(path, name, &value.to_string())
        }
        fn delete(&self, path: &str, name: &str) {
            self.0.borrow_mut().remove(&(path.into(), name.into()));
        }
        fn delete_tree(&self, path: &str) {
            self.0.borrow_mut().retain(|k, _| k.0 != path);
        }
    }

    struct Yard {
        dir: PathBuf,
        registry: Made,
        stops: Cell<bool>,
        given: Cell<u32>,
    }
    impl Yard {
        fn new(test: &str) -> Yard {
            let dir = std::env::temp_dir().join(format!("ailune-site-{test}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::write(dir.join("download.exe"), "the new one").unwrap();
            Yard { dir, registry: Made::default(), stops: Cell::new(true), given: Cell::new(0) }
        }
        fn on<T>(&self, chosen: bool, does: impl FnOnce(&Site) -> T) -> T {
            let link = |at: &Path, to: &Path| std::fs::write(at, to.to_string_lossy().as_bytes()).map_err(|e| windows::core::Error::new(windows::Win32::Foundation::E_FAIL, e.to_string()));
            does(&Site {
                home: self.dir.join(r"Programs\Ailune"),
                shortcut: self.dir.join("Ailune.lnk"),
                data: self.dir.join("Ailune"),
                chosen,
                registry: &self.registry,
                link: &link,
                stop: &|| self.stops.get(),
                // As in the real one: the note goes when Windows has its taskbar back. Here it is for the test to delete.
                give_back: &|| {
                    self.given.set(self.given.get() + 1);
                    !self.has(r"Ailune\taskbar.txt")
                },
            })
        }
        fn install(&self) -> Result<(), Trouble> {
            self.on(false, |s| s.install(&self.dir.join("download.exe"), "0.2.0"))
        }
        fn data(&self) -> PathBuf {
            let data = self.dir.join("Ailune");
            std::fs::create_dir_all(data.join("calendars")).unwrap();
            std::fs::write(data.join("config.toml"), "mine").unwrap();
            std::fs::write(data.join("crash.txt"), "old").unwrap();
            data
        }
        fn has(&self, what: &str) -> bool {
            self.dir.join(what).exists()
        }
    }
    impl Drop for Yard {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.dir);
        }
    }
    /// A junction, which unlike a symbolic link needs no rights.
    fn junction(at: &Path, to: &Path) {
        let done = Command::new("cmd.exe").args(["/C", "mklink", "/J"]).arg(at).arg(to).output().unwrap();
        assert!(done.status.success() && at.symlink_metadata().unwrap().file_type().is_symlink());
    }

    #[test]
    fn installs_and_takes_all_of_it_away_again() {
        let y = Yard::new("whole");
        assert_eq!(y.on(false, |s| s.found()), Found::Nothing);
        y.install().unwrap();
        assert!(y.has(r"Programs\Ailune\ailune.exe") && y.has("Ailune.lnk") && y.has("download.exe"));
        assert_eq!(y.on(false, |s| s.found()), Found::Version(Version(0, 2, 0)));
        assert!(y.registry.text(REMOVE, "UninstallString").unwrap().ends_with("ailune.exe\" --uninstall"));
        assert_eq!(y.registry.text(RUN, APP), None, "nobody asked for that");
        y.data();
        assert_eq!(y.on(false, |s| s.remove(false, false, &|| ())), Ok(Data::Kept));
        assert!(!y.has(r"Programs\Ailune") && !y.has("Ailune.lnk") && y.registry.0.borrow().is_empty());
        assert!(y.has(r"Ailune\config.toml") && !y.has(r"Ailune\crash.txt"));
    }
    #[test]
    fn starts_the_installed_copy_with_windows_if_another_one_was() {
        let y = Yard::new("run");
        y.registry.set_text(RUN, APP, "\"C:\\Downloads\\ailune.exe\" --run").unwrap();
        y.install().unwrap();
        let entry = y.registry.text(RUN, APP).unwrap();
        assert!(entry.ends_with("Programs\\Ailune\\ailune.exe\""), "{entry}");
    }
    #[test]
    fn a_copy_that_does_not_end_is_left_as_it_is() {
        let y = Yard::new("open");
        y.install().unwrap();
        std::fs::write(y.dir.join("download.exe"), "a newer one").unwrap();
        y.stops.set(false);
        assert_eq!(y.install(), Err(Trouble::Open));
        let home = y.dir.join(r"Programs\Ailune");
        assert_eq!(std::fs::read_to_string(home.join(EXE)).unwrap(), "the new one");
        assert_eq!(std::fs::read_dir(home).unwrap().count(), 1);
        assert_eq!(y.on(false, |s| s.remove(true, false, &|| panic!("nothing is undone"))), Err(Trouble::Open));
        assert_eq!(y.given.get(), 1, "the taskbar comes back all the same");
        assert!(y.has(r"Programs\Ailune\ailune.exe") && y.has("Ailune.lnk") && y.registry.text(REMOVE, "DisplayName").is_some());
    }
    #[test]
    fn nothing_goes_while_windows_is_without_its_taskbar() {
        let y = Yard::new("taskbar");
        y.install().unwrap();
        let note = y.data().join("taskbar.txt");
        std::fs::write(&note, "2").unwrap();
        for all in [true, false] {
            assert_eq!(y.on(false, |s| s.remove(all, false, &|| panic!("nothing is undone"))), Err(Trouble::Taskbar));
            assert_eq!(std::fs::read_to_string(&note).unwrap(), "2");
            assert!(y.has(r"Ailune\config.toml") && y.has(r"Ailune\crash.txt") && y.has(r"Programs\Ailune\ailune.exe") && y.has("Ailune.lnk"));
            assert!(y.registry.text(REMOVE, "UninstallString").is_some());
        }
        // Explorer is there again.
        std::fs::remove_file(&note).unwrap();
        assert_eq!(y.on(false, |s| s.remove(true, false, &|| ())), Ok(Data::Deleted), "and can be tried again");
    }
    #[test]
    fn touches_nothing_without_the_folders_of_windows() {
        let y = Yard::new("nowhere");
        y.data();
        let nowhere = PathBuf::from(r"Programs\Ailune-of-a-test");
        y.on(false, |s| {
            let lost = [(nowhere.clone(), s.shortcut.clone()), (s.home.clone(), PathBuf::from("Ailune-of-a-test.lnk"))];
            for (home, shortcut) in lost {
                let s = Site { home, shortcut, data: s.data.clone(), ..*s };
                assert!(matches!(s.install(&y.dir.join("download.exe"), "0.2.0"), Err(Trouble::Other { .. })));
                assert!(matches!(s.remove(true, false, &|| panic!("nothing is undone")), Err(Trouble::Other { .. })));
                assert_eq!(s.found(), Found::Nothing);
            }
            // Nor is a folder forgotten that is ours only by its name.
            let s = Site { home: s.home.clone(), shortcut: s.shortcut.clone(), data: PathBuf::from("Ailune"), ..*s };
            assert_eq!(s.part_with_data(false), Data::Kept);
        });
        assert!(!nowhere.exists() && y.has(r"Ailune\config.toml") && y.registry.0.borrow().is_empty() && !y.has("Programs"));
    }
    #[test]
    fn what_cannot_be_removed_stays_in_the_list_of_windows() {
        let y = Yard::new("stuck");
        y.install().unwrap();
        let data = y.data();
        std::fs::remove_file(y.dir.join("Ailune.lnk")).unwrap();
        // A folder in its place cannot be deleted as a file.
        std::fs::create_dir(y.dir.join("Ailune.lnk")).unwrap();
        let done = y.on(false, |s| s.remove(true, false, &|| ()));
        assert!(matches!(&done, Err(Trouble::Other { file, .. }) if file.ends_with("Ailune.lnk")), "{done:?}");
        assert!(y.registry.text(REMOVE, "UninstallString").is_some() && data.join("config.toml").exists());
        std::fs::remove_dir(y.dir.join("Ailune.lnk")).unwrap();
        assert_eq!(y.on(false, |s| s.remove(true, false, &|| ())), Ok(Data::Deleted), "and can be tried again");
        assert!(!data.exists());
    }
    #[test]
    fn deletes_no_more_than_the_folder_of_the_data() {
        let y = Yard::new("links");
        let (data, other) = (y.data(), y.dir.join("Photos"));
        std::fs::create_dir(&other).unwrap();
        std::fs::write(other.join("me.jpg"), "me").unwrap();
        junction(&data.join("calendars").join("photos"), &other);
        assert_eq!(y.on(false, |s| s.remove(true, false, &|| ())), Ok(Data::Deleted));
        assert!(!data.exists() && y.has(r"Photos\me.jpg"), "a junction goes, and what it leads to stays");
        // The folder itself is one.
        junction(&data, &other);
        assert_eq!(y.on(false, |s| s.remove(true, false, &|| ())), Ok(Data::Left(data.display().to_string())));
        assert!(y.has(r"Photos\me.jpg"));
        std::fs::remove_dir(&data).unwrap();
    }
    #[test]
    fn never_deletes_a_folder_the_user_has_named() {
        let y = Yard::new("chosen");
        let data = y.data();
        for all in [true, false] {
            let done = y.on(true, |s| s.remove(all, false, &|| ())).unwrap();
            assert_eq!(done, if all { Data::Left(data.display().to_string()) } else { Data::Kept });
            assert!(data.join("config.toml").exists() && data.join("crash.txt").exists());
        }
    }
    #[test]
    fn a_folder_that_cannot_be_ours_is_left() {
        let y = Yard::new("odd");
        for data in [PathBuf::from("Ailune"), PathBuf::new(), y.dir.clone(), y.dir.join(r"Programs\Ailune")] {
            y.on(false, |s| assert!(!Site { data: data.clone(), home: s.home.clone(), shortcut: s.shortcut.clone(), ..*s }.ours(), "{data:?}"));
        }
        y.on(false, |s| assert!(s.ours()));
    }
    #[test]
    fn a_file_in_use_is_told() {
        use std::os::windows::fs::OpenOptionsExt;
        let y = Yard::new("busy");
        let data = y.data();
        let held = std::fs::OpenOptions::new().read(true).share_mode(1).open(data.join("config.toml")).unwrap();
        assert_eq!(y.on(false, |s| s.remove(true, false, &|| ())), Ok(Data::Left(data.display().to_string())));
        drop(held);
    }
    #[test]
    fn the_running_program_leaves_its_own_file_for_later() {
        let y = Yard::new("self");
        y.install().unwrap();
        assert_eq!(y.on(false, |s| s.remove(false, true, &|| ())), Ok(Data::Kept));
        assert!(y.has(r"Programs\Ailune\ailune.exe") && y.registry.0.borrow().is_empty());
    }
    #[test]
    fn a_program_is_the_same_however_it_is_spelled() {
        let y = Yard::new("same");
        let exe = y.dir.join("download.exe");
        assert!(same(&exe, Path::new(&exe.to_string_lossy().to_uppercase())));
        assert!(same(&exe, &y.dir.join(".").join("download.exe")) && !same(&exe, &y.dir.join("other.exe")));
    }
}
