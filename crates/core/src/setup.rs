//! The screens that install and remove the program: which one comes first, which one follows, and what the keys do on
//! each. Nothing here touches a file.
use crate::release::Version;

/// What is found where the program would be installed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Found {
    Nothing,
    Version(Version),
    /// A program that does not say which one it is.
    Unknown,
}

/// What came of the settings, notes and lists.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Data {
    Kept,
    Deleted,
    /// They were to go, but something of them is still in this folder.
    Left(String),
}

/// What went wrong.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Trouble {
    /// A copy is running and does not end.
    Open,
    /// Windows has not taken its taskbar back. What that takes is noted with the data, so nothing was removed.
    Taskbar,
    /// The program could not be put in its place. What was there before still is.
    Copy { full: bool, why: String, file: String },
    /// Anything after that, or while removing.
    Other { why: String, file: String },
}
impl Trouble {
    pub fn copy(e: &std::io::Error, file: String) -> Trouble {
        Trouble::Copy { full: full(e), why: reason(e), file }
    }
    pub fn other(e: &std::io::Error, file: String) -> Trouble {
        Trouble::Other { why: reason(e), file }
    }
}

/// Whether there was no room left: the disk is full, or what the user may use of it.
fn full(e: &std::io::Error) -> bool {
    matches!(e.kind(), std::io::ErrorKind::StorageFull | std::io::ErrorKind::QuotaExceeded) || matches!(e.raw_os_error(), Some(39 | 112 | 1295))
}
/// What Windows says, without the number that Rust puts behind it.
fn reason(e: &std::io::Error) -> String {
    let said = e.to_string();
    let plain = said.rsplit_once(" (os error ").map_or(said.as_str(), |(s, _)| s);
    plain.trim().trim_end_matches('.').to_string()
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Step {
    Welcome,
    /// An older one is installed.
    Update(Version),
    /// This very one is.
    Same,
    /// A newer one is: going back has to be asked for.
    Newer(Version),
    Installing,
    Ready,
    InstallFailed(Trouble),
    /// `all`: the settings, notes and lists are to go too.
    Confirm {
        all: bool,
    },
    Removing,
    Removed(Data),
    RemoveFailed(Trouble),
}

/// What can be done on them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Do {
    Install,
    /// Start it beside the taskbar, without installing anything.
    Try,
    /// Start the copy that is installed.
    Open,
    Keep,
    DeleteAll,
    Remove,
    Licence,
    Close,
}

impl Step {
    /// The screen for somebody who has opened a program that is not installed.
    pub fn first(found: Found, own: Version) -> Step {
        match found {
            Found::Nothing | Found::Unknown => Step::Welcome,
            Found::Version(v) if v < own => Step::Update(v),
            Found::Version(v) if v > own => Step::Newer(v),
            Found::Version(_) => Step::Same,
        }
    }
    /// The same for somebody who has already said to install: only going back is still asked.
    pub fn asked_to_install(found: Found, own: Version) -> Step {
        match Step::first(found, own) {
            newer @ Step::Newer(_) => newer,
            _ => Step::Installing,
        }
    }
    /// Files are being changed: there is nothing to press, and nothing closes the window.
    pub fn working(&self) -> bool {
        matches!(self, Step::Installing | Step::Removing)
    }
    /// What the main button does, and with it Enter.
    pub fn main(&self) -> Option<Do> {
        match self {
            Step::Welcome | Step::Update(_) | Step::InstallFailed(_) => Some(Do::Install),
            // Going back to an older one must not happen by an Enter that was meant for something else.
            Step::Same | Step::Newer(_) => Some(Do::Open),
            Step::Confirm { .. } | Step::RemoveFailed(_) => Some(Do::Remove),
            Step::Removed(_) => Some(Do::Close),
            Step::Installing | Step::Ready | Step::Removing => None,
        }
    }
    /// The one beside it.
    pub fn second(&self) -> Option<Do> {
        match self {
            Step::Welcome => Some(Do::Try),
            Step::Same | Step::Newer(_) => Some(Do::Install),
            Step::Update(_) | Step::InstallFailed(_) | Step::Confirm { .. } | Step::RemoveFailed(_) => Some(Do::Close),
            _ => None,
        }
    }
    /// Whether the window can be closed here, by its button or with Escape.
    pub fn closes(&self) -> bool {
        !self.working() && *self != Step::Ready
    }
    /// It ends without the program being put in place or taken away: a copy that had to leave for it comes back.
    pub fn undone(&self) -> bool {
        matches!(self, Step::InstallFailed(_) | Step::RemoveFailed(Trouble::Taskbar))
    }
    /// Whether the large wing is behind it. Never where something is taken away.
    pub fn winged(&self) -> bool {
        matches!(self, Step::Welcome | Step::Update(_) | Step::Same | Step::Newer(_) | Step::InstallFailed(_))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Error, ErrorKind};

    const OWN: Version = Version(0, 2, 0);

    fn steps() -> Vec<Step> {
        let t = Trouble::Open;
        vec![
            Step::Welcome,
            Step::Update(OWN),
            Step::Same,
            Step::Newer(OWN),
            Step::Installing,
            Step::Ready,
            Step::InstallFailed(t.clone()),
            Step::Confirm { all: false },
            Step::Confirm { all: true },
            Step::Removing,
            Step::Removed(Data::Kept),
            Step::RemoveFailed(t),
        ]
    }

    #[test]
    fn what_is_installed_decides_about_the_first_screen() {
        let first = |f| Step::first(f, OWN);
        assert_eq!(first(Found::Nothing), Step::Welcome);
        assert_eq!(first(Found::Unknown), Step::Welcome);
        assert_eq!(first(Found::Version(Version(0, 1, 9))), Step::Update(Version(0, 1, 9)));
        assert_eq!(first(Found::Version(OWN)), Step::Same);
        assert_eq!(first(Found::Version(Version(0, 10, 0))), Step::Newer(Version(0, 10, 0)), "numbers, not letters");
    }
    #[test]
    fn never_goes_back_to_an_older_version_without_asking() {
        let newer = Found::Version(Version(1, 0, 0));
        assert_eq!(Step::asked_to_install(newer, OWN), Step::Newer(Version(1, 0, 0)));
        assert_ne!(Step::Newer(OWN).main(), Some(Do::Install), "nor with Enter");
        for f in [Found::Nothing, Found::Unknown, Found::Version(OWN), Found::Version(Version(0, 1, 0))] {
            assert_eq!(Step::asked_to_install(f, OWN), Step::Installing);
        }
    }
    #[test]
    fn while_it_works_there_is_nothing_to_press() {
        for s in steps() {
            let quiet = s.working() || s == Step::Ready;
            assert_eq!(s.main().is_none() && s.second().is_none(), quiet, "{s:?}");
            assert_eq!(!s.closes(), quiet, "{s:?}");
        }
    }
    #[test]
    fn the_wing_is_never_there_when_something_is_removed() {
        assert!(steps().iter().filter(|s| s.winged()).all(|s| s.main() != Some(Do::Remove) && s.main() != Some(Do::Close)));
    }
    #[test]
    fn knows_a_full_disk_and_repeats_what_windows_said() {
        for code in [39, 112, 1295] {
            assert!(full(&Error::from_raw_os_error(code)), "{code}");
        }
        assert!(full(&ErrorKind::StorageFull.into()) && !full(&Error::from_raw_os_error(32)));
        let said = reason(&Error::from_raw_os_error(32));
        assert!(!said.contains("os error") && !said.ends_with('.') && !said.is_empty(), "{said}");
    }
}
