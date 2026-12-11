//! The X server's half of the Leader's delivery: a client of the X11 wire
//! protocol written here, in safe Rust, that asks the server for one chord and
//! reads its presses ([`crate::leader`], `NOCTUA.md §12.8`).
//!
//! **Written here because the alternative is a C library or a crate of
//! bindings to one**, and what a Leader needs of the protocol is seven
//! requests: the connection's setup, `GetModifierMapping`, `GrabKey`,
//! `GetInputFocus` — asked only so the server answers every grab before it —
//! `UngrabKeyboard`, `UngrabKey` and `QueryKeymap`. Each is encoded by a
//! function of this module and held to its bytes by a test beside it.
//!
//! # What is asked of the server, in order
//!
//! 1. **The display** is the one `DISPLAY` names, on this machine and no
//!    other: `:N` or `unix:N`, a screen after it or none, or a socket's path,
//!    read as X's own libraries read one — a name that begins with `/`, or
//!    with `unix:` and then `/`, is the socket's path whole, and the display
//!    is its first. A name with a host in it is refused — this dials no
//!    network — and so is one that does not read.
//! 2. **The socket** is `/tmp/.X11-unix/X<N>`, and where no file is at that
//!    path, on Linux, the abstract socket of the same name, which is how a
//!    server is reached from a mount namespace that has another `/tmp`. A
//!    socket that is a file is spoken to only when the file is this user's or
//!    root's, asked before anything is sent; a file nothing listens at — what
//!    a server that was killed leaves — is no server, and is not gone round
//!    by the abstract name; and a display named by its socket's path is
//!    reached at that path or not at all — the path whole, a `:` in it
//!    included, or, only where no file is at the whole of it and one is at
//!    what stands before a last `.<screen>`, at that.
//! 3. **Who this is**: the `MIT-MAGIC-COOKIE-1` the file `XAUTHORITY` names
//!    holds for this machine and this display, or `.Xauthority` under `HOME`.
//!    With no cookie the setup is sent with none, which a server that admits
//!    its own user by the socket's credentials accepts.
//! 4. **Which modifier each key is**: the server's own map, asked for and read
//!    by physical key — the modifier Left Alt is in, the one Left Super is in,
//!    the one Num Lock is in — never the convention that Alt is `Mod1`. The
//!    answer is the reply to that request and no other message: a server
//!    sends every client an event unasked when any client changes a mapping,
//!    which a session's start is full of, and whatever arrives first is read
//!    past ([`reply_to`]).
//! 5. **The grab**: `GrabKey` on every screen's root window, of the Leader's
//!    one key with its modifiers exactly, and again with Caps Lock, with Num
//!    Lock and with both held, since the server matches the modifiers exactly
//!    and a lock left on is not part of the chord. Where the server answers
//!    `BadAccess` — another client holds the chord — whatever part it granted
//!    is let go and the chord is asked for again as in 8, by the thread that
//!    then reads the presses, the registration answered at once and said
//!    granted only once a try is.
//! 6. **Each press**, read on a thread of this module's. A grab that fires
//!    hands this client the whole keyboard until the key goes up; it is handed
//!    back at once (`UngrabKeyboard`), so the keys pressed while the Leader is
//!    held reach the window that has the focus and never this client.
//! 7. **One press for one time the key goes down.** The server fires a grab
//!    again for each repeat of a held key — measured on Xvfb 21.1, every
//!    forty milliseconds past the first two thirds of a second — and each
//!    firing takes the keyboard from the window that has the focus anew. So
//!    with the keyboard the grabs themselves are let go as the press is
//!    reported, and made again once the key is up. That the server is asked,
//!    every [`session::ASKED_EVERY`], with `QueryKeymap`, the one request
//!    that says so to a client the key's release is not sent to.
//! 8. **The chord again, and its loss.** While the key was down the chord
//!    was nobody's, so the server may have granted it to another client, and
//!    then answers `BadAccess` to the grabs made again. Whatever part of the
//!    chord it did grant is let go, and it is asked again every
//!    [`session::TRIED_EVERY`], [`session::TRIES`] times in all; after the
//!    last the connection is closed and the caller is told the chord is
//!    lost, as it is told when the server goes away. A chord another client
//!    held as it was first grabbed is asked for the same way, and told lost
//!    the same way. Nothing ends in silence but a registration dropped.
//!
//! # Physical keys
//!
//! A key is its keycode, and a keycode on a Linux X server — Xorg under
//! `evdev` or `libinput`, Xwayland, Xvfb, Xephyr — is the kernel's code for
//! the key plus eight. So the key grabbed is a place on the board, whatever
//! the layout types with it, and no keysym is ever asked for.
//!
//! # What this answers (`§2.4`)
//!
//! - **A grab is a keylogger's capability, so one chord is all that is
//!   asked.** The one key with a modifier — [`nc_schema::keys::Leader`] cannot
//!   be built without one — and nothing else: no event is selected on any
//!   window and no keyboard is grabbed. The keyboard a firing grab hands over
//!   is handed back before the caller is told, and an event that is not the
//!   Leader's press is dropped unread but for the two bytes that say so. The
//!   keys' state is asked for only between the Leader's press and its
//!   release, and of the answer one bit is read, the Leader's own key's.
//! - **Every length the server sends is untrusted.** A reply longer than the
//!   longest this asks for, a setup that ends before its own counts do, a map
//!   whose length disagrees with its header: each ends the connection and the
//!   registration, and nothing is allocated for a length before it is held to
//!   a bound.
//! - **Another program holding the chord** is the server's `BadAccess` to the
//!   grab, and is refused as [`Refused::Taken`] with every grab this made let
//!   go — told once the chord was asked for again for five seconds: the
//!   chord is never shared and never taken from its holder.
//! - **The cookie is sent to this user's server or the system's**, where the
//!   socket is a file: one another account made in `/tmp/.X11-unix` — a
//!   directory every account may write in — is refused before a byte is
//!   sent. The file it is read from is read up to a bound.
//! - **A registration that stops delivering says so.** The caller is told
//!   when the server went away and when the chord was lost to another
//!   client, once, and no registration is left looking held.
//! - **A server whose map cannot say which modifier Alt or Super is**, for a
//!   chord that holds it, or puts the two in one, for a chord that holds
//!   either, is refused: grabbing by a guess would grab another chord. A
//!   chord that holds neither asks the map for neither. And a map that puts
//!   Num Lock in Alt's modifier or in Super's has no Num Lock to grab with,
//!   for any chord: the chord with that modifier added is another chord.
//!
//! # What it does not
//!
//! - **Another account answering at the abstract socket's name** while no
//!   server holds it and no file is at the socket's path in `/tmp`: an
//!   abstract name is anyone's to bind and has no owner to ask after, so that
//!   account is sent this display's cookie, if the file still holds one, and
//!   can send presses. It reaches no key the person types. A socket file a
//!   server that is gone left at the path is not such a case: it is never
//!   gone round.
//! - **A server that numbers its keys another way** — the retired `kbd`
//!   driver, a server of another system — where the keycode sent is another
//!   key's. Every server a Linux session runs today numbers them as above.
//! - **A process of this user's**, which can ask the server for the same grab
//!   first, send it synthetic presses, or read the keyboard itself: an X
//!   server keeps nothing of one client from another.
//! - **The chord while the Leader's key is down.** From the press until the
//!   grabs are made again — for as long as the key is held, which is seconds
//!   when the Leader is held for what holding it does (`§12.8`), and then one
//!   [`session::ASKED_EVERY`] and an answer — the chord is nobody's. A second
//!   press in it reaches the window with the focus; and another client that
//!   asks for the chord then is granted it, not refused as
//!   [`Refused::Taken`]. That client keeps the chord for as long as it holds
//!   it: this one has it back only if the other lets it go within the tries
//!   above, and is otherwise told it lost it. A registration that asks for
//!   the chord again because this one held it as it was first grabbed (5)
//!   is such a client where one of its tries, every
//!   [`session::TRIED_EVERY`] for five seconds, falls then. Where the key
//!   comes up before a repeat of it fires that one's grabs, that one keeps
//!   the chord. Where a repeat does (7), that one lets every grab go and
//!   tells its caller of a press, and once the key is up the two grab
//!   again, the first the server grants the chord to keeping it. Keeping
//!   the grabs through the hold would close this, at the price of the focus
//!   taken from the window twenty-five times a second while the key
//!   repeats.
//! - **While the Leader is held, its own repeats**, which reach the window
//!   with the focus as any key's do.
//! - **A modifier map changed after the registration.** The masks are read
//!   once, as the chord is grabbed. The server tells every client of a
//!   change (`MappingNotify`), and here that event is dropped with every
//!   other that is not the Leader's press: the grabs stay on the bits the
//!   map had, so where a later `xmodmap` or layout moves Alt, Super or Num
//!   Lock to another modifier the chord grabbed is the old map's — unheard,
//!   or heard for other keys held — and no loss is told. Dropping the
//!   registration and registering again reads the map anew.
//! - **A display named by a path that is not absolute**, which X's libraries
//!   read after `unix:` and this refuses: the socket dialled is never one
//!   that depends on the directory this process happens to be in.

use std::io::Read;

use nc_schema::keys::{Modifier, Modifiers};

use crate::leader::Refused;

/// The name of the one authorization this client speaks.
const MIT_MAGIC_COOKIE_1: &[u8] = b"MIT-MAGIC-COOKIE-1";

/// An entry of the authorization file for a display on this machine, named by
/// the machine's host name.
const FAMILY_LOCAL: u16 = 256;

/// An entry of the authorization file for any machine's display.
const FAMILY_WILD: u16 = 65535;

/// The error a server answers a grab with when another client holds it.
const BAD_ACCESS: u8 = 10;

/// The event a key going down is.
pub(crate) const KEY_PRESS: u8 = 2;

/// The event that carries a length of its own, which nothing here asks for.
const GENERIC_EVENT: u8 = 35;

/// The modifier bit Shift is, fixed by the protocol.
const SHIFT: u16 = 1 << 0;

/// The modifier bit Caps Lock is, fixed by the protocol.
const LOCK: u16 = 1 << 1;

/// The modifier bit Control is, fixed by the protocol.
const CONTROL: u16 = 1 << 2;

/// What a Linux X server adds to the kernel's code for a key to make its
/// keycode.
const EVDEV_OFFSET: u8 = 8;

/// The kernel's code for Left Alt, by which the server's map is asked which
/// modifier Alt is.
const EVDEV_LEFT_ALT: u8 = 56;

/// The kernel's code for Left Super, by which the map is asked which
/// modifier Super is.
const EVDEV_LEFT_SUPER: u8 = 125;

/// The kernel's code for Num Lock, by which the map is asked which modifier,
/// if any, Num Lock is.
const EVDEV_NUM_LOCK: u8 = 69;

/// The most bytes a reply or an event may carry past its first thirty-two.
///
/// The longest this asks for is the modifier map's: eight modifiers of at
/// most 255 keycodes each, 2040 bytes. Anything longer is a server saying
/// what this did not ask, and ends the connection.
pub(crate) const EXTRA_BYTES_MAX: usize = 2040;

/// The most bytes of an authorization file that are read.
///
/// A person's file holds an entry per display, of some sixty bytes each; a
/// megabyte is past sixteen thousand of them.
pub(crate) const AUTHORITY_BYTES_MAX: u64 = 1 << 20;

/// The most characters of a server's reason for refusing a connection that
/// are kept.
const REASON_CHARS_MAX: usize = 120;

/// `length` rounded up to the protocol's unit, four bytes.
const fn padded(length: usize) -> usize {
    length.div_ceil(4) * 4
}

/// A display on this machine, as `DISPLAY` names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Display {
    /// The name itself, when it is a socket's path: the path whole, with
    /// whatever screen may end it ([`Display::socket`]).
    pub(crate) path: Option<String>,
    /// The display's number, which is zero for one named by its socket's
    /// path: the first display of that socket's server.
    pub(crate) number: u16,
}

impl Display {
    /// The display `text` names.
    ///
    /// **A name that begins with `/`, or with `unix:` and then `/`, is a
    /// socket's path, whole**, as libxcb reads one: nothing in it is a
    /// display's number — a `:` is a character of the path, which is how a
    /// socket named `…/org.xquartz:0` is reached — and the display is the
    /// server's first.
    /// Measured against libxcb 1.17: `/run/x/s` reads as that path and
    /// `/run/x/s:0`, with the socket at `/run/x/s`, does not read at all.
    ///
    /// # Errors
    ///
    /// [`Refused::Failed`] when it names a host, which this never dials, or
    /// does not read as a display at all.
    pub(crate) fn parse(text: &str) -> Result<Self, Refused> {
        let unreadable = || Self::unreadable(text);
        let named = text.strip_prefix("unix:").unwrap_or(text);
        if named.starts_with('/') {
            return Ok(Self {
                path: Some(named.to_owned()),
                number: 0,
            });
        }
        let (before, after) = text.rsplit_once(':').ok_or_else(unreadable)?;
        let number = after.split_once('.').map_or(after, |(number, screen)| {
            if screen.bytes().all(|byte| byte.is_ascii_digit()) && !screen.is_empty() {
                number
            } else {
                ""
            }
        });
        if number.is_empty() || !number.bytes().all(|byte| byte.is_ascii_digit()) {
            return Err(unreadable());
        }
        let number: u16 = number.parse().map_err(|_| unreadable())?;
        match before {
            "" | "unix" => Ok(Self { path: None, number }),
            _ => Err(unreadable()),
        }
    }

    /// Why `text` is no display this dials.
    pub(crate) fn unreadable(text: &str) -> Refused {
        Refused::Failed(format!(
            "`DISPLAY` is `{text}`, which names no display on this machine: one is `:N`, \
             `unix:N` or a socket's path"
        ))
    }

    /// The path of the socket a server of this display listens at; whether
    /// no file is at a path is `absent`'s to say.
    ///
    /// **A display named by a path is that path, whole.** Only where no file
    /// is at the whole of it, and one is at what stands before a last
    /// `.<screen>`, is the screen read off — libxcb's rule, so `/run/x/s.1`
    /// is the socket of that name where there is one, and otherwise the
    /// second screen of the server at `/run/x/s`. Where neither is there the
    /// name whole is what nothing answers at.
    pub(crate) fn socket(&self, absent: &dyn Fn(&str) -> bool) -> String {
        let Some(path) = &self.path else {
            return format!("/tmp/.X11-unix/X{}", self.number);
        };
        match without_screen(path) {
            Some(socket) if absent(path) && !absent(socket) => socket.to_owned(),
            _ => path.clone(),
        }
    }
}

/// What stands before the screen that ends `path`, a `.` and digits, where
/// one does.
fn without_screen(path: &str) -> Option<&str> {
    let (socket, screen) = path.rsplit_once('.')?;
    (!screen.is_empty() && screen.bytes().all(|byte| byte.is_ascii_digit())).then_some(socket)
}

/// The cookie `file` — an authorization file's bytes — holds for the display
/// numbered `number` of the machine named `host`, if it holds one.
///
/// **The first entry that fits, and none from a file that does not read.** An
/// entry fits when it is this machine's by name or any machine's, names this
/// display or none, and is a `MIT-MAGIC-COOKIE-1`. A file that ends inside an
/// entry holds no cookie at all, since what it held before the break is not
/// known to be what its writer meant.
pub(crate) fn cookie(file: &[u8], host: Option<&[u8]>, number: u16) -> Option<Vec<u8>> {
    let wanted = number.to_string();
    let mut rest = file;
    let mut found = None;
    while !rest.is_empty() {
        let family = u16::from_be_bytes(taken(&mut rest, 2)?.try_into().ok()?);
        let address = counted(&mut rest)?;
        let display = counted(&mut rest)?;
        let name = counted(&mut rest)?;
        let data = counted(&mut rest)?;
        let ours = match family {
            FAMILY_LOCAL => host == Some(address),
            FAMILY_WILD => true,
            _ => false,
        };
        let this_display = display.is_empty() || display == wanted.as_bytes();
        if found.is_none() && ours && this_display && name == MIT_MAGIC_COOKIE_1 {
            found = Some(data.to_vec());
        }
    }
    found
}

/// The first `length` bytes of `rest`, which then begins after them.
fn taken<'a>(rest: &mut &'a [u8], length: usize) -> Option<&'a [u8]> {
    let (head, tail) = rest.split_at_checked(length)?;
    *rest = tail;
    Some(head)
}

/// A field of the authorization file: its length in two bytes, most
/// significant first, then that many bytes.
fn counted<'a>(rest: &mut &'a [u8]) -> Option<&'a [u8]> {
    let length = u16::from_be_bytes(taken(rest, 2)?.try_into().ok()?);
    taken(rest, usize::from(length))
}

/// The connection's first message, with `cookie` as a `MIT-MAGIC-COOKIE-1`
/// or no authorization at all.
///
/// It says the least significant byte comes first, and the protocol's
/// version, 11.0.
pub(crate) fn setup_request(cookie: Option<&[u8]>) -> Vec<u8> {
    let (name, data) = cookie.map_or((&[][..], &[][..]), |data| (MIT_MAGIC_COOKIE_1, data));
    let mut request = vec![b'l', 0, 11, 0, 0, 0];
    request.extend(u16::try_from(name.len()).unwrap_or(0).to_le_bytes());
    request.extend(u16::try_from(data.len()).unwrap_or(0).to_le_bytes());
    request.extend([0, 0]);
    for field in [name, data] {
        request.extend(field);
        request.resize(padded(request.len()), 0);
    }
    request
}

/// What a server says of itself as a connection opens, as far as a grab needs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Setup {
    /// Every screen's root window.
    pub(crate) roots: Vec<u32>,
    /// The lowest keycode the server has.
    pub(crate) min_keycode: u8,
    /// The highest keycode the server has.
    pub(crate) max_keycode: u8,
}

/// Why a server's message was not read.
fn unread(what: &str) -> Refused {
    Refused::Failed(format!(
        "the X server sent {what}, which is not the protocol this reads, so the connection was \
         closed"
    ))
}

/// Why a connection ended before a message did.
fn cut_short(error: &std::io::Error) -> Refused {
    Refused::Failed(format!(
        "the X server's connection ended before its answer did: {error}"
    ))
}

/// Exactly `N` bytes of `from`.
fn exactly<const N: usize>(from: &mut impl Read) -> Result<[u8; N], Refused> {
    let mut bytes = [0_u8; N];
    from.read_exact(&mut bytes)
        .map_err(|error| cut_short(&error))?;
    Ok(bytes)
}

/// `length` bytes of `from`, a length already held to a bound by its caller.
fn bytes_of(from: &mut impl Read, length: usize) -> Result<Vec<u8>, Refused> {
    let mut bytes = vec![0_u8; length];
    from.read_exact(&mut bytes)
        .map_err(|error| cut_short(&error))?;
    Ok(bytes)
}

/// Two bytes of `bytes` at `at`, least significant first.
fn u16_at(bytes: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_le_bytes(
        bytes.get(at..at.checked_add(2)?)?.try_into().ok()?,
    ))
}

/// Four bytes of `bytes` at `at`, least significant first.
fn u32_at(bytes: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(
        bytes.get(at..at.checked_add(4)?)?.try_into().ok()?,
    ))
}

/// The server's answer to [`setup_request`], read from `from`.
///
/// **Bounded by the protocol itself**: the answer's length is two bytes of
/// four-byte units, a quarter of a megabyte at most, read whole before any of
/// it is believed, and every count inside it is held to what was read.
///
/// # Errors
///
/// [`Refused::Failed`] when the server refuses the connection, with the
/// reason it gives; when it asks for an authorization this does not speak; and
/// when what it sends ends early or is not a setup.
pub(crate) fn read_setup(from: &mut impl Read) -> Result<Setup, Refused> {
    let head: [u8; 8] = exactly(from)?;
    let length = usize::from(u16::from_le_bytes([head[6], head[7]])) * 4;
    let body = bytes_of(from, length)?;
    match head[0] {
        1 => setup_of(&body).ok_or_else(|| unread("a setup that ends before its own counts do")),
        0 => {
            let reason = body.get(..usize::from(head[1])).unwrap_or(&body);
            let reason: String = String::from_utf8_lossy(reason)
                .chars()
                .filter(|character| !character.is_control())
                .take(REASON_CHARS_MAX)
                .collect();
            Err(Refused::Failed(format!(
                "the X server refused the connection: {reason}"
            )))
        }
        _ => Err(unread("a request for an authorization this does not speak")),
    }
}

/// What an accepted setup's `body` says, or `None` where it ends early.
fn setup_of(body: &[u8]) -> Option<Setup> {
    let vendor = usize::from(u16_at(body, 16)?);
    let screens = *body.get(20)?;
    let formats = usize::from(*body.get(21)?);
    let min_keycode = *body.get(26)?;
    let max_keycode = *body.get(27)?;
    let mut rest = body.get(32 + padded(vendor) + 8 * formats..)?;
    let mut roots = Vec::new();
    for _ in 0..screens {
        let screen = taken(&mut rest, 40)?;
        roots.push(u32_at(screen, 0)?);
        for _ in 0..screen[39] {
            let depth = taken(&mut rest, 8)?;
            taken(&mut rest, usize::from(u16_at(depth, 2)?) * 24)?;
        }
    }
    (!roots.is_empty()).then_some(Setup {
        roots,
        min_keycode,
        max_keycode,
    })
}

/// `GetModifierMapping`: which keycodes each of the eight modifiers is.
pub(crate) const fn get_modifier_mapping() -> [u8; 4] {
    [119, 0, 1, 0]
}

/// `GetInputFocus`: asked for its reply alone, which the server sends after
/// it has answered every request before it.
pub(crate) const fn get_input_focus() -> [u8; 4] {
    [43, 0, 1, 0]
}

/// `GetKeyboardMapping` of the one key numbered `keycode`: the keysyms its
/// columns hold, which the keyboard layout's labels are read from
/// ([`crate::keyboard`]).
///
/// **One key to a request**, so each reply holds one key's columns — at most
/// 255 of four bytes, within [`EXTRA_BYTES_MAX`] — where one request for
/// every key from the first to the last the vocabulary holds would be past
/// it on a server of seven columns.
pub(crate) const fn get_keyboard_mapping(keycode: u8) -> [u8; 8] {
    [101, 0, 2, 0, keycode, 1, 0, 0]
}

/// The keysym the first column of one key holds, as a `GetKeyboardMapping`
/// reply for that key alone carries it: `per` columns, and `rest`, their
/// keysyms of four bytes each.
///
/// **None for a reply that is not one key's** — its length not `per`
/// keysyms — and for a key with no column, or whose first is `NoSymbol`.
pub(crate) fn first_keysym(per: u8, rest: &[u8]) -> Option<u32> {
    if per == 0 || rest.len() != usize::from(per) * 4 {
        return None;
    }
    u32_at(rest, 0).filter(|keysym| *keysym != 0)
}

/// The character `keysym` is, as xorgproto's `keysymdef.h` maps it; none for
/// a keysym that is no character, or whose character it maps only
/// approximately.
///
/// **Latin-1 is its own code**, and a keysym of `0x01000100` and above is
/// the code point that far past `0x01000000`, as the header says every new
/// keysym is; a legacy keysym between them is a row of [`LEGACY_KEYSYMS`];
/// and a dead key is labelled with its accent, the spacing character of its
/// name ([`DEAD_KEYSYMS`]).
pub(crate) fn keysym_char(keysym: u32) -> Option<char> {
    match keysym {
        0x20..=0x7e | 0xa0..=0xff => char::from_u32(keysym),
        0x0100_0100..=0x0110_ffff => char::from_u32(keysym - 0x0100_0000),
        0xfe50..=0xfe5c => DEAD_KEYSYMS
            .get(usize::try_from(keysym - 0xfe50).ok()?)
            .and_then(|spacing| keysym_char(*spacing)),
        0x0100..=0x20ff => {
            let keysym = u16::try_from(keysym).ok()?;
            LEGACY_KEYSYMS
                .binary_search_by_key(&keysym, |(legacy, _)| *legacy)
                .ok()
                .map(|at| LEGACY_KEYSYMS[at].1)
        }
        _ => None,
    }
}

/// The accent a dead key is labelled with, for each dead key from
/// `dead_grave` (`0xfe50`) to `dead_ogonek` (`0xfe5c`) in their order: the
/// keysym of the same name without `dead_` — `asciicircum` and `asciitilde`
/// for the circumflex and the tilde — and for `dead_abovering`, whose name
/// no keysym has, `U+02DA RING ABOVE` as a keysym of Unicode's.
const DEAD_KEYSYMS: [u32; 13] = [
    0x0060,      // grave
    0x00b4,      // acute
    0x005e,      // asciicircum
    0x007e,      // asciitilde
    0x00af,      // macron
    0x01a2,      // breve
    0x01ff,      // abovedot
    0x00a8,      // diaeresis
    0x0100_02da, // RING ABOVE
    0x01bd,      // doubleacute
    0x01b7,      // caron
    0x00b8,      // cedilla
    0x01b2,      // ogonek
];

