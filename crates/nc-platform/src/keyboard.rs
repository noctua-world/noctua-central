//! The keyboard layout's own labels: what each key of the vocabulary prints
//! in the layout in use when it is asked (`NOCTUA.md §12.8`, §12.9), so the
//! interface draws a key as the person's board shows it and never only as a
//! US board does.
//!
//! | System | What is asked |
//! |---|---|
//! | X11 | the X server's keyboard map, by this crate's own client of the protocol: the keysym the key's first column holds, written as the character it is |
//! | Windows | `ToUnicodeEx`, for the virtual key the layout has at the key's scan code, with nothing held and the keyboard's state left as it was |
//! | macOS | `UCKeyTranslate`, over the current keyboard layout's own table, with nothing held and no dead key begun |
//! | Wayland | nothing: a Wayland session tells a window its layout only through the keyboard it has the focus of, which no request reaches, so every key is labelled as a US board labels it, and said so ([`Unread::Wayland`]) |
//!
//! **A key is a place on the board** ([`nc_schema::keys::Key`]), asked for
//! by the code each system gives that place ([`crate::leader::physical`]);
//! only a key a layout moves prints a character a layout chooses
//! ([`prints`]) — a letter, a digit, a punctuation key — and every other key
//! (Space, the arrows, the function keys) is labelled by its name, the same
//! on every layout.
//!
//! **A label is one character a reader sees** ([`label_of`]): the one the
//! key prints with nothing held, upper-cased as a key cap shows it where it
//! has one upper-case character, and a dead key's own accent where the key
//! is one. Whatever else a system answers — nothing, two characters, a
//! character no reader sees — is no label, and that key is labelled as a US
//! board labels it ([`Labels::unlabelled`] counts them).
//!
//! **Read at each asking, never kept**: a layout switched since the last
//! read is the one the next read answers.
//!
//! # Where it is asked
//!
//! **On macOS, on the main thread**: the system's input sources are read on
//! that thread alone, which the desktop's event loop is, so a caller written
//! for every system asks on the thread its event loop runs on. On Windows a
//! read asks for the layout of the thread whose window is in front, which is
//! the person's typing now; and on X11 it is one connection, opened and
//! closed for the read.
//!
//! # What this answers (`§2.4`)
//!
//! - **It reads, and changes nothing**: no keyboard state, no dead key begun,
//!   no map written, and nothing kept.
//! - **What a system answers is untrusted**: a label is one visible
//!   character or none, so nothing a layout holds draws as anything else; an
//!   X server's every length is held to a bound before it is read, as the
//!   Leader's client holds them.
//! - **A session that cannot be named, or a system that cannot be asked, is
//!   no layout**: every key is then labelled as a US board labels it, with
//!   why ([`Unread`]).
//!
//! # What it does not
//!
//! - **On X11, a layout switched by a group of the keyboard extension**: the
//!   core protocol's map holds every group of the keymap, and the group in
//!   use is said only by that extension, which this client does not speak;
//!   the first group's labels are the ones read. A layout set anew —
//!   `setxkbmap`, a desktop's settings — is a new map, read at the next read.
//! - **A Wayland session's layout**, as the table above says; under Xwayland
//!   the server's map is the compositor's own copy, which is not asked.

use std::ffi::OsString;

use nc_schema::keys::Key;

use crate::clipboard::System;
use crate::leader::{Delivery, delivery_on, physical};

/// Why the layout was not read: every key is then labelled as a US board
/// labels it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Unread {
    /// A Wayland session, which tells a window its layout through no request
    /// (decided for Stage 16).
    Wayland,
    /// The environment names no graphical session, so nothing is guessed and
    /// nothing is asked.
    NoSession,
    /// The system could not be asked, or answered what this does not read.
    Failed(String),
}

/// What the layout in use labels each key of the vocabulary with, as one
/// read found it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Labels {
    /// Each key that prints a character and the label its layout gives it,
    /// in [`Key::ALL`]'s order; a key with none is not here.
    labelled: Vec<(Key, String)>,
    /// How many keys that print a character the layout gave no label.
    unlabelled: usize,
    /// Why the layout was not read, where it was not.
    unread: Option<Unread>,
}

