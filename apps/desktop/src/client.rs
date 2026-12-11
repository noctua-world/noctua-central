//! The interface's two connections to its daemon, through the one client
//! every program asks a daemon through (`nc_ipc::client`, `NOCTUA.md §11.1`).
//!
//! **A watch waits, so it has a connection of its own** ([`follow`]): it asks
//! for the interface's state having seen nothing, then again naming the
//! revision each answer was at, and hands every state that arrives to its
//! caller; the other connection ([`Asker`]) carries what the window asks —
//! a command, and a note of what moves at the rate it draws. Neither holds
//! anything the daemon does not: the state is the kernel's (`§12.1`).
//!
//! **A daemon that is not there is waited for, never given up on.** A
//! connection refused, a watch that fails and a connection that closes are
//! each handed to the caller and tried again after `ipc_heartbeat_ms`, the
//! catalog's beat for a connection — the window keeps the state it held and
//! the daemon may come back (`§12.17`); a connection made again begins having
//! seen nothing, since a revision is one daemon's. The caller ends the loop,
//! and nothing else does. **A daemon that answered that its kernel does not
//! run yet is asked again soon** ([`again_once`]): it is starting, or
//! recovering what its last run left, and runs its kernel a moment later, so
//! a window started with its daemon — a cold start (`§12.10`) — is drawn from
//! the kernel's state once it runs, not a heartbeat later; for a heartbeat at
//! most, after which it is asked as any daemon lost is.
//!
//! **A window the daemon started attaches as its desktop** ([`secret_from`],
//! [`Asker::hand`]): the daemon hands the one process it starts a secret of
//! 32 bytes down its standard input and closes it (`NOCTUA.md §11.1`), and
//! the asking connection proves it by an attach, made again on each
//! connection, since a proof is good on its connection alone. A window
//! started by hand or by a test reads no secret — an input that is empty,
//! shorter, longer or never ends — and stays an ordinary client, which can
//! confirm nothing ([`Standing::Plain`]). **A secret a daemon refuses was
//! another daemon's** — the one that started this window is gone, and the one
//! answering starts a desktop of its own — so the window lets the secret go
//! and retires ([`Standing::Retired`]); once it has given the Leader's chord
//! back, it announces the graphical environment it runs in where it names a
//! display ([`announce`]), so the daemon answering can start its own there.
//!
//! **The asking connection is kept alive, and one found dead is made again
//! under the request that found it.** A connection says it is there by a
//! ping after each `ipc_heartbeat_ms` of silence, which the protocol's writer
//! sends from a task of its own (`nc_ipc`), so the runtime the asker's
//! connection lives on has to run between two requests — the window's is a
//! runtime with a thread of its own ([`crate::host`]) — or the daemon drops
//! the connection as silent after `ipc_silent_after_ms`, and the attach with
//! it. And a command, or an answer to a held call, whose connection was
//! closed under it — the daemon turned it away, or closed it before it
//! answered — is asked once more, and only once, on a connection made anew,
//! attached again ([`found_dead`]). A daemon closes a connection under a
//! request it took only by ending, and one that ended after finishing a
//! request and before answering it, and was started again before it is
//! asked once more, runs that request twice: the window cannot tell that
//! from a request never taken.
//!
//! **And it is lent to a command that may wait** ([`Asker::lend`]): a call the
//! daemon holds for the person waits for an answer the window itself gives,
//! so the window runs each command on the connection it lends it, attached as
//! it stands, and asks what must not wait behind it — the read of a held call
//! and the answer to one (`crate::host::lets_run_aside`) — on a connection made
//! again and attached again; a command that ran hands its connection back
//! ([`Asker::take_back`]). One lent holds no secret, so a command asked once
//! more where its connection was found dead goes on one of its own, which
//! attaches nothing.
//!
//! # What this answers (`NOCTUA.md §2.4`)
//!
//! Whatever `nc_ipc::client` checks before anything is sent — the endpoint's
//! other end this user's, the token private, the handshake proving both ends,
//! the welcome naming that process and this channel — is checked for both
//! connections, by that one module. A wait is bounded by the daemon at
//! `ipc_watch_wait_ms` whatever is asked, and asked at that bound here, so a
//! watch never asks to hold its connection longer than the daemon would.

