//! The desktop interface the daemon starts, and how it proves it is that one
//! (`NOCTUA.md §11.1`, `§12.10`).
//!
//! **The daemon starts the desktop, detached and hidden** ([`Desktop`]): the
//! executable its install names beside the CLI and the daemon
//! (`nc_channel::Layout::desktop`), with no argument — the desktop starts with
//! its window hidden — its standard output null, its standard error
//! `<log>/desktop.err`, and its standard input a pipe holding a [`Secret`]
//! drawn for that one process, written whole and then closed
//! (`nc_platform::process::spawn_detached`). The daemon keeps the secret and
//! the process it started, and nothing else of it: the secret is never written
//! to disk, logged or sent. A desktop that runs on is not started again; one
//! that ended is started again the next time the daemon is asked to
//! ([`Desktop::wanted`]): when its kernel begins to serve, when a person's
//! connection announces a graphical environment, and before a press of the
//! Leader is dispatched, so a person who closed or killed it opens it again by
//! the Leader. **And one that ended having run [`RESTARTED_AFTER`] is started
//! again at once** ([`Desktop::ended`]): the daemon asks, once a connection
//! whose other end was that process ended, whether the process ended too — a
//! desktop's connections end with it, killed or crashed — so a hidden window is
//! ready again before the person asks for one, and a reopening after a crash
//! shows a window as a reopening after a close does (`NOCTUA.md §12.10`). **Never
//! through a loop of starts**: one that ended sooner — that cannot open its
//! window where it is started, or ends as it starts — waits for the next time
//! the daemon is asked, so the daemon starts at most one desktop of its own
//! accord each [`RESTARTED_AFTER`].
//!
//! **Where a window could be shown, and nowhere else** ([`environment_for`]):
//! on macOS and Windows the daemon runs inside the person's session, so the
//! desktop is started as the daemon is; on Linux the daemon is a user service
//! that may run with no display in its environment (§12.8), so the desktop is
//! started with the graphical environment a person's connection announced last
//! set over the daemon's own — or with the daemon's own where it names a
//! display — and not at all where neither names one: it is started once one is
//! announced.
//!
//! **A connection attaches as that desktop by proving both halves**
//! ([`Desktop::attaches`]): the secret, proven over the connection's own
//! handshake ([`nc_ipc::Secret::proves`]), so a proof is good on the connection
//! it was made for alone; and the process at the other end, as the system says
//! it, which must be the one the daemon started. A process that only speaks the
//! protocol has neither; one the daemon did not start has no secret; and one
//! that read the secret somewhere is, while it runs, not the process it was
//! handed to. The secret alone was not enough, nor the process alone: the
//! executable's path is the user's to replace, and a process of the user's can
//! start the real binary as its own child. **The process is compared by its
//! number**, which the system named when the connection was accepted and hands
//! out again once that process is gone: a connection its process handed to
//! another before it ended goes on naming the number, and passes the process
//! half once the daemon starts a desktop under it (below).
//!
//! # What this does not answer
//!
//! **A process running as the same user that tampers with the desktop
//! itself** (`AGENTS.md`, What is deliberately not claimed): it can read the
//! secret out of the desktop's memory or drive it — attach a debugger to it,
//! inject a library, send it synthetic input — replace its executable or the
//! service's definition before the daemon starts it, or announce a display of
//! its own. On a desktop operating system that is not a boundary that exists
//! between two processes of one user (`NOCTUA.md §2.4`); what the daemon holds
//! the desktop to keeps every process that only speaks the protocol — the CLI,
//! an MCP client, an agent, a plugin, a dispatched command — from confirming
//! anything.
//!
//! **A process number handed out again.** The process half compares the
//! number the system named at the connection's other end, never when that
//! process started: a process that read the secret, opened a connection, handed
//! it to another process and ended, leaves a connection naming a number the
//! system may give the next desktop the daemon starts, and that connection then
//! proves both halves. Reading the secret is already among what is not
//! answered above, so the process half adds nothing against a process that
//! did, once its number is reused.

use std::ffi::OsString;
use std::path::PathBuf;
use std::sync::{Mutex, PoisonError};

use core::time::Duration;
use std::time::Instant;

use nc_ipc::{Drawn, Graphical, Secret};
use nc_platform::clipboard::System;

/// How long a desktop the daemon started must have run for another to be
/// started at once when it ends ([`Desktop::ended`]): far longer than a
/// desktop that cannot open its window takes to end — a missing display, a
/// webview that will not start, each measured ending within a second of its
/// start — so a desktop that ends as it starts is started again only when the
/// daemon is next asked for one, and one that ends each time it has run this
/// long costs the machine one start a desktop takes, under a second's work,
/// each five seconds at most.
pub const RESTARTED_AFTER: Duration = Duration::from_secs(5);

/// How long the daemon waits, once a connection of the desktop it started
/// ended, for that process to be one that ended: a process's connections
/// close as it ends, a moment before the system says it has; and a desktop
/// that renewed a connection still runs once this has passed.
pub const ENDS_WITHIN: Duration = Duration::from_secs(1);

/// How often, within [`ENDS_WITHIN`], the daemon asks whether the desktop
/// ended.
pub const LOOKS_EVERY: Duration = Duration::from_millis(20);