impl Labels {
    /// No layout read, for `why`: every key labelled as a US board labels it.
    #[must_use]
    pub fn unread(why: Unread) -> Self {
        Self {
            labelled: Vec::new(),
            unlabelled: Key::ALL.into_iter().filter(|key| prints(*key)).count(),
            unread: Some(why),
        }
    }

    /// The labels `texts` make — each key that prints a character beside what
    /// its layout's system answered for it — each held to [`label_of`]; a key
    /// that prints none is never labelled, whatever its system answered.
    #[must_use]
    pub fn of(texts: impl IntoIterator<Item = (Key, Option<String>)>) -> Self {
        let mut found: Vec<(Key, Option<String>)> = texts
            .into_iter()
            .filter(|(key, _)| prints(*key))
            .map(|(key, text)| (key, text.as_deref().and_then(label_of)))
            .collect();
        found.sort_by_key(|(key, _)| *key);
        found.dedup_by_key(|(key, _)| *key);
        let printed = Key::ALL.into_iter().filter(|key| prints(*key)).count();
        let labelled: Vec<(Key, String)> = found
            .into_iter()
            .filter_map(|(key, label)| label.map(|label| (key, label)))
            .collect();
        Self {
            unlabelled: printed - labelled.len(),
            labelled,
            unread: None,
        }
    }

    /// The label `key` has in the layout read; none where it has none, or
    /// prints no character — it is then labelled as a US board labels it.
    #[must_use]
    pub fn label(&self, key: Key) -> Option<&str> {
        self.labelled
            .iter()
            .find(|(labelled, _)| *labelled == key)
            .map(|(_, label)| label.as_str())
    }

    /// Every key the layout read labels, and its label, in [`Key::ALL`]'s
    /// order.
    pub fn iter(&self) -> impl Iterator<Item = (Key, &str)> {
        self.labelled
            .iter()
            .map(|(key, label)| (*key, label.as_str()))
    }

    /// How many keys that print a character are labelled as a US board
    /// labels them, the layout giving them no label: every one where the
    /// layout was not read.
    #[must_use]
    pub const fn unlabelled(&self) -> usize {
        self.unlabelled
    }

    /// Why the layout was not read, where it was not.
    #[must_use]
    pub const fn why_unread(&self) -> Option<&Unread> {
        self.unread.as_ref()
    }
}

/// Whether `key` prints a character a layout chooses: a key a layout moves,
/// which Windows is asked for by its scan code ([`crate::leader::physical`]).
///
/// Every other key is labelled by its name, on every layout.
#[must_use]
pub const fn prints(key: Key) -> bool {
    physical(key).windows.is_none()
}

/// Whether `character` is a mark drawn on the character before it, which
/// alone draws as nothing a reader can name: the combining marks' blocks.
const fn combines(character: char) -> bool {
    matches!(
        character as u32,
        0x0300..=0x036F | 0x1AB0..=0x1AFF | 0x1DC0..=0x1DFF | 0x20D0..=0x20FF | 0xFE20..=0xFE2F
    )
}

/// The label `text`, what a layout's system answered for a key, is: **its
/// one character, where it is one a reader sees** — no space, no control, no
/// mark that combines with the character before it, nothing
/// `nc_schema::unseen` answers for — upper-cased where it has one upper-case
/// character, as a key cap shows it; and none for any other text.
#[must_use]
pub fn label_of(text: &str) -> Option<String> {
    let mut characters = text.chars();
    let (Some(character), None) = (characters.next(), characters.next()) else {
        return None;
    };
    if character.is_whitespace() || nc_schema::unseen(character) || combines(character) {
        return None;
    }
    let mut upper = character.to_uppercase();
    let shown = match (upper.next(), upper.next()) {
        (Some(one), None) => one,
        _ => character,
    };
    Some(shown.to_string())
}

/// The labels of the layout in use, in the session the environment
/// `variable` reads names.
///
/// **On macOS, called on the main thread** (the module header says why).
/// Never fails: a layout not read is every key labelled as a US board labels
/// it, with why.
#[must_use]
pub fn read(variable: &dyn Fn(&str) -> Option<OsString>) -> Labels {
    read_on(crate::clipboard::SYSTEM, variable)
}