use core::time::Duration;
use std::time::Instant;

use nc_canon::Value;
use nc_channel::found::Found;
use nc_ipc::client::{Changed, Connection, Dispatched, Unasked};

/// What following the daemon heard, in the order it happened.
#[derive(Debug)]
pub enum Heard {
    /// A connection was made, and its watch begins having seen nothing.
    Reached,
    /// The state is at a revision this connection had not seen.
    Changed(Changed),
    /// No connection was made, or the one made failed or closed: the daemon
    /// is asked again after `ipc_heartbeat_ms`, or sooner where it answered
    /// that its kernel does not run yet ([`again_once`]).
    Lost(Unasked),
}

/// Whether to go on following.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Flow {
    /// Go on.
    Go,
    /// Stop, now.
    Stop,
}

/// How long a watch asks the daemon to wait: `ipc_watch_wait_ms`, the most
/// the daemon waits anyway.
#[must_use]
pub fn watch_wait() -> Duration {
    Duration::from_millis(nc_catalog::DAEMON.ipc_watch_wait_ms)
}

/// How long to wait before the daemon is asked again, once a connection was
/// lost or never made: `ipc_heartbeat_ms`, the catalog's beat for a
/// connection.
#[must_use]
pub fn again_after() -> Duration {
    Duration::from_millis(nc_catalog::DAEMON.ipc_heartbeat_ms)
}

/// How long to wait before a daemon that answered that its kernel does not
/// run yet is asked again: a moment, since one starting or recovering what
/// its last run left runs its kernel a moment later.
///
/// Measured on the hosted runners, a window that waited the heartbeat
/// instead was drawn from its daemon's state a heartbeat late, two seconds
/// past a cold start's own time, in some of the cold starts of every system
/// (`NOCTUA.md §12.10`).
pub const NOT_RUNNING_YET_AGAIN: Duration = Duration::from_millis(25);

/// How long to wait before the daemon is asked again, once a connection was
/// lost or never made, `lost` saying why: [`NOT_RUNNING_YET_AGAIN`] where the
/// daemon answered that its kernel does not run yet, until a heartbeat has
/// passed since the first of such answers in a row — `since`, which this
/// keeps, `now` being when it is asked — and [`again_after`] for any other
/// loss, which ends the row, and for such an answer past that heartbeat.
///
/// **So a daemon whose kernel takes long to run is asked as often as a lost
/// one**: each time is a connection made and its handshake, which the
/// daemon answers while it opens its store, and a recovery that outlasts a
/// heartbeat is asked once each heartbeat from then on.
pub fn again_once(lost: &Unasked, since: &mut Option<Instant>, now: Instant) -> Duration {
    let not_yet = matches!(
        lost,
        Unasked::Refused(refusal) if refusal.code == nc_catalog::ErrorCode::DaemonNotRunning
    );
    if !not_yet {
        *since = None;
        return again_after();
    }
    let first = *since.get_or_insert(now);
    if now.saturating_duration_since(first) < again_after() {
        NOT_RUNNING_YET_AGAIN
    } else {
        again_after()
    }
}

/// Follows the interface's state the daemon of `found`'s install holds,
/// handing `heard` everything that happens, until it answers
/// [`Flow::Stop`].
///
/// Each state is handed over once, at the revision it is at; an answer that
/// says nothing changed is not handed over. A connection lost is tried again
/// after [`again_after`], or sooner where the daemon answered that its kernel
/// does not run yet ([`again_once`]).
pub async fn follow(found: &Found, heard: &mut impl FnMut(Heard) -> Flow) {
    let mut not_running_since = None;
    loop {
        let lost = match nc_ipc::client::connect(found).await {
            Err(unasked) => unasked,
            Ok(connection) => {
                if heard(Heard::Reached) == Flow::Stop {
                    return;
                }
                match watched(connection, heard).await {
                    Some(unasked) => unasked,
                    None => return,
                }
            }
        };
        let wait = again_once(&lost, &mut not_running_since, Instant::now());
        if heard(Heard::Lost(lost)) == Flow::Stop {
            return;
        }
        tokio::time::sleep(wait).await;
    }
}

