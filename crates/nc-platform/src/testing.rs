//! The doors a suite stages a path through, on every system the same way:
//! **for tests**, behind `test-support`.
//!
//! **One body for every system.** A test asks for a path another user can
//! reach, or one its owner cannot write, and is handed back the words the
//! refusal names it by on this system; it asks what a path lets in and
//! compares two answers, never a mode or an access list of its own. So a test
//! written once is the Unix test and its Windows twin, and the two cannot
//! drift apart.

#![cfg(any(test, feature = "test-support"))]

use std::io;
use std::path::Path;

use crate::{Kind, User, imp};

/// Whether [`crate::hold`] holds a directory through the lock file it names:
/// true on Windows, which locks no directory.
///
/// Where it does, the file is created private or judged as any file of the
/// user's; where it does not, nothing at that name is made or read.
pub const HOLDS_THROUGH_A_FILE: bool = imp::HOLDS_THROUGH_A_FILE;

/// The name Python 3 answers to on this system, for a suite that drives a
/// script in it: `python3` on Unix and `python` on Windows.
pub const PYTHON: &str = imp::PYTHON;

/// A process this user may read and may not hold for a signal, for as long as
/// this lives.
///
/// On Unix it is process 1, `init` or `launchd`, which the system runs as root
/// from its boot on. On Windows it is a child this starts, the system's command
/// interpreter waiting on its input, whose access list lets this user query it
/// and nothing more: it is ended and waited for when this is dropped, and read
/// within [`without_privileges`], since a privilege such as the debug one opens
/// any process whatever its list says. **Not another account's process on
/// Windows**, which an account that is not an elevated administrator may not
/// even query.
#[derive(Debug)]
pub struct ReadAndNotHeld {
    /// Its process id.
    pid: u32,
    /// The child, where this started one.
    child: Option<std::process::Child>,
}

impl ReadAndNotHeld {
    /// Its process id.
    #[must_use]
    pub const fn pid(&self) -> u32 {
        self.pid
    }
}