/// The desktop interface a daemon starts, and the one it started last.
#[derive(Debug)]
pub struct Desktop {
    /// Its executable.
    executable: PathBuf,
    /// What it is started with.
    arguments: Vec<String>,
    /// Where its standard error goes.
    standard_error: PathBuf,
    /// How long one must have run to be started again at once when it ends:
    /// [`RESTARTED_AFTER`], save in a test that holds another bound.
    again_after: Duration,
    /// The one started last, while it may still run.
    started: Mutex<Option<Started>>,
}

/// One desktop the daemon started: its process, the secret it was handed,
/// and when it was started.
#[derive(Debug)]
struct Started {
    /// The process, reaped once it ends or is let go.
    process: nc_platform::process::Detached,
    /// The secret it was handed down its standard input.
    secret: Secret,
    /// When it was started.
    since: Instant,
}

/// What became of the desktop the daemon started last, asked of a process.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ended {
    /// That process is not the one the daemon started last, or none was.
    Other,
    /// It runs.
    Running,
    /// It ended, having run this long.
    After(Duration),
}

/// Whether a desktop that ended having run `ran` is started again at once,
/// where one must have run `again_after` ([`RESTARTED_AFTER`]).
#[must_use]
pub fn started_again_at_once(ran: Duration, again_after: Duration) -> bool {
    ran >= again_after
}

/// What came of asking for a desktop.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Wanted {
    /// One the daemon started runs, as this process.
    Running(u32),
    /// One was started now, as this process.
    Started(u32),
    /// None runs, and no window could be shown where the daemon is: nothing
    /// names a display.
    NoDisplay,
    /// None runs, and it could not be started — its executable is not
    /// installed, or the system refused.
    NotStarted,
}

impl Desktop {
    /// The desktop of the install `layout` lays out: its executable beside
    /// the daemon's, under the name the layout gives it, started with no
    /// argument.
    #[must_use]
    pub fn of(layout: &nc_channel::Layout) -> Self {
        Self::at(
            layout.install.join(format!(
                "{}{}",
                layout.desktop,
                nc_platform::EXECUTABLE_SUFFIX
            )),
            Vec::new(),
            layout.desktop_err.clone(),
        )
    }

    /// A desktop started as `executable` with `arguments`, its standard error
    /// `standard_error`. **For tests only**: a suite starts a stand-in of its
    /// own where the install's desktop is not built.
    #[cfg(any(test, feature = "test-support"))]
    #[doc(hidden)]
    #[must_use]
    pub fn for_tests(executable: PathBuf, arguments: Vec<String>, standard_error: PathBuf) -> Self {
        Self::at(executable, arguments, standard_error)
    }

    /// This desktop, started again at once only once one ran `again_after`
    /// rather than `RESTARTED_AFTER`. **For tests only**: a suite that
    /// holds a desktop's end to a bound of its own.
    #[cfg(any(test, feature = "test-support"))]
    #[doc(hidden)]
    #[must_use]
    pub const fn started_again_after(mut self, again_after: Duration) -> Self {
        self.again_after = again_after;
        self
    }

    /// The desktop at `executable`.
    const fn at(executable: PathBuf, arguments: Vec<String>, standard_error: PathBuf) -> Self {
        Self {
            executable,
            arguments,
            standard_error,
            again_after: RESTARTED_AFTER,
            started: Mutex::new(None),
        }
    }

    /// What became of the desktop started last, asked of the process `peer`:
    /// [`Ended::Other`] where `peer` is not it — another program's
    /// connection, or a desktop started before it — [`Ended::Running`] while
    /// it runs, and how long it had run once it ended.
    pub fn ended(&self, peer: u32) -> Ended {
        let mut started = self.started.lock().unwrap_or_else(PoisonError::into_inner);
        let Some(last) = started.as_mut().filter(|last| last.process.pid() == peer) else {
            return Ended::Other;
        };
        match last.process.ended() {
            Ok(None) => Ended::Running,
            Ok(Some(_)) => Ended::After(last.since.elapsed()),
            Err(_) => Ended::Other,
        }
    }

    /// Whether a desktop that ended having run `ran` is started again at once
    /// ([`started_again_at_once`], over this desktop's bound).
    #[must_use]
    pub fn again_at_once(&self, ran: Duration) -> bool {
        started_again_at_once(ran, self.again_after)
    }

    /// A desktop, started where none the daemon started runs and a window
    /// could be shown, in the graphical environment `announced` — the one a
    /// person's connection announced last, if one did — over the daemon's
    /// own, which `own` reads.
    pub fn wanted(
        &self,
        announced: Option<&Graphical>,
        own: &dyn Fn(&str) -> Option<OsString>,
    ) -> Wanted {
        let mut started = self.started.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(running) = started.as_mut()
            && matches!(running.process.ended(), Ok(None))
        {
            return Wanted::Running(running.process.pid());
        }
        *started = None;
        if !self.executable.is_file() {
            return Wanted::NotStarted;
        }
        let Some(environment) = environment_for(nc_platform::clipboard::SYSTEM, announced, own)
        else {
            return Wanted::NoDisplay;
        };
        let Ok(secret) = Secret::fresh() else {
            return Wanted::NotStarted;
        };
        let Ok(standard_error) = self.standard_error() else {
            return Wanted::NotStarted;
        };
        let pairs: Vec<(&str, &str)> = environment
            .iter()
            .map(|(name, value)| (name.as_str(), value.as_str()))
            .collect();
        let arguments: Vec<&str> = self.arguments.iter().map(String::as_str).collect();
        let handed = nc_platform::process::Handed {
            input: Some(secret.as_bytes()),
            environment: &pairs,
        };
        match nc_platform::process::spawn_detached(
            &self.executable,
            &arguments,
            standard_error,
            handed,
        ) {
            Ok(process) => {
                let pid = process.pid();
                *started = Some(Started {
                    process,
                    secret,
                    since: Instant::now(),
                });
                Wanted::Started(pid)
            }
            Err(_) => Wanted::NotStarted,
        }
    }