/// Watches over `connection` until it is lost, answering why, or `heard`
/// says stop, answering nothing.
async fn watched(
    mut connection: Connection,
    heard: &mut impl FnMut(Heard) -> Flow,
) -> Option<Unasked> {
    let mut seen = None;
    loop {
        match connection.watch(seen, watch_wait()).await {
            Ok(changed) => {
                seen = Some(changed.revision);
                if changed.state.is_some() && heard(Heard::Changed(changed)) == Flow::Stop {
                    return None;
                }
            }
            Err(unasked) => return Some(unasked),
        }
    }
}

/// How many bytes the secret a daemon hands its desktop is.
const SECRET_BYTES: usize = 32;

/// The secret `input` holds, where it holds exactly one: 32 bytes and then
/// its end, as the daemon writes it down the standard input of the desktop it
/// starts. Anything else — nothing, fewer bytes, more, or an input that
/// fails — is no secret, and never part of one.
#[must_use]
pub fn secret_from(input: impl std::io::Read) -> Option<nc_ipc::Secret> {
    use std::io::Read as _;
    let mut bytes = Vec::with_capacity(SECRET_BYTES + 1);
    input
        .take(u64::try_from(SECRET_BYTES + 1).unwrap_or(u64::MAX))
        .read_to_end(&mut bytes)
        .ok()?;
    <[u8; SECRET_BYTES]>::try_from(bytes)
        .ok()
        .map(nc_ipc::Secret::from_bytes)
}

/// The graphical environment this window runs in, as `variable` reads it:
/// what a window announces to a daemon so that it can start a desktop of its
/// own there; none where nothing names a display, or a value is one the
/// protocol refuses.
#[must_use]
pub fn environment(
    variable: &dyn Fn(&str) -> Option<std::ffi::OsString>,
) -> Option<nc_ipc::Graphical> {
    let read: Vec<(&str, String)> = nc_ipc::Graphical::NAMES
        .iter()
        .filter_map(|name| Some((*name, variable(name)?.into_string().ok()?)))
        .filter(|(_, value)| !value.is_empty())
        .collect();
    nc_ipc::Graphical::new(read.iter().map(|(name, value)| (*name, value.as_str()))).ok()
}

/// Announces where a window that retired runs to the daemon of `found`'s install.
///
/// The graphical `environment` it runs in ([`environment`]) goes on a
/// connection of its own, an ordinary client's, so that daemon starts a
/// desktop of its own there; nothing is sent where none names a display.
/// **Asked only once the window has given the Leader's chord back**
/// (`crate::host::given_back_then`), since the desktop that daemon starts asks
/// for the chord as soon as its own window is made.
///
/// # Errors
///
/// What `nc_ipc::client::connect` refuses, and what the connection's
/// `display` does.
pub async fn announce(
    found: &Found,
    environment: Option<nc_ipc::Graphical>,
) -> Result<(), Unasked> {
    let Some(environment) = environment else {
        return Ok(());
    };
    let mut announcing = nc_ipc::client::connect(found).await?;
    announcing.display(environment).await
}

/// Whether `asked` failed as a connection found dead does: closed by the
/// daemon, saying why or not, before the request was answered — and not as
/// one never made, a daemon that answered, or one silent, which is still
/// there. What failed so is asked once more on a connection made anew.
#[must_use]
pub const fn found_dead<T>(asked: &Result<T, Unasked>) -> bool {
    matches!(
        asked,
        Err(Unasked::Asking(
            nc_ipc::IpcError::Lost(_) | nc_ipc::IpcError::TurnedAway(_)
        ))
    )
}

/// What the asking connection is to its daemon.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Standing {
    /// An ordinary client: it holds no secret, or has not proven it on the
    /// connection it holds, and can confirm nothing.
    #[default]
    Plain,
    /// Attached as the desktop the daemon started: it answers the calls held
    /// for the person.
    Attached,
    /// Its secret was refused: it was another daemon's, and this window
    /// retires.
    Retired,
}