impl Drop for ReadAndNotHeld {
    fn drop(&mut self) {
        if let Some(child) = &mut self.child {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

/// A [`ReadAndNotHeld`], started where it is a child of this process.
///
/// # Errors
///
/// [`io::Error`] as the system answered it: the child could not be started,
/// or its access list written.
pub fn a_process_read_and_not_held() -> io::Result<ReadAndNotHeld> {
    let (pid, child) = imp::a_process_read_and_not_held()?;
    Ok(ReadAndNotHeld { pid, child })
}

/// `run`, on this thread, as this process's user holding no privilege, so the
/// access list of a process is what decides what the thread may open of it;
/// the thread is itself again however `run` ends. On Unix it is `run` as it
/// is.
///
/// # Errors
///
/// [`io::Error`] when the thread could not be made to hold no privilege.
pub fn without_privileges<T>(run: impl FnOnce() -> T) -> io::Result<T> {
    imp::without_privileges(run)
}

/// What a path lets in, read so that two readings compare: on Unix its mode
/// bits; on Windows its owner, every entry of its access list and its
/// read-only mark.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Access(imp::Access);

/// What a path lets in now.
///
/// # Errors
///
/// [`io::Error`] as the system answered it, when it could not be read.
pub fn access(path: &Path) -> io::Result<Access> {
    imp::access(path).map(Access)
}

/// Whether `path` is exactly what this crate creates.
///
/// A directory or a file private to this user, as
/// [`crate::create_private_directory`] and [`crate::create_private`] make
/// one, and nothing else.
#[must_use]
pub fn is_as_created(path: &Path) -> bool {
    imp::is_as_created(path)
}

/// Whether `path` lets in this user alone, with everything — what SQLite
/// creates beside a database in a directory this crate made is this, though
/// not made by this crate.
#[must_use]
pub fn is_private(path: &Path) -> bool {
    imp::is_private(path)
}

/// Makes `path` private to this user again, as this crate creates one.
///
/// # Errors
///
/// [`io::Error`] as the system answered it.
pub fn make_private(path: &Path) -> io::Result<()> {
    imp::make_private(path)
}

/// Lets another user reach `path`, and answers the words a refusal of it
/// names that by: on Unix its mode (`mode 750`, `mode 604`); on Windows the
/// group let in.
///
/// # Errors
///
/// [`io::Error`] as the system answered it.
pub fn open_to_another_user(path: &Path) -> io::Result<String> {
    imp::open_to_another_user(path)
}

/// Lets another user write in the directory `path`, and answers the words a
/// refusal of a directory written by its user alone names that by: on Unix
/// its mode; on Windows the group let in.
///
/// # Errors
///
/// [`io::Error`] as the system answered it.
pub fn let_another_user_write(path: &Path) -> io::Result<String> {
    imp::let_another_user_write(path)
}

/// Takes from the owner of `path` what the store needs to write it — and
/// write in it, for a directory — and answers the words a refusal of it says.
///
/// # Errors
///
/// [`io::Error`] as the system answered it.
pub fn shut_its_owner_out(path: &Path) -> io::Result<String> {
    imp::shut_its_owner_out(path)
}

/// Takes from the owner of `directory` the right to list it, and
/// leaves it written in and entered: on Unix `0300`.
///
/// # Errors
///
/// [`io::Error`] as the system answered it.
pub fn hide_its_entries(directory: &Path) -> io::Result<()> {
    imp::hide_its_entries(directory)
}

/// Takes from the owner of the file `path` the right to read it, which
/// [`make_private`] gives back: on Unix `0000`; on Windows a deny entry.
///
/// # Errors
///
/// [`io::Error`] as the system answered it.
pub fn make_unreadable(path: &Path) -> io::Result<()> {
    imp::make_unreadable(path)
}

/// Gives `path` the owner the system gives what this process creates, and
/// answers whether that owner is somebody other than this user — on Windows,
/// in an elevated administrator's process, the Administrators group; nowhere
/// else.
///
/// # Errors
///
/// [`io::Error`] as the system answered it.
pub fn owned_as_this_process_creates(path: &Path) -> io::Result<bool> {
    imp::owned_as_this_process_creates(path)
}

/// A link at `link` to the file `target`, which need not exist.
///
/// # Errors
///
/// [`io::Error`] as the system answered it: on Windows, for a process that
/// may not make symbolic links.
pub fn link_file(target: &Path, link: &Path) -> io::Result<()> {
    imp::link_file(target, link)
}

/// A link at `link` to the directory `target`: a symbolic link on Unix, and
/// a junction on Windows, which needs no privilege to make.
///
/// # Errors
///
/// [`io::Error`] as the system answered it.
pub fn link_directory(target: &Path, link: &Path) -> io::Result<()> {
    imp::link_directory(target, link)
}

/// A symbolic link at `link` to the directory `target`, on every system.
///
/// On Windows a directory's symbolic link is a reparse point of another tag
/// than the junction [`link_directory`] makes there, and needs the privilege
/// to make symbolic links; on Unix the two doors make one link.
///
/// # Errors
///
/// [`io::Error`] as the system answered it: on Windows, for a process that
/// may not make symbolic links.
pub fn symlink_directory(target: &Path, link: &Path) -> io::Result<()> {
    imp::symlink_directory(target, link)
}

/// Which file `path` is, as two readings compare: the same answer is the same
/// file, kept or renamed, and another is a file made in its place.
///
/// # Errors
///
/// [`io::Error`] as the system answered it.
pub fn identity(path: &Path) -> io::Result<(u64, u64)> {
    imp::identity(path)
}

/// Whether something holds `directory`, as [`crate::hold`] would, now.
#[must_use]
pub fn is_held(directory: &Path, name: &str) -> bool {
    imp::is_held(directory, name)
}

/// The session the process `pid` is in, as the system numbers it, or nothing
/// where this system has no session of the POSIX kind.
///
/// # Errors
///
/// [`io::Error`] as the system answered it.
pub fn session_of(pid: u32) -> io::Result<Option<u32>> {
    imp::session_of(pid)
}

/// The process group the process `pid` is in, as the system numbers it, or
/// nothing where this system has no group of the POSIX kind.
///
/// # Errors
///
/// [`io::Error`] as the system answered it.
pub fn group_of(pid: u32) -> io::Result<Option<u32>> {
    imp::group_of(pid)
}

/// A user that is not `user`: what a path another user owns is judged
/// against, since one cannot be made without the superuser.
#[must_use]
pub fn someone_else(user: &User) -> User {
    User(imp::someone_else(&user.0))
}

/// Whether a child process ended as `std::process::abort` ends one on this
/// system: by `SIGABRT` on Unix, and through `__fastfail` on Windows.
#[must_use]
pub fn stopped_by_abort(status: std::process::ExitStatus) -> bool {
    imp::stopped_by_abort(status)
}

/// One way a path can be not this user's alone, or a restriction that leaves
/// it so, staged on demand.
#[derive(Debug, Clone)]
pub struct Opening(imp::Opening);

impl Opening {
    /// Stages this on `path`, and answers the words its refusal says — for
    /// a harmless restriction, which no refusal names, what was staged.
    ///
    /// # Errors
    ///
    /// [`io::Error`] as the system answered it.
    pub fn apply(&self, path: &Path) -> io::Result<String> {
        imp::apply(&self.0, path)
    }
}

/// Every way another user can reach a path of `kind`, one at a time.
///
/// On Unix each group and other bit alone; on Windows no access list at all,
/// an entry letting a group in, an entry of a type no rule there reads, and,
/// on a directory, one only what is made inside it inherits.
#[must_use]
pub fn every_way_another_user_can_reach(kind: Kind) -> Vec<Opening> {
    imp::every_way_another_user_can_reach(kind)
        .into_iter()
        .map(Opening)
        .collect()
}

/// Every way the owner of a path of `kind` can lack what the store needs.
///
/// One at a time: on Unix each owner bit alone; on Windows each right denied
/// alone, an entry granting less than all of them, on a directory every right
/// granted only to what is made inside it, and on a file the read-only mark.
#[must_use]
pub fn every_way_its_owner_lacks(kind: Kind) -> Vec<Opening> {
    imp::every_way_its_owner_lacks(kind)
        .into_iter()
        .map(Opening)
        .collect()
}

/// Every restriction a path of `kind` can carry that keeps it private and
/// takes nothing the store needs, so a path under it is still judged private.
///
/// One at a time: on Windows a deny entry for `Everyone` of a right the store
/// never asks of the path, and on a directory one that only the files made
/// inside it inherit; on Unix none, since a mode has no way to deny.
#[must_use]
pub fn every_harmless_restriction(kind: Kind) -> Vec<Opening> {
    imp::every_harmless_restriction(kind)
        .into_iter()
        .map(Opening)
        .collect()
}

/// Whether an IPC endpoint is a name on disk that a bind judges, which it is
/// on Unix alone.
///
/// **A socket's path on Unix; on Windows a pipe's name is the system's**, and
/// nothing is made at the socket's path there.
pub const ENDPOINT_ON_DISK: bool = imp::ENDPOINT_ON_DISK;

/// Whether `listener`'s endpoint is made as this crate makes one private, read
/// back from the system.
///
/// **On Unix a socket of the listener's user, mode `0600`**, read from the
/// socket's file; on Windows a pipe owned by the user whose protected access
/// list holds one entry, the user with every right, read from the instance
/// waiting for the next client.
#[must_use]
pub fn endpoint_is_as_created(listener: &crate::ipc::Listener) -> bool {
    imp::endpoint_is_as_created(&listener.inner, &listener.user.0)
}

/// What a daemon stopped without removing its endpoint leaves at it: on Unix
/// a socket nothing listens on; on Windows nothing, since a pipe goes with
/// the last of its instances.
///
/// # Errors
///
/// [`io::Error`] as the system answered it.
pub fn leave_a_dead_endpoint(endpoint: &crate::ipc::Endpoint) -> io::Result<()> {
    imp::leave_a_dead_endpoint(endpoint)
}

/// What a bind makes of what stands at `endpoint`'s name for `user`, before
/// it asks whether anything answers there: on Unix the very judgement a bind
/// makes of the socket's path, so a test can hand it a user it cannot be; on
/// Windows nothing, since a pipe's name is the system's.
///
/// # Errors
///
/// [`crate::ipc::Refused::NotPrivate`] for anything at the name but a socket
/// of `user`'s, which a bind leaves as it was, and
/// [`crate::ipc::Refused::Failed`] where the name could not be read.
pub fn judge_what_stands_at(
    endpoint: &crate::ipc::Endpoint,
    user: &User,
) -> Result<(), crate::ipc::Refused> {
    imp::judge_what_stands_at(endpoint, &user.0)
}

/// Whether a window a test opens is shown on an X server the test starts:
/// on Linux, where the session may be the person's own and a runner has
/// none; never elsewhere, where the runner's interactive session, or the
/// person's, is where a window opens.
const ON_AN_X_SERVER_OF_ITS_OWN: bool = cfg!(target_os = "linux");

/// A display a test opens a window on, for as long as this lives: what a
/// child it starts is handed so its window opens there.
///
/// **On Linux an `Xvfb` of the test's own**, reached by its abstract socket
/// alone — no socket in `/tmp`, no network — so no window a test opens reaches
/// the person's session: the child is handed `DISPLAY` naming it and no
/// `WAYLAND_DISPLAY`, which GTK would choose over it, `XDG_SESSION_TYPE`
/// saying the session is X's — so a person's Wayland session, which a suite
/// run inside it would hand on, is not taken for the child's
/// (`crate::leader::delivery`, `crate::keyboard::read`) — and a session bus
/// `disabled:`, so a webview's start never waits out D-Bus's timeout on a bus
/// that does not answer — measured on a runner, 25 s at every start. **On
/// macOS and Windows the session's own**, which the child keeps. It never
/// stands aside: a Linux machine with no `Xvfb` on `PATH` fails the test that
/// asked, told how to get one, since a skip would read as a pass nobody saw
/// not run.
#[derive(Debug)]
pub struct Display {
    /// The X server, where one was started; killed and waited for when this
    /// is dropped.
    server: Option<std::process::Child>,
    /// Each variable a child is handed, or has taken away where it is none.
    environment: Vec<(&'static str, Option<String>)>,
}

impl Display {
    /// A display for a window: an X server of the test's own on Linux, and
    /// the session's own elsewhere.
    ///
    /// # Errors
    ///
    /// [`io::Error`] when `Xvfb` is not on `PATH`, does not start, or names
    /// no display.
    pub fn for_a_window() -> io::Result<Self> {
        if !ON_AN_X_SERVER_OF_ITS_OWN {
            return Ok(Self {
                server: None,
                environment: Vec::new(),
            });
        }
        let (server, number) = an_x_server()?;
        Ok(Self {
            server: Some(server),
            environment: vec![
                ("DISPLAY", Some(format!(":{number}"))),
                ("WAYLAND_DISPLAY", None),
                ("XDG_SESSION_TYPE", Some("x11".to_owned())),
                ("DBUS_SESSION_BUS_ADDRESS", Some("disabled:".to_owned())),
            ],
        })
    }

    /// `command`, handed this display: each variable set, or taken away.
    pub fn handed_to<'a>(
        &self,
        command: &'a mut std::process::Command,
    ) -> &'a mut std::process::Command {
        for (name, value) in &self.environment {
            match value {
                Some(value) => command.env(name, value),
                None => command.env_remove(name),
            };
        }
        command
    }

    /// The key a keyboard's Escape is, as an X server numbers it.
    pub const ESCAPE: u8 = 9;
    /// The key a keyboard's Tab is, as an X server numbers it.
    pub const TAB: u8 = 23;
    /// The key a keyboard's Enter is, as an X server numbers it.
    pub const ENTER: u8 = 36;

    /// Presses each of `keys` and lets it go, in order, on this display, as
    /// a hand on its keyboard would: through the X server's own test
    /// extension, `XTEST`, so the window that has the keyboard is sent real
    /// key events, which no page tells from a person's. The server has made
    /// of every one of them what it makes before this answers.
    ///
    /// # Errors
    ///
    /// [`io::Error`] where the display is not an X server of the test's own
    /// (`crate::system::A_TEST_PRESSES_A_KEY`), where it does not answer or has no `XTEST`,
    /// and where a write to it or a read from it fails.
    pub fn press(&self, keys: &[u8]) -> io::Result<()> {
        let inputs: Vec<(u8, u8, (i16, i16))> = keys
            .iter()
            .flat_map(|key| [(2, *key, (0, 0)), (3, *key, (0, 0))])
            .collect();
        self.faked(&inputs)
    }

    /// Presses `key` with each of `held` held down, as a hand presses a
    /// chord: every key of `held` goes down in order, then `key` goes down
    /// and up, then `held` goes up in the other order — through `XTEST`, as
    /// [`Self::press`] presses a key.
    ///
    /// # Errors
    ///
    /// [`io::Error`], as [`Self::press`] refuses.
    pub fn chord(&self, held: &[u8], key: u8) -> io::Result<()> {
        let inputs: Vec<(u8, u8, (i16, i16))> = held
            .iter()
            .map(|down| (2, *down, (0, 0)))
            .chain([(2, key, (0, 0)), (3, key, (0, 0))])
            .chain(held.iter().rev().map(|up| (3, *up, (0, 0))))
            .collect();
        self.faked(&inputs)
    }

    /// Puts each of `keys` down, in order, and lets none go, as a hand holds
    /// keys before it presses another with them: through `XTEST`, as
    /// [`Self::press`] presses a key. [`Self::up`] lets them go.
    ///
    /// # Errors
    ///
    /// [`io::Error`], as [`Self::press`] refuses.
    pub fn down(&self, keys: &[u8]) -> io::Result<()> {
        let inputs: Vec<(u8, u8, (i16, i16))> = keys.iter().map(|key| (2, *key, (0, 0))).collect();
        self.faked(&inputs)
    }

    /// Lets each of `keys` go, in order, as [`Self::down`] put them down.
    ///
    /// # Errors
    ///
    /// [`io::Error`], as [`Self::press`] refuses.
    pub fn up(&self, keys: &[u8]) -> io::Result<()> {
        let inputs: Vec<(u8, u8, (i16, i16))> = keys.iter().map(|key| (3, *key, (0, 0))).collect();
        self.faked(&inputs)
    }

    /// Moves this display's pointer to `at`, in the screen's pixels from its
    /// corner, pressing nothing, as a hand brings its mouse over a control
    /// before it presses it: through `XTEST`, as [`Self::click`] moves it.
    ///
    /// # Errors
    ///
    /// [`io::Error`], as [`Self::press`] refuses.
    pub fn point(&self, at: (i16, i16)) -> io::Result<()> {
        self.faked(&[(6, 0, at)])
    }

    /// Moves this display's pointer to `at`, in the screen's pixels from its
    /// corner, and presses its first button there and lets it go, as a hand
    /// on its mouse would: through `XTEST`, as [`Self::press`] presses a
    /// key, so the window under it is sent a real pointer's events, which no
    /// page tells from a person's.
    ///
    /// # Errors
    ///
    /// [`io::Error`], as [`Self::press`] refuses.
    pub fn click(&self, at: (i16, i16)) -> io::Result<()> {
        self.faked(&[(6, 0, at), (4, 1, at), (5, 1, at)])
    }

    /// The window a client of this display shows titled `title` — a child of
    /// the screen's root, mapped and viewable, an input and output window,
    /// whose `WM_NAME` is that title — by its X identifier; none where the
    /// display shows no such window. **With no window manager on the display**,
    /// which a test's own never has, a client's window is the root's own child.
    ///
    /// # Errors
    ///
    /// [`io::Error`], as [`Self::press`] refuses.
    pub fn window_titled(&self, title: &str) -> io::Result<Option<u32>> {
        use std::io::Write as _;
        let (mut stream, root) = self.dialed()?;
        let mut sequence: u16 = 0;
        let mut asked = |stream: &mut crate::x11::Socket, request: &[u8]| -> io::Result<u16> {
            stream.write_all(request)?;
            sequence = sequence.wrapping_add(1);
            Ok(sequence)
        };
        let answer = |stream: &mut crate::x11::Socket, asked: u16, what: &str| {
            crate::x11::reply_to(stream, asked, what)
                .map_err(|refused| io::Error::other(refused.to_string()))
        };
        let mut query = vec![15, 0, 2, 0];
        query.extend(root.to_le_bytes());
        let tree = asked(&mut stream, &query)?;
        let tree = answer(&mut stream, tree, "the root's children")?;
        let count = usize::from(u16::from_le_bytes([tree.head[8], tree.head[9]]));
        let children: Vec<u32> = tree
            .rest
            .as_chunks::<4>()
            .0
            .iter()
            .take(count)
            .map(|id| u32::from_le_bytes(*id))
            .collect();
        for child in children {
            let mut attributes = vec![3, 0, 2, 0];
            attributes.extend(child.to_le_bytes());
            let attributes = asked(&mut stream, &attributes)?;
            let attributes = answer(&mut stream, attributes, "a window's attributes")?;
            let input_output = u16::from_le_bytes([attributes.head[4], attributes.head[5]]) == 1;
            let viewable = attributes.head[18] == 2;
            if !input_output || !viewable {
                continue;
            }
            // `WM_NAME`, the atom the protocol fixes as 39, of any type, its
            // first 64 units.
            let mut name = vec![20, 0, 6, 0];
            name.extend(child.to_le_bytes());
            name.extend(39_u32.to_le_bytes());
            name.extend([0_u8; 4]);
            name.extend(0_u32.to_le_bytes());
            name.extend(64_u32.to_le_bytes());
            let name = asked(&mut stream, &name)?;
            let name = answer(&mut stream, name, "a window's name")?;
            let units =
                u32::from_le_bytes([name.head[8], name.head[9], name.head[10], name.head[11]]);
            let length = usize::try_from(units)
                .unwrap_or(usize::MAX)
                .saturating_mul(usize::from(name.detail / 8));
            if name.rest.get(..length) == Some(title.as_bytes()) {
                return Ok(Some(child));
            }
        }
        Ok(None)
    }

    /// The window this display's keyboard is given to, by its X identifier,
    /// as the server answers `GetInputFocus`: none where it is given to no
    /// window of a client's — `None`, or `PointerRoot`, which sends each key
    /// to the window under the pointer, as a server starts. **With no window
    /// manager on the display**, which a test's own never has, a client's
    /// window holds it only where its client asked for it.
    ///
    /// # Errors
    ///
    /// [`io::Error`], as [`Self::press`] refuses.
    pub fn focus(&self) -> io::Result<Option<u32>> {
        use std::io::Write as _;
        let (mut stream, root) = self.dialed()?;
        stream.write_all(&crate::x11::get_input_focus())?;
        let focus = crate::x11::reply_to(&mut stream, 1, "the input focus")
            .map_err(|refused| io::Error::other(refused.to_string()))?;
        let window =
            u32::from_le_bytes([focus.head[0], focus.head[1], focus.head[2], focus.head[3]]);
        // `None` is 0 and `PointerRoot` 1; the root itself is no client's.
        Ok((window > 1 && window != root).then_some(window))
    }

    /// Takes this display's keyboard from `window`, **as a person who leaves
    /// it for the screen behind it does**: the pointer moved off it, to a
    /// corner of the screen it does not cover, and the input focus given to
    /// the screen's root window, at the server's own time — so the window is
    /// told it lost the keyboard and [`Self::focus`] answers none, while a
    /// grab on the root, as a registration of the Leader's is, still fires.
    ///
    /// **The pointer goes first**: the root holding the focus sends each key
    /// to the window under the pointer, which GTK holds as the focus kept.
    /// Answers once the server has made of it what it makes.
    ///
    /// # Errors
    ///
    /// [`io::Error`], as [`Self::press`] refuses, where `window` covers every
    /// corner of the screen, and where the server refuses a request.
    pub fn leave(&self, window: u32) -> io::Result<()> {
        use std::io::Write as _;
        let (mut stream, root) = self.dialed()?;
        let mut box_of = |drawable: u32, asked: u16| -> io::Result<[i32; 4]> {
            let mut geometry = vec![14, 0, 2, 0];
            geometry.extend(drawable.to_le_bytes());
            stream.write_all(&geometry)?;
            let answered = crate::x11::reply_to(&mut stream, asked, "a window's geometry")
                .map_err(|refused| io::Error::other(refused.to_string()))?;
            let at = |from: usize| [answered.head[from], answered.head[from + 1]];
            let border = i32::from(u16::from_le_bytes(at(12)));
            Ok([
                i32::from(i16::from_le_bytes(at(4))),
                i32::from(i16::from_le_bytes(at(6))),
                i32::from(u16::from_le_bytes(at(8))) + 2 * border,
                i32::from(u16::from_le_bytes(at(10))) + 2 * border,
            ])
        };
        let [left, top, width, height] = box_of(window, 1)?;
        let [_, _, across, down] = box_of(root, 2)?;
        let covered = |(x, y): (i32, i32)| {
            (left..left + width).contains(&x) && (top..top + height).contains(&y)
        };
        let corner = [
            (0, 0),
            (across - 1, 0),
            (0, down - 1),
            (across - 1, down - 1),
        ]
        .into_iter()
        .find(|corner| !covered(*corner))
        .ok_or_else(|| io::Error::other("the window covers every corner of the screen"))?;
        let at = |value: i32| i16::try_from(value).unwrap_or(i16::MAX);
        self.point((at(corner.0), at(corner.1)))?;
        // The focus reverting to none, the root, and the time `CurrentTime`.
        let mut focus = vec![42, 0, 3, 0];
        focus.extend(root.to_le_bytes());
        focus.extend(0_u32.to_le_bytes());
        stream.write_all(&focus)?;
        stream.write_all(&crate::x11::get_input_focus())?;
        carried_out(&mut stream, 4)
    }

    /// Puts `window`'s corner at `at` and makes it `size`, in the screen's
    /// pixels, **as a window manager does for the person's own gesture**: a
    /// `ConfigureWindow` of another client's, which the server carries out
    /// and tells the window's own client of, as it tells it of a move and a
    /// resize a person made by dragging — no window manager being on the
    /// display to redirect it. Answers once the server has made of it what
    /// it makes.
    ///
    /// # Errors
    ///
    /// [`io::Error`], as [`Self::press`] refuses, and where the server
    /// refuses the request.
    pub fn arrange(&self, window: u32, at: (i16, i16), size: (u16, u16)) -> io::Result<()> {
        use std::io::Write as _;
        let (mut stream, _) = self.dialed()?;
        // x, y, width and height: the first four bits of the value mask.
        let mut configure = vec![12, 0, 7, 0];
        configure.extend(window.to_le_bytes());
        configure.extend([0x0f, 0, 0, 0]);
        configure.extend(i32::from(at.0).to_le_bytes());
        configure.extend(i32::from(at.1).to_le_bytes());
        configure.extend(u32::from(size.0).to_le_bytes());
        configure.extend(u32::from(size.1).to_le_bytes());
        stream.write_all(&configure)?;
        stream.write_all(&crate::x11::get_input_focus())?;
        carried_out(&mut stream, 2)
    }

    /// Asks `window`'s client to close it **as a window manager does for the
    /// person's own gesture**, a close button's or a key's: the
    /// `WM_DELETE_WINDOW` message of the `WM_PROTOCOLS` a window's client
    /// takes, sent to the client that made the window. Answers once the
    /// server has made of it what it makes.
    ///
    /// # Errors
    ///
    /// [`io::Error`], as [`Self::press`] refuses, and where the server
    /// refuses a request.
    pub fn ask_to_close(&self, window: u32) -> io::Result<()> {
        use std::io::Write as _;
        let (mut stream, _) = self.dialed()?;
        let mut atoms = [0_u32; 2];
        for ((atom, name), asked) in atoms
            .iter_mut()
            .zip(["WM_PROTOCOLS", "WM_DELETE_WINDOW"])
            .zip(1_u16..)
        {
            let length = name.len();
            let units = 2 + length.div_ceil(4);
            let mut intern = vec![16, 0];
            intern.extend(u16::try_from(units).unwrap_or(u16::MAX).to_le_bytes());
            intern.extend(u16::try_from(length).unwrap_or(u16::MAX).to_le_bytes());
            intern.extend([0, 0]);
            intern.extend(name.as_bytes());
            intern.resize(units * 4, 0);
            stream.write_all(&intern)?;
            let interned = crate::x11::reply_to(&mut stream, asked, name)
                .map_err(|refused| io::Error::other(refused.to_string()))?;
            *atom = u32::from_le_bytes([
                interned.head[0],
                interned.head[1],
                interned.head[2],
                interned.head[3],
            ]);
        }
        let [protocols, delete] = atoms;
        // `SendEvent` to the window's own client — no propagation, no mask —
        // of a `ClientMessage` of 32-bit data: the protocol, then the time,
        // the server's own now.
        let mut send = vec![25, 0, 11, 0];
        send.extend(window.to_le_bytes());
        send.extend(0_u32.to_le_bytes());
        let mut message = vec![33, 32, 0, 0];
        message.extend(window.to_le_bytes());
        message.extend(protocols.to_le_bytes());
        message.extend(delete.to_le_bytes());
        message.resize(32, 0);
        send.extend(message);
        stream.write_all(&send)?;
        stream.write_all(&crate::x11::get_input_focus())?;
        carried_out(&mut stream, 4)
    }

    /// Sets the columns of the key numbered `keycode` to `keysyms`, **as a
    /// keyboard layout set anew does**: `ChangeKeyboardMapping`, which the
    /// server tells every client of, and whose map a client reading the
    /// layout reads anew (`crate::keyboard`). Answers once the server has made
    /// of it what it makes.
    ///
    /// # Errors
    ///
    /// [`io::Error`], as [`Self::press`] refuses, where `keysyms` holds more
    /// columns than a key has, and where the server refuses the request.
    pub fn map_key(&self, keycode: u8, keysyms: &[u32]) -> io::Result<()> {
        use std::io::Write as _;
        let too_many = || io::Error::other("more columns than a key has");
        let per = u8::try_from(keysyms.len()).map_err(|_| too_many())?;
        let units = u16::try_from(2 + keysyms.len()).map_err(|_| too_many())?;
        let (mut stream, _) = self.dialed()?;
        let mut change = vec![100, 1];
        change.extend(units.to_le_bytes());
        change.extend([keycode, per, 0, 0]);
        for keysym in keysyms {
            change.extend(keysym.to_le_bytes());
        }
        stream.write_all(&change)?;
        stream.write_all(&crate::x11::get_input_focus())?;
        carried_out(&mut stream, 2)
    }

    /// A connection to this display, its setup read, and its first screen's
    /// root window.
    fn dialed(&self) -> io::Result<(crate::x11::Socket, u32)> {
        use std::io::Write as _;
        let named = self
            .environment
            .iter()
            .find(|(name, _)| *name == "DISPLAY")
            .and_then(|(_, value)| value.clone())
            .filter(|_| self.server.is_some())
            .ok_or_else(|| {
                io::Error::new(
                    io::ErrorKind::Unsupported,
                    "a key is pressed, and a window arranged or asked to close, only on an X \
                     server of the test's own",
                )
            })?;
        let refused = |refused: crate::leader::Refused| io::Error::other(refused.to_string());
        let display = crate::x11::Display::parse(&named).map_err(refused)?;
        let mut stream = crate::x11::dial(&display).map_err(refused)?;
        stream.write_all(&crate::x11::setup_request(None))?;
        let setup = crate::x11::read_setup(&mut stream).map_err(refused)?;
        let root = setup
            .roots
            .first()
            .copied()
            .ok_or_else(|| io::Error::other("the X server has no screen"))?;
        Ok((stream, root))
    }

    /// Sends each of `inputs` to this display through `XTEST`, in order —
    /// the kind of event a core protocol's is numbered as (a key going down
    /// 2 and up 3, a button 4 and 5, the pointer moved 6), its key or its
    /// button, or zero for a move to a place of the screen, and that place —
    /// and answers once the server has made of every one what it makes.
    fn faked(&self, inputs: &[(u8, u8, (i16, i16))]) -> io::Result<()> {
        use std::io::{Read as _, Write as _};
        let (mut stream, _) = self.dialed()?;
        let mut query = vec![98, 0, 4, 0, 5, 0, 0, 0];
        query.extend(b"XTEST\0\0\0");
        stream.write_all(&query)?;
        let mut reply = [0_u8; 32];
        stream.read_exact(&mut reply)?;
        if (reply[0], reply[8]) != (1, 1) {
            return Err(io::Error::other("the X server has no `XTEST`"));
        }
        for (kind, detail, (across, down)) in inputs {
            let mut fake = vec![reply[9], 2, 9, 0, *kind, *detail];
            fake.resize(24, 0);
            fake.extend(across.to_le_bytes());
            fake.extend(down.to_le_bytes());
            fake.resize(36, 0);
            stream.write_all(&fake)?;
        }
        // Answered after everything before it, so every input was taken; what
        // the server sends every client meanwhile — a keyboard's mapping
        // changed — is no answer, and is read past.
        stream.write_all(&crate::x11::get_input_focus())?;
        loop {
            stream.read_exact(&mut reply)?;
            match reply[0] {
                1 => return Ok(()),
                0 => {
                    return Err(io::Error::other(format!(
                        "the X server refused an input made through `XTEST`, with error {}",
                        reply[1]
                    )));
                }
                _ => {}
            }
        }
    }
}

/// Reads `stream` up to the reply to its request numbered `until`, a
/// `GetInputFocus` sent after every request it waits on, which the server
/// answers after it has carried out each of them: an error to any of them
/// refuses, and what the server sends every client meanwhile — an event —
/// is read past.
fn carried_out(stream: &mut crate::x11::Socket, until: u16) -> io::Result<()> {
    loop {
        match crate::x11::packet(stream).map_err(|refused| io::Error::other(refused.to_string()))? {
            crate::x11::Packet::Reply { sequence, .. } if sequence == until => return Ok(()),
            crate::x11::Packet::Error { code, sequence } => {
                return Err(io::Error::other(format!(
                    "the X server refused request {sequence} with error {code}"
                )));
            }
            crate::x11::Packet::Reply { .. } | crate::x11::Packet::Event { .. } => {}
        }
    }
}

impl Drop for Display {
    fn drop(&mut self) {
        if let Some(server) = &mut self.server {
            let _ = server.kill();
            let _ = server.wait();
        }
    }
}

/// An `Xvfb` started from `PATH` with no socket in `/tmp` and no network,
/// and the number of the display it chose.
#[expect(
    clippy::disallowed_methods,
    reason = "the child is the X server, its input and errors null and its output a pipe \
              this reads its display's number from"
)]
fn an_x_server() -> io::Result<(std::process::Child, String)> {
    use std::io::BufRead as _;
    let xvfb = std::env::var_os("PATH")
        .and_then(|path| {
            std::env::split_paths(&path)
                .map(|directory| directory.join("Xvfb"))
                .find(|program| program.is_file())
        })
        .ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::NotFound,
                "no `Xvfb` on `PATH`, so there is no display to open a window on: install it \
                 (Debian's and Ubuntu's `xvfb`), or run under the nix shell `AGENTS.md` names",
            )
        })?;
    let mut server = std::process::Command::new(xvfb)
        .args(["-displayfd", "1", "-nolisten", "tcp", "-nolisten", "unix"])
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::null())
        .spawn()?;
    let mut number = String::new();
    let said = server
        .stdout
        .take()
        .map(|out| std::io::BufReader::new(out).read_line(&mut number));
    let number = number.trim().to_owned();
    if !matches!(said, Some(Ok(_))) || number.is_empty() {
        let _ = server.kill();
        let _ = server.wait();
        return Err(io::Error::other("`Xvfb` started and named no display"));
    }
    Ok((server, number))
}
