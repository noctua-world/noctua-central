//! The shipped window over a real daemon, measured against the startup and
//! response targets (`NOCTUA.md §12.10`; acceptance criterion 3): how long a
//! window takes to be shown and take keys with no daemon running, shown again
//! once hidden and once closed with one running, how long its response to a
//! key in the prompt line, a filter step and a focus change takes to be
//! drawn, and how long a window takes to be shown once the one before it
//! crashed.
//!
//! **A real daemon and the real binary**, as the window's other suites run
//! them: the daemon is a child of this suite's own binary told to serve a
//! scratch install (`nc_daemon::testing`), and the built `noctua-desktop` is
//! linked beside that install's manifest and started on a display the test is
//! handed (`nc_platform::testing::Display`: on Linux an `Xvfb` of its own, the
//! session's own on macOS and Windows), **with `--bench`**
//! (`nc_desktop::host::bench`), so it says the first frame it draws after each
//! show with the keyboard on the prompt and takes the steps its standard
//! input asks for, timing each in its
//! page (`nc_desktop::bench`). The suite asks as the CLI does, by commands
//! through the one client the window itself asks with
//! (`nc_desktop::client::Asker`), and times each show from the moment it sends
//! `leader.tap` — the command a Leader's press runs — to the moment it reads
//! the window's line saying that frame was drawn with the keyboard on the
//! prompt.
//!
//! **What is measured, in order**:
//!
//! - **A cold start**, each from no daemon and no window running: from the
//!   moment the daemon is started to the window's first frame after it is
//!   shown, the window started once the daemon answers — when a daemon starts
//!   its own (`nc_daemon::desktop`) — and `leader.tap` sent then, a person's
//!   press waiting for the daemon to answer it. **Each starts from the state
//!   the one before kept**: the daemon before it is stopped as `noctua stop`
//!   stops one, which keeps the interface's state before it ends, never
//!   killed between two of the pumps that keep it — a kill there restores a
//!   window shown with the keyboard on the prompt, and the Leader then opens
//!   the leader menu — and the state each restores is read before the Leader
//!   is sent, and held to have every window hidden.
//! - **A show**, the window hidden by `window.hide`, and **a reopening**,
//!   hidden by `window.close`, which hides the last window: each from
//!   `leader.tap` to the frame drawn, with the daemon running and the window
//!   ready, in turn, a tenth of a second after the window said it was hidden.
//!   **And a show the window draws with the keyboard elsewhere is said so**:
//!   shown by `window.show` with the keyboard put on the modeline, its frame
//!   is held to say the prompt does not hold it, so a sample's `prompt` is
//!   the page's word on where the keyboard is and not one it always says.
//! - **The steps**: a letter typed into the prompt line where it filters
//!   nothing, one typed where it filters the command list, one typed where it
//!   filters the registries page in the workspace area, and the keyboard
//!   moved between the prompt line and the modeline, each timed by the page,
//!   **each answered step held to take no less than the frame that drew it,
//!   and some frame of each kind held to take time**, so a time that left its
//!   frame out, or was none, fails in every run.
//! - **A reopening after a crash**: the window is the daemon's own from here
//!   on — the daemon started told to start its desktop with `--bench`
//!   (`nc_daemon::run::serve_with`), whose first line is the process it is
//!   (`nc_desktop::bench::began`) — hidden, having run as long as the daemon
//!   asks before it starts another of its own accord
//!   (`nc_daemon::desktop::RESTARTED_AFTER`), and killed as a crash ends one,
//!   through the one door that holds a process to its record
//!   (`nc_platform::process::Verified`); the window the daemon then starts at
//!   once, hidden and ready, is shown by `leader.tap`, timed to its frame drawn,
//!   read off the file its standard error is as it grows. **On macOS each was
//!   drawn out of sight before its first show** and put away as it was
//!   (`nc_platform::webview::Unseen`) once its page said it drew a frame
//!   there and `WebKit`, asked then to repaint that page, said it presented
//!   that drawing (`nc_platform::webview::repaint`), and said hidden only then
//!   (`nc_desktop::host::asks_its_witness`), so the Leader is sent there to a
//!   window no longer drawn out of sight: the suite holds every one of them
//!   there to have been drawn so, its page to have said it drew, `WebKit` to
//!   have said it repainted the page and the window to have been put away,
//!   in that order and before the Leader was sent — so a window put away at
//!   its page's word alone, which was measured said before the window drew
//!   (`nc_desktop::page::DREW`), fails it — and none on any other system to
//!   have said any of it (`nc_desktop::bench::ready_when_tapped`).
//!
//! **And where each cold start's and each reopening after a crash's time
//! went**: the window's own moments, which it says with `--bench`
//! (`nc_desktop::bench::Moment`) on the system's clock — held, in every run,
//! to be said, each no earlier than the one before — beside the suite's own:
//! the daemon answering, its store opened as its status says, its kernel
//! running, the Leader's command sent and the frame drawn.
//!
//! **What becomes of the numbers is the gate's.** Asked by `cargo xtask check
//! --bench` — `NC_DESKTOP_BENCH` naming a directory, and `NC_DESKTOP_BENCH_TAKES`
//! how many samples of each scenario, the counts the gate judges them by — the
//! suite takes every sample the benchmark judges and writes them to its file
//! of samples there, one row each, in microseconds, and the phases of each
//! cold start and reopening after a crash to its file of phases, and
//! `xtask/src/bench.rs` reads them, refuses a scenario holding any other
//! count, writes their percentiles beside them, judges each against its
//! target and says each sample's phases in its log. Run by the
//! gate itself, it takes a few of each and judges no time at all: it holds
//! only that every sample is taken — each show drawn with the keyboard on the
//! prompt, each step answered — so the benchmark cannot rot between the runs
//! that judge it.
//!
//! **The window is handed a home of its own**, as in the window's other
//! suites, and is held to write nothing in it.
//!
//! It spawns a process, so no mutation command runs it.

use std::ffi::{OsStr, OsString};
use std::fmt::Write as _;
use std::io::{BufRead as _, Write as _};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

use nc_canon::Value;
use nc_daemon::testing::{Installed, PATIENCE, Running};

/// What tells a child of this binary to serve the install it names.
const SERVES: &str = "NC_DESKTOP_BENCH_SERVES";