/// The labels [`read`] answers, on `system`: the one this was built for,
/// outside a test.
///
/// **The system is an argument**, so what a Linux session is answered —
/// Wayland's, or none — is decided, and tested, in code every system runs.
fn read_on(system: System, variable: &dyn Fn(&str) -> Option<OsString>) -> Labels {
    match system {
        System::Linux => match delivery_on(system, variable) {
            Ok(Delivery::CompositorBinding) => Labels::unread(Unread::Wayland),
            Err(_) => Labels::unread(Unread::NoSession),
            Ok(Delivery::GlobalHotkey) => match crate::x11::session::labels(variable) {
                Ok(texts) => Labels::of(texts),
                Err(refused) => Labels::unread(Unread::Failed(refused.to_string())),
            },
        },
        System::MacOs | System::Windows => native(),
    }
}

/// What the layout of the window in front labels each key with, as
/// `ToUnicodeEx` says.
#[cfg(windows)]
fn native() -> Labels {
    Labels::of(crate::windows::layout_texts())
}

/// What the current keyboard layout labels each key with, as `UCKeyTranslate`
/// says.
#[cfg(target_os = "macos")]
fn native() -> Labels {
    match crate::macos::layout_texts() {
        Ok(texts) => Labels::of(texts),
        Err(why) => Labels::unread(Unread::Failed(why)),
    }
}

/// The layout of a system whose sessions are X's or Wayland's, which
/// [`read_on`] has answered for both: none.
#[cfg(not(any(windows, target_os = "macos")))]
fn native() -> Labels {
    Labels::unread(Unread::Failed(
        "this system's sessions are X's or Wayland's, and each is asked as itself".to_owned(),
    ))
}

#[cfg(test)]
mod tests {
    use std::ffi::OsString;

    use nc_schema::keys::Key;

    use super::{Labels, Unread, label_of, prints, read_on};
    use crate::clipboard::System;

    /// An environment holding `variables` and nothing else.
    fn environment(variables: &[(&str, &str)]) -> impl Fn(&str) -> Option<OsString> {
        let variables: Vec<(String, OsString)> = variables
            .iter()
            .map(|(name, value)| ((*name).to_owned(), OsString::from(value)))
            .collect();
        move |name: &str| {
            variables
                .iter()
                .find(|(held, _)| held == name)
                .map(|(_, value)| value.clone())
        }
    }

    /// The keys that print a character are the letters, the digits and the
    /// eleven punctuation keys of a US board — forty-seven — and no other.
    #[test]
    fn a_key_prints_a_character_where_a_layout_moves_it() {
        let printing: Vec<&str> = Key::ALL
            .into_iter()
            .filter(|key| prints(*key))
            .map(Key::code)
            .collect();
        assert_eq!(printing.len(), 47, "{printing:?}");
        for code in [
            "KeyA",
            "KeyZ",
            "Digit0",
            "Digit9",
            "Minus",
            "Equal",
            "BracketLeft",
            "BracketRight",
            "Backslash",
            "Semicolon",
            "Quote",
            "Backquote",
            "Comma",
            "Period",
            "Slash",
        ] {
            assert!(printing.contains(&code), "{code}");
        }
        for key in [Key::Space, Key::Tab, Key::Enter, Key::ArrowLeft, Key::F1] {
            assert!(!prints(key), "{key:?}");
        }
    }

    /// A label is one character a reader sees, upper-cased as a key cap shows
    /// it where it has one upper-case character; anything else is none.
    #[test]
    fn a_label_is_one_character_a_reader_sees() {
        for (text, label) in [
            ("a", "A"),
            ("ы", "Ы"),
            ("é", "É"),
            ("α", "Α"),
            (";", ";"),
            ("1", "1"),
            ("^", "^"),
            ("´", "´"),
            ("ß", "ß"),
            ("ض", "ض"),
        ] {
            assert_eq!(label_of(text).as_deref(), Some(label), "{text:?}");
        }
        for text in [
            "", " ", "\t", "\r", "\u{8}", "ab", "\u{301}", "\u{200b}", "\u{3164}", "\u{a0}",
        ] {
            assert_eq!(label_of(text), None, "{text:?}");
        }
    }