/// Every legacy keysym from `0x0100` to `0x20ff` that xorgproto's
/// `keysymdef.h` maps to one character exactly, beside that character, in
/// the keysym's order: **copied from the header**, each line's keysym and
/// the `U+` its comment gives, a mapping it encloses in brackets — an
/// approximate one, or a more precise twin of another keysym's — left out,
/// and each keysym once, by its first name, written after it. The header
/// read was xorgproto 2025.1's.
const LEGACY_KEYSYMS: [(u16, char); 722] = [
    (0x01a1, '\u{0104}'), // Aogonek
    (0x01a2, '\u{02d8}'), // breve
    (0x01a3, '\u{0141}'), // Lstroke
    (0x01a5, '\u{013d}'), // Lcaron
    (0x01a6, '\u{015a}'), // Sacute
    (0x01a9, '\u{0160}'), // Scaron
    (0x01aa, '\u{015e}'), // Scedilla
    (0x01ab, '\u{0164}'), // Tcaron
    (0x01ac, '\u{0179}'), // Zacute
    (0x01ae, '\u{017d}'), // Zcaron
    (0x01af, '\u{017b}'), // Zabovedot
    (0x01b1, '\u{0105}'), // aogonek
    (0x01b2, '\u{02db}'), // ogonek
    (0x01b3, '\u{0142}'), // lstroke
    (0x01b5, '\u{013e}'), // lcaron
    (0x01b6, '\u{015b}'), // sacute
    (0x01b7, '\u{02c7}'), // caron
    (0x01b9, '\u{0161}'), // scaron
    (0x01ba, '\u{015f}'), // scedilla
    (0x01bb, '\u{0165}'), // tcaron
    (0x01bc, '\u{017a}'), // zacute
    (0x01bd, '\u{02dd}'), // doubleacute
    (0x01be, '\u{017e}'), // zcaron
    (0x01bf, '\u{017c}'), // zabovedot
    (0x01c0, '\u{0154}'), // Racute
    (0x01c3, '\u{0102}'), // Abreve
    (0x01c5, '\u{0139}'), // Lacute
    (0x01c6, '\u{0106}'), // Cacute
    (0x01c8, '\u{010c}'), // Ccaron
    (0x01ca, '\u{0118}'), // Eogonek
    (0x01cc, '\u{011a}'), // Ecaron
    (0x01cf, '\u{010e}'), // Dcaron
    (0x01d0, '\u{0110}'), // Dstroke
    (0x01d1, '\u{0143}'), // Nacute
    (0x01d2, '\u{0147}'), // Ncaron
    (0x01d5, '\u{0150}'), // Odoubleacute
    (0x01d8, '\u{0158}'), // Rcaron
    (0x01d9, '\u{016e}'), // Uring
    (0x01db, '\u{0170}'), // Udoubleacute
    (0x01de, '\u{0162}'), // Tcedilla
    (0x01e0, '\u{0155}'), // racute
    (0x01e3, '\u{0103}'), // abreve
    (0x01e5, '\u{013a}'), // lacute
    (0x01e6, '\u{0107}'), // cacute
    (0x01e8, '\u{010d}'), // ccaron
    (0x01ea, '\u{0119}'), // eogonek
    (0x01ec, '\u{011b}'), // ecaron
    (0x01ef, '\u{010f}'), // dcaron
    (0x01f0, '\u{0111}'), // dstroke
    (0x01f1, '\u{0144}'), // nacute
    (0x01f2, '\u{0148}'), // ncaron
    (0x01f5, '\u{0151}'), // odoubleacute
    (0x01f8, '\u{0159}'), // rcaron
    (0x01f9, '\u{016f}'), // uring
    (0x01fb, '\u{0171}'), // udoubleacute
    (0x01fe, '\u{0163}'), // tcedilla
    (0x01ff, '\u{02d9}'), // abovedot
    (0x02a1, '\u{0126}'), // Hstroke
    (0x02a6, '\u{0124}'), // Hcircumflex
    (0x02a9, '\u{0130}'), // Iabovedot
    (0x02ab, '\u{011e}'), // Gbreve
    (0x02ac, '\u{0134}'), // Jcircumflex
    (0x02b1, '\u{0127}'), // hstroke
    (0x02b6, '\u{0125}'), // hcircumflex
    (0x02b9, '\u{0131}'), // idotless
    (0x02bb, '\u{011f}'), // gbreve
    (0x02bc, '\u{0135}'), // jcircumflex
    (0x02c5, '\u{010a}'), // Cabovedot
    (0x02c6, '\u{0108}'), // Ccircumflex
    (0x02d5, '\u{0120}'), // Gabovedot
    (0x02d8, '\u{011c}'), // Gcircumflex
    (0x02dd, '\u{016c}'), // Ubreve
    (0x02de, '\u{015c}'), // Scircumflex
    (0x02e5, '\u{010b}'), // cabovedot
    (0x02e6, '\u{0109}'), // ccircumflex
    (0x02f5, '\u{0121}'), // gabovedot
    (0x02f8, '\u{011d}'), // gcircumflex
    (0x02fd, '\u{016d}'), // ubreve
    (0x02fe, '\u{015d}'), // scircumflex
    (0x03a2, '\u{0138}'), // kra
    (0x03a3, '\u{0156}'), // Rcedilla
    (0x03a5, '\u{0128}'), // Itilde
    (0x03a6, '\u{013b}'), // Lcedilla
    (0x03aa, '\u{0112}'), // Emacron
    (0x03ab, '\u{0122}'), // Gcedilla
    (0x03ac, '\u{0166}'), // Tslash
    (0x03b3, '\u{0157}'), // rcedilla
    (0x03b5, '\u{0129}'), // itilde
    (0x03b6, '\u{013c}'), // lcedilla
    (0x03ba, '\u{0113}'), // emacron
    (0x03bb, '\u{0123}'), // gcedilla
    (0x03bc, '\u{0167}'), // tslash
    (0x03bd, '\u{014a}'), // ENG
    (0x03bf, '\u{014b}'), // eng
    (0x03c0, '\u{0100}'), // Amacron
    (0x03c7, '\u{012e}'), // Iogonek
    (0x03cc, '\u{0116}'), // Eabovedot
    (0x03cf, '\u{012a}'), // Imacron
    (0x03d1, '\u{0145}'), // Ncedilla
    (0x03d2, '\u{014c}'), // Omacron
    (0x03d3, '\u{0136}'), // Kcedilla
    (0x03d9, '\u{0172}'), // Uogonek
    (0x03dd, '\u{0168}'), // Utilde
    (0x03de, '\u{016a}'), // Umacron
    (0x03e0, '\u{0101}'), // amacron
    (0x03e7, '\u{012f}'), // iogonek
    (0x03ec, '\u{0117}'), // eabovedot
    (0x03ef, '\u{012b}'), // imacron
    (0x03f1, '\u{0146}'), // ncedilla
    (0x03f2, '\u{014d}'), // omacron
    (0x03f3, '\u{0137}'), // kcedilla
    (0x03f9, '\u{0173}'), // uogonek
    (0x03fd, '\u{0169}'), // utilde
    (0x03fe, '\u{016b}'), // umacron
    (0x047e, '\u{203e}'), // overline
    (0x04a1, '\u{3002}'), // kana_fullstop
    (0x04a2, '\u{300c}'), // kana_openingbracket
    (0x04a3, '\u{300d}'), // kana_closingbracket
    (0x04a4, '\u{3001}'), // kana_comma
    (0x04a5, '\u{30fb}'), // kana_conjunctive
    (0x04a6, '\u{30f2}'), // kana_WO
    (0x04a7, '\u{30a1}'), // kana_a
    (0x04a8, '\u{30a3}'), // kana_i
    (0x04a9, '\u{30a5}'), // kana_u
    (0x04aa, '\u{30a7}'), // kana_e
    (0x04ab, '\u{30a9}'), // kana_o
    (0x04ac, '\u{30e3}'), // kana_ya
    (0x04ad, '\u{30e5}'), // kana_yu
    (0x04ae, '\u{30e7}'), // kana_yo
    (0x04af, '\u{30c3}'), // kana_tsu
    (0x04b0, '\u{30fc}'), // prolongedsound
    (0x04b1, '\u{30a2}'), // kana_A
    (0x04b2, '\u{30a4}'), // kana_I
    (0x04b3, '\u{30a6}'), // kana_U
    (0x04b4, '\u{30a8}'), // kana_E
    (0x04b5, '\u{30aa}'), // kana_O
    (0x04b6, '\u{30ab}'), // kana_KA
    (0x04b7, '\u{30ad}'), // kana_KI
    (0x04b8, '\u{30af}'), // kana_KU
    (0x04b9, '\u{30b1}'), // kana_KE
    (0x04ba, '\u{30b3}'), // kana_KO
    (0x04bb, '\u{30b5}'), // kana_SA
    (0x04bc, '\u{30b7}'), // kana_SHI
    (0x04bd, '\u{30b9}'), // kana_SU
    (0x04be, '\u{30bb}'), // kana_SE
    (0x04bf, '\u{30bd}'), // kana_SO
    (0x04c0, '\u{30bf}'), // kana_TA
    (0x04c1, '\u{30c1}'), // kana_CHI
    (0x04c2, '\u{30c4}'), // kana_TSU
    (0x04c3, '\u{30c6}'), // kana_TE
    (0x04c4, '\u{30c8}'), // kana_TO
    (0x04c5, '\u{30ca}'), // kana_NA
    (0x04c6, '\u{30cb}'), // kana_NI
    (0x04c7, '\u{30cc}'), // kana_NU
    (0x04c8, '\u{30cd}'), // kana_NE
    (0x04c9, '\u{30ce}'), // kana_NO
    (0x04ca, '\u{30cf}'), // kana_HA
    (0x04cb, '\u{30d2}'), // kana_HI
    (0x04cc, '\u{30d5}'), // kana_FU
    (0x04cd, '\u{30d8}'), // kana_HE
    (0x04ce, '\u{30db}'), // kana_HO
    (0x04cf, '\u{30de}'), // kana_MA
    (0x04d0, '\u{30df}'), // kana_MI
    (0x04d1, '\u{30e0}'), // kana_MU
    (0x04d2, '\u{30e1}'), // kana_ME
    (0x04d3, '\u{30e2}'), // kana_MO
    (0x04d4, '\u{30e4}'), // kana_YA
    (0x04d5, '\u{30e6}'), // kana_YU
    (0x04d6, '\u{30e8}'), // kana_YO
    (0x04d7, '\u{30e9}'), // kana_RA
    (0x04d8, '\u{30ea}'), // kana_RI
    (0x04d9, '\u{30eb}'), // kana_RU
    (0x04da, '\u{30ec}'), // kana_RE
    (0x04db, '\u{30ed}'), // kana_RO
    (0x04dc, '\u{30ef}'), // kana_WA
    (0x04dd, '\u{30f3}'), // kana_N
    (0x04de, '\u{309b}'), // voicedsound
    (0x04df, '\u{309c}'), // semivoicedsound
    (0x05ac, '\u{060c}'), // Arabic_comma
    (0x05bb, '\u{061b}'), // Arabic_semicolon
    (0x05bf, '\u{061f}'), // Arabic_question_mark
    (0x05c1, '\u{0621}'), // Arabic_hamza
    (0x05c2, '\u{0622}'), // Arabic_maddaonalef
    (0x05c3, '\u{0623}'), // Arabic_hamzaonalef
    (0x05c4, '\u{0624}'), // Arabic_hamzaonwaw
    (0x05c5, '\u{0625}'), // Arabic_hamzaunderalef
    (0x05c6, '\u{0626}'), // Arabic_hamzaonyeh
    (0x05c7, '\u{0627}'), // Arabic_alef
    (0x05c8, '\u{0628}'), // Arabic_beh
    (0x05c9, '\u{0629}'), // Arabic_tehmarbuta
    (0x05ca, '\u{062a}'), // Arabic_teh
    (0x05cb, '\u{062b}'), // Arabic_theh
    (0x05cc, '\u{062c}'), // Arabic_jeem
    (0x05cd, '\u{062d}'), // Arabic_hah
    (0x05ce, '\u{062e}'), // Arabic_khah
    (0x05cf, '\u{062f}'), // Arabic_dal
    (0x05d0, '\u{0630}'), // Arabic_thal
    (0x05d1, '\u{0631}'), // Arabic_ra
    (0x05d2, '\u{0632}'), // Arabic_zain
    (0x05d3, '\u{0633}'), // Arabic_seen
    (0x05d4, '\u{0634}'), // Arabic_sheen
    (0x05d5, '\u{0635}'), // Arabic_sad
    (0x05d6, '\u{0636}'), // Arabic_dad
    (0x05d7, '\u{0637}'), // Arabic_tah
    (0x05d8, '\u{0638}'), // Arabic_zah
    (0x05d9, '\u{0639}'), // Arabic_ain
    (0x05da, '\u{063a}'), // Arabic_ghain
    (0x05e0, '\u{0640}'), // Arabic_tatweel
    (0x05e1, '\u{0641}'), // Arabic_feh
    (0x05e2, '\u{0642}'), // Arabic_qaf
    (0x05e3, '\u{0643}'), // Arabic_kaf
    (0x05e4, '\u{0644}'), // Arabic_lam
    (0x05e5, '\u{0645}'), // Arabic_meem
    (0x05e6, '\u{0646}'), // Arabic_noon
    (0x05e7, '\u{0647}'), // Arabic_ha
    (0x05e8, '\u{0648}'), // Arabic_waw
    (0x05e9, '\u{0649}'), // Arabic_alefmaksura
    (0x05ea, '\u{064a}'), // Arabic_yeh
    (0x05eb, '\u{064b}'), // Arabic_fathatan
    (0x05ec, '\u{064c}'), // Arabic_dammatan
    (0x05ed, '\u{064d}'), // Arabic_kasratan
    (0x05ee, '\u{064e}'), // Arabic_fatha
    (0x05ef, '\u{064f}'), // Arabic_damma
    (0x05f0, '\u{0650}'), // Arabic_kasra
    (0x05f1, '\u{0651}'), // Arabic_shadda
    (0x05f2, '\u{0652}'), // Arabic_sukun
    (0x06a1, '\u{0452}'), // Serbian_dje
    (0x06a2, '\u{0453}'), // Macedonia_gje
    (0x06a3, '\u{0451}'), // Cyrillic_io
    (0x06a4, '\u{0454}'), // Ukrainian_ie
    (0x06a5, '\u{0455}'), // Macedonia_dse
    (0x06a6, '\u{0456}'), // Ukrainian_i
    (0x06a7, '\u{0457}'), // Ukrainian_yi
    (0x06a8, '\u{0458}'), // Cyrillic_je
    (0x06a9, '\u{0459}'), // Cyrillic_lje
    (0x06aa, '\u{045a}'), // Cyrillic_nje
    (0x06ab, '\u{045b}'), // Serbian_tshe
    (0x06ac, '\u{045c}'), // Macedonia_kje
    (0x06ad, '\u{0491}'), // Ukrainian_ghe_with_upturn
    (0x06ae, '\u{045e}'), // Byelorussian_shortu
    (0x06af, '\u{045f}'), // Cyrillic_dzhe
    (0x06b0, '\u{2116}'), // numerosign
    (0x06b1, '\u{0402}'), // Serbian_DJE
    (0x06b2, '\u{0403}'), // Macedonia_GJE
    (0x06b3, '\u{0401}'), // Cyrillic_IO
    (0x06b4, '\u{0404}'), // Ukrainian_IE
    (0x06b5, '\u{0405}'), // Macedonia_DSE
    (0x06b6, '\u{0406}'), // Ukrainian_I
    (0x06b7, '\u{0407}'), // Ukrainian_YI
    (0x06b8, '\u{0408}'), // Cyrillic_JE
    (0x06b9, '\u{0409}'), // Cyrillic_LJE
    (0x06ba, '\u{040a}'), // Cyrillic_NJE
    (0x06bb, '\u{040b}'), // Serbian_TSHE
    (0x06bc, '\u{040c}'), // Macedonia_KJE
    (0x06bd, '\u{0490}'), // Ukrainian_GHE_WITH_UPTURN
    (0x06be, '\u{040e}'), // Byelorussian_SHORTU
    (0x06bf, '\u{040f}'), // Cyrillic_DZHE
    (0x06c0, '\u{044e}'), // Cyrillic_yu
    (0x06c1, '\u{0430}'), // Cyrillic_a
    (0x06c2, '\u{0431}'), // Cyrillic_be
    (0x06c3, '\u{0446}'), // Cyrillic_tse
    (0x06c4, '\u{0434}'), // Cyrillic_de
    (0x06c5, '\u{0435}'), // Cyrillic_ie
    (0x06c6, '\u{0444}'), // Cyrillic_ef
    (0x06c7, '\u{0433}'), // Cyrillic_ghe
    (0x06c8, '\u{0445}'), // Cyrillic_ha
    (0x06c9, '\u{0438}'), // Cyrillic_i
    (0x06ca, '\u{0439}'), // Cyrillic_shorti
    (0x06cb, '\u{043a}'), // Cyrillic_ka
    (0x06cc, '\u{043b}'), // Cyrillic_el
    (0x06cd, '\u{043c}'), // Cyrillic_em
    (0x06ce, '\u{043d}'), // Cyrillic_en
    (0x06cf, '\u{043e}'), // Cyrillic_o
    (0x06d0, '\u{043f}'), // Cyrillic_pe
    (0x06d1, '\u{044f}'), // Cyrillic_ya
    (0x06d2, '\u{0440}'), // Cyrillic_er
    (0x06d3, '\u{0441}'), // Cyrillic_es
    (0x06d4, '\u{0442}'), // Cyrillic_te
    (0x06d5, '\u{0443}'), // Cyrillic_u
    (0x06d6, '\u{0436}'), // Cyrillic_zhe
    (0x06d7, '\u{0432}'), // Cyrillic_ve
    (0x06d8, '\u{044c}'), // Cyrillic_softsign
    (0x06d9, '\u{044b}'), // Cyrillic_yeru
    (0x06da, '\u{0437}'), // Cyrillic_ze
    (0x06db, '\u{0448}'), // Cyrillic_sha
    (0x06dc, '\u{044d}'), // Cyrillic_e
    (0x06dd, '\u{0449}'), // Cyrillic_shcha
    (0x06de, '\u{0447}'), // Cyrillic_che
    (0x06df, '\u{044a}'), // Cyrillic_hardsign
    (0x06e0, '\u{042e}'), // Cyrillic_YU
    (0x06e1, '\u{0410}'), // Cyrillic_A
    (0x06e2, '\u{0411}'), // Cyrillic_BE
    (0x06e3, '\u{0426}'), // Cyrillic_TSE
    (0x06e4, '\u{0414}'), // Cyrillic_DE
    (0x06e5, '\u{0415}'), // Cyrillic_IE
    (0x06e6, '\u{0424}'), // Cyrillic_EF
    (0x06e7, '\u{0413}'), // Cyrillic_GHE
    (0x06e8, '\u{0425}'), // Cyrillic_HA
    (0x06e9, '\u{0418}'), // Cyrillic_I
    (0x06ea, '\u{0419}'), // Cyrillic_SHORTI
    (0x06eb, '\u{041a}'), // Cyrillic_KA
    (0x06ec, '\u{041b}'), // Cyrillic_EL
    (0x06ed, '\u{041c}'), // Cyrillic_EM
    (0x06ee, '\u{041d}'), // Cyrillic_EN
    (0x06ef, '\u{041e}'), // Cyrillic_O
    (0x06f0, '\u{041f}'), // Cyrillic_PE
    (0x06f1, '\u{042f}'), // Cyrillic_YA
    (0x06f2, '\u{0420}'), // Cyrillic_ER
    (0x06f3, '\u{0421}'), // Cyrillic_ES
    (0x06f4, '\u{0422}'), // Cyrillic_TE
    (0x06f5, '\u{0423}'), // Cyrillic_U
    (0x06f6, '\u{0416}'), // Cyrillic_ZHE
    (0x06f7, '\u{0412}'), // Cyrillic_VE
    (0x06f8, '\u{042c}'), // Cyrillic_SOFTSIGN
    (0x06f9, '\u{042b}'), // Cyrillic_YERU
    (0x06fa, '\u{0417}'), // Cyrillic_ZE
    (0x06fb, '\u{0428}'), // Cyrillic_SHA
    (0x06fc, '\u{042d}'), // Cyrillic_E
    (0x06fd, '\u{0429}'), // Cyrillic_SHCHA
    (0x06fe, '\u{0427}'), // Cyrillic_CHE
    (0x06ff, '\u{042a}'), // Cyrillic_HARDSIGN
    (0x07a1, '\u{0386}'), // Greek_ALPHAaccent
    (0x07a2, '\u{0388}'), // Greek_EPSILONaccent
    (0x07a3, '\u{0389}'), // Greek_ETAaccent
    (0x07a4, '\u{038a}'), // Greek_IOTAaccent
    (0x07a5, '\u{03aa}'), // Greek_IOTAdieresis
    (0x07a7, '\u{038c}'), // Greek_OMICRONaccent
    (0x07a8, '\u{038e}'), // Greek_UPSILONaccent
    (0x07a9, '\u{03ab}'), // Greek_UPSILONdieresis
    (0x07ab, '\u{038f}'), // Greek_OMEGAaccent
    (0x07ae, '\u{0385}'), // Greek_accentdieresis
    (0x07af, '\u{2015}'), // Greek_horizbar
    (0x07b1, '\u{03ac}'), // Greek_alphaaccent
    (0x07b2, '\u{03ad}'), // Greek_epsilonaccent
    (0x07b3, '\u{03ae}'), // Greek_etaaccent
    (0x07b4, '\u{03af}'), // Greek_iotaaccent
    (0x07b5, '\u{03ca}'), // Greek_iotadieresis
    (0x07b6, '\u{0390}'), // Greek_iotaaccentdieresis
    (0x07b7, '\u{03cc}'), // Greek_omicronaccent
    (0x07b8, '\u{03cd}'), // Greek_upsilonaccent
    (0x07b9, '\u{03cb}'), // Greek_upsilondieresis
    (0x07ba, '\u{03b0}'), // Greek_upsilonaccentdieresis
    (0x07bb, '\u{03ce}'), // Greek_omegaaccent
    (0x07c1, '\u{0391}'), // Greek_ALPHA
    (0x07c2, '\u{0392}'), // Greek_BETA
    (0x07c3, '\u{0393}'), // Greek_GAMMA
    (0x07c4, '\u{0394}'), // Greek_DELTA
    (0x07c5, '\u{0395}'), // Greek_EPSILON
    (0x07c6, '\u{0396}'), // Greek_ZETA
    (0x07c7, '\u{0397}'), // Greek_ETA
    (0x07c8, '\u{0398}'), // Greek_THETA
    (0x07c9, '\u{0399}'), // Greek_IOTA
    (0x07ca, '\u{039a}'), // Greek_KAPPA
    (0x07cb, '\u{039b}'), // Greek_LAMDA
    (0x07cc, '\u{039c}'), // Greek_MU
    (0x07cd, '\u{039d}'), // Greek_NU
    (0x07ce, '\u{039e}'), // Greek_XI
    (0x07cf, '\u{039f}'), // Greek_OMICRON
    (0x07d0, '\u{03a0}'), // Greek_PI
    (0x07d1, '\u{03a1}'), // Greek_RHO
    (0x07d2, '\u{03a3}'), // Greek_SIGMA
    (0x07d4, '\u{03a4}'), // Greek_TAU
    (0x07d5, '\u{03a5}'), // Greek_UPSILON
    (0x07d6, '\u{03a6}'), // Greek_PHI
    (0x07d7, '\u{03a7}'), // Greek_CHI
    (0x07d8, '\u{03a8}'), // Greek_PSI
    (0x07d9, '\u{03a9}'), // Greek_OMEGA
    (0x07e1, '\u{03b1}'), // Greek_alpha
    (0x07e2, '\u{03b2}'), // Greek_beta
    (0x07e3, '\u{03b3}'), // Greek_gamma
    (0x07e4, '\u{03b4}'), // Greek_delta
    (0x07e5, '\u{03b5}'), // Greek_epsilon
    (0x07e6, '\u{03b6}'), // Greek_zeta
    (0x07e7, '\u{03b7}'), // Greek_eta
    (0x07e8, '\u{03b8}'), // Greek_theta
    (0x07e9, '\u{03b9}'), // Greek_iota
    (0x07ea, '\u{03ba}'), // Greek_kappa
    (0x07eb, '\u{03bb}'), // Greek_lamda
    (0x07ec, '\u{03bc}'), // Greek_mu
    (0x07ed, '\u{03bd}'), // Greek_nu
    (0x07ee, '\u{03be}'), // Greek_xi
    (0x07ef, '\u{03bf}'), // Greek_omicron
    (0x07f0, '\u{03c0}'), // Greek_pi
    (0x07f1, '\u{03c1}'), // Greek_rho
    (0x07f2, '\u{03c3}'), // Greek_sigma
    (0x07f3, '\u{03c2}'), // Greek_finalsmallsigma
    (0x07f4, '\u{03c4}'), // Greek_tau
    (0x07f5, '\u{03c5}'), // Greek_upsilon
    (0x07f6, '\u{03c6}'), // Greek_phi
    (0x07f7, '\u{03c7}'), // Greek_chi
    (0x07f8, '\u{03c8}'), // Greek_psi
    (0x07f9, '\u{03c9}'), // Greek_omega
    (0x08a1, '\u{23b7}'), // leftradical
    (0x08a4, '\u{2320}'), // topintegral
    (0x08a5, '\u{2321}'), // botintegral
    (0x08a7, '\u{23a1}'), // topleftsqbracket
    (0x08a8, '\u{23a3}'), // botleftsqbracket
    (0x08a9, '\u{23a4}'), // toprightsqbracket
    (0x08aa, '\u{23a6}'), // botrightsqbracket
    (0x08ab, '\u{239b}'), // topleftparens
    (0x08ac, '\u{239d}'), // botleftparens
    (0x08ad, '\u{239e}'), // toprightparens
    (0x08ae, '\u{23a0}'), // botrightparens
    (0x08af, '\u{23a8}'), // leftmiddlecurlybrace
    (0x08b0, '\u{23ac}'), // rightmiddlecurlybrace
    (0x08bc, '\u{2264}'), // lessthanequal
    (0x08bd, '\u{2260}'), // notequal
    (0x08be, '\u{2265}'), // greaterthanequal
    (0x08bf, '\u{222b}'), // integral
    (0x08c0, '\u{2234}'), // therefore
    (0x08c1, '\u{221d}'), // variation
    (0x08c2, '\u{221e}'), // infinity
    (0x08c5, '\u{2207}'), // nabla
    (0x08c8, '\u{223c}'), // approximate
    (0x08c9, '\u{2243}'), // similarequal
    (0x08cd, '\u{21d4}'), // ifonlyif
    (0x08ce, '\u{21d2}'), // implies
    (0x08cf, '\u{2261}'), // identical
    (0x08d6, '\u{221a}'), // radical
    (0x08da, '\u{2282}'), // includedin
    (0x08db, '\u{2283}'), // includes
    (0x08dc, '\u{2229}'), // intersection
    (0x08dd, '\u{222a}'), // union
    (0x08de, '\u{2227}'), // logicaland
    (0x08df, '\u{2228}'), // logicalor
    (0x08ef, '\u{2202}'), // partialderivative
    (0x08f6, '\u{0192}'), // function
    (0x08fb, '\u{2190}'), // leftarrow
    (0x08fc, '\u{2191}'), // uparrow
    (0x08fd, '\u{2192}'), // rightarrow
    (0x08fe, '\u{2193}'), // downarrow
    (0x09e0, '\u{25c6}'), // soliddiamond
    (0x09e1, '\u{2592}'), // checkerboard
    (0x09e2, '\u{2409}'), // ht
    (0x09e3, '\u{240c}'), // ff
    (0x09e4, '\u{240d}'), // cr
    (0x09e5, '\u{240a}'), // lf
    (0x09e8, '\u{2424}'), // nl
    (0x09e9, '\u{240b}'), // vt
    (0x09ea, '\u{2518}'), // lowrightcorner
    (0x09eb, '\u{2510}'), // uprightcorner
    (0x09ec, '\u{250c}'), // upleftcorner
    (0x09ed, '\u{2514}'), // lowleftcorner
    (0x09ee, '\u{253c}'), // crossinglines
    (0x09ef, '\u{23ba}'), // horizlinescan1
    (0x09f0, '\u{23bb}'), // horizlinescan3
    (0x09f1, '\u{2500}'), // horizlinescan5
    (0x09f2, '\u{23bc}'), // horizlinescan7
    (0x09f3, '\u{23bd}'), // horizlinescan9
    (0x09f4, '\u{251c}'), // leftt
    (0x09f5, '\u{2524}'), // rightt
    (0x09f6, '\u{2534}'), // bott
    (0x09f7, '\u{252c}'), // topt
    (0x09f8, '\u{2502}'), // vertbar
    (0x0aa1, '\u{2003}'), // emspace
    (0x0aa2, '\u{2002}'), // enspace
    (0x0aa3, '\u{2004}'), // em3space
    (0x0aa4, '\u{2005}'), // em4space
    (0x0aa5, '\u{2007}'), // digitspace
    (0x0aa6, '\u{2008}'), // punctspace
    (0x0aa7, '\u{2009}'), // thinspace
    (0x0aa8, '\u{200a}'), // hairspace
    (0x0aa9, '\u{2014}'), // emdash
    (0x0aaa, '\u{2013}'), // endash
    (0x0aae, '\u{2026}'), // ellipsis
    (0x0aaf, '\u{2025}'), // doubbaselinedot
    (0x0ab0, '\u{2153}'), // onethird
    (0x0ab1, '\u{2154}'), // twothirds
    (0x0ab2, '\u{2155}'), // onefifth
    (0x0ab3, '\u{2156}'), // twofifths
    (0x0ab4, '\u{2157}'), // threefifths
    (0x0ab5, '\u{2158}'), // fourfifths
    (0x0ab6, '\u{2159}'), // onesixth
    (0x0ab7, '\u{215a}'), // fivesixths
    (0x0ab8, '\u{2105}'), // careof
    (0x0abb, '\u{2012}'), // figdash
    (0x0ac3, '\u{215b}'), // oneeighth
    (0x0ac4, '\u{215c}'), // threeeighths
    (0x0ac5, '\u{215d}'), // fiveeighths
    (0x0ac6, '\u{215e}'), // seveneighths
    (0x0ac9, '\u{2122}'), // trademark
    (0x0ad0, '\u{2018}'), // leftsinglequotemark
    (0x0ad1, '\u{2019}'), // rightsinglequotemark
    (0x0ad2, '\u{201c}'), // leftdoublequotemark
    (0x0ad3, '\u{201d}'), // rightdoublequotemark
    (0x0ad4, '\u{211e}'), // prescription
    (0x0ad5, '\u{2030}'), // permille
    (0x0ad6, '\u{2032}'), // minutes
    (0x0ad7, '\u{2033}'), // seconds
    (0x0ad9, '\u{271d}'), // latincross
    (0x0aec, '\u{2663}'), // club
    (0x0aed, '\u{2666}'), // diamond
    (0x0aee, '\u{2665}'), // heart
    (0x0af0, '\u{2720}'), // maltesecross
    (0x0af1, '\u{2020}'), // dagger
    (0x0af2, '\u{2021}'), // doubledagger
    (0x0af3, '\u{2713}'), // checkmark
    (0x0af4, '\u{2717}'), // ballotcross
    (0x0af5, '\u{266f}'), // musicalsharp
    (0x0af6, '\u{266d}'), // musicalflat
    (0x0af7, '\u{2642}'), // malesymbol
    (0x0af8, '\u{2640}'), // femalesymbol
    (0x0af9, '\u{260e}'), // telephone
    (0x0afa, '\u{2315}'), // telephonerecorder
    (0x0afb, '\u{2117}'), // phonographcopyright
    (0x0afc, '\u{2038}'), // caret
    (0x0afd, '\u{201a}'), // singlelowquotemark
    (0x0afe, '\u{201e}'), // doublelowquotemark
    (0x0bc2, '\u{22a4}'), // downtack
    (0x0bc4, '\u{230a}'), // downstile
    (0x0bca, '\u{2218}'), // jot
    (0x0bcc, '\u{2395}'), // quad
    (0x0bce, '\u{22a5}'), // uptack
    (0x0bcf, '\u{25cb}'), // circle
    (0x0bd3, '\u{2308}'), // upstile
    (0x0bdc, '\u{22a3}'), // lefttack
    (0x0bfc, '\u{22a2}'), // righttack
    (0x0cdf, '\u{2017}'), // hebrew_doublelowline
    (0x0ce0, '\u{05d0}'), // hebrew_aleph
    (0x0ce1, '\u{05d1}'), // hebrew_bet
    (0x0ce2, '\u{05d2}'), // hebrew_gimel
    (0x0ce3, '\u{05d3}'), // hebrew_dalet
    (0x0ce4, '\u{05d4}'), // hebrew_he
    (0x0ce5, '\u{05d5}'), // hebrew_waw
    (0x0ce6, '\u{05d6}'), // hebrew_zain
    (0x0ce7, '\u{05d7}'), // hebrew_chet
    (0x0ce8, '\u{05d8}'), // hebrew_tet
    (0x0ce9, '\u{05d9}'), // hebrew_yod
    (0x0cea, '\u{05da}'), // hebrew_finalkaph
    (0x0ceb, '\u{05db}'), // hebrew_kaph
    (0x0cec, '\u{05dc}'), // hebrew_lamed
    (0x0ced, '\u{05dd}'), // hebrew_finalmem
    (0x0cee, '\u{05de}'), // hebrew_mem
    (0x0cef, '\u{05df}'), // hebrew_finalnun
    (0x0cf0, '\u{05e0}'), // hebrew_nun
    (0x0cf1, '\u{05e1}'), // hebrew_samech
    (0x0cf2, '\u{05e2}'), // hebrew_ayin
    (0x0cf3, '\u{05e3}'), // hebrew_finalpe
    (0x0cf4, '\u{05e4}'), // hebrew_pe
    (0x0cf5, '\u{05e5}'), // hebrew_finalzade
    (0x0cf6, '\u{05e6}'), // hebrew_zade
    (0x0cf7, '\u{05e7}'), // hebrew_qoph
    (0x0cf8, '\u{05e8}'), // hebrew_resh
    (0x0cf9, '\u{05e9}'), // hebrew_shin
    (0x0cfa, '\u{05ea}'), // hebrew_taw
    (0x0da1, '\u{0e01}'), // Thai_kokai
    (0x0da2, '\u{0e02}'), // Thai_khokhai
    (0x0da3, '\u{0e03}'), // Thai_khokhuat
    (0x0da4, '\u{0e04}'), // Thai_khokhwai
    (0x0da5, '\u{0e05}'), // Thai_khokhon
    (0x0da6, '\u{0e06}'), // Thai_khorakhang
    (0x0da7, '\u{0e07}'), // Thai_ngongu
    (0x0da8, '\u{0e08}'), // Thai_chochan
    (0x0da9, '\u{0e09}'), // Thai_choching
    (0x0daa, '\u{0e0a}'), // Thai_chochang
    (0x0dab, '\u{0e0b}'), // Thai_soso
    (0x0dac, '\u{0e0c}'), // Thai_chochoe
    (0x0dad, '\u{0e0d}'), // Thai_yoying
    (0x0dae, '\u{0e0e}'), // Thai_dochada
    (0x0daf, '\u{0e0f}'), // Thai_topatak
    (0x0db0, '\u{0e10}'), // Thai_thothan
    (0x0db1, '\u{0e11}'), // Thai_thonangmontho
    (0x0db2, '\u{0e12}'), // Thai_thophuthao
    (0x0db3, '\u{0e13}'), // Thai_nonen
    (0x0db4, '\u{0e14}'), // Thai_dodek
    (0x0db5, '\u{0e15}'), // Thai_totao
    (0x0db6, '\u{0e16}'), // Thai_thothung
    (0x0db7, '\u{0e17}'), // Thai_thothahan
    (0x0db8, '\u{0e18}'), // Thai_thothong
    (0x0db9, '\u{0e19}'), // Thai_nonu
    (0x0dba, '\u{0e1a}'), // Thai_bobaimai
    (0x0dbb, '\u{0e1b}'), // Thai_popla
    (0x0dbc, '\u{0e1c}'), // Thai_phophung
    (0x0dbd, '\u{0e1d}'), // Thai_fofa
    (0x0dbe, '\u{0e1e}'), // Thai_phophan
    (0x0dbf, '\u{0e1f}'), // Thai_fofan
    (0x0dc0, '\u{0e20}'), // Thai_phosamphao
    (0x0dc1, '\u{0e21}'), // Thai_moma
    (0x0dc2, '\u{0e22}'), // Thai_yoyak
    (0x0dc3, '\u{0e23}'), // Thai_rorua
    (0x0dc4, '\u{0e24}'), // Thai_ru
    (0x0dc5, '\u{0e25}'), // Thai_loling
    (0x0dc6, '\u{0e26}'), // Thai_lu
    (0x0dc7, '\u{0e27}'), // Thai_wowaen
    (0x0dc8, '\u{0e28}'), // Thai_sosala
    (0x0dc9, '\u{0e29}'), // Thai_sorusi
    (0x0dca, '\u{0e2a}'), // Thai_sosua
    (0x0dcb, '\u{0e2b}'), // Thai_hohip
    (0x0dcc, '\u{0e2c}'), // Thai_lochula
    (0x0dcd, '\u{0e2d}'), // Thai_oang
    (0x0dce, '\u{0e2e}'), // Thai_honokhuk
    (0x0dcf, '\u{0e2f}'), // Thai_paiyannoi
    (0x0dd0, '\u{0e30}'), // Thai_saraa
    (0x0dd1, '\u{0e31}'), // Thai_maihanakat
    (0x0dd2, '\u{0e32}'), // Thai_saraaa
    (0x0dd3, '\u{0e33}'), // Thai_saraam
    (0x0dd4, '\u{0e34}'), // Thai_sarai
    (0x0dd5, '\u{0e35}'), // Thai_saraii
    (0x0dd6, '\u{0e36}'), // Thai_saraue
    (0x0dd7, '\u{0e37}'), // Thai_sarauee
    (0x0dd8, '\u{0e38}'), // Thai_sarau
    (0x0dd9, '\u{0e39}'), // Thai_sarauu
    (0x0dda, '\u{0e3a}'), // Thai_phinthu
    (0x0ddf, '\u{0e3f}'), // Thai_baht
    (0x0de0, '\u{0e40}'), // Thai_sarae
    (0x0de1, '\u{0e41}'), // Thai_saraae
    (0x0de2, '\u{0e42}'), // Thai_sarao
    (0x0de3, '\u{0e43}'), // Thai_saraaimaimuan
    (0x0de4, '\u{0e44}'), // Thai_saraaimaimalai
    (0x0de5, '\u{0e45}'), // Thai_lakkhangyao
    (0x0de6, '\u{0e46}'), // Thai_maiyamok
    (0x0de7, '\u{0e47}'), // Thai_maitaikhu
    (0x0de8, '\u{0e48}'), // Thai_maiek
    (0x0de9, '\u{0e49}'), // Thai_maitho
    (0x0dea, '\u{0e4a}'), // Thai_maitri
    (0x0deb, '\u{0e4b}'), // Thai_maichattawa
    (0x0dec, '\u{0e4c}'), // Thai_thanthakhat
    (0x0ded, '\u{0e4d}'), // Thai_nikhahit
    (0x0df0, '\u{0e50}'), // Thai_leksun
    (0x0df1, '\u{0e51}'), // Thai_leknung
    (0x0df2, '\u{0e52}'), // Thai_leksong
    (0x0df3, '\u{0e53}'), // Thai_leksam
    (0x0df4, '\u{0e54}'), // Thai_leksi
    (0x0df5, '\u{0e55}'), // Thai_lekha
    (0x0df6, '\u{0e56}'), // Thai_lekhok
    (0x0df7, '\u{0e57}'), // Thai_lekchet
    (0x0df8, '\u{0e58}'), // Thai_lekpaet
    (0x0df9, '\u{0e59}'), // Thai_lekkao
    (0x0ea1, '\u{3131}'), // Hangul_Kiyeog
    (0x0ea2, '\u{3132}'), // Hangul_SsangKiyeog
    (0x0ea3, '\u{3133}'), // Hangul_KiyeogSios
    (0x0ea4, '\u{3134}'), // Hangul_Nieun
    (0x0ea5, '\u{3135}'), // Hangul_NieunJieuj
    (0x0ea6, '\u{3136}'), // Hangul_NieunHieuh
    (0x0ea7, '\u{3137}'), // Hangul_Dikeud
    (0x0ea8, '\u{3138}'), // Hangul_SsangDikeud
    (0x0ea9, '\u{3139}'), // Hangul_Rieul
    (0x0eaa, '\u{313a}'), // Hangul_RieulKiyeog
    (0x0eab, '\u{313b}'), // Hangul_RieulMieum
    (0x0eac, '\u{313c}'), // Hangul_RieulPieub
    (0x0ead, '\u{313d}'), // Hangul_RieulSios
    (0x0eae, '\u{313e}'), // Hangul_RieulTieut
    (0x0eaf, '\u{313f}'), // Hangul_RieulPhieuf
    (0x0eb0, '\u{3140}'), // Hangul_RieulHieuh
    (0x0eb1, '\u{3141}'), // Hangul_Mieum
    (0x0eb2, '\u{3142}'), // Hangul_Pieub
    (0x0eb3, '\u{3143}'), // Hangul_SsangPieub
    (0x0eb4, '\u{3144}'), // Hangul_PieubSios
    (0x0eb5, '\u{3145}'), // Hangul_Sios
    (0x0eb6, '\u{3146}'), // Hangul_SsangSios
    (0x0eb7, '\u{3147}'), // Hangul_Ieung
    (0x0eb8, '\u{3148}'), // Hangul_Jieuj
    (0x0eb9, '\u{3149}'), // Hangul_SsangJieuj
    (0x0eba, '\u{314a}'), // Hangul_Cieuc
    (0x0ebb, '\u{314b}'), // Hangul_Khieuq
    (0x0ebc, '\u{314c}'), // Hangul_Tieut
    (0x0ebd, '\u{314d}'), // Hangul_Phieuf
    (0x0ebe, '\u{314e}'), // Hangul_Hieuh
    (0x0ebf, '\u{314f}'), // Hangul_A
    (0x0ec0, '\u{3150}'), // Hangul_AE
    (0x0ec1, '\u{3151}'), // Hangul_YA
    (0x0ec2, '\u{3152}'), // Hangul_YAE
    (0x0ec3, '\u{3153}'), // Hangul_EO
    (0x0ec4, '\u{3154}'), // Hangul_E
    (0x0ec5, '\u{3155}'), // Hangul_YEO
    (0x0ec6, '\u{3156}'), // Hangul_YE
    (0x0ec7, '\u{3157}'), // Hangul_O
    (0x0ec8, '\u{3158}'), // Hangul_WA
    (0x0ec9, '\u{3159}'), // Hangul_WAE
    (0x0eca, '\u{315a}'), // Hangul_OE
    (0x0ecb, '\u{315b}'), // Hangul_YO
    (0x0ecc, '\u{315c}'), // Hangul_U
    (0x0ecd, '\u{315d}'), // Hangul_WEO
    (0x0ece, '\u{315e}'), // Hangul_WE
    (0x0ecf, '\u{315f}'), // Hangul_WI
    (0x0ed0, '\u{3160}'), // Hangul_YU
    (0x0ed1, '\u{3161}'), // Hangul_EU
    (0x0ed2, '\u{3162}'), // Hangul_YI
    (0x0ed3, '\u{3163}'), // Hangul_I
    (0x0ed4, '\u{11a8}'), // Hangul_J_Kiyeog
    (0x0ed5, '\u{11a9}'), // Hangul_J_SsangKiyeog
    (0x0ed6, '\u{11aa}'), // Hangul_J_KiyeogSios
    (0x0ed7, '\u{11ab}'), // Hangul_J_Nieun
    (0x0ed8, '\u{11ac}'), // Hangul_J_NieunJieuj
    (0x0ed9, '\u{11ad}'), // Hangul_J_NieunHieuh
    (0x0eda, '\u{11ae}'), // Hangul_J_Dikeud
    (0x0edb, '\u{11af}'), // Hangul_J_Rieul
    (0x0edc, '\u{11b0}'), // Hangul_J_RieulKiyeog
    (0x0edd, '\u{11b1}'), // Hangul_J_RieulMieum
    (0x0ede, '\u{11b2}'), // Hangul_J_RieulPieub
    (0x0edf, '\u{11b3}'), // Hangul_J_RieulSios
    (0x0ee0, '\u{11b4}'), // Hangul_J_RieulTieut
    (0x0ee1, '\u{11b5}'), // Hangul_J_RieulPhieuf
    (0x0ee2, '\u{11b6}'), // Hangul_J_RieulHieuh
    (0x0ee3, '\u{11b7}'), // Hangul_J_Mieum
    (0x0ee4, '\u{11b8}'), // Hangul_J_Pieub
    (0x0ee5, '\u{11b9}'), // Hangul_J_PieubSios
    (0x0ee6, '\u{11ba}'), // Hangul_J_Sios
    (0x0ee7, '\u{11bb}'), // Hangul_J_SsangSios
    (0x0ee8, '\u{11bc}'), // Hangul_J_Ieung
    (0x0ee9, '\u{11bd}'), // Hangul_J_Jieuj
    (0x0eea, '\u{11be}'), // Hangul_J_Cieuc
    (0x0eeb, '\u{11bf}'), // Hangul_J_Khieuq
    (0x0eec, '\u{11c0}'), // Hangul_J_Tieut
    (0x0eed, '\u{11c1}'), // Hangul_J_Phieuf
    (0x0eee, '\u{11c2}'), // Hangul_J_Hieuh
    (0x0eef, '\u{316d}'), // Hangul_RieulYeorinHieuh
    (0x0ef0, '\u{3171}'), // Hangul_SunkyeongeumMieum
    (0x0ef1, '\u{3178}'), // Hangul_SunkyeongeumPieub
    (0x0ef2, '\u{317f}'), // Hangul_PanSios
    (0x0ef3, '\u{3181}'), // Hangul_KkogjiDalrinIeung
    (0x0ef4, '\u{3184}'), // Hangul_SunkyeongeumPhieuf
    (0x0ef5, '\u{3186}'), // Hangul_YeorinHieuh
    (0x0ef6, '\u{318d}'), // Hangul_AraeA
    (0x0ef7, '\u{318e}'), // Hangul_AraeAE
    (0x0ef8, '\u{11eb}'), // Hangul_J_PanSios
    (0x0ef9, '\u{11f0}'), // Hangul_J_KkogjiDalrinIeung
    (0x0efa, '\u{11f9}'), // Hangul_J_YeorinHieuh
    (0x13bc, '\u{0152}'), // OE
    (0x13bd, '\u{0153}'), // oe
    (0x13be, '\u{0178}'), // Ydiaeresis
    (0x20ac, '\u{20ac}'), // EuroSign
];