/// What names the directory the samples are written to, which `cargo xtask
/// check --bench` sets; unset, the suite takes a few of each and writes none.
const WRITES: &str = "NC_DESKTOP_BENCH";

/// What says how many samples of each scenario to take where the samples are
/// written, which `cargo xtask check --bench` sets from the counts it judges
/// them by (`TAKEN` in `xtask/src/bench.rs`): each scenario's word, `=` and
/// its count, set apart by single spaces.
const TAKES: &str = "NC_DESKTOP_BENCH_TAKES";

/// What names the desktop's binary to measure, which `cargo xtask check
/// --bench` sets to the one it built in the release profile; unset, the
/// suite measures the one cargo built for it.
const BUILT: &str = "NC_DESKTOP_BENCH_BINARY";

/// The file the samples are written to, in that directory.
const SAMPLES: &str = "samples.tsv";

/// The file where each cold start's and each reopening after a crash's time
/// went is written to, in that directory.
const PHASES: &str = "phases.tsv";

/// The phases a sample's time is said by, in the order each sample's rows
/// say them: the daemon answering, its store opened — its status no longer
/// `starting` — and its kernel running, for a cold start; then the window's
/// own moments (`nc_desktop::bench::Moment`) and the Leader's command sent,
/// in between; and last its first frame drawn once shown.
const PHASED: [&str; 13] = [
    "answered",
    "store",
    "kernel",
    "start",
    "made",
    "loaded",
    "unseen",
    "drew",
    "repainted",
    "seen",
    "tapped",
    "shown",
    "framed",
];

/// The one test, by the name the harness filters it with.
const NAME: &str = "the_window_is_shown_and_answers_within_its_targets";

/// How long the window is left hidden before it is shown again: a person
/// shows it again seconds after hiding it, never as the hide lands.
const BETWEEN: Duration = Duration::from_millis(100);

/// How long a command a daemon refused while its kernel was not running yet
/// waits before it is asked again.
const RECOVERING: Duration = Duration::from_millis(5);

/// How often the file a window the daemon started prints to is read again
/// while the suite waits for a frame of its: a time read off it is late by
/// at most this.
const FRAMED_EVERY: Duration = Duration::from_millis(1);

/// How often that file is read again while the suite waits for anything
/// else.
const READ_EVERY: Duration = Duration::from_millis(20);

/// Every scenario the suite takes samples of, by the word its samples are
/// written under, in the order it takes them.
const SCENARIOS: [&str; 8] = [
    "cold",
    "show",
    "reopen",
    "key",
    "focus",
    "filter",
    "registries",
    "crash",
];

/// How many samples of each scenario are taken, in the order of
/// [`SCENARIOS`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Counts([usize; 8]);

impl Counts {
    /// How many of `scenario`.
    fn of(self, scenario: &str) -> usize {
        SCENARIOS
            .iter()
            .position(|one| *one == scenario)
            .map_or(0, |at| self.0[at])
    }

    /// The counts `written` says, as [`TAKES`] writes them: every scenario
    /// once, with a count of at least one in decimal digits, and nothing
    /// else; none for any other text.
    fn read(written: &str) -> Option<Self> {
        let mut counts = [None; 8];
        for word in written.split(' ') {
            let (scenario, count) = word.split_once('=')?;
            let at = SCENARIOS.iter().position(|one| *one == scenario)?;
            let count = (!count.is_empty() && count.bytes().all(|byte| byte.is_ascii_digit()))
                .then(|| count.parse::<usize>().ok())
                .flatten()
                .filter(|count| *count > 0)?;
            if counts[at].replace(count).is_some() {
                return None;
            }
        }
        let mut read = [0; 8];
        for (at, count) in counts.into_iter().enumerate() {
            read[at] = count?;
        }
        Some(Self(read))
    }
}

/// What the gate itself takes, which it judges no time of: one cold start,
/// two shows and two reopenings, sixteen steps of each kind, and one
/// reopening after a crash.
const TRIED: Counts = Counts([1, 2, 2, 16, 16, 16, 16, 1]);

/// The home a window is handed, under the install's scratch root: `HOME` and
/// each XDG base directory, made empty before the window starts.
struct Home {
    /// Where it is.
    root: std::path::PathBuf,
}

impl Home {
    /// The variables a window is handed, each a directory of this home.
    const VARIABLES: [&'static str; 5] = [
        "HOME",
        "XDG_DATA_HOME",
        "XDG_CACHE_HOME",
        "XDG_CONFIG_HOME",
        "XDG_STATE_HOME",
    ];

    /// A home under `scratch`, each of its directories made.
    fn under(scratch: &Path) -> Self {
        let root = scratch.join("home");
        nc_platform::create_private_directory(&root).expect("a home");
        let home = Self { root };
        for variable in Self::VARIABLES.into_iter().skip(1) {
            nc_platform::create_private_directory(&home.directory(variable))
                .expect("a base directory");
        }
        home
    }

    /// The directory `variable` names.
    fn directory(&self, variable: &str) -> std::path::PathBuf {
        if variable == "HOME" {
            self.root.clone()
        } else {
            self.root.join(variable.to_ascii_lowercase())
        }
    }

    /// `command`, handed this home, and the GL driver's shader cache off.
    fn handed_to<'a>(&self, command: &'a mut Command) -> &'a mut Command {
        for variable in Self::VARIABLES {
            command.env(variable, self.directory(variable));
        }
        command.env("MESA_SHADER_CACHE_DISABLE", "true")
    }

    /// Everything written in this home since it was made: every path in it
    /// but its base directories, empty.
    fn written(&self) -> Vec<std::path::PathBuf> {
        let made: Vec<std::path::PathBuf> = Self::VARIABLES
            .into_iter()
            .map(|variable| self.directory(variable))
            .collect();
        let mut found = Vec::new();
        let mut left = vec![self.root.clone()];
        while let Some(directory) = left.pop() {
            for entry in std::fs::read_dir(&directory)
                .expect("the home is read")
                .map_while(Result::ok)
            {
                let path = entry.path();
                if entry.file_type().is_ok_and(|kind| kind.is_dir()) {
                    left.push(path.clone());
                }
                if !made.contains(&path) {
                    found.push(path);
                }
            }
        }
        found
    }
}