/// The refusal of an answer to a held call on a connection not attached: the
/// daemon's own code for it, said here before anything is sent.
fn not_attached() -> nc_ipc::Refusal {
    nc_ipc::Refusal {
        code: nc_catalog::ErrorCode::DaemonNotAttached,
        kind: nc_ipc::RefusalKind::Denied,
        sentence: "a call held for the person's confirmation is answered by the desktop \
                   interface its daemon started, and this window is not attached as it"
            .to_owned(),
    }
}

/// The connection the window asks through: a command, a note, and — once it
/// is attached as the desktop its daemon started — the answer to a held call.
///
/// **Made when it is first asked through, and made again after it fails**,
/// so a daemon that went away and came back is reached by the next request,
/// with nothing to tell it apart from the first; and attached again on each
/// connection, while a secret is held.
#[derive(Debug)]
pub struct Asker {
    /// The install whose daemon is asked.
    found: Found,
    /// The connection, while one is held.
    connection: Option<Connection>,
    /// The secret the daemon handed this process, while it is held.
    secret: Option<nc_ipc::Secret>,
    /// What the connection held is to its daemon.
    standing: Standing,
}

impl Asker {
    /// An asker of the daemon of `found`'s install, holding no connection yet.
    #[must_use]
    pub const fn new(found: Found) -> Self {
        Self {
            found,
            connection: None,
            secret: None,
            standing: Standing::Plain,
        }
    }

    /// Hands this asker `secret`, the one the daemon handed this process: the
    /// connection it holds, and each it makes, is attached by it from the
    /// next request on. A window that retired proves none again.
    pub fn hand(&mut self, secret: nc_ipc::Secret) {
        self.secret = Some(secret);
    }

    /// Lets the connection held go: a daemon was reached anew, and the one
    /// held may be to a daemon that is gone, which only a request that fails
    /// would find out. The next request makes another, attached again where
    /// a secret is held.
    pub fn renew(&mut self) {
        self.connection = None;
        if self.standing == Standing::Attached {
            self.standing = Standing::Plain;
        }
    }

    /// The connection held lent to a request that may wait for the person —
    /// a command, which the daemon holds while it waits for a confirmation:
    /// an asker of the same daemon holding it as it stands to its daemon, and
    /// no secret, so it attaches nothing and never retires, while this one
    /// holds none — still what it was to its daemon until it asks again, when
    /// it makes another, attached again where a secret is held. **So what
    /// waits on the lent one never waits on this one**
    /// ([`crate::host::lets_run_aside`]).
    #[must_use]
    pub fn lend(&mut self) -> Self {
        Self {
            found: self.found.clone(),
            connection: self.connection.take(),
            secret: None,
            standing: self.standing,
        }
    }

    /// Takes back what `lent` holds once the request it was lent to ran:
    /// its connection, as it stands to its daemon then, where this asker
    /// made none meanwhile; one made meanwhile is kept, and the lent one let
    /// go.
    pub fn take_back(&mut self, lent: Self) {
        if self.connection.is_none() {
            self.connection = lent.connection;
            if self.standing != Standing::Retired {
                self.standing = lent.standing;
            }
        }
    }

    /// What the connection held is to its daemon.
    #[must_use]
    pub const fn standing(&self) -> Standing {
        self.standing
    }