    /// The file the desktop's standard error goes to: made new and private
    /// for each desktop started, as the CLI makes the daemon's, in a log
    /// directory made private where it is not there.
    fn standard_error(&self) -> std::io::Result<std::fs::File> {
        if let Some(log) = self.standard_error.parent()
            && !log.is_dir()
        {
            nc_platform::create_private_directory(log)?;
        }
        match std::fs::remove_file(&self.standard_error) {
            Err(error) if error.kind() != std::io::ErrorKind::NotFound => return Err(error),
            _ => {}
        }
        nc_platform::create_private(&self.standard_error)
    }

    /// The process of the desktop started last, while it runs; none starts.
    #[cfg(test)]
    pub(crate) fn running(&self) -> Option<u32> {
        let mut started = self.started.lock().unwrap_or_else(PoisonError::into_inner);
        let running = started.as_mut()?;
        matches!(running.process.ended(), Ok(None)).then(|| running.process.pid())
    }

    /// Whether the connection whose other end is the process `peer`, and
    /// whose handshake drew `drawn`, is the desktop the daemon started, by
    /// `proof`: the process the daemon started last, still running, and a
    /// proof of the secret it was handed, made for this connection.
    ///
    /// **Both, or the connection is no desktop's**: the secret proven by
    /// another process, the right process proving another secret, or either
    /// once the desktop ended, attaches nothing.
    pub fn attaches(&self, peer: Option<u32>, proof: &[u8; 32], drawn: &Drawn) -> bool {
        let mut started = self.started.lock().unwrap_or_else(PoisonError::into_inner);
        let Some(running) = started.as_mut() else {
            return false;
        };
        let alive = matches!(running.process.ended(), Ok(None));
        alive && peer == Some(running.process.pid()) && running.secret.proves(proof, drawn)
    }
}

/// The variables a desktop is started with over the daemon's own on `system`,
/// or nothing where no window could be shown.
///
/// **On Linux, a display named**: the environment `announced` when a person's
/// connection announced one — its variables set over the daemon's — or none
/// of its own set where the daemon's own, which `own` reads, names a display;
/// and nothing where neither names one. **And there `WebKitGTK`'s compositing
/// mode turned off**, whichever names the display ([`webview_environment`]).
/// **On macOS and Windows, none set**: the daemon runs inside the person's
/// session there, and its children with it.
pub fn environment_for(
    system: System,
    announced: Option<&Graphical>,
    own: &dyn Fn(&str) -> Option<OsString>,
) -> Option<Vec<(String, String)>> {
    let webview = || {
        webview_environment(system)
            .iter()
            .map(|(name, value)| ((*name).to_owned(), (*value).to_owned()))
    };
    match system {
        System::MacOs | System::Windows => Some(Vec::new()),
        System::Linux => {
            if let Some(announced) = announced {
                return Some(
                    announced
                        .pairs()
                        .map(|(name, value)| (name.to_owned(), value.to_owned()))
                        .chain(webview())
                        .collect(),
                );
            }
            Graphical::DISPLAYS
                .iter()
                .any(|name| own(name).is_some_and(|value| !value.is_empty()))
                .then(|| webview().collect())
        }
    }
}

/// The variables the system's webview is started with in a desktop on
/// `system`, set over whatever else it is started with: **on Linux,
/// `WebKitGTK`'s compositing mode off**, and none elsewhere.
///
/// **A window kept hidden is shown at once there only so.** Compositing,
/// `WebKitGTK` sets its drawing up on the GPU's context when the window is
/// first shown, not when it is made, so the window the daemon keeps ready
/// paid that at its first show — about 300 ms where the GPU is drawn by
/// software, as under `Xvfb` and on the hosted Linux runner, and 62 ms
/// against 18 on a machine's own GPU, measured as a reopening after a crash
/// (`NOCTUA.md §12.10`). The desktop draws its pages as a document drawn by
/// the CPU then, which is what they are. **Its own variables cannot be set by
/// the desktop itself**, since setting a process's environment while it runs
/// is `unsafe` and the desktop forbids `unsafe`, nor through `wry`, which
/// offers no setting for it; so whatever starts a desktop sets them: the
/// daemon here, and the window's benchmark as the daemon does.
#[must_use]
pub const fn webview_environment(system: System) -> &'static [(&'static str, &'static str)] {
    match system {
        System::Linux => &[("WEBKIT_DISABLE_COMPOSITING_MODE", "1")],
        System::MacOs | System::Windows => &[],
    }
}

/// The word a child of this test binary started as a desktop that only
/// waits finds among its arguments.
#[cfg(test)]
const WAITS: &str = "nc-daemon-desktop-waits";