    /// The labels a read makes: each key that prints a character with its
    /// label, a text that is none counted as unlabelled, and a key that
    /// prints none never labelled, whatever its system answered.
    #[test]
    fn the_labels_are_what_the_layout_answered_for_each_printing_key() {
        let labels = Labels::of([
            (Key::KeyS, Some("ы".to_owned())),
            (Key::Quote, Some("´".to_owned())),
            (Key::Minus, None),
            (Key::Equal, Some("two".to_owned())),
            (Key::Space, Some("x".to_owned())),
            (Key::KeyS, Some("s".to_owned())),
        ]);
        assert_eq!(labels.label(Key::KeyS), Some("Ы"), "the first answer kept");
        assert_eq!(labels.label(Key::Quote), Some("´"));
        assert_eq!(labels.label(Key::Minus), None);
        assert_eq!(labels.label(Key::Equal), None);
        assert_eq!(labels.label(Key::Space), None, "Space prints no label");
        assert_eq!(
            labels.iter().collect::<Vec<_>>(),
            [(Key::KeyS, "Ы"), (Key::Quote, "´")]
        );
        assert_eq!(labels.unlabelled(), 45, "forty-seven, two labelled");
        assert_eq!(labels.why_unread(), None);
        let none = Labels::unread(Unread::Wayland);
        assert_eq!(none.unlabelled(), 47);
        assert_eq!(none.label(Key::KeyA), None);
        assert_eq!(none.why_unread(), Some(&Unread::Wayland));
    }

    /// A Linux session that is Wayland's is no layout read, and said so; one
    /// that names no display is none either; and neither is asked of any
    /// server — on whichever system this runs, since it is decided before a
    /// system is asked.
    #[test]
    fn a_wayland_session_and_none_are_no_layout_read() {
        for variables in [
            &[("WAYLAND_DISPLAY", "wayland-1"), ("DISPLAY", ":0")][..],
            &[("XDG_SESSION_TYPE", "wayland"), ("DISPLAY", ":0")],
        ] {
            assert_eq!(
                read_on(System::Linux, &environment(variables)).why_unread(),
                Some(&Unread::Wayland),
                "{variables:?}"
            );
        }
        assert_eq!(
            read_on(System::Linux, &environment(&[])).why_unread(),
            Some(&Unread::NoSession)
        );
        let refused = read_on(
            System::Linux,
            &environment(&[("DISPLAY", "/nonexistent/nc-platform/no-server")]),
        );
        assert!(
            matches!(refused.why_unread(), Some(Unread::Failed(why)) if why.contains("no X server answers at")),
            "{refused:?}"
        );
        assert_eq!(refused.unlabelled(), 47);
    }

    /// This system answers the labels of the layout in use.
    ///
    /// **Linux asks a real X server of its own**, whose map is a US board's
    /// until the test sets a key anew on it, and reads the key anew at the
    /// next read; **Windows asks the session's layout**, whatever it is, and
    /// is held to what every layout answers — a letter at every letter's
    /// place and a character at every digit's, each one character a reader
    /// sees. **macOS reads its layout on the main thread alone**
    /// ([`crate::system::A_TEST_THREAD_READS_THE_LAYOUT`]), which a test's is
    /// not: it stands aside, says so, and the desktop's suite reads it there.
    #[test]
    #[expect(
        clippy::disallowed_methods,
        reason = "the part of this a system does not run is said in the test's own output, by \
                  the system's name, as a suite that stands aside says it"
    )]
    fn this_system_answers_the_layouts_labels() {
        use std::io::Write as _;

        if crate::clipboard::SYSTEM == System::Linux {
            crate::x11::served::a_real_server_answers_its_layout_and_a_key_set_anew();
            return;
        }
        if !crate::system::A_TEST_THREAD_READS_THE_LAYOUT {
            let mut out = std::io::stdout().lock();
            let _ = writeln!(
                out,
                "skipped, not applicable on {}: the layout is read on the main thread alone, \
                 which a test's is not, and the desktop's suite reads it there",
                std::env::consts::OS
            );
            return;
        }
        let labels = super::read(&environment(&[]));
        assert_eq!(labels.why_unread(), None, "{labels:?}");
        for key in Key::ALL
            .into_iter()
            .filter(|key| key.code().starts_with("Key") || key.code().starts_with("Digit"))
        {
            let label = labels.label(key).unwrap_or_else(|| {
                panic!("{key:?}: every layout prints a character there: {labels:?}")
            });
            assert_eq!(label.chars().count(), 1, "{key:?}: {label:?}");
        }
    }
}