/// The desktop's binary running for the install with `--bench`: what it
/// prints read line by line on a thread of its own, each line with the moment
/// it was read, and its standard input what the suite asks it; killed and
/// waited for however the suite leaves.
struct Desktop {
    /// The binary, running.
    child: Child,
    /// What the suite asks it.
    input: ChildStdin,
    /// Each line it prints on its standard error, as it prints it, with the
    /// moment it was read.
    lines: mpsc::Receiver<(Instant, String)>,
    /// Every line it has printed so far, for a failure to show.
    heard: Vec<String>,
}

impl Drop for Desktop {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

impl Desktop {
    /// `binary` started with `--bench` on `display`, handed `home`, its
    /// standard input and its standard error piped, and its webview started
    /// as the daemon starts a desktop's (`nc_platform::webview_environment`),
    /// so the window timed is drawn as the one the daemon starts.
    fn start(binary: &Path, display: &nc_platform::testing::Display, home: &Home) -> Self {
        nc_platform::process::keep_standard_handles_from_children()
            .expect("this process's standard handles are kept from its children");
        #[expect(
            clippy::disallowed_methods,
            reason = "the binary under test, its standard error read by this suite, so nothing \
                      it writes reaches the gate's output"
        )]
        let mut command = Command::new(binary);
        home.handed_to(display.handed_to(&mut command))
            .envs(
                nc_platform::webview_environment(nc_platform::clipboard::SYSTEM)
                    .iter()
                    .copied(),
            )
            .arg("--bench")
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::piped());
        let mut child = command.spawn().expect("the desktop starts");
        let input = child.stdin.take().expect("its standard input");
        let error = child.stderr.take().expect("its standard error");
        let (sender, lines) = mpsc::channel();
        std::thread::spawn(move || {
            for line in std::io::BufReader::new(error).lines().map_while(Result::ok) {
                if sender.send((Instant::now(), line)).is_err() {
                    break;
                }
            }
        });
        Self {
            child,
            input,
            lines,
            heard: Vec::new(),
        }
    }

    /// Every line printed and not read yet, read and kept for a failure to
    /// show, so a line the suite waits for next is one printed from now.
    fn drained(&mut self) {
        while let Ok((_, line)) = self.lines.try_recv() {
            self.heard.push(line);
        }
    }

    /// The first line it prints from now on for which `wanted` answers, and
    /// the moment it was read, within [`PATIENCE`]; the suite fails naming
    /// `what`, with everything it printed, otherwise.
    fn until<T>(&mut self, what: &str, wanted: impl Fn(&str) -> Option<T>) -> (Instant, T) {
        let deadline = Instant::now() + PATIENCE;
        loop {
            let left = deadline.saturating_duration_since(Instant::now());
            match self.lines.recv_timeout(left) {
                Ok((at, line)) => {
                    let found = line.strip_prefix("noctua-desktop: ").and_then(&wanted);
                    self.heard.push(line);
                    if let Some(found) = found {
                        return (at, found);
                    }
                }
                Err(mpsc::RecvTimeoutError::Timeout | mpsc::RecvTimeoutError::Disconnected) => {
                    panic!(
                        "the window never said {what} within {PATIENCE:?}; it printed:\n{}",
                        self.heard.join("\n")
                    )
                }
            }
        }
    }

    /// The moment the window said the first frame drawn after a show with the
    /// keyboard on the prompt, and whether the keyboard was there — the
    /// window says it was not where it never got there — and the page held
    /// the system's keyboard.
    fn framed(&mut self) -> (Instant, (bool, bool)) {
        self.until("a frame drawn once shown", |line| {
            let rest = line.strip_prefix("bench framed ")?;
            Some((
                rest.contains("prompt=1"),
                rest.split(' ').any(|word| word == "focused=1"),
            ))
        })
    }

    /// Waits for the window's witness to say it is shown or hidden, `shown`.
    fn shown(&mut self, shown: bool) {
        let wanted = if shown { "shown=1" } else { "shown=0" };
        self.until(&format!("itself {wanted}"), |line| {
            (line.starts_with("witnessed ") && line.split(' ').any(|word| word == wanted))
                .then_some(())
        });
    }

    /// Waits for the window's witness to say it draws `part`.
    fn drawing(&mut self, part: &str) {
        self.until(&format!("its {part} drawn"), |line| {
            let shows = line
                .strip_prefix("witnessed ")?
                .split(' ')
                .find_map(|word| word.strip_prefix("shows="))?;
            shows.split(',').any(|drawn| drawn == part).then_some(())
        });
    }

    /// The window asked to take `count` steps of `kind`: what each took, in
    /// microseconds — the whole of it, and of that the frame that drew its
    /// response — or none for a step nothing answered.
    fn steps(&mut self, kind: &str, count: usize) -> Vec<Option<(u64, u64)>> {
        self.drained();
        writeln!(self.input, "steps {kind} {count}").expect("the steps are asked");
        self.input.flush().expect("asked at once");
        let step = format!("bench step {kind} ");
        let done = format!("bench stepped {kind}");
        let mut took = Vec::new();
        loop {
            let (_, said) = self.until(&format!("its {kind} steps taken"), |line| {
                if line == done {
                    Some(None)
                } else {
                    line.strip_prefix(step.as_str()).map(|rest| {
                        Some(rest.split_once(' ').and_then(|(whole, frame)| {
                            Some((whole.parse::<u64>().ok()?, frame.parse::<u64>().ok()?))
                        }))
                    })
                }
            });
            match said {
                Some(one) => took.push(one),
                None => return took,
            }
        }
    }
}

/// What the windows the daemon starts print, read off the file their
/// standard error is, `<log>/desktop.err`, as it grows: each whole line with
/// the moment it was read, and the file read from its start again once the
/// daemon made it anew for the next window it started.
///
/// **A file made anew is told by what it holds, never by its name or its
/// number**: the daemon removes the file and makes it again for each window
/// it starts, and a file system may give the new one the number the one
/// before had — ext4 did, measured on the hosted Linux runner, where a reader
/// that knew a file by its device and its number went on reading the new one
/// from where it was in the old, past the end of a shorter file, and never
/// read the line the window it is from began with. A window says the
/// process it is before anything else of its own (`nc_desktop::bench::began`),
/// so the file of the next window never begins with what was read of the one
/// before.
struct Printed {
    /// The file.
    path: PathBuf,
    /// What was read of it so far: a file that does not begin with this is
    /// one made anew.
    kept: String,
    /// The end of the last line read, where it was not whole yet.
    partial: String,
    /// The lines read and not yet looked at, each with the moment it was
    /// read: a line printed after the one a step waited for is the next
    /// step's to find.
    unseen: std::collections::VecDeque<(Instant, String)>,
    /// Every line read so far, for a failure to show.
    heard: Vec<String>,
}