/// `GrabKey` of `keycode` held with exactly `modifiers`, on `window`.
///
/// Both devices keep running (`Asynchronous`), and events are reported to the
/// grab window and not to the window they happen in (`owner-events` false).
pub(crate) fn grab_key(window: u32, modifiers: u16, keycode: u8) -> [u8; 16] {
    let window = window.to_le_bytes();
    let modifiers = modifiers.to_le_bytes();
    [
        33,
        0,
        4,
        0,
        window[0],
        window[1],
        window[2],
        window[3],
        modifiers[0],
        modifiers[1],
        keycode,
        1,
        1,
        0,
        0,
        0,
    ]
}

/// `UngrabKey`: the grab [`grab_key`] made, let go.
pub(crate) fn ungrab_key(window: u32, modifiers: u16, keycode: u8) -> [u8; 12] {
    let window = window.to_le_bytes();
    let modifiers = modifiers.to_le_bytes();
    [
        34,
        keycode,
        3,
        0,
        window[0],
        window[1],
        window[2],
        window[3],
        modifiers[0],
        modifiers[1],
        0,
        0,
    ]
}

/// `UngrabKeyboard` at the server's own time: the keyboard a firing grab
/// handed this client, handed back.
pub(crate) const fn ungrab_keyboard() -> [u8; 8] {
    [32, 0, 2, 0, 0, 0, 0, 0]
}

/// `QueryKeymap`: which keys are down, asked while the Leader's key is and
/// read for that key alone.
pub(crate) const fn query_keymap() -> [u8; 4] {
    [44, 0, 1, 0]
}

/// Whether the key numbered `keycode` is down in a `QueryKeymap` reply: a bit
/// a key, the first twenty-four bytes in the reply's `head` and the last
/// eight in its `rest`.
///
/// **A reply that is not a keymap's length says the key is up**, so a server
/// answering what was not asked ends the wait rather than holding it.
pub(crate) fn is_down(head: &[u8; 24], rest: &[u8], keycode: u8) -> bool {
    let at = usize::from(keycode / 8);
    let byte = if rest.len() == 8 {
        head.get(at).or_else(|| rest.get(at - 24))
    } else {
        None
    };
    byte.is_some_and(|byte| byte & (1 << (keycode % 8)) != 0)
}

/// One message of the server's, after the setup.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Packet {
    /// The answer to the request numbered `sequence`.
    Reply {
        /// Which request it answers, in the sixteen bits the server sends.
        sequence: u16,
        /// The byte a reply carries beside its code.
        detail: u8,
        /// What its first thirty-two bytes carry past their header of eight.
        head: [u8; 24],
        /// What it carries past its first thirty-two bytes.
        rest: Vec<u8>,
    },
    /// A request refused.
    Error {
        /// Why, as the protocol numbers it.
        code: u8,
        /// Which request, in the sixteen bits the server sends.
        sequence: u16,
    },
    /// Something that happened.
    Event {
        /// Which, as the protocol numbers it, whoever sent it.
        code: u8,
        /// The byte an event carries beside its code: a key event's keycode.
        detail: u8,
    },
}

/// The next message of `from`.
///
/// # Errors
///
/// [`Refused::Failed`] when the connection ends, and when a message says it
/// is longer than [`EXTRA_BYTES_MAX`] — before a byte of that length is read
/// or allocated.
pub(crate) fn packet(from: &mut impl Read) -> Result<Packet, Refused> {
    let head: [u8; 32] = exactly(from)?;
    let sequence = u16::from_le_bytes([head[2], head[3]]);
    let code = head[0] & 0x7f;
    if head[0] == 0 {
        return Ok(Packet::Error {
            code: head[1],
            sequence,
        });
    }
    if head[0] != 1 && code != GENERIC_EVENT {
        return Ok(Packet::Event {
            code,
            detail: head[1],
        });
    }
    let units = u32::from_le_bytes([head[4], head[5], head[6], head[7]]);
    let length = usize::try_from(units)
        .ok()
        .and_then(|units| units.checked_mul(4))
        .filter(|length| *length <= EXTRA_BYTES_MAX)
        .ok_or_else(|| unread("a message longer than any this asks for"))?;
    let rest = bytes_of(from, length)?;
    Ok(if head[0] == 1 {
        let mut carried = [0_u8; 24];
        carried.copy_from_slice(&head[8..]);
        Packet::Reply {
            sequence,
            detail: head[1],
            head: carried,
            rest,
        }
    } else {
        Packet::Event {
            code,
            detail: head[1],
        }
    })
}

/// The keycode a Linux X server gives the key the kernel numbers `evdev`.
pub(crate) const fn keycode(evdev: u8) -> u8 {
    evdev + EVDEV_OFFSET
}

/// The bit of the modifier that holds `keycode` in `map`, the eight rows
/// of `per` keycodes a `GetModifierMapping` reply carries.
fn modifier_holding(map: &[u8], per: usize, keycode: u8) -> Option<u16> {
    if per == 0 {
        return None;
    }
    map.chunks_exact(per)
        .position(|row| row.contains(&keycode))
        .and_then(|row| u16::try_from(row).ok())
        .map(|row| 1 << row)
}

/// The modifier masks a chord is grabbed with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Masks {
    /// The chord's own modifiers, and no other.
    pub(crate) chord: u16,
    /// The modifier Num Lock is, where the server has one apart from Alt's
    /// and from Super's, held by the chord or not: with either, the chord
    /// with Num Lock on would be another chord.
    pub(crate) num_lock: Option<u16>,
}

impl Masks {
    /// The masks `modifiers` are on a server whose `GetModifierMapping` reply
    /// carried `per` keycodes a modifier and `map`.
    ///
    /// **Read from the server's map by physical key**, and refused where the
    /// map cannot tell the chord's modifiers apart.
    ///
    /// # Errors
    ///
    /// [`Refused::Failed`] when the map's length is not eight rows of `per`,
    /// when Alt or Super is held and no modifier past the protocol's fixed
    /// three holds its key, and when either is held and the two are one
    /// modifier. A chord that holds neither is refused for neither: Control
    /// and Shift are the protocol's own bits, whatever the map says of Alt.
    pub(crate) fn read(modifiers: Modifiers, per: u8, map: &[u8]) -> Result<Self, Refused> {
        let per = usize::from(per);
        if map.len() != 8 * per {
            return Err(unread("a modifier map whose length is not its header's"));
        }
        let found = |evdev: u8| {
            modifier_holding(map, per, keycode(evdev))
                .filter(|bit| *bit & (SHIFT | LOCK | CONTROL) == 0)
        };
        let unmapped = |name: &str| {
            Refused::Failed(format!(
                "the X server's modifier map puts the left {name} key in no modifier of its own, \
                 so a chord holding {name} cannot be told from another and was not grabbed"
            ))
        };
        let mut chord = 0;
        for modifier in modifiers.iter() {
            chord |= match modifier {
                Modifier::Shift => SHIFT,
                Modifier::Control => CONTROL,
                Modifier::Alt => found(EVDEV_LEFT_ALT).ok_or_else(|| unmapped("Alt"))?,
                Modifier::Super => found(EVDEV_LEFT_SUPER).ok_or_else(|| unmapped("Super"))?,
            };
        }
        let holds_either = modifiers
            .iter()
            .any(|modifier| matches!(modifier, Modifier::Alt | Modifier::Super));
        if holds_either
            && found(EVDEV_LEFT_ALT).is_some()
            && found(EVDEV_LEFT_ALT) == found(EVDEV_LEFT_SUPER)
        {
            return Err(Refused::Failed(
                "the X server's modifier map puts the left Alt and the left Super keys in one \
                 modifier, so a chord holding either cannot be told from one holding the other \
                 and was not grabbed"
                    .to_owned(),
            ));
        }
        // Against Alt's and Super's modifiers whether the chord holds them or
        // not: a chord with Num Lock's modifier added is another chord where
        // that modifier is also Alt's or Super's, and grabbing it would
        // report that other chord's press as the Leader's.
        let num_lock = found(EVDEV_NUM_LOCK)
            .filter(|bit| found(EVDEV_LEFT_ALT) != Some(*bit))
            .filter(|bit| found(EVDEV_LEFT_SUPER) != Some(*bit));
        Ok(Self { chord, num_lock })
    }

    /// Every mask the chord is grabbed with: itself, and with each lock that
    /// may be left on.
    pub(crate) fn variants(self) -> Vec<u16> {
        let mut variants = vec![self.chord, self.chord | LOCK];
        if let Some(num_lock) = self.num_lock {
            variants.push(self.chord | num_lock);
            variants.push(self.chord | LOCK | num_lock);
        }
        variants
    }
}

/// What a reply carries, as far as this reads one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Answered {
    /// The byte a reply carries beside its code.
    pub(crate) detail: u8,
    /// What its first thirty-two bytes carry past their header of eight.
    pub(crate) head: [u8; 24],
    /// What it carries past its first thirty-two bytes.
    pub(crate) rest: Vec<u8>,
}

/// The server's reply to the request numbered `asked`, read from `from` past
/// whatever it sends first; `what` is what was asked, for a refusal to name.
///
/// **The answer is the reply that carries the request's own number, and no
/// message that merely arrives next.** An event is the server's to send at
/// any time — `MappingNotify` goes to every client, unasked, when any client
/// changes a mapping; measured on Xvfb 21.1, it is the first message a client
/// reads after its `GetModifierMapping` where another client set the map
/// meanwhile — and a reply or an error to another request is not this one's.
/// Each is read past.
///
/// # Errors
///
/// [`Refused::Failed`] when the server answers that request with an error,
/// and when the connection ends first.
pub(crate) fn reply_to(from: &mut impl Read, asked: u16, what: &str) -> Result<Answered, Refused> {
    loop {
        match packet(from)? {
            Packet::Reply {
                sequence,
                detail,
                head,
                rest,
            } if sequence == asked => return Ok(Answered { detail, head, rest }),
            Packet::Error { code, sequence } if sequence == asked => {
                return Err(Refused::Failed(format!(
                    "the X server refused to say {what}, with error {code}"
                )));
            }
            Packet::Reply { .. } | Packet::Error { .. } | Packet::Event { .. } => {}
        }
    }
}

/// What the server made of the grabs, read from `from` up to the reply
/// numbered `until`.
///
/// # Errors
///
/// [`Refused::Taken`] when any grab was answered `BadAccess`: another client
/// holds the chord. [`Refused::Failed`] for any other error, and for a
/// connection that ends first.
pub(crate) fn grabs_answered(from: &mut impl Read, until: u16) -> Result<(), Refused> {
    let mut verdict = Ok(());
    loop {
        match packet(from)? {
            Packet::Reply { sequence, .. } if sequence == until => return verdict,
            Packet::Error {
                code: BAD_ACCESS, ..
            } => verdict = Err(Refused::Taken),
            Packet::Error { code, .. } => {
                if verdict.is_ok() {
                    verdict = Err(Refused::Failed(format!(
                        "the X server refused the grab with error {code}"
                    )));
                }
            }
            Packet::Reply { .. } | Packet::Event { .. } => {}
        }
    }
}

/// A connection to an X server, as the session needs one: read and written,
/// held by two threads, bounded and closed.
///
/// **A trait, so the session is code every system compiles and tests.** The
/// one connection a session is ever handed outside a test is a Unix socket;
/// the tests hand it a pipe of their own, which every system has.
pub(crate) trait Wire: Read + std::io::Write + Send + Sized + 'static {
    /// A second handle of the same connection, or why the system made none.
    fn second(&self) -> std::io::Result<Self>;

    /// Bounds each read and each write to `bound`, or lifts the bound.
    fn within(&self, bound: Option<std::time::Duration>) -> std::io::Result<()>;

    /// Closes the connection both ways, which ends a read waiting on any
    /// handle of it.
    fn close(&self);
}

/// The socket an X server on this machine is reached through.
#[cfg(unix)]
pub(crate) type Socket = std::os::unix::net::UnixStream;

#[cfg(unix)]
impl Wire for Socket {
    fn second(&self) -> std::io::Result<Self> {
        self.try_clone()
    }

    fn within(&self, bound: Option<std::time::Duration>) -> std::io::Result<()> {
        bounded(self, bound)
    }

    fn close(&self) {
        let _ = self.shutdown(std::net::Shutdown::Both);
    }
}

/// Bounds each read and each write of `socket` to `bound`, or lifts the
/// bound: what keeps a server that takes a connection and never answers from
/// holding a registration.
#[cfg(unix)]
fn bounded(socket: &Socket, bound: Option<std::time::Duration>) -> std::io::Result<()> {
    socket.set_read_timeout(bound)?;
    socket.set_write_timeout(bound)
}

/// Whether a socket file that the user numbered `owner` owns is one the user
/// numbered `me` speaks to: its own, or the system's.
///
/// **Asked before a byte is sent**, since what is sent first carries this
/// display's cookie. `/tmp/.X11-unix` is a directory every account may make a
/// file in, so where no server holds a display's socket another account can
/// put one there; a server this user reaches is one this user started, or one
/// the system did, as root.
#[allow(
    dead_code,
    reason = "asked where a socket is a file with an owner, which is every system but one, and \
              tested on all of them"
)]
pub(crate) const fn answers_for(owner: u32, me: u32) -> bool {
    owner == me || owner == 0
}

/// A connection to the server of `display`: its socket in `/tmp`, and
/// on Linux, where no file is at that path, the abstract socket of that name;
/// or, for a display named by its socket's path, the socket at that path
/// ([`Display::socket`]) and nothing else.
///
/// # Errors
///
/// [`Refused::Failed`] when nothing answers at either, when a file is at the
/// path and nothing listens at it, and when the socket's file is another
/// account's.
#[cfg(unix)]
pub(crate) fn dial(display: &Display) -> Result<Socket, Refused> {
    dial_at(
        &display.socket(&absent),
        display.path.is_none(),
        rustix::process::geteuid().as_raw(),
    )
}

/// Whether the system says no file is at `path`: what decides that a display
/// named by a path ends in a screen ([`Display::socket`]).
///
/// A path that could not be asked after for another reason is not absent:
/// it is dialled whole, and refused there.
#[cfg(unix)]
pub(crate) fn absent(path: &str) -> bool {
    std::fs::metadata(path).is_err_and(|error| {
        matches!(
            error.kind(),
            std::io::ErrorKind::NotFound | std::io::ErrorKind::NotADirectory
        )
    })
}

/// A connection to the server listening at the path `socket`, for the user
/// numbered `me`, and on Linux, where `by_name_too` and no file is at that
/// path, to the one listening at the abstract name of the same bytes.
///
/// **A socket file is judged by its owner before it is connected to**
/// ([`answers_for`]), and one refused is not gone round. The file is read and
/// then connected to, two steps, and what stands between them is the
/// directory's sticky bit, under which only a file's owner replaces it.
///
/// **The abstract name is tried only where the system says no file is at the
/// path**, which is the connection's own refusal and so one answer, not two
/// questions. An abstract name is anyone's to bind, and whoever answers there
/// is sent this display's cookie; a file that is there and refuses — what a
/// server that crashed or was killed leaves behind, this user's or root's —
/// is a display with no server, never a reason to ask at a name with no
/// owner.
///
/// # Errors
///
/// As [`dial`].
#[cfg(unix)]
#[cfg_attr(
    not(target_os = "linux"),
    expect(
        unused_variables,
        reason = "only Linux has a socket's abstract name to ask at as well"
    )
)]
pub(crate) fn dial_at(socket: &str, by_name_too: bool, me: u32) -> Result<Socket, Refused> {
    use std::os::unix::fs::MetadataExt as _;

    if let Ok(found) = std::fs::metadata(socket)
        && !answers_for(found.uid(), me)
    {
        return Err(Refused::Failed(format!(
            "the socket at `{socket}`, the display `DISPLAY` names, belongs to another account, \
             user {}, so nothing was sent to it",
            found.uid()
        )));
    }
    let by_path = Socket::connect(socket);
    #[cfg(target_os = "linux")]
    let by_path = by_path.or_else(|error| {
        use std::os::linux::net::SocketAddrExt as _;
        if !by_name_too {
            return Err(error);
        }
        if error.kind() != std::io::ErrorKind::NotFound {
            return Err(error);
        }
        std::os::unix::net::SocketAddr::from_abstract_name(socket.as_bytes())
            .and_then(|address| Socket::connect_addr(&address))
    });
    by_path.map_err(|error| {
        Refused::Failed(format!(
            "no X server answers at `{socket}`, the display `DISPLAY` names: {error}"
        ))
    })
}

/// The socket an X server on this machine is reached through: on Windows
/// there is none, and so no value of this type.
#[cfg(windows)]
#[derive(Debug)]
pub(crate) enum Socket {}

#[cfg(windows)]
impl Read for Socket {
    fn read(&mut self, _: &mut [u8]) -> std::io::Result<usize> {
        match *self {}
    }
}

#[cfg(windows)]
impl std::io::Write for Socket {
    fn write(&mut self, _: &[u8]) -> std::io::Result<usize> {
        match *self {}
    }

    fn flush(&mut self) -> std::io::Result<()> {
        match *self {}
    }
}

#[cfg(windows)]
impl Wire for Socket {
    fn second(&self) -> std::io::Result<Self> {
        match *self {}
    }

    fn within(&self, _: Option<std::time::Duration>) -> std::io::Result<()> {
        match *self {}
    }

    fn close(&self) {
        match *self {}
    }
}

/// A connection to the server of `display`, which Windows has no socket for.
///
/// # Errors
///
/// [`Refused::Failed`], always: no session of Windows' is an X server's.
#[cfg(windows)]
pub(crate) fn dial(display: &Display) -> Result<Socket, Refused> {
    Err(Refused::Failed(format!(
        "no X server answers at `{}`, the display `DISPLAY` names: this system has no such \
         socket",
        display.socket(&|_| false)
    )))
}

/// The connection itself: the requests in order, and the thread that reads
/// the presses.
pub(crate) mod session {
    use std::ffi::OsString;
    use std::io::Read as _;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{Arc, Mutex, mpsc};
    use std::time::Duration;

    use nc_schema::keys::{Key, Modifiers};

    use super::{
        AUTHORITY_BYTES_MAX, Display, KEY_PRESS, Masks, Packet, Socket, Wire, cookie, dial,
        first_keysym, get_input_focus, get_keyboard_mapping, get_modifier_mapping, grab_key,
        grabs_answered, is_down, keysym_char, packet, query_keymap, read_setup, reply_to,
        setup_request, ungrab_key, ungrab_keyboard,
    };
    use crate::leader::{OnLost, OnPress, Refused};

    /// What a registration tells its caller, each from the thread that reads
    /// the presses and with nothing held.
    pub(crate) struct Told {
        /// Called once for each time the chord goes down.
        pub(crate) on_press: OnPress,
        /// Called once, if ever, when the chord is lost.
        ///
        /// That is when it stops being this client's with the registration
        /// still held: the server went away, or the chord could not be
        /// grabbed again after a press, or at all once it was found another
        /// client's as it was first grabbed.
        pub(crate) on_lost: OnLost,
    }

    /// How long a server may take over each read and write of a registration.
    ///
    /// Far past what a server on this machine takes, and a bound on a
    /// registration that one which never answers would otherwise hold.
    pub(crate) const WITHIN: Duration = Duration::from_secs(5);

    /// How often the server is asked whether the Leader's key is still down,
    /// from its press to its release.
    ///
    /// Short of the gap a person leaves between letting a key go and pressing
    /// it again, which is some tens of milliseconds at the fastest, so the
    /// grabs are made again before the next press.
    pub(crate) const ASKED_EVERY: Duration = Duration::from_millis(10);

    /// How long a chord another client took while the Leader was held is
    /// left before it is asked for again.
    pub(crate) const TRIED_EVERY: Duration = Duration::from_millis(250);

    /// How many times the chord is asked for again once its key is up, before
    /// it is given up as lost: five seconds of [`TRIED_EVERY`].
    ///
    /// Long enough for a program that asked only whether the chord was free
    /// to have let it go, and short enough that the caller is told while the
    /// person still remembers which program they started. A chord found
    /// another client's as it was first grabbed is asked for as many times
    /// ([`crate::leader::ASKED_AGAIN_FOR`]).
    pub(crate) const TRIES: u32 = 20;