    /// The connection held, made first when none is, and attached by the
    /// secret held where it is not yet. **A secret the daemon refuses is let
    /// go, for good** ([`Standing::Retired`]): the daemon closes a connection
    /// it refused an attach on, so another is made, an ordinary client's, on
    /// which nothing is announced — the window announces where it runs once
    /// it has given the Leader's chord back ([`announce`]).
    async fn connection(&mut self) -> Result<&mut Connection, Unasked> {
        if self.connection.is_none() {
            // A connection made anew proves nothing yet: the one this asker
            // was attached on was lent away ([`Self::lend`]).
            if self.standing == Standing::Attached {
                self.standing = Standing::Plain;
            }
            self.connection = Some(nc_ipc::client::connect(&self.found).await?);
        }
        if self.standing == Standing::Plain
            && let Some(secret) = &self.secret
            && let Some(connection) = self.connection.as_mut()
        {
            match connection.attach(secret).await {
                Ok(()) => self.standing = Standing::Attached,
                Err(Unasked::Refused(_)) => {
                    self.secret = None;
                    self.standing = Standing::Retired;
                    self.connection = None;
                    self.connection = Some(nc_ipc::client::connect(&self.found).await?);
                }
                Err(unasked) => {
                    self.connection = None;
                    return Err(unasked);
                }
            }
        }
        self.connection
            .as_mut()
            .ok_or_else(|| Unasked::Unread("a connection was made and is not held".to_owned()))
    }

    /// The result of what was asked over the connection, which is let go
    /// when it failed, so the next request makes another — and kept when
    /// the daemon answered with a refusal, which says the connection works.
    fn kept<T>(&mut self, asked: Result<T, Unasked>) -> Result<T, Unasked> {
        if asked
            .as_ref()
            .is_err_and(|unasked| !matches!(unasked, Unasked::Refused(_)))
        {
            self.connection = None;
            if self.standing == Standing::Attached {
                self.standing = Standing::Plain;
            }
        }
        asked
    }

    /// Attaches the connection where a secret is held and it is not attached
    /// yet, making one first when none is held, and answers what it is to its
    /// daemon then.
    ///
    /// # Errors
    ///
    /// What `nc_ipc::client::connect` refuses, and what
    /// `nc_ipc::client::Connection::attach` does but the daemon's refusal,
    /// which retires this asker.
    pub async fn attached(&mut self) -> Result<Standing, Unasked> {
        let made = self.connection().await.map(drop);
        self.kept(made)?;
        Ok(self.standing)
    }

    /// Answers the call the daemon holds as `pending` for the person:
    /// confirmed, or declined. **Only on a connection attached**: an ordinary
    /// client asks the daemon nothing and is refused here. Asked once more,
    /// on a connection made anew and attached, where the one held was found
    /// dead ([`found_dead`]).
    ///
    /// # Errors
    ///
    /// [`Unasked::Refused`] with `NC-DMN-0018`, as the daemon would refuse
    /// it, where the connection is not attached; what
    /// `nc_ipc::client::connect` refuses, and what
    /// `nc_ipc::client::Connection::settle` does.
    pub async fn settle(&mut self, pending: u64, confirmed: bool) -> Result<(), Unasked> {
        let asked = self.settle_once(pending, confirmed).await;
        if found_dead(&asked) {
            return self.settle_once(pending, confirmed).await;
        }
        asked
    }

    /// What [`Self::settle`] sends, on the connection held or one made for
    /// it.
    async fn settle_once(&mut self, pending: u64, confirmed: bool) -> Result<(), Unasked> {
        let made = self.connection().await.map(drop);
        let asked = match (made, self.standing, self.connection.as_mut()) {
            (Err(unasked), ..) => Err(unasked),
            (Ok(()), Standing::Attached, Some(connection)) => {
                connection.settle(pending, confirmed).await
            }
            (Ok(()), ..) => Err(Unasked::Refused(not_attached())),
        };
        self.kept(asked)
    }

    /// Announces the graphical `environment` this window runs in, so the
    /// daemon can start a desktop of its own there.
    ///
    /// # Errors
    ///
    /// What `nc_ipc::client::connect` refuses, and what
    /// `nc_ipc::client::Connection::display` does.
    pub async fn display(&mut self, environment: nc_ipc::Graphical) -> Result<(), Unasked> {
        let asked = match self.connection().await {
            Ok(connection) => connection.display(environment).await,
            Err(unasked) => Err(unasked),
        };
        self.kept(asked)
    }