/// A desktop that is this test binary, waiting for the file `ends`.
///
/// Started, it reads its input and waits for `ends` — or the suites'
/// patience — then ends, its standard error `standard_error`. **For this
/// crate's tests**: a desktop a test can start and end at will, which
/// attaches nothing.
#[cfg(test)]
pub(crate) fn waiting_for(ends: &std::path::Path, standard_error: PathBuf) -> Desktop {
    waiting_at(
        std::env::current_exe().expect("this test binary"),
        ends,
        standard_error,
    )
}

/// A desktop that waits for the file `ends`, as [`waiting_for`] starts one,
/// started as `executable` — this test binary under another name, which a
/// test may take away and give back.
#[cfg(test)]
pub(crate) fn waiting_at(
    executable: PathBuf,
    ends: &std::path::Path,
    standard_error: PathBuf,
) -> Desktop {
    Desktop::for_tests(
        executable,
        [
            "--exact",
            "desktop::tests::a_desktop_attaches_by_its_own_process_proving_its_own_secret",
            "--nocapture",
            "--test-threads=1",
            "--skip",
            WAITS,
            "--skip",
        ]
        .map(str::to_owned)
        .into_iter()
        .chain([ends.to_string_lossy().into_owned()])
        .collect(),
        standard_error,
    )
}

#[cfg(test)]
mod tests {
    use std::ffi::OsString;
    use std::path::Path;

    use core::time::Duration;

    use nc_catalog::ErrorCode;
    use nc_ipc::{Answer, Graphical, Request};
    use nc_platform::clipboard::System;

    use super::environment_for;

    /// What tells a child of this test binary to serve an install, with this
    /// test binary as the desktop it starts: the install beside the path it
    /// holds.
    const SERVES: &str = "NC_DAEMON_DESKTOP_SERVES";

    /// The word a child of this test binary started as the desktop finds
    /// among its arguments.
    const STANDS_IN: &str = "nc-daemon-desktop-stand-in";

    /// The test this binary runs as each of its children.
    const THIS_TEST: &str = "desktop::tests::a_desktop_the_daemon_started_attaches_and_answers_what_waits_and_nothing_else_does";

    /// The file the stand-in writes in the install's state directory once it
    /// attached.
    const ATTACHED: &str = "stand-in.attached";

    /// The file the second stand-in writes there once it attached.
    const AGAIN: &str = "stand-in.again";

    /// How many held calls the stand-in answers before it ends.
    const ANSWERS: u32 = 4;

    /// The file the first stand-in writes once it answered what it answers,
    /// before it ends: a stand-in started while it is there is the second.
    const ANSWERED: &str = "stand-in.answered";

    /// A plugin manifest granting the reference plugin what its commands use.
    const GRANTED: &str = "id = \"noctua:reference\"\nnamespace = \"reference\"\ncapabilities = \
                           [\"context\", \"store\", \"blobs.read\", \"blobs.write\", \
                           \"commands.dispatch\", \"commands.begin\", \"events.publish\", \
                           \"ui\", \"timers\"]\n";

    /// The arguments a child of this test binary runs this test alone with.
    fn this_test_alone() -> Vec<String> {
        ["--exact", THIS_TEST, "--nocapture", "--test-threads=1"]
            .map(str::to_owned)
            .to_vec()
    }

    /// The desktop the daemon starts: what it was handed down its standard
    /// input read to its end, and a connection to the daemon attached by it.
    ///
    /// **The first**: a second connection of its own attached, then refused
    /// an attach asked again, and closed; then each call held for a
    /// confirmation answered as it comes — the first and the third confirmed,
    /// the second and the fourth declined — and the end, told by
    /// [`ANSWERED`]. **The second**, started once that is told: attached, it
    /// answers nothing, and watches until the daemon goes.
    fn stand_in() {
        use std::io::Read as _;
        let mut bytes = Vec::new();
        std::io::stdin()
            .read_to_end(&mut bytes)
            .expect("the secret is read");
        let secret = nc_ipc::Secret::from_bytes(
            <[u8; 32]>::try_from(bytes.as_slice()).expect("32 bytes were handed"),
        );
        let executable = std::env::var_os(SERVES).expect("the install served");
        let found = nc_channel::found::beside(Path::new(&executable)).expect("the install reads");
        let second = found.layout.state.join(ANSWERED).exists();
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("a runtime");
        runtime.block_on(async {
            let mut connection = nc_ipc::client::connect(&found)
                .await
                .expect("the daemon is reached");
            connection.attach(&secret).await.expect("attached");
            if !second {
                let mut again = nc_ipc::client::connect(&found)
                    .await
                    .expect("the daemon is reached again");
                again
                    .attach(&secret)
                    .await
                    .expect("a second connection of the desktop attaches");
                match again.attach(&secret).await {
                    Err(nc_ipc::client::Unasked::Refused(refusal))
                        if refusal.code == ErrorCode::DaemonAttachRefused => {}
                    other => panic!("a connection attached already attached again: {other:?}"),
                }
                assert!(
                    again.ask(&Request::Status).await.is_err(),
                    "an attach refused closes its connection"
                );
            }
            nc_platform::create_private(&found.layout.state.join(if second {
                AGAIN
            } else {
                ATTACHED
            }))
            .expect("the attach is told");
            if second {
                let mut seen = None;
                let deadline = tokio::time::Instant::now() + crate::testing::PATIENCE;
                while tokio::time::Instant::now() < deadline {
                    match connection.watch(seen, Duration::from_secs(5)).await {
                        Ok(changed) => seen = Some(changed.revision),
                        Err(_) => break,
                    }
                }
                return;
            }
            let (mut seen, mut answered) = (None, 0);
            let deadline = tokio::time::Instant::now() + crate::testing::PATIENCE;
            while answered < ANSWERS && tokio::time::Instant::now() < deadline {
                let changed = connection
                    .watch(seen, Duration::from_secs(5))
                    .await
                    .expect("watched");
                seen = Some(changed.revision);
                let held = changed
                    .state
                    .and_then(nc_canon::Value::into_object)
                    .and_then(|mut state| state.remove("confirmations"))
                    .and_then(nc_canon::Value::into_array)
                    .and_then(|held| held.into_iter().next());
                if let Some(nc_canon::Value::Integer(serial)) = held {
                    let serial = u64::try_from(serial).expect("a serial");
                    connection
                        .settle(serial, answered % 2 == 0)
                        .await
                        .expect("answered");
                    answered += 1;
                }
            }
            nc_platform::create_private(&found.layout.state.join(ANSWERED))
                .expect("the answers are told");
        });
    }