    /// How long each wait of a session is.
    #[derive(Debug, Clone, Copy)]
    pub(crate) struct Pace {
        /// The bound on each read and write of a registration.
        pub(crate) within: Duration,
        /// How often the server is asked whether the key is still down.
        pub(crate) asked_every: Duration,
        /// How long a chord found taken is left before it is asked for again.
        pub(crate) tried_every: Duration,
        /// How many times the chord is asked for before it is lost.
        pub(crate) tries: u32,
    }

    impl Pace {
        /// The pace of every session outside a test.
        pub(crate) const USUAL: Self = Self {
            within: WITHIN,
            asked_every: ASKED_EVERY,
            tried_every: TRIED_EVERY,
            tries: TRIES,
        };
    }

    /// The connection's writing half, and how many requests have crossed it.
    struct Writer<W> {
        /// The connection.
        stream: W,
        /// The number of the last request sent, in the sixteen bits a reply
        /// carries.
        sent: u16,
        /// Whether the registration was dropped, which closes the connection
        /// and is no loss to tell its caller of.
        dropped: bool,
    }

    impl<W: Wire> Writer<W> {
        /// Sends one `request`, and answers the number the server gives it.
        fn send(&mut self, request: &[u8]) -> std::io::Result<u16> {
            self.stream.write_all(request)?;
            self.sent = self.sent.wrapping_add(1);
            Ok(self.sent)
        }
    }

    /// A chord grabbed on a server: let go, and its connection closed, when
    /// this drops.
    pub(crate) struct Grabbed<W: Wire = Socket> {
        /// The connection's writing half, shared with the thread that reads
        /// the presses.
        writer: Arc<Mutex<Writer<W>>>,
        /// Each grab made: the window, the mask and the keycode.
        grabs: Vec<(u32, u16, u8)>,
        /// Whether the server granted the grabs last asked for, which the
        /// thread that reads the presses says at each try ([`regrab`]).
        granted: Arc<AtomicBool>,
        /// What the drop sends to end a wait of the thread that reads the
        /// presses ([`waited`]).
        ending: mpsc::Sender<()>,
        /// The thread reading the presses.
        reader: Option<std::thread::JoinHandle<()>>,
    }

    impl<W: Wire> Grabbed<W> {
        /// Whether the server granted the grabs this registration asked for
        /// last: the first ([`over`]), or the last try of [`regrab`], which
        /// asks for the chord again once the Leader's key is up, and where
        /// another client held it as it was first grabbed.
        ///
        /// **Where it did not, whatever part of the chord the server granted
        /// is let go**, so no press reaches this and the server takes no focus
        /// from a window for it until a try is granted. From a press until the
        /// key is up the grabs are let go too ([`read_presses`]), and this
        /// says what it said before the press. A chord refused at every try,
        /// or the server gone, is told through [`Told::on_lost`].
        pub(crate) fn granted(&self) -> bool {
            self.granted.load(Ordering::Acquire)
        }
    }

    impl<W: Wire> core::fmt::Debug for Grabbed<W> {
        fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
            formatter
                .debug_struct("Grabbed")
                .field("grabs", &self.grabs)
                .finish_non_exhaustive()
        }
    }

    impl<W: Wire> Drop for Grabbed<W> {
        /// Lets every grab go, closes the connection — which ends a read of
        /// the thread that reads the presses — ends a wait of that thread's
        /// ([`waited`]), and waits for it unless this is that thread.
        fn drop(&mut self) {
            if let Ok(mut writer) = self.writer.lock() {
                writer.dropped = true;
                for (window, mask, keycode) in &self.grabs {
                    let _ = writer.send(&ungrab_key(*window, *mask, *keycode));
                }
                writer.stream.close();
            }
            let _ = self.ending.send(());
            if let Some(reader) = self.reader.take()
                && reader.thread().id() != std::thread::current().id()
            {
                let _ = reader.join();
            }
        }
    }

    /// Why the server could not be asked.
    fn unsent(error: &std::io::Error) -> Refused {
        Refused::Failed(format!("the X server could not be asked: {error}"))
    }

    /// This machine's host name, as an authorization file names it.
    ///
    /// The kernel's, which is where `xauth` reads it from; `None` where the
    /// kernel does not say, and then no entry is this machine's by name.
    pub(crate) fn host() -> Option<Vec<u8>> {
        let name = std::fs::read("/proc/sys/kernel/hostname").ok()?;
        Some(name.trim_ascii().to_vec())
    }

    /// The authorization file the environment `variable` reads names, if it
    /// names one.
    ///
    /// **The one `XAUTHORITY` names, and `.Xauthority` under `HOME` only
    /// where it names none; and a variable set to nothing names nothing.** An
    /// empty `HOME` joined to the file's name would be a path with no root —
    /// `.Xauthority` in whatever directory this process is in, which is
    /// anyone's to have put there — so it names no file.
    pub(crate) fn authority(variable: &dyn Fn(&str) -> Option<OsString>) -> Option<PathBuf> {
        variable("XAUTHORITY")
            .filter(|path| !path.is_empty())
            .map(PathBuf::from)
            .or_else(|| {
                variable("HOME")
                    .filter(|home| !home.is_empty())
                    .map(|home| PathBuf::from(home).join(".Xauthority"))
            })
    }

    /// The cookie this user's authorization file holds for `display` of the
    /// machine named `host`, if the environment `variable` reads names a file
    /// that holds one.
    ///
    /// **The file is the one [`authority`] answers**, and no more of it than
    /// [`AUTHORITY_BYTES_MAX`] is read: a longer file is one cut short, which
    /// holds no cookie ([`cookie`]).
    pub(crate) fn cookie_in(
        display: &Display,
        variable: &dyn Fn(&str) -> Option<OsString>,
        host: Option<&[u8]>,
    ) -> Option<Vec<u8>> {
        let file = authority(variable)?;
        let mut bytes = Vec::new();
        std::fs::File::open(file)
            .ok()?
            .take(AUTHORITY_BYTES_MAX)
            .read_to_end(&mut bytes)
            .ok()?;
        cookie(&bytes, host, display.number)
    }

    /// Grabs the key the kernel numbers `evdev`, held with `modifiers`, on
    /// the server the environment `variable` reads names, and tells `told`
    /// of each press, and of the chord lost.
    ///
    /// # Errors
    ///
    /// As [`register_paced`].
    pub(crate) fn register(
        evdev: u8,
        modifiers: Modifiers,
        variable: &dyn Fn(&str) -> Option<OsString>,
        told: Told,
    ) -> Result<Grabbed, Refused> {
        register_paced(evdev, modifiers, variable, Pace::USUAL, told)
    }

    /// As [`register`], with each wait as long as `pace` says.
    ///
    /// # Errors
    ///
    /// What [`over`] refuses; [`Refused::NoSession`] when `DISPLAY` is not
    /// set; and [`Refused::Failed`] when it is set to what is not a text or
    /// names no display on this machine, when no server answers there, and
    /// when the socket there is another account's.
    pub(crate) fn register_paced(
        evdev: u8,
        modifiers: Modifiers,
        variable: &dyn Fn(&str) -> Option<OsString>,
        pace: Pace,
        told: Told,
    ) -> Result<Grabbed, Refused> {
        let (stream, cookie) = dialled(variable)?;
        over(stream, cookie.as_deref(), evdev, modifiers, pace, told)
    }

    /// A connection to the server the environment `variable` reads names,
    /// no message crossed yet, and the cookie this user's authorization file
    /// holds for that display: how every connection of this client's is
    /// made, a registration's and a read of the layout's alike.
    ///
    /// # Errors
    ///
    /// [`Refused::NoSession`] when `DISPLAY` is not set; and
    /// [`Refused::Failed`] when it is set to what is not a text or names no
    /// display on this machine, when no server answers there, and when the
    /// socket there is another account's.
    fn dialled(
        variable: &dyn Fn(&str) -> Option<OsString>,
    ) -> Result<(Socket, Option<Vec<u8>>), Refused> {
        let named = variable("DISPLAY").ok_or(Refused::NoSession)?;
        // Set, and not a text: a display this cannot read, which is another
        // refusal than a session that names none.
        let Some(named) = named.to_str() else {
            return Err(Display::unreadable(&named.to_string_lossy()));
        };
        let display = Display::parse(named)?;
        let stream = dial(&display)?;
        let cookie = cookie_in(&display, variable, host().as_deref());
        Ok((stream, cookie))
    }

    /// Grabs the chord over `stream`, a connection no message has crossed.
    ///
    /// **A chord another client holds is asked for again, not refused**: as
    /// one taken while the Leader's key was down is ([`regrab`]), every
    /// [`Pace::tried_every`], [`Pace::tries`] times more, by the thread that
    /// then reads its presses — so the registration is answered at once, not
    /// yet [`Grabbed::granted`] — and where the last try is refused as the
    /// first was, `told` is told
    /// the chord is lost, [`Refused::Taken`], and the connection closed. A
    /// window that retires holds the chord until its next reach of a
    /// daemon, and the desktop that replaces it asks for the chord as it
    /// starts ([`crate::leader::ASKED_AGAIN_FOR`]). Every read and write is
    /// held to [`Pace::within`] until the chord is granted, the asking again
    /// included ([`taken_then_read`]), since the wait for a press has no
    /// bound.
    ///
    /// **A try that falls while the holder has let its grabs go is
    /// granted** where the holder is a registration of this module's, which
    /// lets them go from a press of the Leader until it reads the key up
    /// ([`read_presses`]). This one keeps the chord where the key comes up
    /// before a repeat of it fires the grabs granted; where a repeat does,
    /// this one reads it as a press, and once the key is up the two grab
    /// again, the first the server grants the chord to keeping it.
    ///
    /// # Errors
    ///
    /// [`Refused::Failed`] when the server refuses the connection, answers
    /// what this does not read, has no such key, or cannot say which
    /// modifier the chord's are.
    pub(crate) fn over<W: Wire>(
        stream: W,
        cookie: Option<&[u8]>,
        evdev: u8,
        modifiers: Modifiers,
        pace: Pace,
        told: Told,
    ) -> Result<Grabbed<W>, Refused> {
        stream
            .within(Some(pace.within))
            .map_err(|error| unsent(&error))?;
        let mut reading = stream.second().map_err(|error| unsent(&error))?;
        let mut writer = Writer {
            stream,
            sent: 0,
            dropped: false,
        };
        writer
            .stream
            .write_all(&setup_request(cookie))
            .map_err(|error| unsent(&error))?;
        let setup = read_setup(&mut reading)?;
        let keycode = super::keycode(evdev);
        if !(setup.min_keycode..=setup.max_keycode).contains(&keycode) {
            return Err(Refused::Failed(format!(
                "the X server has no key numbered {keycode}, so the chord was not grabbed"
            )));
        }
        let asked = writer
            .send(&get_modifier_mapping())
            .map_err(|error| unsent(&error))?;
        let map = reply_to(&mut reading, asked, "which modifier each key is")?;
        let masks = Masks::read(modifiers, map.detail, &map.rest)?;
        let grabs: Vec<(u32, u16, u8)> = setup
            .roots
            .iter()
            .flat_map(|root| {
                masks
                    .variants()
                    .into_iter()
                    .map(move |mask| (*root, mask, keycode))
            })
            .collect();
        let until = grab(&mut writer, &grabs)?;
        let taken = match grabs_answered(&mut reading, until) {
            Ok(()) => false,
            Err(Refused::Taken) => true,
            Err(refused) => return Err(refused),
        };
        if !taken {
            writer.stream.within(None).map_err(|error| unsent(&error))?;
        }
        let granted = Arc::new(AtomicBool::new(!taken));
        let writer = Arc::new(Mutex::new(writer));
        let (shared, grabbed, said) = (Arc::clone(&writer), grabs.clone(), Arc::clone(&granted));
        let (ending, ended) = mpsc::channel();
        let reader = std::thread::Builder::new()
            .name("nc-leader-x11".to_owned())
            .spawn(move || {
                let Told { on_press, on_lost } = told;
                let Err(why) = taken_then_read(
                    &shared,
                    &mut reading,
                    &grabbed,
                    keycode,
                    (pace, &ended),
                    &said,
                    &on_press,
                );
                // The reading ended. Where the drop of the `Grabbed` ended
                // it, by closing the connection, nobody is told; anywhere
                // else the chord is this client's no longer, so the
                // connection is closed — which lets go whatever the server
                // still holds for it — and the caller is told why, with the
                // writer let go first.
                let dropped = shared.lock().map_or(true, |writer| {
                    if !writer.dropped {
                        writer.stream.close();
                    }
                    writer.dropped
                });
                if !dropped {
                    on_lost(why);
                }
            })
            .map_err(|error| {
                Refused::Failed(format!(
                    "the thread reading the Leader did not start: {error}"
                ))
            })?;
        Ok(Grabbed {
            writer,
            grabs,
            granted,
            ending,
            reader: Some(reader),
        })
    }

    /// Asks for every grab of `grabs`, and answers the number of the request
    /// whose reply follows whatever the server makes of them
    /// ([`grabs_answered`]).
    ///
    /// # Errors
    ///
    /// [`Refused::Failed`] when the server is gone.
    fn grab<W: Wire>(writer: &mut Writer<W>, grabs: &[(u32, u16, u8)]) -> Result<u16, Refused> {
        for (window, mask, keycode) in grabs {
            writer
                .send(&grab_key(*window, *mask, *keycode))
                .map_err(|error| unsent(&error))?;
        }
        writer
            .send(&get_input_focus())
            .map_err(|error| unsent(&error))
    }

    /// What the thread a registration starts does: where the chord was
    /// another client's as it was asked for, not yet `granted`, whatever part
    /// of it the server did grant let go, and the chord asked for again once
    /// [`Pace::tried_every`] has passed, as one taken while the Leader's key
    /// was down is ([`regrab`]), and said `granted` once a try is
    /// ([`Grabbed::granted`]); then the presses read ([`read_presses`]).
    ///
    /// **The bound on each read and write, [`Pace::within`], is lifted only
    /// once the chord is granted**, here where it was asked for again as
    /// [`over`] lifts it where it was granted at once: a server that stops
    /// answering while the chord is asked for again ends the reading, and the
    /// caller is told, rather than leaving this thread waiting.
    ///
    /// # Errors
    ///
    /// Why the reading ended: [`Refused::Taken`] where the chord was another
    /// client's at the last try as at the first, and what [`read_presses`]
    /// ends with.
    fn taken_then_read<W: Wire>(
        writer: &Mutex<Writer<W>>,
        reading: &mut W,
        grabs: &[(u32, u16, u8)],
        keycode: u8,
        (pace, ended): (Pace, &mpsc::Receiver<()>),
        granted: &AtomicBool,
        on_press: &OnPress,
    ) -> Result<core::convert::Infallible, Refused> {
        if !granted.load(Ordering::Acquire) {
            let_go(writer, grabs)?;
            waited(ended, pace.tried_every)?;
            regrab(writer, reading, grabs, (pace, ended), granted)?;
            writer
                .lock()
                .map_err(|_| gone())?
                .stream
                .within(None)
                .map_err(|error| unsent(&error))?;
        }
        read_presses(
            writer,
            reading,
            grabs,
            keycode,
            (pace, ended),
            granted,
            on_press,
        )
    }

    /// Reads the server's messages for as long as the connection lasts, and
    /// calls `on_press` once for each time the key numbered `keycode` goes
    /// down.
    ///
    /// **At a press everything is let go** — the keyboard the firing grab
    /// handed over, and the grabs themselves, which the server would fire
    /// again for each repeat — and the caller is told; then the server is
    /// asked, every [`Pace::asked_every`], whether the key is still down —
    /// answered by the reply to that request and no other ([`reply_to`]) —
    /// and once it is not the grabs are made again ([`regrab`]).
    ///
    /// # Errors
    ///
    /// Why the reading ended, which it only ever does so: the connection
    /// closed, or the chord was not this client's to grab again.
    fn read_presses<W: Wire>(
        writer: &Mutex<Writer<W>>,
        reading: &mut W,
        grabs: &[(u32, u16, u8)],
        keycode: u8,
        (pace, ended): (Pace, &mpsc::Receiver<()>),
        granted: &AtomicBool,
        on_press: &OnPress,
    ) -> Result<core::convert::Infallible, Refused> {
        loop {
            if !pressed(&packet(reading)?, keycode) {
                continue;
            }
            let_go(writer, grabs)?;
            on_press();
            loop {
                waited(ended, pace.asked_every)?;
                let asked = writer
                    .lock()
                    .map_err(|_| gone())?
                    .send(&query_keymap())
                    .map_err(|error| unsent(&error))?;
                let keys = reply_to(reading, asked, "which keys are down")?;
                let down = is_down(&keys.head, &keys.rest, keycode);
                if !down {
                    break;
                }
            }
            regrab(writer, reading, grabs, (pace, ended), granted)?;
        }
    }

    /// Why a writer another thread panicked holding cannot be written through.
    fn gone() -> Refused {
        Refused::Failed("the connection's writer is gone".to_owned())
    }

    /// Hands back the keyboard a firing grab handed over, and lets every
    /// grab of `grabs` go.
    ///
    /// Each is nothing to a server that holds none of it for this client.
    ///
    /// # Errors
    ///
    /// [`Refused::Failed`] when the server is gone.
    fn let_go<W: Wire>(writer: &Mutex<Writer<W>>, grabs: &[(u32, u16, u8)]) -> Result<(), Refused> {
        let mut writer = writer.lock().map_err(|_| gone())?;
        writer
            .send(&ungrab_keyboard())
            .map_err(|error| unsent(&error))?;
        for (window, mask, keycode) in grabs {
            writer
                .send(&ungrab_key(*window, *mask, *keycode))
                .map_err(|error| unsent(&error))?;
        }
        Ok(())
    }

    /// Makes the grabs again, once the key is up.
    ///
    /// **The chord was nobody's while the key was down**, so another client
    /// may have been granted it. Where the server says so, whatever part of
    /// the chord it did grant is let go — the chord is held whole or not at
    /// all — and it is asked again after [`Pace::tried_every`], up to
    /// [`Pace::tries`] times in all: a program that asked only whether the
    /// chord was free has let it go by then, and one that keeps it has taken
    /// it. A chord found another client's as it was first grabbed is asked
    /// for again here too ([`taken_then_read`]). Whether each try was granted
    /// is stored in `granted` ([`Grabbed::granted`]).
    ///
    /// # Errors
    ///
    /// [`Refused::Taken`] when the last try is refused as the first was, and
    /// [`Refused::Failed`] when the server refuses for another reason or is
    /// gone.
    fn regrab<W: Wire>(
        writer: &Mutex<Writer<W>>,
        reading: &mut W,
        grabs: &[(u32, u16, u8)],
        (pace, ended): (Pace, &mpsc::Receiver<()>),
        granted: &AtomicBool,
    ) -> Result<(), Refused> {
        let mut tried = 1;
        loop {
            let until = grab(&mut *writer.lock().map_err(|_| gone())?, grabs)?;
            let answered = grabs_answered(reading, until);
            granted.store(answered.is_ok(), Ordering::Release);
            match answered {
                Err(Refused::Taken) if tried < pace.tries => {
                    tried += 1;
                    let_go(writer, grabs)?;
                    waited(ended, pace.tried_every)?;
                }
                answered => return answered,
            }
        }
    }

    /// Waits for `long`, unless the registration is dropped first.
    ///
    /// # Errors
    ///
    /// [`Refused::Failed`] when the registration was dropped, whose drop
    /// sends on `ended`'s other end: the wait ends at once, and the reading
    /// with it.
    fn waited(ended: &mpsc::Receiver<()>, long: Duration) -> Result<(), Refused> {
        match ended.recv_timeout(long) {
            Err(mpsc::RecvTimeoutError::Timeout) => Ok(()),
            Ok(()) | Err(mpsc::RecvTimeoutError::Disconnected) => {
                Err(Refused::Failed("the registration was dropped".to_owned()))
            }
        }
    }

    /// Whether `read` is the press of the key numbered `keycode`: the one
    /// event this client acts on.
    pub(crate) fn pressed(read: &Packet, keycode: u8) -> bool {
        matches!(read, Packet::Event { code, detail } if *code == KEY_PRESS && *detail == keycode)
    }

    /// What each key of the vocabulary that prints a character
    /// (`crate::keyboard::prints`) types in the first column of the map of
    /// the server the environment `variable` reads names, as the character
    /// its keysym is: the keyboard layout's labels, read by one connection
    /// opened and closed for them ([`crate::keyboard`]).
    ///
    /// # Errors
    ///
    /// What [`dialled`] and [`mapped`] refuse.
    pub(crate) fn labels(
        variable: &dyn Fn(&str) -> Option<OsString>,
    ) -> Result<Vec<(Key, Option<String>)>, Refused> {
        let (stream, cookie) = dialled(variable)?;
        mapped(stream, cookie.as_deref(), WITHIN)
    }

    /// What [`labels`] answers, read over `stream`, a connection no message
    /// has crossed, sending `cookie`, each of its reads and writes held to
    /// `within`.
    ///
    /// **Every request is sent, then each answer is read by its own
    /// number** ([`reply_to`]), so an event the server sends unasked — a map
    /// changed by another client — is read past; a key the server has no
    /// keycode for is asked nothing and labelled with nothing. The connection
    /// is closed once the last answer is read.
    ///
    /// # Errors
    ///
    /// [`Refused::Failed`] when the server refuses the connection or a
    /// request, answers what this does not read, or is gone.
    pub(crate) fn mapped<W: Wire>(
        mut stream: W,
        cookie: Option<&[u8]>,
        within: Duration,
    ) -> Result<Vec<(Key, Option<String>)>, Refused> {
        stream
            .within(Some(within))
            .map_err(|error| unsent(&error))?;
        stream
            .write_all(&setup_request(cookie))
            .map_err(|error| unsent(&error))?;
        let setup = read_setup(&mut stream)?;
        let mut requests = Vec::new();
        let mut asked: Vec<(Key, Option<u16>)> = Vec::new();
        let mut sent: u16 = 0;
        for key in Key::ALL
            .into_iter()
            .filter(|key| crate::keyboard::prints(*key))
        {
            let keycode = super::keycode(crate::leader::physical(key).evdev);
            if (setup.min_keycode..=setup.max_keycode).contains(&keycode) {
                requests.extend(get_keyboard_mapping(keycode));
                sent = sent.wrapping_add(1);
                asked.push((key, Some(sent)));
            } else {
                asked.push((key, None));
            }
        }
        stream
            .write_all(&requests)
            .map_err(|error| unsent(&error))?;
        let mut labels = Vec::with_capacity(asked.len());
        for (key, number) in asked {
            let typed = match number {
                Some(number) => {
                    let answered = reply_to(&mut stream, number, "which keysym a key types")?;
                    first_keysym(answered.detail, &answered.rest)
                        .and_then(keysym_char)
                        .map(String::from)
                }
                None => None,
            };
            labels.push((key, typed));
        }
        stream.close();
        Ok(labels)
    }
}

#[cfg(test)]
mod tests {
    use nc_schema::keys::{Modifier, Modifiers};

    use super::session::{authority, cookie_in, host};
    use super::{
        AUTHORITY_BYTES_MAX, Answered, BAD_ACCESS, Display, EXTRA_BYTES_MAX, GENERIC_EVENT,
        KEY_PRESS, LEGACY_KEYSYMS, Masks, Packet, answers_for, cookie, first_keysym,
        get_input_focus, get_keyboard_mapping, get_modifier_mapping, grab_key, grabs_answered,
        is_down, keycode, keysym_char, packet, query_keymap, read_setup, reply_to, setup_request,
        ungrab_key, ungrab_keyboard,
    };
    use crate::leader::Refused;

    /// A directory of one test's own, removed with it.
    pub(super) struct Scratch(pub(super) std::path::PathBuf);