/// How a file a window prints to is read, and waited on.
impl Printed {
    /// What is printed to `path`, none of it read yet.
    fn at(path: &Path) -> Self {
        Self {
            path: path.to_owned(),
            kept: String::new(),
            partial: String::new(),
            unseen: std::collections::VecDeque::new(),
            heard: Vec::new(),
        }
    }

    /// The whole lines printed since the last reading, kept unseen: the
    /// file read whole, and from its start where it no longer begins with
    /// what was read of it, the daemon having made it anew.
    fn read(&mut self) {
        let Ok(text) = std::fs::read_to_string(&self.path) else {
            return;
        };
        if !text.starts_with(self.kept.as_str()) {
            self.kept.clear();
            self.partial.clear();
        }
        let now = Instant::now();
        let printed = &text[self.kept.len()..];
        self.kept.push_str(printed);
        self.partial.push_str(printed);
        while let Some(end) = self.partial.find('\n') {
            let line: String = self.partial.drain(..=end).collect();
            self.unseen.push_back((now, line.trim_end().to_owned()));
        }
    }

    /// Everything printed so far set aside, so the next [`Printed::until`]
    /// looks only at what is printed from now on.
    fn fresh(&mut self) {
        self.read();
        for (_, line) in self.unseen.drain(..) {
            self.heard.push(line);
        }
    }

    /// The first line printed and not looked at yet for which `wanted`
    /// answers, and the moment it was read, the file read again each
    /// `every`, within [`PATIENCE`]; the suite fails naming `what`, with
    /// everything printed, otherwise.
    fn until<T>(
        &mut self,
        what: &str,
        every: Duration,
        wanted: impl Fn(&str) -> Option<T>,
    ) -> (Instant, T) {
        let deadline = Instant::now() + PATIENCE;
        loop {
            while let Some((at, line)) = self.unseen.pop_front() {
                let found = line.strip_prefix("noctua-desktop: ").and_then(&wanted);
                self.heard.push(line);
                if let Some(found) = found {
                    return (at, found);
                }
            }
            assert!(
                Instant::now() < deadline,
                "the window the daemon started never said {what} within {PATIENCE:?}; it \
                 printed:\n{}",
                self.heard.join("\n")
            );
            std::thread::sleep(every);
            self.read();
        }
    }

    /// The process a window the daemon started says it is, first, and the
    /// moment that was read: the next one that is not `before`.
    fn began(&mut self, before: Option<u32>) -> (Instant, nc_platform::process::Identity) {
        self.until("the process it is", READ_EVERY, |line| {
            identity_of(line.strip_prefix("bench began ")?).filter(|one| Some(one.pid) != before)
        })
    }

    /// Once the window's witness says it is shown or hidden, `shown`.
    fn shown(&mut self, shown: bool) {
        let wanted = if shown { "shown=1" } else { "shown=0" };
        self.until(&format!("itself {wanted}"), READ_EVERY, |line| {
            (line.starts_with("witnessed ") && line.split(' ').any(|word| word == wanted))
                .then_some(())
        });
    }

    /// The moment the window said the first frame drawn after a show, and
    /// whether the keyboard was on the prompt then.
    fn framed(&mut self) -> (Instant, bool) {
        self.until("a frame drawn once shown", FRAMED_EVERY, |line| {
            line.strip_prefix("bench framed ")
                .map(|rest| rest.split(' ').any(|word| word == "prompt=1"))
        })
    }
}

/// The process `said` names, as a run with `--bench` says the one it is
/// (`nc_desktop::bench::began`); none for anything else.
fn identity_of(said: &str) -> Option<nc_platform::process::Identity> {
    let fields = nc_canon::parse(said).ok()?.into_object()?;
    let text = |name: &str| match fields.get(name) {
        Some(Value::Text(text)) => Some(text.clone()),
        _ => None,
    };
    let pid = match fields.get("pid")? {
        Value::Integer(pid) => u32::try_from(*pid).ok()?,
        _ => return None,
    };
    let boot = match fields.get("boot")? {
        Value::Null => None,
        Value::Text(boot) => Some(boot.clone()),
        _ => return None,
    };
    Some(nc_platform::process::Identity {
        pid,
        boot,
        started: text("started")?,
        executable: PathBuf::from(text("executable")?),
    })
}

/// The window `identity` names ended as a crash ends one: killed outright,
/// once the system shows it is that process, and waited for until it ended.
fn crashed(identity: &nc_platform::process::Identity) {
    let process = nc_platform::process::Verified::open(identity)
        .unwrap_or_else(|unverified| panic!("the window is not {identity:?}: {unverified:?}"));
    process.kill().expect("the window is killed");
    assert!(
        process
            .wait(PATIENCE)
            .expect("the system says whether it ended"),
        "the window killed never ended"
    );
}

/// The daemon whose windows are its own, and the window it started last:
/// the daemon ended first however the suite leaves, so it starts no other,
/// then the window.
struct Crashing {
    /// The daemon.
    daemon: Option<Running>,
    /// The window it started last, once one said what it is.
    window: Option<nc_platform::process::Identity>,
}

/// The daemon ended before the window it started last, however the suite
/// leaves.
impl Drop for Crashing {
    /// The daemon ended, then the window killed and waited for.
    fn drop(&mut self) {
        drop(self.daemon.take());
        if let Some(window) = self.window.take()
            && let Ok(process) = nc_platform::process::Verified::open(&window)
        {
            let _ = process.kill();
            let _ = process.wait(PATIENCE);
        }
    }
}

/// The variables the daemon is started with over the suite's own, so each
/// window it starts — as it was started itself — is on the display the test
/// is handed and in the home the suite hands a window: each one the display
/// or the home sets, and one the display takes away set empty.
fn handed_to_the_daemon(
    display: &nc_platform::testing::Display,
    home: &Home,
) -> Vec<(String, OsString)> {
    #[expect(
        clippy::disallowed_methods,
        reason = "a command never started: the variables are read off it, since the display \
                  and the home hand them to a command and to nothing else"
    )]
    let mut command = Command::new("never-started");
    home.handed_to(display.handed_to(&mut command));
    command
        .get_envs()
        .map(|(name, value)| {
            (
                name.to_string_lossy().into_owned(),
                value.map(OsStr::to_owned).unwrap_or_default(),
            )
        })
        .collect()
}

