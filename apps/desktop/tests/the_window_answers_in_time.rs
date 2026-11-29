//! The shipped window over a real daemon, measured against the startup and
//! response targets (`NOCTUA.md §12.10`; acceptance criterion 3): how long a
//! window takes to be shown and take keys with no daemon running, shown again
//! once hidden and once closed with one running, and how long its response to
//! a key in the prompt line, a filter step and a focus change takes to be
//! drawn.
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
//!   nothing, one typed where it filters the command list, and the keyboard
//!   moved between the prompt line and the modeline, each timed by the page,
//!   **each answered step held to take no less than the frame that drew it,
//!   and some frame of each kind held to take time**, so a time that left its
//!   frame out, or was none, fails in every run.
//!
//! **What becomes of the numbers is the gate's.** Asked by `cargo xtask check
//! --bench` — `NC_DESKTOP_BENCH` naming a directory, and `NC_DESKTOP_BENCH_TAKES`
//! how many samples of each scenario, the counts the gate judges them by — the
//! suite takes every sample the benchmark judges and writes them to its file
//! of samples there, one row each, in microseconds, and `xtask/src/bench.rs`
//! reads them, refuses a scenario holding any other count, writes their
//! percentiles beside them and judges each against its target. Run by the
//! gate itself, it takes a few of each and judges no time at all: it holds
//! only that every sample is taken — each show drawn with the keyboard on the
//! prompt, each step answered — so the benchmark cannot rot between the runs
//! that judge it.
//!
//! **The window is handed a home of its own**, as in the window's other
//! suites, and is held to write nothing in it.
//!
//! It spawns a process, so no mutation command runs it.

use std::fmt::Write as _;
use std::io::{BufRead as _, Write as _};
use std::path::Path;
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

/// The one test, by the name the harness filters it with.
const NAME: &str = "the_window_is_shown_and_answers_within_its_targets";

/// How long the window is left hidden before it is shown again: a person
/// shows it again seconds after hiding it, never as the hide lands.
const BETWEEN: Duration = Duration::from_millis(100);

/// How long a command a daemon refused while its kernel was not running yet
/// waits before it is asked again.
const RECOVERING: Duration = Duration::from_millis(5);

/// Every scenario the suite takes samples of, by the word its samples are
/// written under, in the order it takes them.
const SCENARIOS: [&str; 6] = ["cold", "show", "reopen", "key", "focus", "filter"];

/// How many samples of each scenario are taken, in the order of
/// [`SCENARIOS`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Counts([usize; 6]);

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
        let mut counts = [None; 6];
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
        let mut read = [0; 6];
        for (at, count) in counts.into_iter().enumerate() {
            read[at] = count?;
        }
        Some(Self(read))
    }
}

/// What the gate itself takes, which it judges no time of: one cold start,
/// two shows and two reopenings, and sixteen steps of each kind.
const TRIED: Counts = Counts([1, 2, 2, 16, 16, 16]);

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
    /// standard input and its standard error piped.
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

/// A cold start, from no daemon and no window running, shows and
/// reopenings with the daemon running and the window ready, and the three
/// kinds of step, each sample taken and — asked by `cargo xtask check
/// --bench` — written for the gate to judge.
#[test]
#[expect(
    clippy::too_many_lines,
    reason = "one benchmark, in order: each phase stands on the window and the daemon the one \
              before left, and splitting it would start a daemon and a webview again for each"
)]
fn the_window_is_shown_and_answers_within_its_targets() {
    if let Some(executable) = std::env::var_os(SERVES) {
        nc_daemon::run::serve(Path::new(&executable)).expect("the daemon ran");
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
    let serve = |installed: &Installed| {
        installed.spawn_as(
            &this,
            &["--exact", NAME, "--nocapture", "--test-threads=1"],
            &[(SERVES, installed.executable.as_os_str())],
        )
    };
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("a runtime");
    let found = nc_channel::found::beside(&installed.executable).expect("the install");
    let mut asker = nc_desktop::client::Asker::new(found);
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
                    std::thread::sleep(RECOVERING);
                }
                Err(refusal) => panic!("{command} was refused: {refusal:?}"),
            }
        }
    };
    let display = nc_platform::testing::Display::for_a_window().expect("a display");
    let home = Home::under(installed.root());
    let mut samples = Samples::default();

    // **Cold**: from no daemon and no window, the daemon started and asked
    // to show the window as soon as it answers, and the window started then
    // — the state the daemon restored read first, while the window starts,
    // and held to have every window hidden, as the stop before it kept it.
    let mut kept = None;
    for cold in 0..counts.of("cold") {
        let started = Instant::now();
        let mut daemon = serve(&installed);
        drop(runtime.block_on(daemon.connected()));
        let mut window = Desktop::start(&binary, &display, &home);
        let restored = run("shell.read", none());
        assert!(
            hidden(&restored),
            "cold start {} restored a window shown, so the Leader would not show it: {}",
            cold + 1,
            restored.to_canonical()
        );
        run("leader.tap", none());
        let (drawn, (prompt, _)) = window.framed();
        samples.timed("cold", (started, drawn), prompt);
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

    drop(window);
    drop(daemon);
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
        }
        None => assert_eq!(
            samples.unanswered(),
            std::collections::BTreeMap::new(),
            "a sample was not answered: {samples:?}"
        ),
    }
}