    /// Runs `command` with `args`, as the person, and answers what it
    /// answered or how the kernel refused it; asked once more, on a
    /// connection made anew, where the one held was found dead
    /// ([`found_dead`]).
    ///
    /// # Errors
    ///
    /// What `nc_ipc::client::connect` refuses, and what
    /// `nc_ipc::client::Connection::dispatch` does.
    pub async fn dispatch(&mut self, command: &str, args: Value) -> Result<Dispatched, Unasked> {
        let asked = self.dispatch_once(command, args.clone()).await;
        if found_dead(&asked) {
            return self.dispatch_once(command, args).await;
        }
        asked
    }

    /// What [`Self::dispatch`] asks, on the connection held or one made for
    /// it.
    async fn dispatch_once(&mut self, command: &str, args: Value) -> Result<Dispatched, Unasked> {
        let asked = match self.connection().await {
            Ok(connection) => connection.dispatch(command, args).await,
            Err(unasked) => Err(unasked),
        };
        self.kept(asked)
    }

    /// Runs `command` with its arguments as the person, as a key, a list, an
    /// entry or a control of the window asks it (`crate::host::Ask::Dispatch`):
    /// **before a command the window shows something of first**
    /// (`crate::host::SHOWN_BEFORE`), what it reads from — before an undo,
    /// what `kernel.history` names as the step it takes back and the agent
    /// that made it — said on the info line in `locale`; then the command;
    /// its refusal said on the info line, never dropped; **the warnings a
    /// setting's set answered said there too** (`crate::pages::warned_said`,
    /// `NOCTUA.md §12.8`); and once it ran, the prompt cleared where `clear`. What
    /// the daemon answers otherwise reaches the window through the state it
    /// then holds. **Answers the
    /// refusal as it was said**, and none where the command was not refused,
    /// so a page that drew what the person chose before the kernel judged it
    /// — a key capture's chord — can draw what is in force again.
    pub async fn run(
        &mut self,
        (command, arguments): (&str, Value),
        clear: bool,
        locale: nc_catalog::Locale,
    ) -> Option<String> {
        let none = || Value::object(Vec::<(&str, Value)>::new());
        if let Some(shown) = crate::host::shown_before(command)
            && let Ok(Ok(answered)) = self.dispatch(&shown, none()).await
            && let Some(said) = crate::over::step_said(&answered, locale)
        {
            let _ = self
                .dispatch("info.say", crate::host::say_on_the_info_line(&said))
                .await;
        }
        let ran = self.dispatch(command, arguments).await;
        if let Ok(Ok(answer)) = &ran
            && let Some(said) = crate::pages::warned_said(command, answer, locale)
        {
            let _ = self
                .dispatch("info.say", crate::host::say_on_the_info_line(&said))
                .await;
        }
        match ran {
            Ok(Ok(_)) if clear => {
                let _ = self.dispatch("prompt.clear", none()).await;
                None
            }
            Ok(Err(refusal)) => {
                let said = crate::host::refused_said(&refusal, locale);
                let _ = self
                    .dispatch("info.say", crate::host::say_on_the_info_line(&said))
                    .await;
                Some(said)
            }
            _ => None,
        }
    }

    /// Every command the daemon's registry holds — the catalog's and every
    /// loaded plugin's — its texts in `locale`.
    ///
    /// # Errors
    ///
    /// What `nc_ipc::client::connect` refuses, and what
    /// `nc_ipc::client::Connection::registry` does.
    pub async fn registry(
        &mut self,
        locale: nc_catalog::Locale,
    ) -> Result<Vec<nc_ipc::client::Listed>, Unasked> {
        let asked = match self.connection().await {
            Ok(connection) => connection.registry(locale).await,
            Err(unasked) => Err(unasked),
        };
        self.kept(asked)
    }

    /// Tells the daemon `note`, which its kernel applies whole or not at all.
    ///
    /// # Errors
    ///
    /// What `nc_ipc::client::connect` refuses, and what
    /// `nc_ipc::client::Connection::note` does — the daemon's refusal among
    /// them.
    pub async fn note(&mut self, note: nc_ipc::Note) -> Result<(), Unasked> {
        let asked = match self.connection().await {
            Ok(connection) => connection.note(note).await,
            Err(unasked) => Err(unasked),
        };
        self.kept(asked)
    }
}