    impl Scratch {
        /// An empty directory named for `name` and this process.
        ///
        /// The name is kept short, since a socket's path made under it has to
        /// fit the hundred or so bytes a system gives one.
        pub(super) fn new(name: &str) -> Self {
            let root = std::env::temp_dir().join(format!("nc-x11-{}-{name}", std::process::id()));
            let _ = std::fs::remove_dir_all(&root);
            std::fs::create_dir_all(&root).expect("a scratch directory");
            Self(root)
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    /// The modifier Alt is in [`a_modifier_map`]: `Mod1`.
    pub(super) const ALT: u16 = 1 << 3;
    /// The modifier Num Lock is in [`a_modifier_map`]: `Mod2`.
    pub(super) const NUM_LOCK: u16 = 1 << 4;
    /// The modifier Super is in [`a_modifier_map`]: `Mod4`.
    pub(super) const SUPER: u16 = 1 << 6;
    /// Space's keycode on a Linux X server.
    pub(super) const SPACE: u8 = 65;

    /// The map an Xorg server starts with, two keycodes a modifier.
    ///
    /// The protocol's Shift, Lock and Control, then Alt in `Mod1`, with Num
    /// Lock in `Mod2`, nothing in `Mod3`, the Super keys in `Mod4` and the
    /// third level in `Mod5`.
    pub(super) fn a_modifier_map() -> Vec<u8> {
        vec![
            50, 62, 66, 0, 37, 105, 64, 108, 77, 0, 0, 0, 133, 134, 92, 203,
        ]
    }

    /// A reply numbered `sequence`, carrying `detail`, `head` after its
    /// header and `rest` after its first thirty-two bytes.
    pub(super) fn a_reply(sequence: u16, detail: u8, head: &[u8], rest: &[u8]) -> Vec<u8> {
        let mut reply = vec![1, detail];
        reply.extend(sequence.to_le_bytes());
        reply.extend(u32::try_from(rest.len() / 4).expect("short").to_le_bytes());
        reply.extend(head);
        reply.resize(32, 0);
        reply.extend(rest);
        reply
    }

    /// The error `code` for the request numbered `sequence`.
    pub(super) fn an_error(code: u8, sequence: u16) -> Vec<u8> {
        let mut error = vec![0, code];
        error.extend(sequence.to_le_bytes());
        error.resize(32, 0);
        error
    }

    /// The event `code` of the key numbered `key`.
    pub(super) fn a_key_event(code: u8, key: u8) -> Vec<u8> {
        let mut event = vec![code, key];
        event.resize(32, 0);
        event
    }

    /// An accepted setup of a server with `roots`, one to a screen, each
    /// screen of one depth with two visuals, and keys numbered 8 to `highest`.
    pub(super) fn a_setup(roots: &[u32], highest: u8) -> Vec<u8> {
        let vendor = b"a test";
        let mut body = vec![0_u8; 16];
        body.extend(u16::try_from(vendor.len()).expect("short").to_le_bytes());
        body.extend([0xff, 0xff]);
        body.push(u8::try_from(roots.len()).expect("few"));
        body.push(1);
        body.extend([0, 0, 32, 32, 8, highest, 0, 0, 0, 0]);
        body.extend(vendor);
        body.extend([0, 0]);
        body.extend([24, 32, 32, 0, 0, 0, 0, 0]);
        for root in roots {
            let mut screen = vec![0_u8; 40];
            screen[..4].copy_from_slice(&root.to_le_bytes());
            screen[39] = 1;
            body.extend(screen);
            body.extend([24, 0, 2, 0, 0, 0, 0, 0]);
            body.extend([0_u8; 48]);
        }
        let mut setup = vec![1, 0, 11, 0, 0, 0];
        setup.extend(u16::try_from(body.len() / 4).expect("short").to_le_bytes());
        setup.extend(body);
        setup
    }

    /// A refused setup, with the server's `reason`.
    pub(super) fn a_refusal(reason: &[u8]) -> Vec<u8> {
        let mut body = reason.to_vec();
        body.resize(reason.len().div_ceil(4) * 4, 0);
        let mut setup = vec![0, u8::try_from(reason.len()).expect("short"), 11, 0, 0, 0];
        setup.extend(u16::try_from(body.len() / 4).expect("short").to_le_bytes());
        setup.extend(body);
        setup
    }

    /// One entry of an authorization file.
    pub(super) fn an_entry(
        family: u16,
        address: &[u8],
        display: &[u8],
        name: &[u8],
        data: &[u8],
    ) -> Vec<u8> {
        let mut entry = family.to_be_bytes().to_vec();
        for field in [address, display, name, data] {
            entry.extend(u16::try_from(field.len()).expect("short").to_be_bytes());
            entry.extend(field);
        }
        entry
    }

    /// Why a registration was refused, as a sentence, or what it was instead.
    fn why(refused: Result<impl core::fmt::Debug, Refused>) -> String {
        match refused {
            Err(Refused::Failed(why)) => why,
            other => format!("not a failure: {other:?}"),
        }
    }

    /// A display is `:N` or `unix:N`, with a screen or none, whose socket is
    /// the one in `/tmp` its number names; or a socket's path, which is the
    /// name whole — after `unix:` or bare, a `:` in it and all — and the
    /// first display of the server there.
    ///
    /// Each path is one libxcb 1.17 reads the same way, with a socket
    /// at it.
    #[test]
    fn a_display_on_this_machine_is_read() {
        for (text, path, number, socket) in [
            (":0", None, 0, "/tmp/.X11-unix/X0"),
            (":1.0", None, 1, "/tmp/.X11-unix/X1"),
            ("unix:12", None, 12, "/tmp/.X11-unix/X12"),
            ("unix:12.3", None, 12, "/tmp/.X11-unix/X12"),
            (":65535", None, 65535, "/tmp/.X11-unix/X65535"),
            ("/run/x/socket", Some("/run/x/socket"), 0, "/run/x/socket"),
            (
                "unix:/run/x/socket",
                Some("/run/x/socket"),
                0,
                "/run/x/socket",
            ),
            (
                "/run/x/socket:0",
                Some("/run/x/socket:0"),
                0,
                "/run/x/socket:0",
            ),
            (
                "/private/tmp/com.apple.launchd.a1/org.xquartz:0",
                Some("/private/tmp/com.apple.launchd.a1/org.xquartz:0"),
                0,
                "/private/tmp/com.apple.launchd.a1/org.xquartz:0",
            ),
            ("/run/x:7/s", Some("/run/x:7/s"), 0, "/run/x:7/s"),
            ("/", Some("/"), 0, "/"),
        ] {
            let display = Display::parse(text).expect(text);
            assert_eq!(display.path.as_deref(), path, "{text}");
            assert_eq!(display.number, number, "{text}");
            assert_eq!(
                display.socket(&|at| at != socket),
                socket,
                "{text}, a socket at that path and nowhere else"
            );
        }
    }

    /// A display named by a path is the socket at that path, whole; a screen
    /// is read off its end only where no file is at the whole of it and one
    /// is at the rest.
    ///
    /// A display named by its number has the socket in `/tmp`, whatever is
    /// or is not there.
    #[test]
    fn a_screen_is_read_off_a_path_only_where_no_file_is_at_the_whole_of_it() {
        let socket_of = |text: &str, there: &[&str]| {
            Display::parse(text)
                .expect(text)
                .socket(&|at| !there.contains(&at))
        };
        for (text, there, socket) in [
            ("/run/x/s.1", &["/run/x/s"][..], "/run/x/s"),
            ("unix:/run/x/s.12", &["/run/x/s"], "/run/x/s"),
            ("/run/x/s.1", &["/run/x/s", "/run/x/s.1"], "/run/x/s.1"),
            ("/run/x/s.1", &["/run/x/s.1"], "/run/x/s.1"),
            ("/run/x/s.1", &[], "/run/x/s.1"),
            ("/run/x/s.1.2", &["/run/x/s"], "/run/x/s.1.2"),
            ("/run/x/s.1.2", &["/run/x/s.1"], "/run/x/s.1"),
            ("/run/x/s.", &["/run/x/s"], "/run/x/s."),
            ("/run/x/s.x", &["/run/x/s"], "/run/x/s.x"),
            ("/run/x/s.1x", &["/run/x/s"], "/run/x/s.1x"),
            ("/run/x/s.-1", &["/run/x/s"], "/run/x/s.-1"),
            ("/run/x/s:0.1", &["/run/x/s"], "/run/x/s:0.1"),
            ("/run/x/s:0.1", &["/run/x/s:0"], "/run/x/s:0"),
            ("/run/x/s", &[], "/run/x/s"),
            (":3.1", &[], "/tmp/.X11-unix/X3"),
            (":3.1", &["/tmp/.X11-unix/X3.1"], "/tmp/.X11-unix/X3"),
        ] {
            assert_eq!(socket_of(text, there), socket, "{text} with {there:?}");
        }
    }

    /// A display with a host in its name is refused, since this dials no
    /// network, and so is every name that does not read.
    #[test]
    fn a_display_on_another_machine_or_unreadable_is_refused() {
        for text in [
            "",
            "0",
            ":",
            ":x",
            ":0.",
            ":0.x",
            ":.0",
            ":65536",
            ":-1",
            ":+1",
            ": 1",
            "host:0",
            "localhost:0",
            "tcp/host:0",
            "127.0.0.1:0",
            "::1:0",
            "relative/path:0",
            "relative/path",
            "./socket",
            "unix:relative/path",
            "unix:./socket",
            "unix",
            "unix:",
            " /run/x/socket",
            "tcp:/run/x/socket",
        ] {
            let refused = why(Display::parse(text));
            assert!(
                refused.contains("names no display on this machine"),
                "`{text}`: {refused}"
            );
            assert!(refused.contains(&format!("`{text}`")), "{refused}");
        }
    }

    /// The cookie is the first entry's that is this machine's or any
    /// machine's, names this display or none, and is a magic cookie.
    #[test]
    fn the_cookie_is_the_entry_for_this_machine_and_this_display() {
        let magic = b"MIT-MAGIC-COOKIE-1";
        let file = [
            an_entry(256, b"elsewhere", b"0", magic, b"another machine's"),
            an_entry(0, b"\x7f\x00\x00\x01", b"0", magic, b"an address's"),
            an_entry(256, b"here", b"1", magic, b"another display's"),
            an_entry(
                256,
                b"here",
                b"0",
                b"XDM-AUTHORIZATION-1",
                b"another scheme's",
            ),
            an_entry(256, b"here", b"0", magic, b"this one"),
            an_entry(256, b"here", b"0", magic, b"a later one"),
            an_entry(65535, b"", b"", magic, b"any machine's"),
        ]
        .concat();
        assert_eq!(
            cookie(&file, Some(b"here"), 0).as_deref(),
            Some(&b"this one"[..])
        );
        assert_eq!(
            cookie(&file, Some(b"here"), 1).as_deref(),
            Some(&b"another display's"[..])
        );
        assert_eq!(
            cookie(&file, Some(b"here"), 2).as_deref(),
            Some(&b"any machine's"[..]),
            "an entry naming no display is every display's"
        );
        assert_eq!(
            cookie(&file, Some(b"nowhere"), 0).as_deref(),
            Some(&b"any machine's"[..])
        );
        assert_eq!(
            cookie(&file, None, 0).as_deref(),
            Some(&b"any machine's"[..]),
            "a machine with no name read is no entry's by name"
        );
        let named = an_entry(256, b"here", b"0", magic, b"this one");
        assert_eq!(cookie(&named, Some(b"nowhere"), 0), None);
        assert_eq!(cookie(&named, None, 0), None);
        assert_eq!(cookie(&[], Some(b"here"), 0), None);
        let wild_for_one = an_entry(65535, b"", b"10", magic, b"display ten's");
        assert_eq!(cookie(&wild_for_one, None, 1), None);
        assert_eq!(
            cookie(&wild_for_one, None, 10).as_deref(),
            Some(&b"display ten's"[..])
        );
    }

    /// A file that ends inside an entry holds no cookie, wherever it ends —
    /// an entry before the break included.
    #[test]
    fn an_authorization_file_cut_short_holds_no_cookie() {
        let magic = b"MIT-MAGIC-COOKIE-1";
        let whole = [
            an_entry(256, b"here", b"0", magic, b"this one"),
            an_entry(256, b"here", b"1", magic, b"the next"),
        ]
        .concat();
        let first = an_entry(256, b"here", b"0", magic, b"this one").len();
        for length in 1..whole.len() {
            let found = cookie(&whole[..length], Some(b"here"), 0);
            if length == first {
                assert_eq!(found.as_deref(), Some(&b"this one"[..]));
            } else {
                assert_eq!(found, None, "cut at {length}");
            }
        }
        let mut long = an_entry(256, b"here", b"0", magic, b"");
        let at = long.len() - 2;
        long[at..].copy_from_slice(&u16::MAX.to_be_bytes());
        long.extend([7_u8; 100]);
        assert_eq!(
            cookie(&long, Some(b"here"), 0),
            None,
            "a length past the file's end is not read"
        );
    }

    /// The cookie is read from the file `XAUTHORITY` names, from `.Xauthority`
    /// under `HOME` only where it names none, for the host it is asked for,
    /// and from no more of either than the bound.
    ///
    /// A file longer than the bound is one cut short, and holds no cookie.
    #[test]
    fn the_cookie_is_read_from_the_file_the_environment_names_up_to_the_bound() {
        use std::path::Path;

        let scratch = Scratch::new("cookie");
        let magic = b"MIT-MAGIC-COOKIE-1";
        let named = scratch.0.join("named");
        std::fs::write(&named, an_entry(256, b"here", b"0", magic, b"the named")).expect("written");
        let home = scratch.0.join("home");
        std::fs::create_dir(&home).expect("made");
        std::fs::write(
            home.join(".Xauthority"),
            an_entry(256, b"here", b"0", magic, b"the home's"),
        )
        .expect("written");
        let display = Display::parse(":0").expect("a display");
        let read_as = |variables: &[(&str, &Path)], host: Option<&[u8]>| {
            cookie_in(
                &display,
                &|name| {
                    variables
                        .iter()
                        .find(|(held, _)| *held == name)
                        .map(|(_, value)| value.as_os_str().to_owned())
                },
                host,
            )
        };
        let read = |variables: &[(&str, &Path)]| read_as(variables, Some(b"here"));
        assert_eq!(
            read(&[("XAUTHORITY", &named), ("HOME", &home)]).as_deref(),
            Some(&b"the named"[..]),
            "the file `XAUTHORITY` names is the one read"
        );
        assert_eq!(
            read(&[("HOME", &home)]).as_deref(),
            Some(&b"the home's"[..])
        );
        assert_eq!(
            read(&[("XAUTHORITY", Path::new("")), ("HOME", &home)]).as_deref(),
            Some(&b"the home's"[..]),
            "an empty `XAUTHORITY` names no file"
        );
        assert_eq!(
            read(&[("XAUTHORITY", &scratch.0.join("absent")), ("HOME", &home)]),
            None,
            "a file named and absent is not gone round"
        );
        assert_eq!(read(&[]), None);
        assert_eq!(read(&[("HOME", Path::new(""))]), None);
        assert_eq!(read(&[("HOME", &scratch.0)]), None);
        assert_eq!(
            read_as(&[("XAUTHORITY", &named)], Some(b"elsewhere")),
            None,
            "an entry is this machine's by the name asked for"
        );
        assert_eq!(read_as(&[("XAUTHORITY", &named)], None), None);

        let two = scratch.0.join("two");
        let mut entries = an_entry(256, b"here", b"0", magic, b"the first display's");
        entries.extend(an_entry(256, b"here", b"1", magic, b"the second display's"));
        std::fs::write(&two, entries).expect("written");
        let of = |named: &str| {
            cookie_in(
                &Display::parse(named).expect("a display"),
                &|name| (name == "XAUTHORITY").then(|| two.clone().into_os_string()),
                Some(b"here"),
            )
        };
        assert_eq!(
            of(":1").as_deref(),
            Some(&b"the second display's"[..]),
            "the cookie read is the one of the display that was named"
        );
        assert_eq!(of(":0").as_deref(), Some(&b"the first display's"[..]));
        assert_eq!(
            of(":2"),
            None,
            "a display the file has no entry for has no cookie"
        );

        let entry = an_entry(256, b"here", b"0", magic, b"0123456789abcdef");
        let bound = usize::try_from(AUTHORITY_BYTES_MAX).expect("a megabyte");
        assert_ne!(bound % entry.len(), 0, "the bound falls inside an entry");
        let fits = bound / entry.len();
        let under = scratch.0.join("under");
        std::fs::write(&under, entry.repeat(fits)).expect("written");
        assert_eq!(
            read(&[("XAUTHORITY", &under)]).as_deref(),
            Some(&b"0123456789abcdef"[..]),
            "a file of whole entries under the bound is read"
        );
        let over = scratch.0.join("over");
        std::fs::write(&over, entry.repeat(fits + 1)).expect("written");
        assert_eq!(
            read(&[("XAUTHORITY", &over)]),
            None,
            "a file past the bound is read up to it, which is a file cut short"
        );
    }

    /// The authorization file is the one `XAUTHORITY` names, and the
    /// file `.Xauthority` under `HOME` only where it names none; and a
    /// variable set to nothing names no file.
    ///
    /// An empty `HOME` least of all: joined to the file's name it would be
    /// `.Xauthority` in whatever directory this process is in. Asked of the
    /// path itself, since a read of that file from a test's own directory
    /// finds none there either way.
    #[test]
    fn the_authorization_file_is_the_one_the_environment_names() {
        use std::path::{Path, PathBuf};

        let named_by = |variables: &[(&str, &str)]| {
            authority(&|name| {
                variables
                    .iter()
                    .find(|(held, _)| *held == name)
                    .map(|(_, value)| std::ffi::OsString::from(value))
            })
        };
        assert_eq!(
            named_by(&[("XAUTHORITY", "/run/user/1000/xauth"), ("HOME", "/home/a")]),
            Some(PathBuf::from("/run/user/1000/xauth"))
        );
        for no_file_named in [
            &[("HOME", "/home/a")][..],
            &[("XAUTHORITY", ""), ("HOME", "/home/a")],
        ] {
            assert_eq!(
                named_by(no_file_named),
                Some(Path::new("/home/a").join(".Xauthority")),
                "{no_file_named:?}"
            );
        }
        for nothing in [
            &[][..],
            &[("HOME", "")],
            &[("XAUTHORITY", ""), ("HOME", "")],
            &[("XAUTHORITY", "")],
            &[("USER", "a")],
        ] {
            assert_eq!(
                named_by(nothing),
                None,
                "{nothing:?}: a variable set to nothing names no file, and never \
                 `.Xauthority` in the directory this process is in"
            );
        }
    }

    /// This machine's name is the kernel's, where the kernel says it in the
    /// one place this reads, with nothing around it.
    #[test]
    fn this_machines_name_is_the_kernels_where_it_says_one() {
        let name = host();
        assert_eq!(
            name.is_some(),
            crate::clipboard::SYSTEM == crate::clipboard::System::Linux,
            "{name:?}"
        );
        if let Some(name) = name {
            assert_ne!(name, b"");
            assert!(!name.iter().any(u8::is_ascii_whitespace), "{name:?}");
        }
    }

    /// A socket's file is spoken to when it is this user's or the system's,
    /// and no other account's.
    #[test]
    fn a_socket_is_spoken_to_when_it_is_this_users_or_the_systems() {
        assert!(answers_for(1000, 1000));
        assert!(answers_for(0, 1000));
        assert!(answers_for(0, 0));
        assert!(!answers_for(1001, 1000));
        assert!(!answers_for(1000, 0), "root speaks to no account's socket");
        assert!(!answers_for(u32::MAX, 1000));
    }

    /// The connection's first message, byte for byte, with a cookie and with
    /// none.
    #[test]
    fn the_setup_request_is_the_protocols_bytes() {
        assert_eq!(
            setup_request(None),
            [b'l', 0, 11, 0, 0, 0, 0, 0, 0, 0, 0, 0]
        );
        let mut with = vec![b'l', 0, 11, 0, 0, 0, 18, 0, 5, 0, 0, 0];
        with.extend(b"MIT-MAGIC-COOKIE-1\0\0");
        with.extend(b"abcde\0\0\0");
        assert_eq!(setup_request(Some(b"abcde")), with);
        assert_eq!(
            setup_request(Some(&[9; 16])).len(),
            12 + 20 + 16,
            "a cookie of the usual sixteen bytes needs no padding"
        );
    }

    /// Each request, byte for byte: the opcode, the length in four-byte
    /// units, and every field where the protocol puts it.
    #[test]
    fn each_request_is_the_protocols_bytes() {
        assert_eq!(get_modifier_mapping(), [119, 0, 1, 0]);
        assert_eq!(get_keyboard_mapping(39), [101, 0, 2, 0, 39, 1, 0, 0]);
        assert_eq!(get_input_focus(), [43, 0, 1, 0]);
        assert_eq!(query_keymap(), [44, 0, 1, 0]);
        assert_eq!(ungrab_keyboard(), [32, 0, 2, 0, 0, 0, 0, 0]);
        assert_eq!(
            grab_key(0x0102_0304, 0x0548, 65),
            [33, 0, 4, 0, 4, 3, 2, 1, 0x48, 0x05, 65, 1, 1, 0, 0, 0]
        );
        assert_eq!(
            ungrab_key(0x0102_0304, 0x0548, 65),
            [34, 65, 3, 0, 4, 3, 2, 1, 0x48, 0x05, 0, 0]
        );
    }

    /// A key's first keysym is the first of the columns a reply of that one
    /// key carries; a reply of no column, of another length than its columns,
    /// or whose first is `NoSymbol`, carries none.
    #[test]
    fn a_keys_first_keysym_is_read_from_a_reply_of_its_columns() {
        let columns = |keysyms: &[u32]| -> Vec<u8> {
            keysyms
                .iter()
                .flat_map(|keysym| keysym.to_le_bytes())
                .collect()
        };
        assert_eq!(first_keysym(2, &columns(&[0x6d9, 0x6f9])), Some(0x6d9));
        assert_eq!(first_keysym(1, &columns(&[0x73])), Some(0x73));
        assert_eq!(first_keysym(2, &columns(&[0, 0x53])), None, "NoSymbol");
        assert_eq!(first_keysym(0, &[]), None, "no column");
        assert_eq!(
            first_keysym(2, &columns(&[0x73])),
            None,
            "shorter than its columns"
        );
        assert_eq!(
            first_keysym(1, &columns(&[0x73, 0x53])),
            None,
            "longer than its columns"
        );
    }

    /// A keysym is the character `keysymdef.h` maps it to: Latin-1 as
    /// itself, a keysym of Unicode's as its code point, a legacy one by its
    /// row, and a dead key as its accent; and nothing for one that is no
    /// character.
    #[test]
    fn a_keysym_is_the_character_keysymdef_maps_it_to() {
        for (keysym, character) in [
            (0x0061, 'a'),
            (0x003b, ';'),
            (0x00e9, 'é'),
            (0x00df, 'ß'),
            (0x01ec, 'ě'),
            (0x03b3, 'ŗ'),
            (0x04b1, 'ア'),
            (0x05c7, 'ا'),
            (0x06c1, 'а'),
            (0x06d9, 'ы'),
            (0x07e1, 'α'),
            (0x0ce0, 'א'),
            (0x0da1, 'ก'),
            (0x13bd, 'œ'),
            (0x20ac, '€'),
            (0x0100_20ac, '€'),
            (0x0100_0430, 'а'),
            (0xfe50, '`'),
            (0xfe51, '´'),
            (0xfe52, '^'),
            (0xfe53, '~'),
            (0xfe57, '¨'),
            (0xfe58, '\u{2da}'),
            (0xfe5a, 'ˇ'),
            (0xfe5c, '˛'),
        ] {
            assert_eq!(keysym_char(keysym), Some(character), "{keysym:#x}");
        }
        for keysym in [
            0x0000,
            0x001f,
            0x007f,
            0x009f,
            0x0100,
            0x0ff0,
            0xfe5d,
            0xff0d,
            0xff51,
            0xffbe,
            0x1008_ff13,
            0x0100_00ff,
            0x0111_0000,
            0xffff_ffff,
        ] {
            assert_eq!(keysym_char(keysym), None, "{keysym:#x}");
        }
        assert!(
            LEGACY_KEYSYMS.is_sorted_by_key(|(keysym, _)| *keysym)
                && LEGACY_KEYSYMS.windows(2).all(|pair| pair[0].0 != pair[1].0),
            "the table is read by halves: each keysym once, in order"
        );
        assert!(
            LEGACY_KEYSYMS
                .iter()
                .all(|(keysym, _)| (0x0100..=0x20ff).contains(keysym)),
            "the table holds the legacy keysyms between Latin-1 and Unicode's"
        );
    }

    /// An accepted setup gives every screen's root and the range of keys,
    /// past a vendor, the formats and each screen's depths and visuals.
    #[test]
    fn an_accepted_setup_gives_every_root_and_the_keys() {
        let setup = read_setup(&mut &a_setup(&[0x1d5, 0x2a0_0001], 255)[..]).expect("accepted");
        assert_eq!(setup.roots, [0x1d5, 0x2a0_0001]);
        assert_eq!((setup.min_keycode, setup.max_keycode), (8, 255));
    }

    /// A setup that ends before its own counts do is refused, wherever it
    /// ends, and so is one with no screen.
    #[test]
    fn a_setup_cut_short_is_refused() {
        let whole = a_setup(&[1, 2], 255);
        for length in 0..whole.len() {
            let mut cut = whole[..length].to_vec();
            if length >= 8 {
                let units = u16::try_from((length - 8) / 4).expect("short");
                cut[6..8].copy_from_slice(&units.to_le_bytes());
                cut.truncate(8 + usize::from(units) * 4);
            }
            let refused = why(read_setup(&mut &cut[..]));
            assert!(
                refused.contains("ends before its own counts do")
                    || refused.contains("ended before its answer did"),
                "cut at {length}: {refused}"
            );
        }
        let refused = why(read_setup(&mut &a_setup(&[], 255)[..]));
        assert!(
            refused.contains("ends before its own counts do"),
            "{refused}"
        );
        let mut many = a_setup(&[1], 255);
        many[8 + 20] = 2;
        let refused = why(read_setup(&mut &many[..]));
        assert!(
            refused.contains("ends before its own counts do"),
            "{refused}"
        );
        let mut visuals = a_setup(&[1], 255);
        let at = visuals.len() - 48 - 6;
        visuals[at..at + 2].copy_from_slice(&u16::MAX.to_le_bytes());
        let refused = why(read_setup(&mut &visuals[..]));
        assert!(
            refused.contains("ends before its own counts do"),
            "{refused}"
        );
    }

    /// A server that refuses says why, in at most a line with nothing a
    /// terminal acts on; one asking for more authorization is not spoken to.
    #[test]
    fn a_refused_setup_says_the_servers_reason() {
        let refused = why(read_setup(&mut &a_refusal(b"Authorization required")[..]));
        assert_eq!(
            refused,
            "the X server refused the connection: Authorization required"
        );
        let mut long = vec![b'a'; 200];
        long.extend(b"\x1b[2J");
        let refused = why(read_setup(&mut &a_refusal(&long)[..]));
        assert_eq!(
            refused,
            format!("the X server refused the connection: {}", "a".repeat(120))
        );
        let refused = why(read_setup(&mut &a_refusal(b"\x1b[2Jb\n")[..]));
        assert_eq!(refused, "the X server refused the connection: [2Jb");
        let mut more = a_refusal(b"more");
        more[0] = 2;
        let refused = why(read_setup(&mut &more[..]));
        assert!(
            refused.contains("an authorization this does not speak"),
            "{refused}"
        );
        let mut unknown = a_setup(&[1], 255);
        unknown[0] = 3;
        let refused = why(read_setup(&mut &unknown[..]));
        assert!(
            refused.contains("an authorization this does not speak"),
            "{refused}"
        );
    }

    /// A message is an error, an event or a reply, read by its first byte, a
    /// sent event as the event it is.
    #[test]
    fn a_message_is_read_as_what_its_first_byte_says() {
        assert_eq!(
            packet(&mut &an_error(BAD_ACCESS, 0x0102)[..]),
            Ok(Packet::Error {
                code: BAD_ACCESS,
                sequence: 0x0102
            })
        );
        assert_eq!(
            packet(&mut &a_key_event(KEY_PRESS, 65)[..]),
            Ok(Packet::Event {
                code: KEY_PRESS,
                detail: 65
            })
        );
        assert_eq!(
            packet(&mut &a_key_event(KEY_PRESS | 0x80, 65)[..]),
            Ok(Packet::Event {
                code: KEY_PRESS,
                detail: 65
            })
        );
        let head: Vec<u8> = (1..=24).collect();
        assert_eq!(
            packet(&mut &a_reply(0xfffe, 2, &head, &[9, 8, 7, 6])[..]),
            Ok(Packet::Reply {
                sequence: 0xfffe,
                detail: 2,
                head: head.clone().try_into().expect("twenty-four"),
                rest: vec![9, 8, 7, 6]
            })
        );
        let mut generic = a_reply(0, 0, &[], &[0; 8]);
        generic[0] = GENERIC_EVENT;
        generic.extend(a_key_event(KEY_PRESS, 65));
        let mut both = &generic[..];
        assert_eq!(
            packet(&mut both),
            Ok(Packet::Event {
                code: GENERIC_EVENT,
                detail: 0
            })
        );
        assert_eq!(
            packet(&mut both),
            Ok(Packet::Event {
                code: KEY_PRESS,
                detail: 65
            }),
            "what an event carries past its thirty-two bytes is read past, not into the next"
        );
        let refused = why(packet(&mut &[0_u8; 31][..]));
        assert!(refused.contains("ended before its answer did"), "{refused}");
    }

    /// A reply or an event that says it is longer than any this asks for is
    /// refused before a byte of that length is read.
    ///
    /// The reader handed it holds nothing past the header, and the refusal is
    /// of the length.
    #[test]
    fn a_message_longer_than_any_asked_for_is_refused_unread() {
        let longest = vec![0_u8; EXTRA_BYTES_MAX];
        assert!(matches!(
            packet(&mut &a_reply(1, 0, &[], &longest)[..]),
            Ok(Packet::Reply { rest, .. }) if rest.len() == EXTRA_BYTES_MAX
        ));
        for first in [1, GENERIC_EVENT, GENERIC_EVENT | 0x80] {
            for units in [
                u32::try_from(EXTRA_BYTES_MAX / 4 + 1).expect("short"),
                0x4000_0000,
                u32::MAX,
            ] {
                let mut head = a_reply(1, 0, &[], &[]);
                head[0] = first;
                head[4..8].copy_from_slice(&units.to_le_bytes());
                let refused = why(packet(&mut &head[..]));
                assert!(
                    refused.contains("a message longer than any this asks for"),
                    "{first} of {units} units: {refused}"
                );
            }
        }
    }

    /// The chord's masks are read from the server's map by physical key, and
    /// grabbed bare and with each lock.
    #[test]
    fn the_masks_are_read_from_the_servers_map() {
        let map = a_modifier_map();
        let masks = |held: &[Modifier]| Masks::read(Modifiers::of(held), 2, &map).expect("read");
        assert_eq!(
            masks(&[Modifier::Alt, Modifier::Super]),
            Masks {
                chord: ALT | SUPER,
                num_lock: Some(NUM_LOCK)
            }
        );
        assert_eq!(masks(&[Modifier::Alt]).chord, ALT);
        assert_eq!(masks(&[Modifier::Control, Modifier::Alt]).chord, 4 | ALT);
        assert_eq!(masks(&[Modifier::Shift, Modifier::Super]).chord, 1 | SUPER);
        assert_eq!(
            masks(&[Modifier::Alt, Modifier::Super]).variants(),
            [
                ALT | SUPER,
                ALT | SUPER | 2,
                ALT | SUPER | NUM_LOCK,
                ALT | SUPER | 2 | NUM_LOCK
            ]
        );
        let mut moved = vec![0_u8; 24];
        moved[3 * 3 + 1] = 133;
        moved[7 * 3 + 2] = 64;
        let moved =
            Masks::read(Modifiers::of(&[Modifier::Alt, Modifier::Super]), 3, &moved).expect("read");
        assert_eq!(
            moved,
            Masks {
                chord: (1 << 7) | (1 << 3),
                num_lock: None
            },
            "a map that keeps Alt in `Mod5` and Super in `Mod1` is believed over the convention"
        );
        assert_eq!(
            moved.variants(),
            [(1 << 7) | (1 << 3), (1 << 7) | (1 << 3) | 2]
        );
    }

    /// A map that cannot tell the chord's modifiers apart is refused, and a
    /// map whose length is not its header's is not read.
    ///
    /// The first is one with Alt or Super in no modifier, in one of the
    /// protocol's fixed three, or both in one. A Num Lock in the modifier of
    /// either is refused nothing, and is no lock the chord is grabbed with.
    #[test]
    fn a_map_that_cannot_tell_the_chord_apart_is_refused() {
        let both = Modifiers::of(&[Modifier::Alt, Modifier::Super]);
        let without = |key: u8| -> Vec<u8> {
            a_modifier_map()
                .into_iter()
                .map(|held| if held == key { 0 } else { held })
                .collect()
        };
        let refused = why(Masks::read(both, 2, &without(64)));
        assert!(
            refused.contains("the left Alt key in no modifier of its own"),
            "{refused}"
        );
        let refused = why(Masks::read(both, 2, &without(133)));
        assert!(
            refused.contains("the left Super key in no modifier of its own"),
            "{refused}"
        );
        assert!(
            Masks::read(Modifiers::of(&[Modifier::Control]), 2, &without(64)).is_ok(),
            "a chord that holds neither asks the map for neither"
        );
        for fixed in 0..3 {
            let mut map = without(64);
            map[fixed * 2 + 1] = 64;
            let refused = why(Masks::read(both, 2, &map));
            assert!(
                refused.contains("the left Alt key in no modifier of its own"),
                "Alt in fixed modifier {fixed}: {refused}"
            );
        }
        let mut one = without(133);
        one[3 * 2 + 1] = 133;
        for held in [
            both,
            Modifiers::of(&[Modifier::Alt]),
            Modifiers::of(&[Modifier::Super]),
            Modifiers::of(&[Modifier::Control, Modifier::Super]),
        ] {
            let refused = why(Masks::read(held, 2, &one));
            assert!(
                refused.contains("the left Alt and the left Super keys in one modifier"),
                "{held:?}: {refused}"
            );
        }
        for held in [
            Modifiers::of(&[Modifier::Control]),
            Modifiers::of(&[Modifier::Shift]),
            Modifiers::of(&[Modifier::Control, Modifier::Shift]),
        ] {
            let read = Masks::read(held, 2, &one).expect(
                "a chord that holds neither Alt nor Super is told from every other by the \
                 protocol's own bits, whatever modifier the map puts those two in",
            );
            assert_eq!(read.num_lock, Some(NUM_LOCK), "{held:?}");
        }
        assert_eq!(
            Masks::read(Modifiers::of(&[Modifier::Control]), 2, &one)
                .expect("read")
                .chord,
            4
        );
        let mut locked = without(77);
        locked[3 * 2 + 1] = 77;
        let mut beside_super = without(77);
        beside_super[6 * 2 + 1] = 77;
        for held in [
            both,
            Modifiers::of(&[Modifier::Alt]),
            Modifiers::of(&[Modifier::Super]),
            Modifiers::of(&[Modifier::Control]),
            Modifiers::of(&[Modifier::Shift, Modifier::Control]),
        ] {
            for (map, shared) in [(&locked, "Alt"), (&beside_super, "Super")] {
                let read = Masks::read(held, 2, map).expect("read");
                assert_eq!(
                    read.num_lock, None,
                    "{held:?}: a Num Lock in {shared}'s modifier is no variant of any chord, \
                     held by it or not: the chord with it on would be another chord"
                );
                assert_eq!(read.variants(), [read.chord, read.chord | 2], "{held:?}");
            }
        }
        for (per, map) in [
            (2, vec![0_u8; 15]),
            (2, vec![0; 17]),
            (3, vec![0; 16]),
            (0, vec![0; 8]),
        ] {
            let refused = why(Masks::read(both, per, &map));
            assert!(
                refused.contains("a modifier map whose length is not its header's"),
                "{refused}"
            );
        }
        let refused = why(Masks::read(both, 0, &[]));
        assert!(refused.contains("in no modifier of its own"), "{refused}");
    }

    /// The answer to a request is the reply that carries its number, read
    /// past an event, another request's reply and another request's error.
    ///
    /// An error to the request itself is a refusal that names it, and a
    /// connection that ends before the reply is one too.
    #[test]
    fn the_answer_to_a_request_is_the_reply_that_carries_its_number() {
        let read = |messages: &[Vec<u8>]| reply_to(&mut &messages.concat()[..], 9, "the time");
        let answer = Answered {
            detail: 2,
            head: [7; 24],
            rest: vec![1, 2, 3, 4],
        };
        let the_reply = a_reply(9, 2, &[7; 24], &[1, 2, 3, 4]);
        assert_eq!(read(core::slice::from_ref(&the_reply)), Ok(answer.clone()));
        // `MappingNotify`, which a server sends every client when any client
        // changes a mapping.
        let mapping_notify = a_key_event(34, 0);
        assert_eq!(
            read(&[mapping_notify.clone(), the_reply.clone()]),
            Ok(answer.clone()),
            "an event that arrives before the reply is not the answer"
        );
        assert_eq!(
            read(&[
                a_reply(8, 0, &[], &[]),
                a_reply(10, 5, &[1; 24], &[0; 8]),
                an_error(BAD_ACCESS, 8),
                an_error(2, 10),
                mapping_notify,
                the_reply.clone(),
                a_reply(9, 0, &[], &[]),
            ]),
            Ok(answer),
            "a reply or an error to another request is not this one's, and the first reply \
             to this one is"
        );
        assert_eq!(
            read(&[a_reply(8, 0, &[], &[]), an_error(3, 9), the_reply]),
            Err(Refused::Failed(
                "the X server refused to say the time, with error 3".to_owned()
            ))
        );
        let refused = why(read(&[a_reply(8, 0, &[], &[]), a_reply(10, 0, &[], &[])]));
        assert!(refused.contains("ended before its answer did"), "{refused}");
    }

    /// The server's answers to the grabs are read up to the reply asked for
    /// and no other.
    ///
    /// A `BadAccess` to any is the chord taken, whatever else was refused,
    /// and another error is a failure.
    #[test]
    fn the_grabs_answers_are_read_up_to_the_reply_asked_for() {
        let read = |messages: &[Vec<u8>]| grabs_answered(&mut &messages.concat()[..], 9);
        assert_eq!(read(&[a_reply(9, 0, &[], &[])]), Ok(()));
        assert_eq!(
            read(&[a_key_event(KEY_PRESS, 65), a_reply(9, 0, &[], &[])]),
            Ok(())
        );
        assert_eq!(
            read(&[an_error(BAD_ACCESS, 3), a_reply(9, 0, &[], &[])]),
            Err(Refused::Taken)
        );
        assert_eq!(
            read(&[
                an_error(2, 3),
                an_error(BAD_ACCESS, 4),
                an_error(8, 5),
                a_reply(9, 0, &[], &[])
            ]),
            Err(Refused::Taken)
        );
        assert_eq!(
            read(&[an_error(2, 3), an_error(8, 4), a_reply(9, 0, &[], &[])]),
            Err(Refused::Failed(
                "the X server refused the grab with error 2".to_owned()
            ))
        );
        let refused = why(read(&[a_reply(8, 0, &[], &[]), a_reply(10, 0, &[], &[])]));
        assert!(
            refused.contains("ended before its answer did"),
            "a reply to another request is not the one waited for: {refused}"
        );
        let refused = why(read(&[an_error(BAD_ACCESS, 3)]));
        assert!(refused.contains("ended before its answer did"), "{refused}");
    }

    /// A key is down by its own bit of the keymap, in the reply's head or in
    /// its rest, and up in a reply that is not a keymap's length.
    #[test]
    fn a_key_is_down_by_its_own_bit_of_the_keymap() {
        for key in [8_u8, 65, 191, 192, 255] {
            let mut keys = [0_u8; 32];
            keys[usize::from(key / 8)] = 1 << (key % 8);
            let head: [u8; 24] = keys[..24].try_into().expect("twenty-four");
            for asked in 8..=255_u8 {
                assert_eq!(
                    is_down(&head, &keys[24..], asked),
                    asked == key,
                    "{asked} of {key}"
                );
            }
            assert!(!is_down(&head, &keys[24..31], key));
            assert!(!is_down(&head, &[], key));
            assert!(!is_down(&head, &[0xff; 12], key));
        }
    }

    /// A keycode is the kernel's code plus eight.
    #[test]
    fn a_keycode_is_the_kernels_code_plus_eight() {
        assert_eq!(keycode(57), SPACE);
        assert_eq!(keycode(111), 119);
    }
}

/// The connection driven end to end, against a server written here and,
/// for the system whose sessions have one, a real one.
///
/// The server written here answers as the protocol says and keeps what it
/// was sent, on every system.
#[cfg(test)]
pub(crate) mod served {
    use std::collections::VecDeque;
    use std::io::{Read, Write};
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
    use std::sync::{Arc, Mutex, mpsc};
    use std::time::{Duration, Instant};