/// Where the daemon of the install `layout` lays out starts its desktop: the
/// install's own desktop, beside the manifest.
fn started_by_the_daemon(layout: &nc_channel::Layout) -> PathBuf {
    layout.install.join(format!(
        "{}{}",
        layout.desktop,
        nc_platform::EXECUTABLE_SUFFIX
    ))
}

/// An empty object: a command's arguments where it takes none.
fn none() -> Value {
    Value::object(Vec::<(&str, Value)>::new())
}

/// `shell.focus` of `region`.
fn focused(region: &str) -> Value {
    Value::object([("region", Value::text(region))])
}

/// Whether the state `read`, as `shell.read` answers it, has every window
/// hidden, and holds one at least.
fn hidden(read: &Value) -> bool {
    let field = |value: &Value, name: &str| match value {
        Value::Object(fields) => fields.get(name).cloned(),
        _ => None,
    };
    match field(read, "shell").and_then(|shell| field(&shell, "windows")) {
        Some(Value::Array(ref windows)) => {
            !windows.is_empty()
                && windows
                    .iter()
                    .all(|window| field(window, "shown") == Some(Value::Bool(false)))
        }
        _ => false,
    }
}

/// `daemon` stopped as `noctua stop` stops it — asked over its endpoint, so
/// it keeps the interface's state before it ends (`Kernel::keep_interface`)
/// — and waited for until it ended well.
fn stopped(runtime: &tokio::runtime::Runtime, daemon: &mut Running) {
    runtime.block_on(async {
        let (mut client, _) = daemon.connected().await;
        let answered = client
            .ask(&nc_ipc::Request::Stop)
            .await
            .expect("the stop answered");
        assert_eq!(answered, nc_ipc::Answer::Stopping, "the stop was refused");
        drop(client);
        assert_eq!(daemon.ended().await, Some(0), "the daemon did not end well");
    });
}

/// The steps of `kind` the window took, `took`, each answered one no less
/// than the frame that drew it, and some frame of them a time: what the page
/// says of a step is its own measure, which a time that left its frame out,
/// or was no time at all, has gone wrong in.
fn held_to_their_frames(kind: &str, took: &[Option<(u64, u64)>]) {
    let answered: Vec<(u64, u64)> = took.iter().flatten().copied().collect();
    assert!(
        answered.iter().all(|(whole, frame)| whole >= frame),
        "a {kind} step took less than the frame that drew it: {took:?}"
    );
    assert!(
        answered.iter().any(|(_, frame)| *frame > 0),
        "no {kind} step's frame took any time: {took:?}"
    );
}