    /// Once the stand-in said it attached, within the suites' patience.
    fn attached_within(installed: &crate::testing::Installed) {
        told_within(installed, ATTACHED, "the desktop never attached");
    }

    /// Once the file `told` is in the install's state directory, within the
    /// suites' patience, failing as `otherwise` says.
    fn told_within(installed: &crate::testing::Installed, told: &str, otherwise: &str) {
        let told = installed.layout.state.join(told);
        let deadline = std::time::Instant::now() + crate::testing::PATIENCE;
        while !told.exists() {
            assert!(
                std::time::Instant::now() < deadline,
                "{otherwise}: {}",
                std::fs::read_to_string(&installed.layout.desktop_err).unwrap_or_default()
            );
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    /// Once the serials the daemon's watched state holds as held for the
    /// person's confirmation, as `person` watches them, are not none.
    async fn something_held(person: &mut nc_ipc::Client) {
        let deadline = tokio::time::Instant::now() + crate::testing::PATIENCE;
        let mut seen = None;
        loop {
            assert!(
                tokio::time::Instant::now() < deadline,
                "no call was held in time"
            );
            let request = Request::Watch {
                seen,
                wait_ms: 1_000,
            };
            let Answer::Changed { revision, state } = asked(person, request).await else {
                panic!("a watch was answered otherwise");
            };
            seen = Some(revision);
            let held = state
                .and_then(nc_canon::Value::into_object)
                .and_then(|mut state| state.remove("confirmations"))
                .and_then(nc_canon::Value::into_array)
                .is_some_and(|held| !held.is_empty());
            if held {
                return;
            }
        }
    }

    /// How many times the daemon `installed` serves logged a connection
    /// refused with `code`, on its standard error.
    fn refused_and_logged(installed: &crate::testing::Installed, code: ErrorCode) -> usize {
        installed
            .standard_error()
            .lines()
            .filter(|line| {
                line.contains("\"_msg\":\"ipc.refused\"")
                    && line.contains(&format!("\"code\":\"{}\"", code.code()))
            })
            .count()
    }

    /// The answer `request` is given on `client`.
    async fn asked(client: &mut nc_ipc::Client, request: Request) -> Answer {
        client.ask(&request).await.expect("answered")
    }

    /// MCP switched on from the CLI of `found`'s install, in `english`, while
    /// the stand-in answers: the third call held is confirmed and the fourth
    /// declined, and the switch off between them is never held.
    fn mcp_waits_for_the_desktop(found: &nc_channel::found::Found, english: &nc_cli::Env) {
        let words = |words: &[&str]| {
            words
                .iter()
                .map(std::ffi::OsString::from)
                .collect::<Vec<_>>()
        };
        let mcp = || {
            let read = nc_cli::run(&words(&["--json", "settings.mcp.read"]), found, english);
            assert_eq!(read.code(), 0, "{read:?}");
            read.stdout
        };
        let switched_on = nc_cli::run(&words(&["settings.mcp.set", "--on"]), found, english);
        assert_eq!(switched_on.code(), 0, "{switched_on:?}");
        assert!(mcp().contains(r#""on":true"#), "confirmed, MCP is on");
        let switched_off = nc_cli::run(&words(&["settings.mcp.set", "--on=false"]), found, english);
        assert_eq!(switched_off.code(), 0, "{switched_off:?}");
        let refused_on = nc_cli::run(&words(&["settings.mcp.set", "--on"]), found, english);
        assert_eq!(refused_on.code(), 15, "{refused_on:?}");
        assert!(
            refused_on
                .stderr
                .contains(ErrorCode::KernelMcpDeclined.code()),
            "{}",
            refused_on.stderr
        );
        assert!(mcp().contains(r#""on":false"#), "declined, MCP stays off");
    }

    /// A held call answered on `person`'s connection, which did not attach,
    /// is refused with `NC-DMN-0018`; and an attach with a proof of no secret,
    /// on a connection of its own to `daemon`, with `NC-DMN-0017`, and closed.
    async fn refused_where_not_attached(
        daemon: &mut crate::testing::Running,
        person: &mut nc_ipc::Client,
    ) {
        match asked(person, Request::Confirm { pending: 1 }).await {
            Answer::Refused(refusal) => {
                assert_eq!(refusal.code, ErrorCode::DaemonNotAttached, "{refusal:?}");
            }
            other => panic!("a connection not attached answered a held call: {other:?}"),
        }
        let (mut impostor, _) = daemon.connected().await;
        match asked(&mut impostor, Request::AttachDesktop { proof: [0; 32] }).await {
            Answer::Refused(refusal) => {
                assert_eq!(refusal.code, ErrorCode::DaemonAttachRefused, "{refusal:?}");
            }
            other => panic!("a proof of no secret attached: {other:?}"),
        }
        assert!(
            impostor.ask(&Request::Status).await.is_err(),
            "a refused attach closes its connection"
        );
    }

    /// A run of the CLI ended by the daemon's stop while its call was held.
    ///
    /// `held` ended in 14 with `NC-KERN-0029`, the stop asked `after` ago,
    /// well before `confirmation_ttl_ms`.
    fn ended_by_the_stop(held: &nc_cli::Outcome, after: Duration) {
        assert_eq!(held.code(), 14, "{held:?}");
        assert!(
            held.stderr
                .contains(ErrorCode::KernelNotConfirmedInTime.code()),
            "{}",
            held.stderr
        );
        let ttl = Duration::from_millis(nc_catalog::KERNEL.confirmation_ttl_ms);
        assert!(
            after < ttl / 2,
            "a stop ended the held call's wait only after {after:?}"
        );
    }

    /// A desktop the daemon started attaches, and answers what waits for the
    /// person; nothing else does.
    ///
    /// **Over a daemon a child of this test binary serves**, its desktop
    /// another child — this test binary again, handed its secret down its
    /// standard input. Once an environment naming a display is announced the
    /// daemon starts it, and it attaches by that secret, from that process —
    /// a second connection of its own attaching too, and refused an attach
    /// asked again with `NC-DMN-0017` and closed. Then an irreversible command
    /// from the CLI waits for it and runs once it confirms, ending in 0; the
    /// next it declines ends in 15 with `NC-KERN-0030`. **MCP switched on from
    /// the CLI waits for it the same way** (`NOCTUA.md §12.15`): confirmed, it
    /// ends in 0 and MCP reads on; switched off, it is never held and ends in
    /// 0 at once; switched on again and declined, it ends in 15 with
    /// `NC-KERN-0034` and MCP reads off. **It is started again at once once
    /// it ended**: its connections end with it, and the daemon then starts
    /// another, which attaches — a daemon told to start one again however
    /// long the one that ended ran, so the first's end alone starts it, and no
    /// press of the Leader. A person's connection that did not attach answering a held
    /// call is refused with `NC-DMN-0018`, and one attaching with a proof of no
    /// secret is refused with `NC-DMN-0017` and closed. **A stop ends a held
    /// call's wait**: an irreversible command from the CLI held while the
    /// desktop started again answers nothing ends in 14 with `NC-KERN-0029`
    /// once the person stops the daemon, well before `confirmation_ttl_ms`.
    /// The daemon logged each refused attach and each answer refused as
    /// `ipc.refused` with its code: `NC-DMN-0017` twice, `NC-DMN-0018` once.
    #[test]
    fn a_desktop_the_daemon_started_attaches_and_answers_what_waits_and_nothing_else_does() {
        if std::env::args().any(|argument| argument == STANDS_IN) {
            stand_in();
            return;
        }
        let this = std::env::current_exe().expect("this test binary");
        if let Some(executable) = std::env::var_os(SERVES) {
            let found = nc_channel::found::beside(Path::new(&executable)).expect("the install");
            let mut arguments = this_test_alone();
            arguments.extend(["--skip".to_owned(), STANDS_IN.to_owned()]);
            // Started again at once whenever one ends, however long it ran,
            // so the second is started by the first's end alone.
            let desktop = super::Desktop::for_tests(this, arguments, found.layout.desktop_err)
                .started_again_after(Duration::ZERO);
            crate::run::serve_with(Path::new(&executable), desktop).expect("the daemon ran");
            return;
        }
        let installed = crate::testing::Installed::new(&this);
        installed.without_a_central_log();
        installed.install_plugin(
            "reference",
            GRANTED,
            &crate::testing::entries_of("reference"),
            &nc_kernel::component_for_tests("reference"),
        );
        let alone = this_test_alone();
        let alone: Vec<&str> = alone.iter().map(String::as_str).collect();
        let mut daemon =
            installed.spawn_as(&this, &alone, &[(SERVES, installed.executable.as_os_str())]);
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
            .expect("a runtime");
        let mut person = runtime.block_on(async {
            let (mut person, _) = daemon.connected().await;
            let running = "\"state\":\"running\"";
            let deadline = tokio::time::Instant::now() + crate::testing::PATIENCE;
            loop {
                match asked(&mut person, Request::Status).await {
                    Answer::Status(status) if status.to_canonical().contains(running) => break,
                    _ => assert!(tokio::time::Instant::now() < deadline, "it never ran"),
                }
                tokio::time::sleep(Duration::from_millis(20)).await;
            }
            let display = Graphical::new([("DISPLAY", ":99")]).expect("an environment");
            assert_eq!(
                asked(&mut person, Request::Display(display)).await,
                Answer::Displayed
            );
            person
        });
        attached_within(&installed);
        let found = nc_channel::found::beside(&installed.executable).expect("the install reads");
        let line = |note: &str| {
            ["reference.irreversible.do", "--note", note]
                .map(std::ffi::OsString::from)
                .to_vec()
        };
        let english = nc_cli::Env::of(|name| (name == "LANG").then(|| "en_US.UTF-8".to_owned()));
        let confirmed = nc_cli::run(&line("photo"), &found, &english);
        assert_eq!(confirmed.code(), 0, "{confirmed:?}");
        let declined = nc_cli::run(&line("diary"), &found, &english);
        assert_eq!(declined.code(), 15, "{declined:?}");
        assert!(
            declined.stderr.contains(ErrorCode::KernelDeclined.code()),
            "{}",
            declined.stderr
        );
        mcp_waits_for_the_desktop(&found, &english);
        told_within(&installed, ANSWERED, "the desktop never answered");
        told_within(
            &installed,
            AGAIN,
            "no desktop was started again once the one that answered ended",
        );
        runtime.block_on(refused_where_not_attached(&mut daemon, &mut person));
        let holding = {
            let (found, english) = (found.clone(), english.clone());
            std::thread::spawn(move || nc_cli::run(&line("photo"), &found, &english))
        };
        runtime.block_on(async {
            something_held(&mut person).await;
            let stopped = std::time::Instant::now();
            assert_eq!(asked(&mut person, Request::Stop).await, Answer::Stopping);
            let held = holding.join().expect("the CLI ran");
            ended_by_the_stop(&held, stopped.elapsed());
            assert_eq!(
                daemon.ended().await,
                Some(0),
                "{}",
                installed.standard_error()
            );
        });
        assert_eq!(
            (
                refused_and_logged(&installed, ErrorCode::DaemonAttachRefused),
                refused_and_logged(&installed, ErrorCode::DaemonNotAttached),
            ),
            (2, 1),
            "{}",
            installed.standard_error()
        );
    }

    /// A scratch directory of this test's, removed however the test leaves.
    struct Scratch(std::path::PathBuf);

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    impl Scratch {
        /// A private directory of its own, under the temporary one.
        fn new() -> Self {
            let root = std::env::temp_dir().join(format!("nc-dsk-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&root);
            nc_platform::create_private_directory(&root).expect("a scratch");
            Self(root)
        }
    }

    /// A desktop that is not there is not started, and nothing of it is
    /// made; one started runs once,
    /// and attaches a connection only by its own process proving its own
    /// secret for that connection.
    ///
    /// **Both halves, each held alone**: the child this test binary starts as
    /// the desktop — it reads its input and waits for the file its last
    /// argument names — is started once and asked for again as running, the
    /// same process; a proof of its secret over a connection's nonces attaches
    /// that connection from its process, and not from another process, from no
    /// process the system named, over another connection's nonces, nor as a
    /// proof of another secret; and once it ended, nothing attaches. **Its end
    /// is asked of its own process alone**: running, then ended, and another
    /// process's end never its.
    #[test]
    fn a_desktop_attaches_by_its_own_process_proving_its_own_secret() {
        if std::env::args().any(|argument| argument == super::WAITS) {
            use std::io::Read as _;
            let mut secret = Vec::new();
            let _ = std::io::stdin().read_to_end(&mut secret);
            let ends = std::env::args().next_back().expect("the file it waits for");
            let deadline = std::time::Instant::now() + crate::testing::PATIENCE;
            while !Path::new(&ends).exists() && std::time::Instant::now() < deadline {
                std::thread::sleep(Duration::from_millis(20));
            }
            return;
        }
        let scratch = Scratch::new();
        let scratch = &scratch.0;
        let x = |name: &str| (name == "DISPLAY").then(|| OsString::from(":0"));
        let missing = super::Desktop::for_tests(
            scratch.join("not-there"),
            Vec::new(),
            scratch.join("missing.err"),
        );
        assert_eq!(missing.wanted(None, &x), super::Wanted::NotStarted);
        assert!(
            !scratch.join("missing.err").exists(),
            "nothing of a desktop not installed is made, its standard error included"
        );
        let desktop = super::waiting_for(&scratch.join("ends"), scratch.join("desktop.err"));
        let super::Wanted::Started(pid) = desktop.wanted(None, &x) else {
            panic!("the desktop was not started");
        };
        assert_eq!(desktop.wanted(None, &x), super::Wanted::Running(pid));
        assert_eq!(desktop.ended(pid), super::Ended::Running);
        assert_eq!(
            desktop.ended(pid + 1),
            super::Ended::Other,
            "another process's end is not this desktop's"
        );
        let drawn = nc_ipc::Drawn::new([1; 32], [2; 32]);
        let proof = desktop
            .started
            .lock()
            .expect("nothing panics holding it")
            .as_ref()
            .expect("started")
            .secret
            .proof(&drawn);
        assert!(desktop.attaches(Some(pid), &proof, &drawn));
        assert!(
            !desktop.attaches(Some(pid + 1), &proof, &drawn),
            "another process"
        );
        assert!(!desktop.attaches(None, &proof, &drawn), "no process named");
        let another = nc_ipc::Drawn::new([1; 32], [3; 32]);
        assert!(
            !desktop.attaches(Some(pid), &proof, &another),
            "another connection's nonces"
        );
        let stranger = nc_ipc::Secret::fresh().expect("a secret").proof(&drawn);
        assert!(
            !desktop.attaches(Some(pid), &stranger, &drawn),
            "another secret"
        );
        drop(nc_platform::create_private(&scratch.join("ends")).expect("the end is told"));
        let deadline = std::time::Instant::now() + crate::testing::PATIENCE;
        while desktop.attaches(Some(pid), &proof, &drawn) {
            assert!(std::time::Instant::now() < deadline, "it never ended");
            std::thread::sleep(Duration::from_millis(20));
        }
        assert!(
            matches!(desktop.ended(pid), super::Ended::After(_)),
            "an ended desktop is said to have ended"
        );
        assert_eq!(desktop.ended(pid + 1), super::Ended::Other);
    }

    /// A desktop that ended is started again at once once it had run its
    /// bound, and not a moment sooner; and the bounds are the ones written,
    /// each wait shorter than the one it waits within.
    #[test]
    fn a_desktop_is_started_again_at_once_once_it_ran_its_bound() {
        let bound = super::RESTARTED_AFTER;
        let a_moment = Duration::from_millis(1);
        let short = bound
            .checked_sub(a_moment)
            .expect("a bound longer than a moment");
        assert!(super::started_again_at_once(bound, bound), "at its bound");
        assert!(super::started_again_at_once(bound + a_moment, bound));
        assert!(
            !super::started_again_at_once(short, bound),
            "a moment short of its bound"
        );
        assert!(!super::started_again_at_once(Duration::ZERO, bound));
        assert!(super::started_again_at_once(Duration::ZERO, Duration::ZERO));
        assert_eq!(
            (bound, super::ENDS_WITHIN, super::LOOKS_EVERY),
            (
                Duration::from_secs(5),
                Duration::from_secs(1),
                Duration::from_millis(20)
            ),
            "the bounds `NOCTUA.md §12.10` and this module's header state"
        );
        assert!(super::LOOKS_EVERY < super::ENDS_WITHIN);
        assert!(super::ENDS_WITHIN < bound);
        let desktop = super::Desktop::for_tests(
            std::path::PathBuf::from("not-there"),
            Vec::new(),
            std::path::PathBuf::from("not-there.err"),
        );
        assert!(desktop.again_at_once(bound));
        assert!(!desktop.again_at_once(short));
        let held = desktop.started_again_after(Duration::ZERO);
        assert!(held.again_at_once(Duration::ZERO));
        assert_eq!(held.ended(1), super::Ended::Other, "none was started");
    }

    /// A desktop is started where a window could be shown, with the
    /// environment announced last set over the daemon's, on every system.
    ///
    /// **Linux names a display or starts nothing**: the environment announced
    /// is set whole, whatever the daemon's names; with none announced, the
    /// daemon's own is enough where it names an X or a Wayland display, and
    /// one naming neither — or naming one empty — starts nothing. Either way
    /// `WebKitGTK`'s compositing mode is turned off there, after what was
    /// announced, so nothing announced turns it on again. macOS and Windows
    /// start one as the daemon was started, announced or not.
    #[test]
    fn a_desktop_is_started_where_a_window_could_be_shown_in_the_environment_announced() {
        let announced = Graphical::new([
            ("WAYLAND_DISPLAY", "wayland-1"),
            ("XDG_RUNTIME_DIR", "/run/u"),
        ])
        .expect("an environment");
        let none = |_: &str| None;
        let x = |name: &str| (name == "DISPLAY").then(|| OsString::from(":0"));
        let wayland = |name: &str| (name == "WAYLAND_DISPLAY").then(|| OsString::from("w-0"));
        let empty = |name: &str| (name == "DISPLAY").then(OsString::new);
        let other = |name: &str| (name == "XAUTHORITY").then(|| OsString::from("/a"));
        let compositing_off = || ("WEBKIT_DISABLE_COMPOSITING_MODE".to_owned(), "1".to_owned());
        let set = Some(vec![
            ("WAYLAND_DISPLAY".to_owned(), "wayland-1".to_owned()),
            ("XDG_RUNTIME_DIR".to_owned(), "/run/u".to_owned()),
            compositing_off(),
        ]);
        for own in [&none as &dyn Fn(&str) -> Option<OsString>, &x, &other] {
            assert_eq!(
                environment_for(System::Linux, Some(&announced), own),
                set,
                "what was announced is set whole, and compositing turned off after it"
            );
        }
        assert_eq!(
            environment_for(System::Linux, None, &x),
            Some(vec![compositing_off()])
        );
        assert_eq!(
            environment_for(System::Linux, None, &wayland),
            Some(vec![compositing_off()])
        );
        for own in [&none as &dyn Fn(&str) -> Option<OsString>, &empty, &other] {
            assert_eq!(
                environment_for(System::Linux, None, own),
                None,
                "no display named, no desktop started"
            );
        }
        for system in [System::MacOs, System::Windows] {
            for announced in [None, Some(&announced)] {
                assert_eq!(
                    environment_for(system, announced, &none),
                    Some(Vec::new()),
                    "{system:?}"
                );
            }
            assert!(
                super::webview_environment(system).is_empty(),
                "the window's benchmark starts {system:?}'s as the daemon does"
            );
        }
    }
}