    use nc_schema::keys::{Modifier, Modifiers};

    use super::Wire;
    use super::session::{Grabbed, Pace, Told, mapped, over, register_paced};
    use super::tests::{
        ALT, NUM_LOCK, SPACE, SUPER, Scratch, a_key_event, a_modifier_map, a_refusal, a_reply,
        a_setup, an_entry, an_error,
    };
    use super::{
        BAD_ACCESS, KEY_PRESS, get_input_focus, get_keyboard_mapping, get_modifier_mapping,
        grab_key, keycode, query_keymap, setup_request, ungrab_key, ungrab_keyboard,
    };
    use crate::leader::Refused;

    /// How long a test waits for what a thread of the module's does.
    const SOON: Duration = Duration::from_secs(10);

    /// The event a server sends every client when any client changes a
    /// mapping, which no client asks for.
    const MAPPING_NOTIFY: u8 = 34;

    /// The error a server answers a request it failed at with.
    const BAD_IMPLEMENTATION: u8 = 17;

    /// One end of a connection made of two channels, which every system has.
    struct End {
        /// What the other end sent and has not been read: the channel, and
        /// the bytes of the message being read.
        incoming: Mutex<(mpsc::Receiver<Vec<u8>>, VecDeque<u8>)>,
        /// The way to the other end, until this end closes.
        outgoing: Mutex<Option<mpsc::Sender<Vec<u8>>>>,
        /// Whether this end was closed.
        closed: AtomicBool,
        /// Every bound this end's reads and writes were given, in order.
        bounds: Mutex<Vec<Option<Duration>>>,
    }

    /// A handle of one end of such a connection.
    pub(super) struct Pipe(Arc<End>);

    impl Pipe {
        /// A connection, as its two ends.
        fn pair() -> (Self, Self) {
            let (to_one, at_one) = mpsc::channel();
            let (to_other, at_other) = mpsc::channel();
            let end = |incoming, outgoing| {
                Self(Arc::new(End {
                    incoming: Mutex::new((incoming, VecDeque::new())),
                    outgoing: Mutex::new(Some(outgoing)),
                    closed: AtomicBool::new(false),
                    bounds: Mutex::new(Vec::new()),
                }))
            };
            (end(at_one, to_other), end(at_other, to_one))
        }
    }

    impl Read for Pipe {
        /// What the other end sent, waited for until this end is closed or
        /// the other end is gone, either of which is the connection's end.
        fn read(&mut self, into: &mut [u8]) -> std::io::Result<usize> {
            let mut incoming = self.0.incoming.lock().expect("unpoisoned");
            loop {
                if !incoming.1.is_empty() {
                    let count = into.len().min(incoming.1.len());
                    for (slot, byte) in into.iter_mut().zip(incoming.1.drain(..count)) {
                        *slot = byte;
                    }
                    return Ok(count);
                }
                if self.0.closed.load(Ordering::SeqCst) {
                    return Ok(0);
                }
                match incoming.0.recv_timeout(Duration::from_millis(2)) {
                    Ok(bytes) => incoming.1.extend(bytes),
                    Err(mpsc::RecvTimeoutError::Timeout) => {}
                    Err(mpsc::RecvTimeoutError::Disconnected) => return Ok(0),
                }
            }
        }
    }

    impl Write for Pipe {
        fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
            let gone = || std::io::Error::from(std::io::ErrorKind::BrokenPipe);
            let outgoing = self.0.outgoing.lock().expect("unpoisoned");
            let sender = outgoing.as_ref().ok_or_else(gone)?;
            sender.send(bytes.to_vec()).map_err(|_| gone())?;
            Ok(bytes.len())
        }

        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    impl Wire for Pipe {
        fn second(&self) -> std::io::Result<Self> {
            Ok(Self(Arc::clone(&self.0)))
        }

        fn within(&self, bound: Option<Duration>) -> std::io::Result<()> {
            self.0.bounds.lock().expect("unpoisoned").push(bound);
            Ok(())
        }

        fn close(&self) {
            self.0.closed.store(true, Ordering::SeqCst);
            self.0.outgoing.lock().expect("unpoisoned").take();
        }
    }

    /// How a server written here answers.
    #[derive(Clone, Copy)]
    struct Answers {
        /// What it says as the connection opens: a setup, or a refusal.
        accepts: bool,
        /// The highest keycode it has.
        highest: u8,
        /// Whether another client holds every grab asked of it.
        taken: bool,
        /// Whether it sends the key's press again before each answer that
        /// says the key is down, as a server repeating a held key does.
        repeats: bool,
        /// What it sends that was not asked.
        unasked: Unasked,
        /// What it answers the request for the keys' state with.
        keys: Keys,
    }

    /// What a server written here answers the request for the keys' state
    /// with.
    #[derive(Clone, Copy, PartialEq, Eq)]
    enum Keys {
        /// A reply that says which keys are down.
        Said,
        /// An error.
        Refused,
    }

    /// What a server written here sends that was not asked.
    #[derive(Clone, Copy, PartialEq, Eq)]
    enum Unasked {
        /// Nothing.
        Nothing,
        /// Before each answer that is a reply's, what is not that answer.
        ///
        /// Before its modifier map, the event every client is sent when
        /// another changes a mapping and a reply to another request that
        /// carries no map; before each answer about the keys, a reply to
        /// another request that says every key is up.
        Strays,
    }

    /// A server that accepts, has every key, and holds nothing.
    const WILLING: Answers = Answers {
        accepts: true,
        highest: 255,
        taken: false,
        repeats: false,
        unasked: Unasked::Nothing,
        keys: Keys::Said,
    };

    /// A server written here, at the other end of a [`Pipe`].
    struct Server {
        /// The setup request it read, then every request, in order.
        heard: Arc<Mutex<Vec<Vec<u8>>>>,
        /// Its end of the connection, for the events a test has it send.
        events: Arc<Mutex<Pipe>>,
        /// How many more times it answers that the key is down.
        down_for: Arc<AtomicUsize>,
        /// How many more grabs it answers that another client holds.
        taken_for: Arc<AtomicUsize>,
        /// Its thread, which ends when the client's end closes.
        serving: Option<std::thread::JoinHandle<()>>,
    }

    impl Server {
        /// A server with two screens, answering as `answers` says, and the
        /// client's end of its connection.
        fn start(answers: Answers) -> (Self, Pipe) {
            let (client, served) = Pipe::pair();
            let heard = Arc::new(Mutex::new(Vec::new()));
            let events = Arc::new(Mutex::new(served.second().expect("a second handle")));
            let down_for = Arc::new(AtomicUsize::new(0));
            let taken_for = Arc::new(AtomicUsize::new(0));
            let (log, writer, down, taken) = (
                Arc::clone(&heard),
                Arc::clone(&events),
                Arc::clone(&down_for),
                Arc::clone(&taken_for),
            );
            let serving = std::thread::spawn(move || {
                let _ = serve(served, &log, &writer, (&down, &taken), answers);
            });
            (
                Self {
                    heard,
                    events,
                    down_for,
                    taken_for,
                    serving: Some(serving),
                },
                client,
            )
        }

        /// Ends the connection from the server's side, as a server going
        /// away does.
        fn hang_up(&self) {
            self.events.lock().expect("unpoisoned").close();
        }

        /// Sends the client `message`.
        fn send(&self, message: &[u8]) {
            self.events
                .lock()
                .expect("unpoisoned")
                .write_all(message)
                .expect("sent");
        }

        /// Everything heard so far.
        fn heard(&self) -> Vec<Vec<u8>> {
            self.heard.lock().expect("unpoisoned").clone()
        }

        /// Everything heard once it is `count` messages, or what was heard
        /// when the wait ran out.
        fn heard_once(&self, count: usize) -> Vec<Vec<u8>> {
            let deadline = Instant::now() + SOON;
            loop {
                let heard = self.heard();
                if heard.len() >= count || Instant::now() >= deadline {
                    return heard;
                }
                std::thread::sleep(Duration::from_millis(2));
            }
        }

        /// Waits for the server's thread, which the client's close ends.
        fn ended(mut self) -> Vec<Vec<u8>> {
            self.serving
                .take()
                .expect("serving")
                .join()
                .expect("the server did not panic");
            self.heard()
        }
    }

    /// Serves one connection until its client closes it.
    ///
    /// **Each request is put among those heard and answered under the lock
    /// [`Server::send`] takes**, so what a test sends once it has seen a
    /// request heard reaches the client after that request's answer.
    fn serve(
        mut stream: Pipe,
        heard: &Mutex<Vec<Vec<u8>>>,
        writer: &Mutex<Pipe>,
        (down_for, taken_for): (&AtomicUsize, &AtomicUsize),
        answers: Answers,
    ) -> std::io::Result<()> {
        let send = |message: &[u8]| writer.lock().expect("unpoisoned").write_all(message);
        let mut setup = vec![0_u8; 12];
        stream.read_exact(&mut setup)?;
        let name = usize::from(u16::from_le_bytes([setup[6], setup[7]])).div_ceil(4) * 4;
        let data = usize::from(u16::from_le_bytes([setup[8], setup[9]])).div_ceil(4) * 4;
        let mut rest = vec![0_u8; name + data];
        stream.read_exact(&mut rest)?;
        setup.extend(rest);
        heard.lock().expect("unpoisoned").push(setup);
        if !answers.accepts {
            return send(&a_refusal(b"No protocol specified"));
        }
        send(&a_setup(&[0x1d5, 0x2a0], answers.highest))?;
        let mut sequence = 0_u16;
        loop {
            let mut request = vec![0_u8; 4];
            stream.read_exact(&mut request)?;
            let length = usize::from(u16::from_le_bytes([request[2], request[3]])) * 4;
            let mut rest = vec![0_u8; length - 4];
            stream.read_exact(&mut rest)?;
            request.extend(rest);
            sequence += 1;
            let opcode = request[0];
            // The keycode a request about one key names, beside its length.
            let named = request.get(4).copied().unwrap_or(0);
            let mut answering = writer.lock().expect("unpoisoned");
            heard.lock().expect("unpoisoned").push(request);
            let mut send = |message: &[u8]| answering.write_all(message);
            match opcode {
                119 => {
                    if answers.unasked == Unasked::Strays {
                        send(&a_key_event(MAPPING_NOTIFY, 0))?;
                        send(&a_reply(sequence.wrapping_add(7), 0, &[], &[]))?;
                    }
                    send(&a_reply(sequence, 2, &[], &a_modifier_map()))?;
                }
                33 if answers.taken => send(&an_error(BAD_ACCESS, sequence))?,
                // This thread alone counts down, as for the key below.
                33 if taken_for.load(Ordering::SeqCst) > 0 => {
                    taken_for.fetch_sub(1, Ordering::SeqCst);
                    send(&an_error(BAD_ACCESS, sequence))?;
                }
                43 => send(&a_reply(sequence, 0, &[], &[]))?,
                101 => {
                    if answers.unasked == Unasked::Strays {
                        send(&a_key_event(MAPPING_NOTIFY, 0))?;
                        send(&a_reply(sequence.wrapping_add(7), 2, &[], &[0; 8]))?;
                    }
                    let (per, columns) = a_keys_columns(named);
                    send(&a_reply(sequence, per, &[], &columns))?;
                }
                44 if answers.keys == Keys::Refused => {
                    send(&an_error(BAD_IMPLEMENTATION, sequence))?;
                }
                44 => {
                    // This thread alone counts down, and a test stores a
                    // count only while the client waits for a press.
                    let left = down_for.load(Ordering::SeqCst);
                    let down = left > 0;
                    if down {
                        down_for.store(left - 1, Ordering::SeqCst);
                    }
                    let mut keys = [0_u8; 32];
                    if down {
                        keys[usize::from(SPACE / 8)] = 1 << (SPACE % 8);
                        if answers.repeats {
                            send(&a_key_event(KEY_PRESS, SPACE))?;
                        }
                    }
                    if answers.unasked == Unasked::Strays {
                        send(&a_reply(sequence.wrapping_sub(1), 0, &[0; 24], &[0; 8]))?;
                    }
                    send(&a_reply(sequence, 0, &keys[..24], &keys[24..]))?;
                }
                _ => {}
            }
        }
    }

    /// What a server written here holds in the columns of the key numbered
    /// `keycode`: no column for a US board's minus, `NoSymbol` for its equal,
    /// a dead acute for its backquote, a Cyrillic letter for its `s` and the
    /// euro sign of Unicode's for its quote, and `a` for every other key.
    fn a_keys_columns(keycode: u8) -> (u8, Vec<u8>) {
        let keysyms: &[u32] = match keycode {
            20 => &[],
            21 => &[0, 0],
            49 => &[0xfe51, 0xfe51],
            39 => &[0x6d9, 0x6f9],
            48 => &[0x0100_20ac, 0x0100_20ac],
            _ => &[0x61, 0x41],
        };
        (
            u8::try_from(keysyms.len()).expect("few"),
            keysyms
                .iter()
                .flat_map(|keysym| keysym.to_le_bytes())
                .collect(),
        )
    }

    /// The keys of the vocabulary that print a character, in its order, and
    /// the keycode a Linux X server gives each.
    fn the_printing_keys() -> Vec<(nc_schema::keys::Key, u8)> {
        nc_schema::keys::Key::ALL
            .into_iter()
            .filter(|key| crate::keyboard::prints(*key))
            .map(|key| (key, keycode(crate::leader::physical(key).evdev)))
            .collect()
    }

    /// The layout is read key by key, every request sent before the first
    /// answer is read, each answer by its own number past what the server
    /// sends unasked, and the connection closed: each key's first keysym the
    /// character it is, and nothing for a key with no column, `NoSymbol`, or
    /// a keycode the server does not have, which is asked nothing.
    #[test]
    fn a_layout_is_read_key_by_key_past_what_was_not_asked() {
        use nc_schema::keys::Key;

        for unasked in [Unasked::Nothing, Unasked::Strays] {
            let (server, client) = Server::start(Answers { unasked, ..WILLING });
            let read = mapped(client, Some(b"a cookie"), SOON).expect("read");
            let heard = server.ended();
            let printing = the_printing_keys();
            assert_eq!(
                heard[1..].to_vec(),
                printing
                    .iter()
                    .map(|(_, code)| get_keyboard_mapping(*code).to_vec())
                    .collect::<Vec<_>>(),
                "one request a key, in the vocabulary's order"
            );
            let typed = |key: Key| {
                read.iter()
                    .find(|(found, _)| *found == key)
                    .and_then(|(_, typed)| typed.clone())
            };
            assert_eq!(read.len(), 47);
            assert_eq!(typed(Key::KeyS).as_deref(), Some("ы"));
            assert_eq!(typed(Key::Backquote).as_deref(), Some("´"));
            assert_eq!(typed(Key::Quote).as_deref(), Some("€"));
            assert_eq!(typed(Key::KeyA).as_deref(), Some("a"));
            assert_eq!(typed(Key::Minus), None, "no column");
            assert_eq!(typed(Key::Equal), None, "NoSymbol");
        }
        let (server, client) = Server::start(Answers {
            highest: 40,
            ..WILLING
        });
        let read = mapped(client, None, SOON).expect("read");
        let heard = server.ended();
        let within: Vec<(nc_schema::keys::Key, u8)> = the_printing_keys()
            .into_iter()
            .filter(|(_, code)| *code <= 40)
            .collect();
        assert_eq!(
            heard.len() - 1,
            within.len(),
            "a key past the highest is asked nothing"
        );
        for (key, typed) in &read {
            let asked = within.iter().any(|(had, _)| had == key);
            let held = !matches!(
                key,
                nc_schema::keys::Key::Minus | nc_schema::keys::Key::Equal
            );
            assert_eq!(typed.is_some(), asked && held, "{key:?}: {read:?}");
        }
    }

    /// A layout is not read from a server that refuses the connection.
    #[test]
    fn a_layout_is_not_read_from_a_server_that_refuses() {
        let (server, client) = Server::start(Answers {
            accepts: false,
            ..WILLING
        });
        let refused = mapped(client, None, SOON).expect_err("refused");
        assert!(
            matches!(&refused, Refused::Failed(why) if why.contains("refused the connection")),
            "{refused:?}"
        );
        drop(server);
    }

    /// Alt, Super and Space grabbed over `client`, each press sent on the
    /// channel answered beside it.
    fn grabbed(client: Pipe) -> (Result<Grabbed<Pipe>, Refused>, mpsc::Receiver<()>) {
        let (held, presses, _lost) = grabbed_at(client, Pace::USUAL);
        (held, presses)
    }

    /// What tells a channel of each press, and another of the chord lost.
    fn told() -> (Told, mpsc::Receiver<()>, mpsc::Receiver<Refused>) {
        let (said, presses) = mpsc::channel();
        let (gone, lost) = mpsc::channel();
        let told = Told {
            on_press: Box::new(move || {
                let _ = said.send(());
            }),
            on_lost: Box::new(move |why| {
                let _ = gone.send(why);
            }),
        };
        (told, presses, lost)
    }

    /// As [`grabbed`], each wait as long as `pace` says, and with the channel
    /// the chord's loss is sent on.
    fn grabbed_at(
        client: Pipe,
        pace: Pace,
    ) -> (
        Result<Grabbed<Pipe>, Refused>,
        mpsc::Receiver<()>,
        mpsc::Receiver<Refused>,
    ) {
        let (told, presses, lost) = told();
        let held = over(
            client,
            Some(b"a cookie"),
            57,
            Modifiers::of(&[Modifier::Alt, Modifier::Super]),
            pace,
            told,
        );
        (held, presses, lost)
    }

    /// A pace that asks again at once, `tries` times.
    fn hurried(tries: u32) -> Pace {
        Pace {
            asked_every: Duration::from_millis(1),
            tried_every: Duration::from_millis(1),
            tries,
            ..Pace::USUAL
        }
    }

    /// Everything let go: the keyboard handed back, and every grab.
    fn the_letting_go() -> Vec<Vec<u8>> {
        let mut sent = vec![ungrab_keyboard().to_vec()];
        sent.extend(the_ungrabs());
        sent
    }

    /// The eight grabs of the chord: two roots, bare and with each lock.
    fn the_grabs() -> Vec<(u32, u16)> {
        [0x1d5, 0x2a0]
            .into_iter()
            .flat_map(|root| {
                [0, 2, NUM_LOCK, 2 | NUM_LOCK]
                    .into_iter()
                    .map(move |locks| (root, ALT | SUPER | locks))
            })
            .collect()
    }

    /// What a registration sends: the setup with its cookie, the map asked
    /// for, a grab of the one key on every root with each lock, and the
    /// request whose reply follows them.
    fn the_registration() -> Vec<Vec<u8>> {
        let mut sent = vec![
            setup_request(Some(b"a cookie")),
            get_modifier_mapping().to_vec(),
        ];
        sent.extend(
            the_grabs()
                .into_iter()
                .map(|(root, mask)| grab_key(root, mask, SPACE).to_vec()),
        );
        sent.push(get_input_focus().to_vec());
        sent
    }

    /// Every grab of the chord, let go.
    fn the_ungrabs() -> Vec<Vec<u8>> {
        the_grabs()
            .into_iter()
            .map(|(root, mask)| ungrab_key(root, mask, SPACE).to_vec())
            .collect()
    }

    /// A registration asks for the one chord and nothing else, hears a press
    /// of it once, and lets every grab go when it is dropped.
    ///
    /// Granted, it is said so at once; at the press the keyboard is handed
    /// back and the grabs are let go until the key is up, and then made
    /// again; no other event is a press; and the drop closes the connection.
    #[test]
    fn a_chord_is_grabbed_pressed_once_and_let_go() {
        let (server, client) = Server::start(WILLING);
        let watched = client.second().expect("a second handle");
        let (held, presses, lost) = grabbed_at(client, Pace::USUAL);
        let held = held.expect("grabbed");
        assert!(held.granted(), "a chord granted at once is said so at once");
        let mut expected = the_registration();
        assert_eq!(server.heard(), expected);
        assert_eq!(
            *watched.0.bounds.lock().expect("unpoisoned"),
            [Some(super::session::WITHIN), None],
            "the registration's reads and writes are bounded, and the wait for a press is not"
        );

        server.send(&a_key_event(KEY_PRESS, SPACE - 1));
        server.send(&a_key_event(3, SPACE));
        server.send(&a_key_event(KEY_PRESS | 0x80, SPACE + 1));
        server.down_for.store(3, Ordering::SeqCst);
        server.send(&a_key_event(KEY_PRESS, SPACE));
        presses.recv_timeout(SOON).expect("the press is heard");
        expected.push(ungrab_keyboard().to_vec());
        expected.extend(the_ungrabs());
        expected.extend(std::iter::repeat_n(query_keymap().to_vec(), 4));
        expected.extend(the_registration().split_off(2));
        assert_eq!(
            server.heard_once(expected.len()),
            expected,
            "everything is let go at the press, the key is asked after until it is up, and the \
             grabs are made again"
        );
        assert!(
            presses.try_recv().is_err(),
            "one press, and none for a key beside it, its release or a sent event"
        );

        server.send(&a_key_event(KEY_PRESS, SPACE));
        presses.recv_timeout(SOON).expect("the next press is heard");
        expected.push(ungrab_keyboard().to_vec());
        expected.extend(the_ungrabs());
        expected.push(query_keymap().to_vec());
        expected.extend(the_registration().split_off(2));
        assert_eq!(server.heard_once(expected.len()), expected);

        drop(held);
        expected.extend(the_ungrabs());
        assert_eq!(
            server.ended(),
            expected,
            "the drop lets every grab go, and the server's read ended: the connection is closed"
        );
        assert!(presses.try_recv().is_err());
        assert_eq!(
            lost.try_recv(),
            Err(mpsc::TryRecvError::Disconnected),
            "a registration dropped is not one lost: what a loss is told to was dropped untold"
        );
    }

    /// The keyboard a firing grab handed over is handed back, and every grab
    /// let go, before the caller is told of the press.
    ///
    /// What the caller is told with is its own function, and takes the time
    /// it takes: told first, it would hold every key the person types grabbed
    /// for that long. The function here does not return until the server has
    /// been seen to hear everything let go, so a client that tells first is
    /// one the server hears nothing more from.
    ///
    /// **The function is let return before anything is asserted.** A
    /// registration dropped waits for its reading thread, which is inside
    /// that function: an assertion failing first would unwind into that drop
    /// and wait for ever, and the test would hold its suite where it should
    /// fail it.
    #[test]
    fn everything_is_let_go_before_the_caller_is_told_of_the_press() {
        let (server, client) = Server::start(WILLING);
        let (telling, is_told) = mpsc::channel();
        let (go_on, may_go_on) = mpsc::channel::<()>();
        let (gone, _lost) = mpsc::channel();
        let told = Told {
            on_press: Box::new(move || {
                let _ = telling.send(());
                let _ = may_go_on.recv();
            }),
            on_lost: Box::new(move |why| {
                let _ = gone.send(why);
            }),
        };
        let held = over(
            client,
            Some(b"a cookie"),
            57,
            Modifiers::of(&[Modifier::Alt, Modifier::Super]),
            Pace::USUAL,
            told,
        )
        .expect("grabbed");
        // Named again after the registration, so that a panic below drops
        // it first: the function returns, and the registration's drop has a
        // reading thread that ends to wait for.
        let go_on = go_on;
        server.send(&a_key_event(KEY_PRESS, SPACE));
        is_told
            .recv_timeout(SOON)
            .expect("the caller is told of the press");
        let mut expected = the_registration();
        expected.extend(the_letting_go());
        let heard = server.heard_once(expected.len());
        drop(go_on);
        assert_eq!(
            heard, expected,
            "the keyboard is handed back and every grab let go while the caller's function \
             has yet to return: before it was called"
        );
        drop(held);
    }

    /// An error to the request for the keys' state ends the wait for the key
    /// to go up, and the registration with it: the loss is told, with what
    /// was asked, and the key is not taken as up.
    #[test]
    fn a_server_that_will_not_say_which_keys_are_down_is_a_loss_told() {
        let (server, client) = Server::start(Answers {
            keys: Keys::Refused,
            ..WILLING
        });
        let (held, presses, lost) = grabbed_at(client, hurried(3));
        let held = held.expect("grabbed");
        server.send(&a_key_event(KEY_PRESS, SPACE));
        presses.recv_timeout(SOON).expect("the press is heard");
        let why = lost
            .recv_timeout(SOON)
            .expect("the loss is told: an error to the request is no answer that the key is up");
        assert!(
            matches!(&why, Refused::Failed(why) if why.contains("which keys are down")),
            "{why:?}"
        );
        let mut expected = the_registration();
        expected.extend(the_letting_go());
        expected.push(query_keymap().to_vec());
        assert_eq!(
            server.ended(),
            expected,
            "no grab is made again on the word of an error, and the connection is closed"
        );
        drop(held);
    }

    /// What a server sends unasked is read past to the answer asked for.
    ///
    /// The modifier map is the reply to its own request, whatever event and
    /// whatever other reply arrive before it — a registration at a session's
    /// start, when other clients are setting the keyboard's mappings, is
    /// sent `MappingNotify` first. And whether the key is still down is the
    /// reply to that request: a reply to another, saying every key is up,
    /// does not have the grabs made again while the key is down.
    #[test]
    fn what_a_server_sends_unasked_is_read_past_to_the_answer_asked_for() {
        let (server, client) = Server::start(Answers {
            unasked: Unasked::Strays,
            ..WILLING
        });
        let (held, presses, lost) = grabbed_at(client, Pace::USUAL);
        let held = held.expect(
            "grabbed: the map is read past the event and the other request's reply before it",
        );
        let mut expected = the_registration();
        assert_eq!(
            server.heard(),
            expected,
            "the grabs are the ones the server's own map gives, not a stray reply's"
        );
        server.down_for.store(3, Ordering::SeqCst);
        server.send(&a_key_event(KEY_PRESS, SPACE));
        presses.recv_timeout(SOON).expect("the press is heard");
        expected.extend(the_letting_go());
        expected.extend(std::iter::repeat_n(query_keymap().to_vec(), 4));
        expected.extend(the_registration().split_off(2));
        assert_eq!(
            server.heard_once(expected.len()),
            expected,
            "the key is asked after until the reply to that request says it is up: four times, \
             a reply to another request that says so each time notwithstanding"
        );
        server.send(&a_key_event(KEY_PRESS, SPACE));
        presses
            .recv_timeout(SOON)
            .expect("the grabs were made again, and the next press is heard");
        assert_eq!(lost.try_recv(), Err(mpsc::TryRecvError::Empty));
        drop(held);
    }

    /// A chord another client was granted while the key was down is asked
    /// for again, whatever part of it the server did grant let go first, and
    /// is this client's once more when the other has let it go.
    #[test]
    fn a_chord_taken_while_the_key_was_down_is_asked_for_again() {
        let (server, client) = Server::start(WILLING);
        let (held, presses, lost) = grabbed_at(client, hurried(3));
        let held = held.expect("grabbed");
        server.taken_for.store(5, Ordering::SeqCst);
        server.send(&a_key_event(KEY_PRESS, SPACE));
        presses.recv_timeout(SOON).expect("the press is heard");
        let mut expected = the_registration();
        expected.extend(the_letting_go());
        expected.push(query_keymap().to_vec());
        expected.extend(the_registration().split_off(2));
        expected.extend(the_letting_go());
        expected.extend(the_registration().split_off(2));
        assert_eq!(
            server.heard_once(expected.len()),
            expected,
            "five of the eight grabs refused is the chord taken: the three granted are let go, \
             and all eight are asked for again"
        );
        server.send(&a_key_event(KEY_PRESS, SPACE));
        presses
            .recv_timeout(SOON)
            .expect("the chord is this client's again, and its press is heard");
        assert_eq!(lost.try_recv(), Err(mpsc::TryRecvError::Empty));
        drop(held);
    }