/// The samples taken, by the scenario each is of, in the order taken: what
/// each took in microseconds, or none for one that was not answered — a show
/// drawn with the keyboard elsewhere than the prompt, a step nothing drew.
#[derive(Debug, Default)]
struct Samples(Vec<(&'static str, Option<u64>)>);

impl Samples {
    /// One sample of `scenario`.
    fn push(&mut self, scenario: &'static str, took: Option<u64>) {
        self.0.push((scenario, took));
    }

    /// One sample of `scenario`, from `from` to `to`, where `answered`.
    fn timed(&mut self, scenario: &'static str, (from, to): (Instant, Instant), answered: bool) {
        let took = u64::try_from(to.saturating_duration_since(from).as_micros()).ok();
        self.push(scenario, took.filter(|_| answered));
    }

    /// The samples as their file holds them: a line naming what they are,
    /// a header, and one row for each — the scenario, its sample's number
    /// counted from 1 in it, and the microseconds it took, or `-`.
    fn written(&self) -> String {
        let mut text = String::from(
            "# the desktop interface measured by `cargo xtask check --bench` \
             (NOCTUA.md §12.10), in microseconds\nscenario\tsample\tmicroseconds\n",
        );
        let mut counted: std::collections::BTreeMap<&str, usize> =
            std::collections::BTreeMap::new();
        for (scenario, took) in &self.0 {
            let number = counted.entry(scenario).or_default();
            *number += 1;
            let took = took.map_or_else(|| "-".to_owned(), |took| took.to_string());
            writeln!(text, "{scenario}\t{number}\t{took}").expect("a string is written");
        }
        text
    }

    /// Every scenario that holds a sample not answered, with how many.
    fn unanswered(&self) -> std::collections::BTreeMap<String, usize> {
        let mut found = std::collections::BTreeMap::new();
        for (scenario, _) in self.0.iter().filter(|(_, took)| took.is_none()) {
            *found.entry((*scenario).to_owned()).or_default() += 1;
        }
        found
    }
}

/// Where each cold start's and each reopening after a crash's time went, in
/// the order taken: the scenario, and each phase it was said by
/// ([`PHASED`]) with the microseconds from the sample's zero to it — the
/// daemon's start for a cold start, the end of the window killed before it
/// for a reopening after a crash.
#[derive(Debug, Default)]
struct Phases(Vec<(&'static str, Vec<(&'static str, u64)>)>);

impl Phases {
    /// The phases as their file holds them: a line naming what they are, a
    /// header, and one row for each phase of each sample — the scenario, its
    /// sample's number counted from 1 in it, the phase, and its microseconds
    /// from the sample's zero — each sample's rows in the order of
    /// [`PHASED`].
    fn written(&self) -> String {
        let mut text = String::from(
            "# where each cold start's and reopening after a crash's time went, measured by \
             `cargo xtask check --bench` (NOCTUA.md §12.10), in microseconds from the sample's \
             zero\nscenario\tsample\tphase\tmicroseconds\n",
        );
        let mut counted: std::collections::BTreeMap<&str, usize> =
            std::collections::BTreeMap::new();
        for (scenario, phases) in &self.0 {
            let number = counted.entry(scenario).or_default();
            *number += 1;
            for (phase, at) in phases {
                writeln!(text, "{scenario}\t{number}\t{phase}\t{at}").expect("a string is written");
            }
        }
        text
    }
}

/// Microseconds since the Unix epoch, now, on the clock the window says its
/// moments on.
fn wall() -> u64 {
    nc_desktop::bench::now()
}

/// The moments the window whose lines are the last of `lines` to begin said,
/// as `nc_desktop::bench::at` writes one: each moment's word and the
/// microseconds since the Unix epoch it came at, the last said of each, from
/// the last line saying the process it is on.
fn moments(lines: &[String]) -> std::collections::BTreeMap<String, u64> {
    let from = lines
        .iter()
        .rposition(|line| line.starts_with("noctua-desktop: bench began "))
        .unwrap_or(0);
    lines[from..]
        .iter()
        .filter_map(|line| {
            let rest = line.strip_prefix("noctua-desktop: bench at ")?;
            let (word, at) = rest.split_once(' ')?;
            Some((word.to_owned(), at.parse().ok()?))
        })
        .collect()
}

/// The window's moments of one sample, `marks`, held to be said — the
/// window's start, its webview made, its document loaded and its show, each
/// no earlier than the one before on the window's own clock, and its window
/// drawn out of sight, its page's frame drawn there, `WebKit`'s repaint of
/// that page presented and its window put away, where it said them, in that
/// order before the show — for the sample `which`; and each as a phase, in
/// microseconds from `zero`, the sample's zero on the same clock. Which
/// system says those four, and that a reopening after a crash's were said
/// before the Leader was sent, is `nc_desktop::bench::ready_when_tapped`'s.
// allow-logging: `window_phases` hands back the names of phases written as literals in this file
fn window_phases(
    which: &str,
    marks: &std::collections::BTreeMap<String, u64>,
    zero: u64,
) -> Vec<(&'static str, u64)> {
    let mut said = Vec::new();
    for phase in [
        "start",
        "made",
        "loaded",
        "unseen",
        "drew",
        "repainted",
        "seen",
        "shown",
    ] {
        let at = marks.get(phase).copied();
        let Some(at) = at else {
            assert!(
                ["unseen", "drew", "repainted", "seen"].contains(&phase),
                "{which}: the window never said its moment `{phase}`, only {marks:?}"
            );
            continue;
        };
        if let Some((before, then)) = said.last() {
            assert!(
                zero + then <= at,
                "{which}: the window said `{phase}` before `{before}`: {marks:?}"
            );
        }
        said.push((phase, at.saturating_sub(zero)));
    }
    said
}

/// `phases`, each where it is in [`PHASED`]: the order every sample's rows
/// say them in.
// allow-logging: `in_order` hands back the phases it is handed, named by literals of this file
fn in_order(mut phases: Vec<(&'static str, u64)>) -> Vec<(&'static str, u64)> {
    phases.sort_by_key(|(phase, _)| PHASED.iter().position(|one| one == phase));
    phases
}

/// The microseconds from `zero` to `then`.
fn since(zero: Instant, then: Instant) -> u64 {
    u64::try_from(then.saturating_duration_since(zero).as_micros()).unwrap_or(u64::MAX)
}

/// A daemon's status asked while a command is refused for its kernel not
/// running yet, through a connection of its own, during a cold start: when
/// it first said it had left `starting` — its store opened and its mark read,
/// past which it is recovering its kernel.
struct Starting {
    /// The connection the status is asked on.
    client: nc_ipc::Client,
    /// When the daemon was started.
    since: Instant,
    /// When its status first said it was past `starting`.
    left: Option<Instant>,
}

impl Starting {
    /// The status asked, where it has not said yet it left `starting`.
    fn ask(&mut self, runtime: &tokio::runtime::Runtime) {
        if self.left.is_some() {
            return;
        }
        let answered = runtime.block_on(self.client.ask(&nc_ipc::Request::Status));
        if let Ok(nc_ipc::Answer::Status(Value::Object(ref fields))) = answered
            && fields
                .get("state")
                .is_some_and(|state| *state != Value::text(nc_ipc::State::Starting.word()))
        {
            self.left = Some(Instant::now());
        }
    }
}

/// A cold start, from no daemon and no window running, shows and
/// reopenings with the daemon running and the window ready, the three kinds
/// of step, and reopenings after a crash, each sample taken and — asked by
/// `cargo xtask check --bench` — written for the gate to judge.
#[test]
#[expect(
    clippy::too_many_lines,
    reason = "one benchmark, in order: each phase stands on the window and the daemon the one \
              before left, and splitting it would start a daemon and a webview again for each"
)]
fn the_window_is_shown_and_answers_within_its_targets() {
    if let Some(executable) = std::env::var_os(SERVES) {
        // **The daemon starts its own windows with `--bench`**: the install's
        // desktop, where the suite puts it once the crashes are timed.
        let found = nc_channel::found::beside(Path::new(&executable)).expect("the install");
        let desktop = nc_daemon::desktop::Desktop::for_tests(
            started_by_the_daemon(&found.layout),
            vec!["--bench".to_owned()],
            found.layout.desktop_err.clone(),
        );
        nc_daemon::run::serve_with(Path::new(&executable), desktop).expect("the daemon ran");
        return;
    }
    let writes = std::env::var_os(WRITES).map(std::path::PathBuf::from);
    let counts = if writes.is_some() {
        let told = std::env::var(TAKES).unwrap_or_default();
        Counts::read(&told).unwrap_or_else(|| {
            panic!("`{TAKES}` says how many samples to take as `{SCENARIOS:?}` each `=` a count, and it says {told:?}")
        })
    } else {
        TRIED
    };
    assert_eq!(
        counts.of("show"),
        counts.of("reopen"),
        "the shows and the reopenings are taken in turn, as many of each"
    );
    let this = std::env::current_exe().expect("this test binary");
    let installed = Installed::new(&this);
    // **The binary `cargo xtask check --bench` built for it**, where it names
    // one — the release profile's, which ships — and this suite's own
    // otherwise.
    let release = std::env::var_os(BUILT).map(std::path::PathBuf::from);
    let built = release
        .as_deref()
        .unwrap_or_else(|| Path::new(env!("CARGO_BIN_EXE_noctua-desktop")));
    let binary = installed
        .layout
        .install
        .join(built.file_name().expect("a binary's name"));
    // Linked where the system allows it, and copied where it does not, as
    // the daemon's own binary is.
    if std::fs::hard_link(built, &binary).is_err() {
        std::fs::copy(built, &binary).expect("the desktop is copied beside the manifest");
    }
    let display = nc_platform::testing::Display::for_a_window().expect("a display");
    let home = Home::under(installed.root());
    let variables = handed_to_the_daemon(&display, &home);
    let serve = |installed: &Installed| {
        let mut handed: Vec<(&str, &OsStr)> = variables
            .iter()
            .map(|(name, value)| (name.as_str(), value.as_os_str()))
            .collect();
        handed.push((SERVES, installed.executable.as_os_str()));
        installed.spawn_as(
            &this,
            &["--exact", NAME, "--nocapture", "--test-threads=1"],
            &handed,
        )
    };
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("a runtime");
    let found = nc_channel::found::beside(&installed.executable).expect("the install");
    let mut asker = nc_desktop::client::Asker::new(found);
    // A cold start's daemon, asked its status while its kernel does not run
    // yet, so the phases say when its store opened.
    let starting: std::cell::RefCell<Option<Starting>> = std::cell::RefCell::new(None);
    // **A daemon answers before its kernel runs**, and refuses a command
    // until it does: what a person's press meets then is asked again at once,
    // as the refusal says to, so a cold start is timed to the kernel running.
    let mut run = |command: &str, args: Value| -> Value {
        let deadline = Instant::now() + PATIENCE;
        loop {
            match runtime
                .block_on(asker.dispatch(command, args.clone()))
                .expect("the daemon answered")
            {
                Ok(answer) => return answer,
                Err(refusal)
                    if refusal.code == nc_catalog::ErrorCode::DaemonNotRunning
                        && Instant::now() < deadline =>
                {
                    if let Some(starting) = starting.borrow_mut().as_mut() {
                        starting.ask(&runtime);
                    }
                    std::thread::sleep(RECOVERING);
                }
                Err(refusal) => panic!("{command} was refused: {refusal:?}"),
            }
        }
    };
    let mut samples = Samples::default();
    let mut phases = Phases::default();

    // **Cold**: from no daemon and no window, the daemon started and asked
    // to show the window as soon as it answers, and the window started then
    // — the state the daemon restored read first, while the window starts,
    // and held to have every window hidden, as the stop before it kept it.
    let mut kept = None;
    for cold in 0..counts.of("cold") {
        let (started, zero) = (Instant::now(), wall());
        let mut daemon = serve(&installed);
        let (client, _) = runtime.block_on(daemon.connected());
        let answered = Instant::now();
        let mut window = Desktop::start(&binary, &display, &home);
        *starting.borrow_mut() = Some(Starting {
            client,
            since: started,
            left: None,
        });
        let restored = run("shell.read", none());
        let kernel = Instant::now();
        let store = starting
            .borrow_mut()
            .take()
            .and_then(|starting| starting.left.map(|left| since(starting.since, left)));
        assert!(
            hidden(&restored),
            "cold start {} restored a window shown, so the Leader would not show it: {}",
            cold + 1,
            restored.to_canonical()
        );
        let tapped = Instant::now();
        run("leader.tap", none());
        let (drawn, (prompt, _)) = window.framed();
        samples.timed("cold", (started, drawn), prompt);
        let mut went = window_phases(
            &format!("cold start {}", cold + 1),
            &moments(&window.heard),
            zero,
        );
        went.extend([
            ("answered", since(started, answered)),
            ("kernel", since(started, kernel)),
            ("tapped", since(started, tapped)),
            ("framed", since(started, drawn)),
        ]);
        went.extend(store.map(|store| ("store", store)));
        phases.0.push(("cold", in_order(went)));
        run("window.hide", none());
        window.shown(false);
        if cold + 1 == counts.of("cold") {
            kept = Some((daemon, window));
        } else {
            drop(window);
            stopped(&runtime, &mut daemon);
            drop(daemon);
        }
    }
    let (daemon, mut window) = kept.expect("at least one cold start");

    // **Shown again**, hidden by `window.hide` and by `window.close` in turn:
    // the last cold start hid it by `window.hide`.
    let hidden_by = |show: usize| {
        if show.is_multiple_of(2) {
            ("show", "window.hide")
        } else {
            ("reopen", "window.close")
        }
    };
    let shows = counts.of("show") + counts.of("reopen");
    for show in 0..shows {
        let (scenario, _) = hidden_by(show);
        std::thread::sleep(BETWEEN);
        window.drained();
        let tapped = Instant::now();
        run("leader.tap", none());
        let (drawn, (prompt, _)) = window.framed();
        samples.timed(scenario, (tapped, drawn), prompt);
        if show + 1 < shows {
            run(hidden_by(show + 1).1, none());
            window.shown(false);
        }
    }
    window.shown(true);

    // **A show drawn with the keyboard off the prompt is said so**: hidden,
    // the keyboard put on the modeline, and shown by `window.show`, which
    // moves no keyboard.
    run("window.hide", none());
    window.shown(false);
    run("shell.focus", focused("modeline"));
    window.drained();
    run("window.show", none());
    let (_, (prompt, _)) = window.framed();
    assert!(
        !prompt,
        "a show drawn with the keyboard on the modeline was said to have it on the prompt"
    );
    run("shell.focus", focused("prompt"));
    window.shown(true);

    // **The steps**: a key where the prompt filters nothing, the keyboard
    // moved between two parts, and a filter step on the command list.
    for kind in ["key", "focus", "filter"] {
        if kind == "filter" {
            run("prompt.set", Value::object([("text", Value::text(":"))]));
            window.drawing("drawer");
        }
        let took = window.steps(kind, counts.of(kind));
        held_to_their_frames(kind, &took);
        for one in took {
            samples.push(kind, one.map(|(whole, _)| whole));
        }
    }
    run("prompt.clear", none());

    // **A filter step on the registries page**, open in the workspace area
    // with the keyboard on the prompt, which asks for nothing: its text
    // filters the page's entries, each letter the page drawn again by the
    // window. The page is closed after, so what follows shows what it showed.
    run(
        "page.open",
        Value::object([
            ("kind", Value::text("dev")),
            ("topic", Value::text("registries")),
            ("in", Value::text("workspace")),
        ]),
    );
    run("shell.focus", focused("prompt"));
    window.until(
        "the registries page drawn, its keyboard on the prompt",
        |line| {
            let words: Vec<&str> = line.strip_prefix("witnessed ")?.split(' ').collect();
            (words.contains(&"keyboard=prompt")
                && words.iter().any(|word| {
                    word.strip_prefix("paged=").is_some_and(|paged| {
                        paged.split(',').any(|one| one.starts_with("w:registries:"))
                    })
                }))
            .then_some(())
        },
    );
    let took = window.steps("registries", counts.of("registries"));
    held_to_their_frames("registries", &took);
    for one in took {
        samples.push("registries", one.map(|(whole, _)| whole));
    }
    run("prompt.clear", none());
    run(
        "page.close",
        Value::object([("in", Value::text("workspace"))]),
    );

    // **Reopened after a crash**: the window the suite started is let go, and
    // the daemon starts its own from now on, as it does for a person — once
    // the install holds it, and asked by the Leader. Each, hidden and having
    // run as long as the daemon asks of one before it starts another of its
    // own accord, is killed as a crash ends one; the window the daemon then
    // started at once, hidden and ready, is shown by `leader.tap`, timed to
    // its frame drawn.
    run("window.hide", none());
    window.shown(false);
    drop(window);
    let started = started_by_the_daemon(&installed.layout);
    if std::fs::hard_link(&binary, &started).is_err() {
        std::fs::copy(&binary, &started).expect("the desktop is copied where the daemon starts it");
    }
    let mut crashing = Crashing {
        daemon: Some(daemon),
        window: None,
    };
    let mut printed = Printed::at(&installed.layout.desktop_err);
    run("leader.tap", none());
    let (mut ran, mut identity) = printed.began(None);
    crashing.window = Some(identity.clone());
    printed.framed();
    run("window.hide", none());
    printed.shown(false);
    for crash in 0..counts.of("crash") {
        std::thread::sleep(
            (ran + nc_daemon::desktop::RESTARTED_AFTER).saturating_duration_since(Instant::now()),
        );
        crashed(&identity);
        let (killed, zero) = (Instant::now(), wall());
        let (began, next) = printed.began(Some(identity.pid));
        crashing.window = Some(next.clone());
        printed.shown(false);
        std::thread::sleep(BETWEEN);
        printed.fresh();
        let tapped = Instant::now();
        run("leader.tap", none());
        let (drawn, prompt) = printed.framed();
        samples.timed("crash", (tapped, drawn), prompt);
        let which = format!("reopening after crash {}", crash + 1);
        let heard = moments(&printed.heard);
        // **On macOS the window kept hidden was drawn out of sight before
        // its first show**, its page drew a frame there, `WebKit` repainted
        // that page and it was put away as it was, all before the Leader was
        // sent to it — said hidden and ready only then; on no other system
        // any of it. The Leader's
        // command was sent `since(killed, tapped)` after `zero`, on the
        // window's clock.
        if let Err(fault) = nc_desktop::bench::ready_when_tapped(
            |moment| heard.get(moment.word()).copied(),
            zero + since(killed, tapped),
            nc_platform::webview::DRAWS_OUT_OF_SIGHT,
        ) {
            panic!("{which}: {fault}; it said {heard:?}");
        }
        let mut went = window_phases(&which, &heard, zero);
        went.extend([
            ("tapped", since(killed, tapped)),
            ("framed", since(killed, drawn)),
        ]);
        phases.0.push(("crash", in_order(went)));
        run("window.hide", none());
        printed.shown(false);
        (ran, identity) = (began, next);
    }
    assert!(
        !printed
            .heard
            .iter()
            .any(|line| line.ends_with(nc_desktop::bench::UNRESTORED)),
        "a window drawn out of sight was put away other than as it was, or was the key or the \
         main window as it was put away:\n{}",
        printed.heard.join("\n")
    );

    drop(crashing);
    drop(display);
    assert_eq!(
        home.written(),
        Vec::<std::path::PathBuf>::new(),
        "the window wrote in the home it was handed"
    );
    let taken = |scenario: &str| {
        samples
            .0
            .iter()
            .filter(|(seen, _)| *seen == scenario)
            .count()
    };
    assert_eq!(
        Counts(SCENARIOS.map(taken)),
        counts,
        "a sample was not taken: {samples:?}"
    );
    match writes {
        Some(directory) => {
            std::fs::create_dir_all(&directory).expect("the samples' directory");
            std::fs::write(directory.join(SAMPLES), samples.written())
                .expect("the samples are written");
            std::fs::write(directory.join(PHASES), phases.written())
                .expect("the phases are written");
        }
        None => assert_eq!(
            samples.unanswered(),
            std::collections::BTreeMap::new(),
            "a sample was not answered: {samples:?}"
        ),
    }
}