    /// A chord another client keeps is asked for the times the pace says and
    /// no more, and then its loss is told, once, and the connection closed;
    /// the registration, granted at once, is said granted no longer.
    #[test]
    fn a_chord_another_client_keeps_is_lost_and_its_loss_is_told() {
        let (server, client) = Server::start(WILLING);
        let (held, presses, lost) = grabbed_at(client, hurried(3));
        let held = held.expect("grabbed");
        assert!(held.granted(), "granted at once");
        server.taken_for.store(usize::MAX, Ordering::SeqCst);
        server.send(&a_key_event(KEY_PRESS, SPACE));
        presses.recv_timeout(SOON).expect("the press is heard");
        assert_eq!(
            lost.recv_timeout(SOON),
            Ok(Refused::Taken),
            "the caller is told the chord is another program's"
        );
        assert!(
            !held.granted(),
            "and the registration, refused the chord at its tries, is not said granted"
        );
        let mut expected = the_registration();
        expected.extend(the_letting_go());
        expected.push(query_keymap().to_vec());
        for tried in 1..=3 {
            expected.extend(the_registration().split_off(2));
            if tried < 3 {
                expected.extend(the_letting_go());
            }
        }
        assert_eq!(
            server.ended(),
            expected,
            "asked three times, let go between them, and then the connection is closed"
        );
        assert!(presses.try_recv().is_err());
        assert_eq!(
            lost.recv_timeout(SOON),
            Err(mpsc::RecvTimeoutError::Disconnected),
            "told once"
        );
        drop(held);
    }

    /// A server that goes away with the registration held is a loss told,
    /// with why.
    #[test]
    fn a_server_gone_with_the_chord_held_is_a_loss_told() {
        let (server, client) = Server::start(WILLING);
        let (held, _presses, lost) = grabbed_at(client, Pace::USUAL);
        let held = held.expect("grabbed");
        server.hang_up();
        let why = lost.recv_timeout(SOON).expect("the loss is told");
        assert!(
            matches!(&why, Refused::Failed(why) if why.contains("ended before its answer did")),
            "{why:?}"
        );
        drop(held);
    }

    /// The one message this client acts on is the press of the Leader's own
    /// key.
    ///
    /// Not a key beside it, not that key going up, no reply and no error.
    #[test]
    fn only_the_press_of_the_leaders_own_key_is_a_press() {
        use super::Packet;
        use super::session::pressed;

        let event = |code, detail| Packet::Event { code, detail };
        assert!(pressed(&event(KEY_PRESS, SPACE), SPACE));
        assert!(!pressed(&event(KEY_PRESS, SPACE - 1), SPACE));
        assert!(!pressed(&event(KEY_PRESS, SPACE + 1), SPACE));
        assert!(!pressed(&event(3, SPACE), SPACE), "the key going up");
        assert!(!pressed(&event(SPACE, KEY_PRESS), SPACE));
        assert!(!pressed(
            &Packet::Error {
                code: KEY_PRESS,
                sequence: u16::from(SPACE)
            },
            SPACE
        ));
        assert!(!pressed(
            &Packet::Reply {
                sequence: u16::from(KEY_PRESS),
                detail: SPACE,
                head: [0; 24],
                rest: Vec::new()
            },
            SPACE
        ));
    }

    /// A key held is one press, however often the server sends it again
    /// while it is down.
    #[test]
    fn a_key_the_server_repeats_while_held_is_one_press() {
        let (server, client) = Server::start(Answers {
            repeats: true,
            ..WILLING
        });
        let (held, presses) = grabbed(client);
        let held = held.expect("grabbed");
        server.down_for.store(5, Ordering::SeqCst);
        server.send(&a_key_event(KEY_PRESS, SPACE));
        presses.recv_timeout(SOON).expect("the press is heard");
        let count = the_registration().len() + 1 + 8 + 6 + 9;
        assert_eq!(server.heard_once(count).len(), count, "the key went up");
        assert!(
            presses.try_recv().is_err(),
            "five repeats while the key was down are no press"
        );
        server.send(&a_key_event(KEY_PRESS, SPACE));
        presses
            .recv_timeout(SOON)
            .expect("a press after the key went up is one");
        drop(held);
    }

    /// A chord another client holds as it is first grabbed is asked for again
    /// before it is refused as taken, and the connection is then closed,
    /// which lets go whatever was grabbed.
    ///
    /// The registration is answered at once; the chord is asked for the times
    /// the pace says, whatever part of it the server did grant let go before
    /// each, as one taken while the key was down is, every answer read within
    /// the bound; only after the last is the caller told, once, that it is
    /// another program's; and the registration is never said granted.
    #[test]
    fn a_chord_another_client_holds_is_refused_as_taken() {
        let (server, client) = Server::start(Answers {
            taken: true,
            ..WILLING
        });
        let watched = client.second().expect("a second handle");
        let (held, presses, lost) = grabbed_at(client, hurried(3));
        let held = held.expect("answered at once, the chord to be asked for again");
        assert_eq!(
            lost.recv_timeout(SOON),
            Ok(Refused::Taken),
            "the caller is told the chord is another program's"
        );
        let mut expected = the_registration();
        expected.extend(the_letting_go());
        for tried in 1..=3 {
            expected.extend(the_registration().split_off(2));
            if tried < 3 {
                expected.extend(the_letting_go());
            }
        }
        assert_eq!(
            server.ended(),
            expected,
            "refused, let go, asked three times more, let go between them, and then the \
             connection is closed"
        );
        assert_eq!(
            *watched.0.bounds.lock().expect("unpoisoned"),
            [Some(super::session::WITHIN)],
            "a chord asked for again is read within the bound, which a chord never granted \
             never lifts"
        );
        assert!(presses.try_recv().is_err());
        assert_eq!(
            lost.recv_timeout(SOON),
            Err(mpsc::RecvTimeoutError::Disconnected),
            "told once"
        );
        assert!(
            !held.granted(),
            "a chord another client held at every try is never said granted"
        );
        drop(held);
    }

    /// A chord another client holds as it is first grabbed is this client's
    /// once the other has let it go.
    ///
    /// The first grab and the next are refused and each let go, the third is
    /// granted, within the times the pace says, and no loss is told; the bound
    /// on the answers is lifted, and the registration said granted, once the
    /// third is granted.
    #[test]
    fn a_chord_another_client_holds_as_it_is_grabbed_is_granted_once_let_go() {
        let (server, client) = Server::start(WILLING);
        server.taken_for.store(16, Ordering::SeqCst);
        let watched = client.second().expect("a second handle");
        let (held, presses, lost) = grabbed_at(client, hurried(3));
        let held = held.expect("answered at once, the chord to be asked for again");
        let mut expected = the_registration();
        for _ in 0..2 {
            expected.extend(the_letting_go());
            expected.extend(the_registration().split_off(2));
        }
        assert_eq!(
            server.heard_once(expected.len()),
            expected,
            "the first grab and the next refused, each let go, and the third granted"
        );
        server.send(&a_key_event(KEY_PRESS, SPACE));
        presses
            .recv_timeout(SOON)
            .expect("the chord is this client's, and its press is heard");
        assert_eq!(lost.try_recv(), Err(mpsc::TryRecvError::Empty));
        assert_eq!(
            *watched.0.bounds.lock().expect("unpoisoned"),
            [Some(super::session::WITHIN), None],
            "the chord asked for again was read within the bound, lifted once it was granted"
        );
        assert!(held.granted(), "and the registration is said granted");
        drop(held);
    }

    /// A registration dropped while its reading waits ends that wait: the
    /// drop returns within a tenth of it.
    ///
    /// Each wait is [`SOON`] long — before the chord another client held as it
    /// was first grabbed is asked for again, before one taken while the key
    /// was down is, and before the server is asked whether the key is still
    /// down — and each registration is dropped once the server has heard what
    /// it sends before that wait.
    #[test]
    fn a_registration_dropped_while_its_reading_waits_ends_the_wait() {
        let timed = |server: &Server, held: Grabbed<Pipe>, expected: &[Vec<u8>], case: &str| {
            assert_eq!(server.heard_once(expected.len()), expected, "{case}");
            let dropping = Instant::now();
            drop(held);
            let took = dropping.elapsed();
            assert!(
                took < SOON / 10,
                "{case}: dropped after {took:?} of a wait of {SOON:?}"
            );
        };
        let slow = Pace {
            asked_every: Duration::from_millis(1),
            tried_every: SOON,
            tries: 3,
            ..Pace::USUAL
        };

        let (server, client) = Server::start(Answers {
            taken: true,
            ..WILLING
        });
        let (held, _, _) = grabbed_at(client, slow);
        let mut expected = the_registration();
        expected.extend(the_letting_go());
        timed(
            &server,
            held.expect("answered at once, the chord to be asked for again"),
            &expected,
            "before a chord held as it was first grabbed is asked for again",
        );

        let (server, client) = Server::start(WILLING);
        let (held, presses, _) = grabbed_at(client, slow);
        let held = held.expect("grabbed");
        server.taken_for.store(usize::MAX, Ordering::SeqCst);
        server.send(&a_key_event(KEY_PRESS, SPACE));
        presses.recv_timeout(SOON).expect("the press is heard");
        let mut expected = the_registration();
        expected.extend(the_letting_go());
        expected.push(query_keymap().to_vec());
        expected.extend(the_registration().split_off(2));
        expected.extend(the_letting_go());
        timed(
            &server,
            held,
            &expected,
            "before a chord taken while the key was down is asked for again",
        );

        let (server, client) = Server::start(WILLING);
        let (held, presses, _) = grabbed_at(
            client,
            Pace {
                asked_every: SOON,
                ..slow
            },
        );
        let held = held.expect("grabbed");
        server.send(&a_key_event(KEY_PRESS, SPACE));
        presses.recv_timeout(SOON).expect("the press is heard");
        let mut expected = the_registration();
        expected.extend(the_letting_go());
        timed(
            &server,
            held,
            &expected,
            "before the server is asked whether the key is still down",
        );
    }

    /// A server that refuses the connection, has no such key, or goes away
    /// is a registration refused, with nothing grabbed.
    #[test]
    fn a_server_that_cannot_be_asked_is_a_registration_refused() {
        let (server, client) = Server::start(Answers {
            accepts: false,
            ..WILLING
        });
        let (held, _presses) = grabbed(client);
        assert_eq!(
            held.err(),
            Some(Refused::Failed(
                "the X server refused the connection: No protocol specified".to_owned()
            ))
        );
        assert_eq!(server.ended().len(), 1, "only the setup was sent");

        let (server, client) = Server::start(Answers {
            highest: SPACE - 1,
            ..WILLING
        });
        let (held, _presses) = grabbed(client);
        assert_eq!(
            held.err(),
            Some(Refused::Failed(
                "the X server has no key numbered 65, so the chord was not grabbed".to_owned()
            ))
        );
        assert_eq!(server.ended().len(), 1, "no grab was asked of it");
        let (server, client) = Server::start(Answers {
            highest: SPACE,
            ..WILLING
        });
        assert!(grabbed(client).0.is_ok(), "the highest key is a key");
        drop(server);

        let (client, gone) = Pipe::pair();
        drop(gone);
        let (held, _presses) = grabbed(client);
        assert!(
            matches!(&held, Err(Refused::Failed(why))
                if why.contains("could not be asked") || why.contains("ended before its answer did")),
            "{held:?}"
        );
    }

    /// What a test asks of this system's sockets, where a socket is a file.
    #[cfg(unix)]
    mod sockets {
        use std::any::Any;
        use std::ffi::OsString;
        use std::path::Path;

        use std::io::{Read as _, Write as _};
        use std::time::Duration;

        use crate::leader::Refused;
        use crate::x11::{Display, Socket, Wire as _};

        /// A socket listening at `path` for as long as what is answered is
        /// kept, which takes a connection and never answers it.
        #[expect(
            clippy::unnecessary_wraps,
            reason = "one signature for both systems' halves, and the other has none to answer"
        )]
        pub(super) fn listening_at(path: &Path) -> Option<Box<dyn Any>> {
            let listener = std::os::unix::net::UnixListener::bind(path).expect("bound");
            Some(Box::new(listener))
        }

        /// The same at the abstract name `name`, where the system has such
        /// names.
        #[cfg(target_os = "linux")]
        #[expect(
            clippy::unnecessary_wraps,
            reason = "one signature for both systems' halves, and the other has none to answer"
        )]
        pub(super) fn listening_by_name(name: &str) -> Option<Box<dyn Any>> {
            use std::os::linux::net::SocketAddrExt as _;

            let address = std::os::unix::net::SocketAddr::from_abstract_name(name.as_bytes())
                .expect("an abstract name");
            let listener =
                std::os::unix::net::UnixListener::bind_addr(&address).expect("bound by name");
            Some(Box::new(listener))
        }

        /// The same at the abstract name `name`, which this system has none
        /// of.
        #[cfg(not(target_os = "linux"))]
        pub(super) fn listening_by_name(_name: &str) -> Option<Box<dyn Any>> {
            None
        }

        /// What dialling the socket at `path`, and the abstract name of the
        /// same bytes where there is no file, is answered twice: with a
        /// socket file there that nothing listens at, which this makes, and
        /// with that file gone.
        #[expect(
            clippy::unnecessary_wraps,
            reason = "one signature for both systems' halves, and the other has none to answer"
        )]
        pub(super) fn dialled_stale_then_gone(path: &Path) -> Option<[Result<(), Refused>; 2]> {
            use std::os::unix::fs::MetadataExt as _;

            drop(std::os::unix::net::UnixListener::bind(path).expect("bound"));
            // **Dropped is not yet gone.** Another test's thread that starts
            // a child between the bind and the drop leaves the child a copy
            // of the listening socket until it runs its program, and for
            // that long the file still takes a connection: measured, 291 of
            // 20,000 dials of a listener just dropped were answered beside a
            // thread starting children. So the file is stale once the system
            // refuses a connection to it, which is waited for.
            let waited = std::time::Instant::now();
            while std::os::unix::net::UnixStream::connect(path).is_ok() {
                assert!(
                    waited.elapsed() < super::SOON,
                    "a listener dropped is one nothing listens at, soon"
                );
                std::thread::sleep(Duration::from_millis(1));
            }
            let me = std::fs::metadata(path)
                .expect("a listener that is gone leaves its file")
                .uid();
            let dialled = || crate::x11::dial_at(&path.to_string_lossy(), true, me).map(|_| ());
            let stale = dialled();
            std::fs::remove_file(path).expect("removed");
            Some([stale, dialled()])
        }

        /// Whether a read bounded to `bound` ended with nothing sent, and
        /// how many bytes a read with the bound lifted then read, one byte
        /// sent six times the bound later.
        ///
        /// **The bounded read is sent a byte too, six times its bound
        /// later, unless it has ended by then**: a bound that was never set
        /// is then a read that ended with a byte, which is answered here,
        /// and not a read that waits for ever on a socket nobody writes to,
        /// which holds the suite and answers nothing.
        #[expect(
            clippy::unnecessary_wraps,
            reason = "one signature for both systems' halves, and the other has none to answer"
        )]
        pub(super) fn read_bounded_then_not(bound: Duration) -> Option<(bool, Option<usize>)> {
            let (mut near, mut far) = Socket::pair().expect("a pair of sockets");
            let mut byte = [0_u8; 1];
            near.within(Some(bound)).expect("bounded");
            let (over, is_over) = std::sync::mpsc::channel::<()>();
            let rescuer = std::thread::spawn(move || {
                if is_over.recv_timeout(6 * bound).is_err() {
                    far.write_all(b"x").expect("sent");
                }
                far
            });
            let ended = near.read(&mut byte).is_err();
            let _ = over.send(());
            let mut far = rescuer.join().expect("the other end is handed back");
            near.within(None).expect("lifted");
            let sender = std::thread::spawn(move || {
                std::thread::sleep(6 * bound);
                far.write_all(b"x").expect("sent");
                far
            });
            let read = near.read(&mut byte).ok();
            drop(sender.join());
            Some((ended, read))
        }

        /// Who owns the socket of `display`, and what dialling it as the
        /// user numbered one past its owner is answered.
        #[expect(
            clippy::unnecessary_wraps,
            reason = "one signature for both systems' halves, and the other has none to answer"
        )]
        pub(super) fn dialled_as_another(display: &Display) -> Option<(u32, Result<(), Refused>)> {
            use std::os::unix::fs::MetadataExt as _;

            let socket = display.socket(&crate::x11::absent);
            let owner = std::fs::metadata(&socket).expect("a socket").uid();
            let dialled =
                crate::x11::dial_at(&socket, display.path.is_none(), owner.wrapping_add(1))
                    .map(|_| ());
            Some((owner, dialled))
        }

        /// Whether the system says no file is at `path`, as a display named
        /// by a path is asked ([`crate::x11::absent`]).
        #[expect(
            clippy::unnecessary_wraps,
            reason = "one signature for both systems' halves, and the other has none to answer"
        )]
        pub(super) fn absent(path: &Path) -> Option<bool> {
            Some(crate::x11::absent(&path.to_string_lossy()))
        }

        /// Makes `path` a link that leads to itself, which no path through
        /// it can be asked after.
        #[expect(
            clippy::unnecessary_wraps,
            reason = "one signature for both systems' halves, and the other has none to answer"
        )]
        pub(super) fn linked_to_itself(path: &Path) -> Option<()> {
            std::os::unix::fs::symlink(path, path).expect("linked");
            Some(())
        }

        /// A display's name that is not a text, and would name a socket's
        /// path if what does not read in it were let through.
        pub(super) fn not_a_text() -> OsString {
            use std::os::unix::ffi::OsStringExt as _;

            OsString::from_vec(b"/nonexistent/nc-platform/\xff".to_vec())
        }
    }

    /// What a test asks of this system's sockets, where a socket is no file:
    /// nothing listens, and nothing is dialled.
    #[cfg(windows)]
    mod sockets {
        use std::any::Any;
        use std::ffi::OsString;
        use std::path::Path;

        use std::time::Duration;

        use crate::leader::Refused;
        use crate::x11::Display;

        /// Nothing: no socket here is a file.
        pub(super) fn listening_at(_path: &Path) -> Option<Box<dyn Any>> {
            None
        }

        /// Nothing: no socket here has an abstract name.
        pub(super) fn listening_by_name(_name: &str) -> Option<Box<dyn Any>> {
            None
        }

        /// Nothing: no socket here is a file to be left behind.
        pub(super) fn dialled_stale_then_gone(_path: &Path) -> Option<[Result<(), Refused>; 2]> {
            None
        }

        /// Nothing: no socket here has a value to read.
        pub(super) fn read_bounded_then_not(_bound: Duration) -> Option<(bool, Option<usize>)> {
            None
        }

        /// Nothing: no socket here has an owner to be another's.
        pub(super) fn dialled_as_another(_display: &Display) -> Option<(u32, Result<(), Refused>)> {
            None
        }

        /// Nothing: no display here is named by a path to ask after.
        pub(super) fn absent(_path: &Path) -> Option<bool> {
            None
        }

        /// Nothing: no path here is asked after, through a link or not.
        pub(super) fn linked_to_itself(_path: &Path) -> Option<()> {
            None
        }

        /// A display's name that is not a text, and would name a socket's
        /// path if what does not read in it were let through.
        pub(super) fn not_a_text() -> OsString {
            use std::os::windows::ffi::OsStringExt as _;

            let mut name: Vec<u16> = "/nonexistent/nc-platform/".encode_utf16().collect();
            name.push(0xD800);
            OsString::from_wide(&name)
        }
    }

    /// A `DISPLAY` that is not a text, on this system.
    pub(crate) fn a_display_that_is_not_a_text() -> std::ffi::OsString {
        sockets::not_a_text()
    }

    /// A pace whose registration is bounded to a third of a second.
    fn brisk() -> Pace {
        Pace {
            within: Duration::from_millis(300),
            ..Pace::USUAL
        }
    }

    /// What registering Alt, Super and Space on the display `named` is
    /// answered at the pace `brisk`, asked on a thread of its own so that a
    /// registration that never returns fails the test and does not hold it.
    fn registered_briskly(named: std::ffi::OsString) -> Result<(), Refused> {
        let (said, answered) = mpsc::channel();
        std::thread::spawn(move || {
            let (told, _presses, _lost) = told();
            let registered = register_paced(
                57,
                Modifiers::of(&[Modifier::Alt, Modifier::Super]),
                &|name| (name == "DISPLAY").then(|| named.clone()),
                brisk(),
                told,
            );
            let _ = said.send(registered.map(|_| ()));
        });
        answered
            .recv_timeout(SOON)
            .expect("a registration is answered within its bound, whatever the server does")
    }

    /// Whether a socket is a file on this system.
    ///
    /// It decides what a display named by a path under a scratch directory
    /// is refused as: by what happens at the socket where it is one, and
    /// before any socket is thought of where it is not.
    fn a_socket_is_a_file() -> bool {
        crate::clipboard::SYSTEM != crate::clipboard::System::Windows
    }

    /// Why a registration was refused, or that it was not.
    fn failure(registered: Result<(), Refused>) -> String {
        match registered {
            Err(Refused::Failed(why)) => why,
            other => format!("not a failure: {other:?}"),
        }
    }

    /// A server that takes the connection and never answers holds a
    /// registration for its bound and no longer.
    ///
    /// Where a socket is a file one listens here and never answers; where it
    /// is not, nothing is dialled, and the registration is refused all the
    /// same.
    #[test]
    fn a_server_that_never_answers_holds_a_registration_for_its_bound_alone() {
        let scratch = Scratch::new("mute");
        let path = scratch.0.join("s");
        let listener = sockets::listening_at(&path);
        assert_eq!(listener.is_some(), a_socket_is_a_file());
        let began = Instant::now();
        let why = failure(registered_briskly(path.into_os_string()));
        assert!(began.elapsed() < SOON, "refused within the bound");
        assert!(!why.starts_with("not a failure"), "{why}");
        if a_socket_is_a_file() {
            assert!(why.contains("ended before its answer did"), "{why}");
        }
    }

    /// A display named by its socket's path is reached at that path whole,
    /// as X's own libraries read one, and at what stands before a screen
    /// only where no file is at the whole of it.
    ///
    /// The sockets here take a connection and never answer, so a display
    /// that was reached is one whose answer ended early, and one that was
    /// not is one nothing answers at — by the name that was dialled. Where
    /// no socket is a file nothing is reached, and each is refused.
    #[test]
    fn a_display_named_by_a_path_is_reached_at_that_path_whole() {
        let scratch = Scratch::new("whole");
        let at = |name: &str| scratch.0.join(name).to_string_lossy().into_owned();
        let listeners = [
            sockets::listening_at(&scratch.0.join("s")),
            sockets::listening_at(&scratch.0.join("t:0")),
            sockets::listening_at(&scratch.0.join("u.2")),
        ];
        assert!(
            listeners
                .iter()
                .all(|listener| listener.is_some() == a_socket_is_a_file())
        );
        for (named, reached) in [
            (at("s"), true),
            (format!("unix:{}", at("s")), true),
            (at("s.1"), true),
            (at("t:0"), true),
            (at("t:0.3"), true),
            (at("u.2"), true),
            (at("s:0"), false),
            (at("t"), false),
            (at("u"), false),
            (at("u.3"), false),
            (at("s.x"), false),
        ] {
            let why = failure(registered_briskly(named.clone().into()));
            assert!(!why.starts_with("not a failure"), "`{named}`: {why}");
            if !a_socket_is_a_file() {
                continue;
            }
            if reached {
                assert!(
                    why.contains("ended before its answer did"),
                    "`{named}` names a socket that is there: {why}"
                );
            } else {
                let whole = named.strip_prefix("unix:").unwrap_or(&named);
                assert!(
                    why.contains(&format!("no X server answers at `{whole}`")),
                    "`{named}` names no socket, and is refused by its whole name: {why}"
                );
            }
        }
    }

    /// A display named by its socket's path is reached at that path or not
    /// at all: never at an abstract socket of the same name.
    #[test]
    fn a_display_named_by_its_path_is_reached_by_no_abstract_name() {
        let scratch = Scratch::new("named");
        let path = scratch.0.join("s");
        let _listener = sockets::listening_by_name(&path.to_string_lossy());
        for named in [
            path.clone().into_os_string(),
            format!("unix:{}", path.display()).into(),
            format!("{}.1", path.display()).into(),
        ] {
            let why = failure(registered_briskly(named.clone()));
            assert!(!why.starts_with("not a failure"), "{named:?}: {why}");
            if a_socket_is_a_file() {
                assert!(why.contains("no X server answers at"), "{named:?}: {why}");
            }
        }
    }

    /// A socket file nothing listens at is a display with no server, and is
    /// not gone round by the abstract name, which is asked only where no
    /// file is at the path.
    ///
    /// Something listens at the abstract name of the path throughout, where
    /// the system has such names: with the file there it is never reached,
    /// and with the file gone it is. Where the system has none, nothing
    /// answers either time.
    #[test]
    fn a_socket_file_nothing_listens_at_is_not_gone_round_by_an_abstract_name() {
        let scratch = Scratch::new("stale");
        let path = scratch.0.join("s");
        let named = sockets::listening_by_name(&path.to_string_lossy());
        let Some([stale, gone]) = sockets::dialled_stale_then_gone(&path) else {
            assert!(!a_socket_is_a_file(), "only where no socket is a file");
            return;
        };
        let why = failure(stale);
        assert!(why.contains("no X server answers at"), "{why}");
        assert_eq!(
            gone.is_ok(),
            named.is_some(),
            "with no file at the path the abstract name is asked, where the system has one: \
             {gone:?}"
        );
    }

    /// No file is at a path where the system says there is none: nothing of
    /// that name, or a file that is no directory on the way to it. A path the
    /// system could not be asked after for another reason is not absent, so
    /// it is dialled whole and refused there, never read as another path
    /// with a screen after it.
    ///
    /// The two other reasons here are ones every account is given, the
    /// system's included: a name longer than a file's may be, and a link
    /// that leads to itself. Where no socket is a file, no path is asked
    /// after.
    #[test]
    fn a_path_is_absent_only_where_the_system_says_no_file_is_there() {
        let scratch = Scratch::new("absent");
        std::fs::write(scratch.0.join("file"), b"").expect("written");
        let Some(()) = sockets::linked_to_itself(&scratch.0.join("loop")) else {
            assert!(!a_socket_is_a_file(), "only where no socket is a file");
            return;
        };
        let absent = |name: &str| {
            sockets::absent(&scratch.0.join(name)).expect("asked, where a socket is a file")
        };
        assert!(!absent("file"), "a file that is there");
        assert!(!absent(""), "a directory that is there");
        assert!(absent("nothing"), "no file of that name");
        assert!(absent("nothing/s"), "no directory of that name");
        assert!(
            absent("file/s"),
            "a file on the way that is no directory: nothing can be at a path through it"
        );
        let long = "n".repeat(300);
        assert!(
            std::fs::metadata(scratch.0.join(&long)).is_err(),
            "a name of three hundred bytes is longer than this system gives a file"
        );
        assert!(
            !absent(&long),
            "a path that could not be asked after is not one the system says is absent"
        );
        assert!(std::fs::metadata(scratch.0.join("loop/s")).is_err());
        assert!(
            !absent("loop/s"),
            "nor is one through a link that leads to itself"
        );
    }

    /// A bound lifted from a socket no longer ends its reads: the wait for a
    /// press, which may be hours, is not the wait for an answer.
    #[test]
    fn a_bound_lifted_from_a_socket_no_longer_ends_its_reads() {
        let Some((ended, read)) = sockets::read_bounded_then_not(Duration::from_millis(50)) else {
            assert!(!a_socket_is_a_file(), "only where no socket has a value");
            return;
        };
        assert!(ended, "a bounded read ends with nothing sent");
        assert_eq!(
            read,
            Some(1),
            "a read with no bound waits for what is sent, however long past the bound it had"
        );
    }

    /// The pace of every session outside a test is the one the documents
    /// state.
    ///
    /// `AGENTS.md` and `NOCTUA.md §12.8` say a chord found taken is asked for
    /// again every quarter of a second, twenty times in all — five seconds —
    /// and the crate's own headers say each read and write of a registration
    /// is bounded to five seconds; a figure changed here changes there.
    #[test]
    fn the_usual_pace_is_the_one_written_down() {
        let Pace {
            within,
            asked_every,
            tried_every,
            tries,
        } = Pace::USUAL;
        assert_eq!(within, Duration::from_secs(5));
        assert_eq!(asked_every, Duration::from_millis(10));
        assert_eq!(tried_every, Duration::from_millis(250));
        assert_eq!(tries, 20);
        assert_eq!(tried_every * tries, Duration::from_secs(5));
        assert_eq!(
            crate::leader::ASKED_AGAIN_FOR,
            tried_every * tries,
            "a chord found taken as it is registered is asked for again at the same pace"
        );
    }

    /// A socket another account made is sent nothing, and is not gone round.
    ///
    /// The socket here is this user's, dialled as the user numbered one past
    /// it, which is refused unless this user is the system's.
    #[test]
    fn a_socket_another_account_made_is_sent_nothing() {
        let scratch = Scratch::new("owned");
        let path = scratch.0.join("s");
        let listener = sockets::listening_at(&path);
        let display = super::Display {
            path: Some(path.to_string_lossy().into_owned()),
            number: 0,
        };
        if let Some((owner, dialled)) = sockets::dialled_as_another(&display) {
            if owner == 0 {
                assert_eq!(
                    dialled,
                    Ok(()),
                    "the system's socket is every user's to dial"
                );
            } else {
                let why = failure(dialled);
                assert!(why.contains("belongs to another account"), "{why}");
                assert!(why.contains(&format!("user {owner}")), "{why}");
            }
        }
        assert!(
            super::dial(&display).is_ok() == listener.is_some(),
            "a socket of this user's own is dialled, where a socket is a file"
        );
    }

    /// A `DISPLAY` that is set and is not a text names no display this
    /// reads, and is never read around what does not read in it.
    #[test]
    fn a_display_that_is_not_a_text_is_refused_as_unreadable() {
        let why = failure(registered_briskly(a_display_that_is_not_a_text()));
        assert!(why.contains("names no display on this machine"), "{why}");
    }

    /// A real X server, started for one test and ended with it.
    struct Xvfb(std::process::Child);

    impl Drop for Xvfb {
        fn drop(&mut self) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }

    /// A connection read and written.
    trait Duplex: Read + Write {}

    impl<T: Read + Write> Duplex for T {}

    /// A second client of a real server, which presses keys there through
    /// the server's own test extension, and has a window of its own to see
    /// which keys a window is sent.
    ///
    /// No client of this crate's does either outside a test.
    struct Keyboard {
        /// Its connection, boxed.
        ///
        /// So this type has a value on a system whose socket has none, and
        /// what follows its making there is still read by the compiler.
        stream: Box<dyn Duplex>,
        /// The opcode the server gave `XTEST`.
        xtest: u8,
        /// The first screen's root window.
        root: u32,
        /// The first identifier the server gave this client for what it
        /// makes.
        base: u32,
    }

    impl Keyboard {
        /// A client of the server of `display` that has asked for `XTEST`.
        fn of(display: &super::Display) -> Self {
            let mut stream = super::dial(display)
                .map(|socket| -> Box<dyn Duplex> { Box::new(socket) })
                .expect("the server answers");
            stream.write_all(&setup_request(None)).expect("sent");
            let mut setup = vec![0_u8; 8];
            stream.read_exact(&mut setup).expect("answered");
            let mut body = vec![0_u8; usize::from(u16::from_le_bytes([setup[6], setup[7]])) * 4];
            stream.read_exact(&mut body).expect("answered whole");
            setup.extend(&body);
            let root = super::read_setup(&mut &setup[..]).expect("accepted").roots[0];
            let base = u32::from_le_bytes(body[4..8].try_into().expect("four"));
            let mut query = vec![98, 0, 4, 0, 5, 0, 0, 0];
            query.extend(b"XTEST\0\0\0");
            stream.write_all(&query).expect("sent");
            let mut reply = [0_u8; 32];
            stream.read_exact(&mut reply).expect("answered");
            assert_eq!((reply[0], reply[8]), (1, 1), "the server has `XTEST`");
            Self {
                stream,
                xtest: reply[9],
                root,
                base,
            }
        }

        /// Sends the key numbered `key` down, or up.
        fn key(&mut self, key: u8, down: bool) {
            let mut fake = vec![self.xtest, 2, 9, 0, if down { 2 } else { 3 }, key];
            fake.resize(36, 0);
            self.stream.write_all(&fake).expect("sent");
        }

        /// Sets the columns of the key numbered `keycode` to `keysyms`, as a
        /// layout set anew does — `ChangeKeyboardMapping` — and answers once
        /// the server has made of it what it makes.
        fn set(&mut self, keycode: u8, keysyms: &[u32]) {
            let per = u8::try_from(keysyms.len()).expect("few");
            let units = u16::try_from(2 + keysyms.len()).expect("few");
            let mut change = vec![100, 1];
            change.extend(units.to_le_bytes());
            change.extend([keycode, per, 0, 0]);
            for keysym in keysyms {
                change.extend(keysym.to_le_bytes());
            }
            self.stream.write_all(&change).expect("sent");
            self.typed();
        }

        /// Presses `keys` in order, holds them `held`, and lets them go in
        /// the reverse order.
        fn chord(&mut self, keys: &[u8], held: Duration) {
            self.down(keys);
            std::thread::sleep(held);
            self.up(keys);
        }

        /// Presses `keys` in order, and keeps them down.
        fn down(&mut self, keys: &[u8]) {
            for key in keys {
                self.key(*key, true);
            }
        }

        /// Lets `keys` go, in the reverse order.
        fn up(&mut self, keys: &[u8]) {
            for key in keys.iter().rev() {
                self.key(*key, false);
            }
        }

        /// Makes a window that asks for the keys pressed in it, shows it and
        /// gives it the focus.
        ///
        /// Three requests: `CreateWindow` with `KeyPress` selected, `MapWindow`
        /// and `SetInputFocus`.
        fn takes_the_focus(&mut self) {
            let (window, root) = (self.base.to_le_bytes(), self.root.to_le_bytes());
            let mut requests = vec![1, 0, 9, 0];
            requests.extend(window);
            requests.extend(root);
            requests.extend([0, 0, 0, 0, 16, 0, 16, 0, 0, 0, 1, 0, 0, 0, 0, 0]);
            requests.extend([0, 8, 0, 0, 1, 0, 0, 0]);
            requests.extend([8, 0, 2, 0]);
            requests.extend(window);
            requests.extend([42, 1, 3, 0]);
            requests.extend(window);
            requests.extend([0, 0, 0, 0]);
            self.stream.write_all(&requests).expect("sent");
            assert_eq!(self.typed(), [0_u8; 0], "no key was pressed in it yet");
        }

        /// The keys whose presses the window was sent since this was last
        /// asked: everything the server sent up to its answer to a request
        /// made now, which follows whatever it made of the requests before.
        fn typed(&mut self) -> Vec<u8> {
            self.stream.write_all(&get_input_focus()).expect("sent");
            let mut keys = Vec::new();
            loop {
                let mut message = [0_u8; 32];
                self.stream.read_exact(&mut message).expect("answered");
                match message[0] & 0x7f {
                    0 => panic!("the server refused a request: error {}", message[1]),
                    1 => return keys,
                    KEY_PRESS => keys.push(message[1]),
                    _ => {}
                }
            }
        }
    }

    /// `Xvfb`, where a directory of `PATH` holds it.
    fn xvfb() -> Option<std::path::PathBuf> {
        std::env::split_paths(&std::env::var_os("PATH")?)
            .map(|directory| directory.join("Xvfb"))
            .find(|program| program.is_file())
    }

    /// A real X server started with `more` arguments and no socket
    /// in `/tmp`, and the name of the display it chose.
    ///
    /// **`Xvfb`, reached by its abstract socket**, which Linux has, so a
    /// server killed leaves no file.
    ///
    /// **And never reset** (`-noreset`): a server that resets once its last
    /// client leaves drops a client that dials while it does, which a test
    /// whose first client is gone before its next dials met — measured on a
    /// loaded machine, the layout's suite read the end of the setup in 2 of 30
    /// runs and 11 of 60, and in none of 60 with the reset off — and gives
    /// back the keyboard map a test set.
    ///
    /// **It never stands aside**: every X server a Linux session runs is the
    /// one program this drives, so a machine without `Xvfb` fails here and is
    /// told how to run it, where a skip would count as a pass nobody saw not
    /// run.
    #[expect(
        clippy::disallowed_methods,
        reason = "the child is the X server, started with its input and its errors null and \
                  its output a pipe this reads its display from"
    )]
    fn a_real_server(more: &[&std::ffi::OsStr]) -> (Xvfb, String) {
        use std::io::BufRead as _;

        let xvfb = xvfb().expect(
            "no `Xvfb` on `PATH`, so there is no real X server to press the Leader on: install \
             it (Debian's and Ubuntu's `xvfb`), or run under `nix shell nixpkgs#xvfb --command`",
        );
        let mut server = Xvfb(
            std::process::Command::new(xvfb)
                .args(["-displayfd", "1", "-nolisten", "tcp", "-nolisten", "unix"])
                .arg("-noreset")
                .args(more)
                .stdin(std::process::Stdio::null())
                .stdout(std::process::Stdio::piped())
                .stderr(std::process::Stdio::null())
                .spawn()
                .expect("Xvfb starts"),
        );
        let mut number = String::new();
        std::io::BufReader::new(server.0.stdout.take().expect("piped"))
            .read_line(&mut number)
            .expect("Xvfb names its display");
        let number = number.trim();
        if let Err(another) = is_this_servers_alone(std::path::Path::new("/tmp/.X11-unix"), number)
        {
            panic!("{another}");
        }
        (server, format!(":{number}"))
    }

    /// Whether the display numbered `number` can only be the server this
    /// started, which listens at the abstract name alone: that no file is at
    /// that display's path in `directory`, or the reason it is not.
    ///
    /// **A number free at the abstract name is not a number with no file at
    /// its path.** `Xvfb` chooses a number nothing listens at by name and no
    /// lock file holds; a server that listens at the file alone, and keeps no
    /// lock file, holds neither. A display is dialled at its file first
    /// ([`super::dial_at`]), so a test that went on would grab the chord on
    /// that other server, a person's own session, and send it key presses.
    fn is_this_servers_alone(directory: &std::path::Path, number: &str) -> Result<(), String> {
        let path = directory.join(format!("X{number}"));
        match std::fs::symlink_metadata(&path) {
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
            found => Err(format!(
                "`Xvfb` chose display :{number}, which it listens at by its abstract name alone, \
                 and `{}` is not known to be absent ({}): another server's file may be there, \
                 and a display is dialled at its file first, so nothing was sent. End that \
                 server or remove the file it left, and run again",
                path.display(),
                found.map_or_else(|error| error.to_string(), |_| "a file is there".to_owned()),
            )),
        }
    }

    /// A real server's display is this test's to press keys on only where a
    /// file is known to be absent at that display's path: one that is there,
    /// or a path that cannot be asked after, stops the test before anything is
    /// sent.
    ///
    /// **The path that cannot be asked after is one no system can be asked
    /// after**: a name holding a NUL byte, which is refused before the system
    /// is asked anything, on every system alike. A path through a file is not
    /// that: Unix says the file is no directory, and Windows says the path
    /// was not found, which is this helper's word for absent. So that one is
    /// held where the system tells the two apart, and nowhere else.
    #[test]
    fn a_display_with_a_file_at_its_path_is_not_taken_for_the_server_started() {
        let scratch = Scratch::new("alone");
        assert_eq!(is_this_servers_alone(&scratch.0, "7"), Ok(()));
        std::fs::write(scratch.0.join("X7"), b"").expect("written");
        let another = is_this_servers_alone(&scratch.0, "7").expect_err("a file is there");
        assert!(another.contains("chose display :7"), "{another}");
        assert!(another.contains("a file is there"), "{another}");
        assert_eq!(is_this_servers_alone(&scratch.0, "8"), Ok(()));
        let unasked = std::fs::symlink_metadata(scratch.0.join("X9\0"))
            .expect_err("a name holding a NUL byte is asked after on no system");
        assert_ne!(
            unasked.kind(),
            std::io::ErrorKind::NotFound,
            "and no system says of it that no file is there: {unasked}"
        );
        assert!(
            is_this_servers_alone(&scratch.0, "9\0").is_err(),
            "a path that could not be asked after is not known to be absent"
        );
        if cfg!(unix) {
            assert!(
                is_this_servers_alone(&scratch.0.join("X7"), "7").is_err(),
                "nor is a path through a file, where the system says the file is no directory"
            );
        }
    }

    /// Alt, Super and Space: the development channel's default Leader.
    fn the_leader() -> nc_schema::keys::Leader {
        use nc_schema::keys::{Chord, Key, Leader};

        let Ok(leader) = Leader::of(Chord::new(
            Modifiers::of(&[Modifier::Alt, Modifier::Super]),
            Key::Space,
        )) else {
            panic!("a chord with a modifier is a Leader");
        };
        leader
    }

    /// How long a test leaves a real server and this crate's client of it to
    /// act on what was sent: well past [`super::session::ASKED_EVERY`], after
    /// which the grabs let go at a press are made again.
    const SETTLED: Duration = Duration::from_millis(300);

    /// How long a test waits for a press that must not come.
    const UNHEARD: Duration = Duration::from_millis(300);

    /// Against real X servers, through [`crate::leader::register`]: what
    /// [`a_real_server_asks_again_for_a_chord_another_client_holds`],
    /// [`a_real_server_delivers_the_chord`],
    /// [`a_real_server_gone_is_a_loss_told_and_a_panic_in_the_telling_goes_no_further`],
    /// [`a_real_server_grants_a_chord_held_down_and_tells_its_loss`],
    /// [`a_real_server_says_a_registration_granted_once_the_holder_lets_go`]
    /// and [`a_real_server_is_sent_the_cookie_of_this_users_file`] hold.
    pub(crate) fn a_real_server_grants_the_chord_hears_it_and_gives_it_back() {
        a_real_server_asks_again_for_a_chord_another_client_holds();
        a_real_server_delivers_the_chord();
        a_real_server_gone_is_a_loss_told_and_a_panic_in_the_telling_goes_no_further();
        a_real_server_grants_a_chord_held_down_and_tells_its_loss();
        a_real_server_says_a_registration_granted_once_the_holder_lets_go();
        a_real_server_is_sent_the_cookie_of_this_users_file();
    }

    /// Against a real X server, the layout's labels are a US board's — every
    /// key that prints a character labelled — and a key the map is set anew
    /// for is read anew at the next read: a Cyrillic letter, a dead acute,
    /// and `NoSymbol`, which is no label.
    pub(crate) fn a_real_server_answers_its_layout_and_a_key_set_anew() {
        use nc_schema::keys::Key;

        let (_server, named) = a_real_server(&[]);
        let variable = |name: &str| (name == "DISPLAY").then(|| named.clone().into());
        let labels = crate::keyboard::read(&variable);
        assert_eq!(labels.why_unread(), None, "{labels:?}");
        assert_eq!(labels.unlabelled(), 0, "{labels:?}");
        for (key, label) in [
            (Key::KeyA, "A"),
            (Key::KeyS, "S"),
            (Key::Digit1, "1"),
            (Key::Minus, "-"),
            (Key::Semicolon, ";"),
            (Key::Quote, "'"),
            (Key::Backquote, "`"),
            (Key::Backslash, "\\"),
            (Key::Slash, "/"),
        ] {
            assert_eq!(labels.label(key), Some(label), "{key:?}");
        }
        let mut keyboard = Keyboard::of(&super::Display::parse(&named).expect("a display"));
        keyboard.set(keycode(31), &[0x6d9, 0x6f9]);
        keyboard.set(keycode(40), &[0xfe51, 0xfe51]);
        keyboard.set(keycode(12), &[0, 0]);
        let again = crate::keyboard::read(&variable);
        assert_eq!(again.label(Key::KeyS), Some("Ы"));
        assert_eq!(again.label(Key::Quote), Some("´"));
        assert_eq!(again.label(Key::Minus), None, "NoSymbol is no label");
        assert_eq!(again.label(Key::KeyA), Some("A"));
        assert_eq!(again.unlabelled(), 1);
    }

    /// What a panic raised in a test's function carries: it says, as it is
    /// let go, which thread let it go.
    struct Carried(mpsc::Sender<std::thread::ThreadId>);

    impl Drop for Carried {
        /// Says which thread this is let go on.
        fn drop(&mut self) {
            let _ = self.0.send(std::thread::current().id());
        }
    }

    /// Against a real X server that goes away, the loss is told through
    /// [`crate::leader::register`], and a panic in what it is told to goes no
    /// further than the registration.
    ///
    /// **What the loss is handed to panics once it has said so**, as a
    /// caller's function may, and what the panic carries is let go on the
    /// thread that told the loss, while the registration is still held: the
    /// registration caught it there. Let through, the panic would end that
    /// thread and what it carries would be kept for whoever waits for the
    /// thread, which is the drop of the registration — on this thread, and
    /// not before.
    fn a_real_server_gone_is_a_loss_told_and_a_panic_in_the_telling_goes_no_further() {
        let (mut server, named) = a_real_server(&[]);
        let (said, lost) = mpsc::channel();
        let (let_go, ended) = mpsc::channel();
        let held = crate::leader::register(
            the_leader(),
            &|name| (name == "DISPLAY").then(|| named.clone().into()),
            || {},
            move |why| {
                let _ = said.send((why, std::thread::current().id()));
                std::panic::resume_unwind(Box::new(Carried(let_go)));
            },
        )
        .expect("a real server grants the chord");
        let _ = server.0.kill();
        let _ = server.0.wait();
        let (why, told_on) = lost
            .recv_timeout(SOON)
            .expect("a server that went away is a loss told");
        assert!(matches!(why, Refused::Failed(_)), "{why:?}");
        assert_ne!(told_on, std::thread::current().id());
        assert_eq!(
            ended.recv_timeout(SOON),
            Ok(told_on),
            "the panic was caught where it was raised: what it carried was let go on the \
             thread that told the loss, with the registration still held"
        );
        drop(held);
    }

    /// What [`register_on`] answers: the registration, the channel each press
    /// is sent on and the channel a loss is.
    type Registered = (
        Result<crate::leader::Held, Refused>,
        mpsc::Receiver<()>,
        mpsc::Receiver<Refused>,
    );

    /// The Leader registered on the display `named`, through
    /// [`crate::leader::register`].
    ///
    /// **What it hands each press to panics once it has said so**, as a
    /// caller's function may: a registration that let the panic through
    /// would end the thread its presses arrive on, and every press after the
    /// first would go unheard with no loss told.
    fn register_on(named: &str) -> Registered {
        let (said, presses) = mpsc::channel();
        let (gone, lost) = mpsc::channel();
        let held = crate::leader::register(
            the_leader(),
            &|name| (name == "DISPLAY").then(|| named.into()),
            move || {
                let _ = said.send(());
                std::panic::resume_unwind(Box::new("a panic with no message printed"));
            },
            move |why| {
                let _ = gone.send(why);
            },
        );
        (held, presses, lost)
    }

    /// The keycodes a Linux X server gives Left Alt, Left Super, Left Shift
    /// and Caps Lock.
    const KEYS: (u8, u8, u8, u8) = (64, 133, 50, 66);

    /// How long a key is held for a tap.
    const TAP: Duration = Duration::from_millis(20);

    /// Against a real X server, the chord pressed there reaches the caller.
    ///
    /// Once, held past the server's repeat or not, and with Caps Lock on; a
    /// chord beside it does not, with the grabs in place; and a key pressed
    /// with the Leader held reaches the window that has the focus.
    fn a_real_server_delivers_the_chord() {
        let (mut server, named) = a_real_server(&[]);
        let (held, presses, _lost) = register_on(&named);
        let held = held.expect("a real server grants the chord");
        let mut keyboard = Keyboard::of(&super::Display::parse(&named).expect("a display"));
        // Another key is the one the kernel numbers 16, a US board's Q; the
        // key numbered one under Space's is Left Alt, which is no other key.
        let ((alt, meta, shift, caps), other, tap) = (KEYS, super::keycode(16), TAP);

        keyboard.chord(&[alt, meta, SPACE], tap);
        presses.recv_timeout(SOON).expect("the chord is heard");
        // The grabs were let go at the press and are made again once the key
        // is up: only then is a chord beside the Leader's one a grab could
        // answer, and each is left time to be seen up before the next.
        std::thread::sleep(SETTLED);
        for neighbour in [
            &[alt, SPACE][..],
            &[meta, SPACE],
            &[alt, meta, shift, SPACE],
            &[alt, meta, other],
            &[SPACE],
        ] {
            keyboard.chord(neighbour, tap);
            std::thread::sleep(SETTLED);
        }
        assert!(
            presses.try_recv().is_err(),
            "a chord short of a modifier, with one more, on another key, or bare is not \
             the Leader"
        );
        keyboard.chord(&[alt, meta, SPACE], tap);
        presses
            .recv_timeout(SOON)
            .expect("the grabs were in place while the chords beside it were pressed");
        assert!(
            presses.recv_timeout(UNHEARD).is_err(),
            "and it is one press"
        );

        keyboard.takes_the_focus();
        keyboard.down(&[alt, meta, SPACE]);
        presses.recv_timeout(SOON).expect("the chord is heard");
        std::thread::sleep(SETTLED);
        keyboard.chord(&[other], tap);
        let typed = keyboard.typed();
        assert!(
            typed.contains(&other),
            "a key pressed with the Leader held reaches the window that has the focus: {typed:?}"
        );
        keyboard.up(&[alt, meta, SPACE]);
        std::thread::sleep(SETTLED);

        keyboard.chord(&[alt, meta, SPACE], Duration::from_millis(1200));
        presses.recv_timeout(SOON).expect("the held chord is heard");
        assert!(
            presses.recv_timeout(UNHEARD).is_err(),
            "held past the server's repeat, it is one press"
        );

        keyboard.chord(&[caps], tap);
        keyboard.chord(&[alt, meta, SPACE], tap);
        presses
            .recv_timeout(SOON)
            .expect("the chord is heard with Caps Lock on");
        keyboard.chord(&[caps], tap);
        std::thread::sleep(SETTLED);
        drop(held);
        let _ = server.0.kill();
    }

    /// Against a real X server, a registration made through
    /// [`crate::leader::register`] while another holds the chord is not said
    /// granted, and is said granted once the other lets the chord go.
    fn a_real_server_says_a_registration_granted_once_the_holder_lets_go() {
        let (mut server, named) = a_real_server(&[]);
        let holder = register_on(&named)
            .0
            .expect("a real server grants the chord");
        let asking = register_on(&named)
            .0
            .expect("answered at once, the chord another client holds asked again");
        assert!(
            !asking.granted(),
            "and not said granted while the other keeps the chord"
        );
        drop(holder);
        let let_go = Instant::now();
        while !asking.granted() && let_go.elapsed() < SOON {
            std::thread::sleep(Duration::from_millis(10));
        }
        assert!(
            asking.granted(),
            "and said granted once the other let it go"
        );
        drop(asking);
        let _ = server.0.kill();
    }

    /// Against a real X server, a chord another client holds as a second
    /// registration asks for it, its key up, is asked for again.
    ///
    /// It is the second's once the first lets it go within the bound, said
    /// granted only then, with no loss told, and the second is told it is
    /// taken where the holder keeps it, once the bound has passed and not
    /// before, never said granted. A press of the Leader held for 400 ms —
    /// eight tries of a registration that asks again, short of the server's
    /// repeat — hands that one the chord: it is told of no press of that
    /// hold and hears the next, and the holder, which heard the press, is
    /// told the chord is taken.
    fn a_real_server_asks_again_for_a_chord_another_client_holds() {
        let (mut server, named) = a_real_server(&[]);
        let environment = |name: &str| (name == "DISPLAY").then(|| named.clone().into());
        let pace = Pace {
            tried_every: Duration::from_millis(50),
            tries: 20,
            ..brisk()
        };
        let bound = pace.tried_every * pace.tries;
        let paced = || {
            let (told, presses, lost) = told();
            let held = register_paced(
                57,
                Modifiers::of(&[Modifier::Alt, Modifier::Super]),
                &environment,
                pace,
                told,
            );
            (held, presses, lost)
        };
        let mut keyboard = Keyboard::of(&super::Display::parse(&named).expect("a display"));
        let ((alt, meta, _, _), tap) = (KEYS, TAP);

        let holder = register_on(&named)
            .0
            .expect("a real server grants the chord");
        let (asking, presses, lost) = paced();
        let asking = asking.expect("answered at once, the chord another client holds asked again");
        assert!(
            !asking.granted(),
            "and not said granted while the holder keeps the chord"
        );
        std::thread::sleep(bound / 4);
        drop(holder);
        std::thread::sleep(SETTLED);
        keyboard.chord(&[alt, meta, SPACE], tap);
        presses
            .recv_timeout(SOON)
            .expect("the chord let go within the bound is the second's, and its press is heard");
        assert!(asking.granted(), "and it is said granted");
        std::thread::sleep(bound);
        assert_eq!(
            lost.try_recv(),
            Err(mpsc::TryRecvError::Empty),
            "and no loss is told"
        );

        let asked = Instant::now();
        let (kept_out, unheard, refused) = paced();
        let kept_out =
            kept_out.expect("answered at once, the chord another client holds asked again");
        assert_eq!(
            refused.recv_timeout(SOON),
            Ok(Refused::Taken),
            "a chord the holder keeps is told taken"
        );
        assert!(
            asked.elapsed() >= bound,
            "once the bound has passed, and not before: told after {:?} of {bound:?}",
            asked.elapsed()
        );
        assert!(!kept_out.granted(), "and was never said granted");
        keyboard.chord(&[alt, meta, SPACE], tap);
        presses
            .recv_timeout(SOON)
            .expect("the chord is heard by who holds it");
        assert!(unheard.try_recv().is_err(), "and by nobody else");
        std::thread::sleep(SETTLED);

        let (handed, heard, kept) = paced();
        let handed = handed.expect("answered at once, the chord another client holds asked again");
        let down = Instant::now();
        keyboard.down(&[alt, meta, SPACE]);
        presses
            .recv_timeout(SOON)
            .expect("the holder hears the press");
        // Held for eight tries of the one asking, any of which is granted,
        // and let go short of the two thirds of a second after which `Xvfb`
        // repeats a held key.
        std::thread::sleep((pace.tried_every * 8).saturating_sub(down.elapsed()));
        keyboard.up(&[alt, meta, SPACE]);
        assert!(
            heard.try_recv().is_err(),
            "the one that asked again is told of no press of that hold"
        );
        assert_eq!(
            lost.recv_timeout(SOON),
            Ok(Refused::Taken),
            "that hold hands the one asking again the chord, and the holder is told it is taken"
        );
        keyboard.chord(&[alt, meta, SPACE], tap);
        heard
            .recv_timeout(SOON)
            .expect("the chord is heard by the one that asked again");
        assert!(handed.granted(), "which is said granted");
        assert!(
            presses.try_recv().is_err(),
            "and not by the one that held it"
        );
        assert_eq!(kept.try_recv(), Err(mpsc::TryRecvError::Empty));
        drop(handed);
        drop(kept_out);
        drop(asking);
        let _ = server.0.kill();
    }

    /// Against a real X server, a chord whose key is down is granted to a
    /// second registration, and its loss is told.
    ///
    /// The chord is nobody's while the key is down: the second, said granted
    /// at once, hears the next press while the first asks again once the key
    /// is up, not said granted then. The first has the chord back, said
    /// granted again, when the second let it go, and is told when the second
    /// kept it; a dropped registration gives the chord
    /// back; and a registration left idle past the bound on its answers still
    /// hears the chord.
    fn a_real_server_grants_a_chord_held_down_and_tells_its_loss() {
        let (mut server, named) = a_real_server(&[]);
        let environment = |name: &str| (name == "DISPLAY").then(|| named.clone().into());
        let register = || register_on(&named);
        let (held, presses, lost) = register();
        let held = held.expect("a real server grants the chord");
        let mut keyboard = Keyboard::of(&super::Display::parse(&named).expect("a display"));
        let ((alt, meta, _, _), tap) = (KEYS, TAP);

        keyboard.down(&[alt, meta, SPACE]);
        presses.recv_timeout(SOON).expect("the chord is heard");
        std::thread::sleep(SETTLED);
        let (second, heard, _) = register();
        let second = second.expect("a second client asking while the key is down is answered");
        assert!(
            second.granted(),
            "the chord is nobody's while its key is down, so a second client asking then is \
             granted it"
        );
        keyboard.up(&[alt, meta, SPACE]);
        std::thread::sleep(SETTLED + super::session::TRIED_EVERY);
        assert_eq!(
            lost.try_recv(),
            Err(mpsc::TryRecvError::Empty),
            "the first asks again before it calls the chord lost"
        );
        let up = Instant::now();
        while held.granted() && up.elapsed() < SOON {
            std::thread::sleep(Duration::from_millis(10));
        }
        assert!(!held.granted(), "and is not said granted while it asks");
        keyboard.chord(&[alt, meta, SPACE], tap);
        heard
            .recv_timeout(SOON)
            .expect("the chord is the second's while the first asks again, and its press is heard");
        assert!(
            presses.recv_timeout(UNHEARD).is_err(),
            "and not by the first"
        );
        drop(second);
        std::thread::sleep(SETTLED + super::session::TRIED_EVERY);
        keyboard.chord(&[alt, meta, SPACE], tap);
        presses
            .recv_timeout(SOON)
            .expect("the second let the chord go, and it is the first's again");
        assert!(held.granted(), "and the first is said granted again");
        std::thread::sleep(SETTLED);
        drop(held);

        let (told, presses, lost) = told();
        let quick = register_paced(
            57,
            Modifiers::of(&[Modifier::Alt, Modifier::Super]),
            &environment,
            Pace {
                tried_every: Duration::from_millis(20),
                tries: 3,
                ..brisk()
            },
            told,
        )
        .expect("a dropped registration gave the chord back");
        // Left idle well past the bound its answers were held to, which was
        // lifted once the chord was granted: the wait for a press has none.
        std::thread::sleep(3 * brisk().within);
        assert_eq!(
            lost.try_recv(),
            Err(mpsc::TryRecvError::Empty),
            "a server that sends nothing while no key is pressed is no server gone"
        );
        keyboard.down(&[alt, meta, SPACE]);
        presses
            .recv_timeout(SOON)
            .expect("the chord is heard, however long after it was granted");
        std::thread::sleep(SETTLED);
        let (keeper, kept, _) = register();
        let keeper = keeper.expect("answered while the key is down");
        assert!(keeper.granted(), "and granted, the chord nobody's then");
        keyboard.up(&[alt, meta, SPACE]);
        assert_eq!(
            lost.recv_timeout(SOON),
            Ok(Refused::Taken),
            "a chord another client was granted and kept is lost, and its loss is told"
        );
        keyboard.chord(&[alt, meta, SPACE], tap);
        kept.recv_timeout(SOON)
            .expect("the chord is heard by who holds it now");
        assert!(presses.try_recv().is_err(), "and by nobody else");
        drop(quick);
        drop(keeper);
        let _ = server.0.kill();
    }

    /// Against a real X server that admits by cookie alone, the cookie found
    /// is the one sent.
    ///
    /// A registration is refused where the environment names no file, and
    /// granted where `XAUTHORITY` names the file the server was started with.
    fn a_real_server_is_sent_the_cookie_of_this_users_file() {
        let scratch = Scratch::new("auth");
        let file = scratch.0.join("authority");
        let host = super::session::host().expect("this machine's name");
        std::fs::write(
            &file,
            an_entry(
                256,
                &host,
                b"",
                b"MIT-MAGIC-COOKIE-1",
                b"\x9e\x11\x4c\xd0\x27\x6a\xf3\x05\xb8\x72\xe9\x3d\x50\xc6\x1f\xaa",
            ),
        )
        .expect("written");
        let (mut server, named) = a_real_server(&[std::ffi::OsStr::new("-auth"), file.as_os_str()]);
        let register = |authority: Option<&std::path::Path>| {
            crate::leader::register(
                the_leader(),
                &|name| match name {
                    "DISPLAY" => Some(named.clone().into()),
                    "XAUTHORITY" => authority.map(|file| file.as_os_str().to_owned()),
                    _ => None,
                },
                || {},
                |_| {},
            )
            .map(|_| ())
        };
        let refused = failure(register(None));
        assert!(
            refused.contains("the X server refused the connection"),
            "a server that admits by cookie refuses a client that sends none: {refused}"
        );
        assert_eq!(
            register(Some(&file)),
            Ok(()),
            "the cookie of the file `XAUTHORITY` names is the one the server was started with"
        );
        let _ = server.0.kill();
    }
}