/// A file the daemon made anew is read from its start, though it is the
/// same file as the system names one — as ext4 gave the next window's
/// `desktop.err` the number of the one before, measured on the hosted Linux
/// runner — whether it is shorter than what was read of the one before or
/// longer; and a file that grew is read on from where it was.
///
/// A reader that knew the file by its device and its number went on reading
/// the new one from where it was in the old, read nothing of a shorter one,
/// and the benchmark waited for the line a window began with until it
/// failed; one that read again only a file shorter than what it had read
/// would skip the start of a longer one.
#[test]
fn a_file_made_anew_where_one_was_read_is_read_from_its_start() {
    let this = std::env::current_exe().expect("this test binary");
    let installed = Installed::new(&this);
    let path = installed.root().join("desktop.err");
    let mut printed = Printed::at(&path);
    let mut read = |text: &str| -> Vec<String> {
        // Written in place: the same file, as the system names one.
        std::fs::write(&path, text).expect("the file is written");
        printed.read();
        printed.unseen.drain(..).map(|(_, line)| line).collect()
    };
    let first = "noctua-desktop: bench began {\"pid\":1}\nnoctua-desktop: witnessed shown=0\n";
    assert_eq!(
        read(first),
        [
            "noctua-desktop: bench began {\"pid\":1}",
            "noctua-desktop: witnessed shown=0"
        ]
    );
    assert_eq!(
        read(&format!("{first}noctua-desktop: bench framed prompt=1\n")),
        ["noctua-desktop: bench framed prompt=1"],
        "a file that grew is read on from where it was"
    );
    assert_eq!(
        read("noctua-desktop: bench began {\"pid\":2}\n"),
        ["noctua-desktop: bench began {\"pid\":2}"],
        "a file made anew, shorter, is read from its start"
    );
    assert_eq!(
        read(
            "noctua-desktop: bench began {\"pid\":3}\nnoctua-desktop: witnessed shown=0 \
             keyboard=prompt\n"
        ),
        [
            "noctua-desktop: bench began {\"pid\":3}",
            "noctua-desktop: witnessed shown=0 keyboard=prompt"
        ],
        "a file made anew, longer, is read from its start"
    );
}
