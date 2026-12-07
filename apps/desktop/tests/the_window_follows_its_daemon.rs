//! The shipped window over a real daemon: it opens hidden and undecorated
//! with the footer alone, shows, hides, resizes and moves as the daemon's
//! state says, draws a second seat as the design system draws the first,
//! holds every page inside the smallest window with every control a touch
//! can reach, scrolls a page where the state holds it, and, killed, comes
//! back drawing exactly what it drew, at the size and the place it had and
//! its page scrolled where it was, from the state the daemon kept; and, its
//! daemon killed, runs on saying so on its alert line until a daemon is
//! reached again (`NOCTUA.md §12.1`, §12.2, §12.17, §12.18, §12.19;
//! acceptance criteria 2, 4 and 10).
//!
//! **A real daemon and the real binary.** The daemon is a child of this
//! suite's own binary told to serve a scratch install (`nc_daemon::testing`),
//! so no stale `noctua-daemon` is what runs; the built `noctua-desktop` is
//! linked beside that install's manifest, as an installer puts it, and
//! started on a display the test is handed (`nc_platform::testing::Display`:
//! on Linux an `Xvfb` of its own, the session's own on macOS and Windows).
//! The suite changes the interface's state only as the CLI does, by commands
//! through the one client the window itself asks with
//! (`nc_desktop::client::Asker`).
//!
//! **What the window shows is read from what it says**: the install is a
//! test's — relocated under a namespace — so the window prints, each time the
//! state, the page's scale, the registry or its place moved, one line of what
//! the system says of the window — shown, decorated, where its corner is —
//! of whether it acts as one that holds the system's focus, and whether its
//! last word as that focus moved was that seat 1's keyboard left it, and of
//! what its page says it shows: its size in CSS pixels, whether
//! everything drawn stands inside it either way, whether every line of the
//! footer stands whole inside it, whether every control is at
//! least `--noctua-target-min` each way and every box that scrolls what it
//! holds a stop of the keyboard or holding one, whether each seat's attribute
//! changes how its element is drawn, where the system's own keyboard is,
//! which parts draw anything, every seat's state by the element it is on, and
//! a digest of the markup the page holds (`nc_desktop::host::witnessed_line`).
//! A real install never prints it.
//!
//! **The window is handed a home of its own** (`Home`): `HOME` and every
//! XDG base directory under the install's scratch root, so the suite holds
//! that the window writes nothing in a person's own directories — its
//! webview keeps nothing of its own, and the folder a system's webview keeps
//! even so is the install's (`nc_platform::webview::Kept`) — and never
//! touches the person's real ones. The GL driver's shader cache, which is the
//! driver's and no webview's, is turned off for it.
//!
//! **Nothing here is not applicable on any system**: each step is the
//! window's own, through `tao` and the system's webview, on the display a
//! runner has. Moving and resizing by the system's own gestures, and a touch
//! screen's own tap, are not driven — no runner has the hand that makes them
//! — and are on the list kept by hand at the Stage's close.
//!
//! It spawns a process, so no mutation command runs it.

use std::collections::BTreeMap;
use std::io::BufRead as _;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

use nc_canon::Value;
use nc_daemon::testing::{Installed, PATIENCE};

/// What tells a child of this binary to serve the install it names.
const SERVES: &str = "NC_DESKTOP_WINDOW_SERVES";

/// How long a window prints nothing before what it printed last is taken
/// as what it settled on.
///
/// A note the window says once it drew a state reaches the daemon and comes
/// back as the next state within a round trip of the channel, milliseconds
/// on a runner; this is three orders of magnitude above that and two below
/// [`PATIENCE`].
const QUIET: Duration = Duration::from_secs(2);

/// How often the daemon is asked again while the suite waits for its state
/// to stand ([`stood`]).
const SOON: Duration = Duration::from_millis(10);

/// How long the state holds seat 1's keyboard in one place, read every
/// [`SOON`], before the suite takes it as where the windows left it
/// ([`stood`]): far past the note's round trip for which a window that acts
/// on a loss of the system's focus at once holds it on no part, where that
/// system reports the focus lost and taken again and the loop hands the two
/// over apart (`nc_desktop::host::away_after`,
/// `nc_desktop::host::acts_on_a_loss`), and past the order two desktops' words
/// reach the daemon in — a few milliseconds on an idle machine, and under 25
/// measured under 16 busy loops on 16 cores.
const STOOD: Duration = Duration::from_millis(500);

/// The one test, by the name the harness filters it with.
const NAME: &str = "the_window_shows_hides_and_comes_back_from_its_daemon_with_a_second_seat";

/// One line the window printed of what it shows, by its words.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Witnessed(BTreeMap<String, String>);

impl Witnessed {
    /// The line `line` is, where it is one the window prints of itself.
    fn read(line: &str) -> Option<Self> {
        let rest = line.strip_prefix("noctua-desktop: witnessed ")?;
        Some(Self(
            rest.split(' ')
                .filter_map(|word| word.split_once('='))
                .map(|(name, value)| (name.to_owned(), value.to_owned()))
                .collect(),
        ))
    }

    /// The value of `name`, or nothing where the line holds none.
    fn get(&self, name: &str) -> &str {
        self.0.get(name).map_or("", String::as_str)
    }

    /// Every seat's state on the page.
    fn seats(&self) -> Vec<&str> {
        match self.get("seats") {
            "-" | "" => Vec::new(),
            seats => seats.split(',').collect(),
        }
    }
}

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

/// The desktop's binary running for the install, what it prints read line
/// by line on a thread of its own; killed and waited for however the suite
/// leaves.
struct Desktop {
    /// The binary, running.
    child: Child,
    /// Each line it prints on its standard error, as it prints it.
    lines: mpsc::Receiver<String>,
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
    /// `binary` started on `display`, handed `home`, its standard error
    /// piped, and its webview started as the daemon starts a desktop's
    /// (`nc_platform::webview_environment`).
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
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::piped());
        let mut child = command.spawn().expect("the desktop starts");
        let error = child.stderr.take().expect("its standard error");
        let (sender, lines) = mpsc::channel();
        std::thread::spawn(move || {
            for line in std::io::BufReader::new(error).lines().map_while(Result::ok) {
                if sender.send(line).is_err() {
                    break;
                }
            }
        });
        Self {
            child,
            lines,
            heard: Vec::new(),
        }
    }

    /// The first line it prints from now on of which `wanted` holds, within
    /// [`PATIENCE`]; the suite fails naming `what`, with everything it
    /// printed, otherwise.
    fn until(&mut self, what: &str, wanted: impl Fn(&Witnessed) -> bool) -> Witnessed {
        let deadline = Instant::now() + PATIENCE;
        loop {
            let left = deadline.saturating_duration_since(Instant::now());
            match self.lines.recv_timeout(left) {
                Ok(line) => {
                    let seen = Witnessed::read(&line);
                    self.heard.push(line);
                    if let Some(seen) = seen
                        && wanted(&seen)
                    {
                        return seen;
                    }
                }
                Err(mpsc::RecvTimeoutError::Timeout | mpsc::RecvTimeoutError::Disconnected) => {
                    panic!(
                        "the window never showed {what} within {PATIENCE:?}; it printed:\n{}",
                        self.heard.join("\n")
                    )
                }
            }
        }
    }

    /// The last line it prints from `latest` on, once it has printed nothing
    /// for [`QUIET`], within [`PATIENCE`]; the suite fails with everything it
    /// printed otherwise.
    ///
    /// **The first line a step waits for is not always the last the window
    /// draws for that step.** The window prints a line for each state it
    /// draws, and a note it says of itself once it drew one moves the state
    /// again: the system's keyboard put on a list is said as seat 1's
    /// selection, and a part the page cannot take the keyboard on is answered
    /// with where the keyboard is. So the line a step waited for can be
    /// followed by the one the window settles on, and a window started again
    /// is handed only that last state.
    fn settled(&mut self, latest: Witnessed) -> Witnessed {
        let deadline = Instant::now() + PATIENCE;
        let mut latest = latest;
        loop {
            let left = deadline.saturating_duration_since(Instant::now());
            let quiet = left >= QUIET;
            match self.lines.recv_timeout(if quiet { QUIET } else { left }) {
                Ok(line) => {
                    if let Some(seen) = Witnessed::read(&line) {
                        latest = seen;
                    }
                    self.heard.push(line);
                }
                Err(mpsc::RecvTimeoutError::Timeout) if quiet => return latest,
                Err(mpsc::RecvTimeoutError::Timeout | mpsc::RecvTimeoutError::Disconnected) => {
                    panic!(
                        "the window never stopped printing within {PATIENCE:?}; it printed:\n{}",
                        self.heard.join("\n")
                    )
                }
            }
        }
    }
}

/// An empty object: a command's arguments where it takes none.
fn none() -> Value {
    Value::object(Vec::<(&str, Value)>::new())
}

/// Where the daemon's state, as `shell.read` answers it in `read`, puts the
/// system's own seat's keyboard: the part's word, or `-` for nowhere.
fn keyboard_of(read: &Value) -> String {
    /// The field `name` of `value`, where it is an object.
    fn field<'a>(value: &'a Value, name: &str) -> Option<&'a Value> {
        match value {
            Value::Object(fields) => fields.get(name),
            _ => None,
        }
    }
    let seats = field(read, "shell").and_then(|shell| field(shell, "seats"));
    let Some(Value::Array(seats)) = seats else {
        return "-".to_owned();
    };
    seats
        .iter()
        .find(|seat| matches!(field(seat, "seat"), Some(Value::Integer(1))))
        .and_then(|seat| field(seat, "focus"))
        .and_then(|focus| match field(focus, "region") {
            Some(Value::Text(region)) => Some(region.clone()),
            _ => None,
        })
        .unwrap_or_else(|| "-".to_owned())
}

/// The state as `read` answers it, read every [`SOON`] until it has held
/// seat 1's keyboard in one place — a part, or nothing — for [`STOOD`], within
/// [`PATIENCE`]; the suite fails naming `what` otherwise.
///
/// **A read the windows' words can still move is read until it stood**: a
/// window that acts on a loss of the system's focus at once says the
/// keyboard left it and then that it is back, a note's round trip apart,
/// where its system reports the focus lost and taken again and the loop hands
/// the two over apart (`nc_desktop::host::away_after`,
/// `nc_desktop::host::acts_on_a_loss`); and two desktops of the same window
/// each say where the keyboard is, in an order their scheduling decides.
fn stood(what: &str, read: &mut dyn FnMut() -> Value) -> Value {
    let deadline = Instant::now() + PATIENCE;
    let mut held: Option<(Instant, String)> = None;
    loop {
        let state = read();
        let now = keyboard_of(&state);
        held = match held {
            Some((since, on)) if on == now => Some((since, on)),
            _ => Some((Instant::now(), now)),
        };
        if held
            .as_ref()
            .is_some_and(|(since, _)| since.elapsed() >= STOOD)
        {
            return state;
        }
        assert!(
            Instant::now() < deadline,
            "the state never held seat 1's keyboard in one place for {STOOD:?} {what}, within \
             {PATIENCE:?}; it holds it on {:?}",
            keyboard_of(&state)
        );
        std::thread::sleep(SOON);
    }
}

/// Whether the daemon's state, as `shell.read` answers it in `read`, holds a
/// page open in the drawer — the leader menu a tap opens among them.
fn drawer_holds_a_page(read: &Value) -> bool {
    let Value::Object(top) = read else {
        return false;
    };
    let pages = match top.get("shell") {
        Some(Value::Object(shell)) => match shell.get("drawer") {
            Some(Value::Object(drawer)) => drawer.get("pages"),
            _ => None,
        },
        _ => None,
    };
    matches!(pages, Some(Value::Array(pages)) if !pages.is_empty())
}

/// Whether the page `seen` holds has been laid out in a window shown: a
/// webview a hidden window holds may have no size at all, which `WebKitGTK`
/// gives it until the window is mapped, and says its size once it has one.
fn laid_out(seen: &Witnessed) -> bool {
    seen.get("shown") == "1"
        && !seen.get("page").starts_with("0x")
        && !seen.get("page").ends_with("x0")
}

/// The window opens hidden and undecorated with nothing but the footer,
/// shows when the Leader is tapped with the keyboard on its prompt, opens
/// the leader menu in its drawer at the next tap, gives the keyboard back to
/// the prompt line when Esc's command closes the menu and keeps it in the
/// drawer where the drawer still shows a page, answers a part it cannot take
/// the keyboard on with where its keyboard is, keeps the keyboard in the
/// drawer when the menu's list becomes the command list, which takes it no
/// longer, the state following the page each time, draws a second seat's
/// hover and keyboard where the state puts them and as the design system
/// draws a state, keeps everything inside the smallest window with every
/// control at least the least target, moves where the state puts it, puts
/// the keyboard on the sidebar; killed, it leaves the daemon's state as it
/// was, and started again it draws exactly what it drew, at its size and its
/// place; its daemon killed, it says so on its alert line, inside the
/// smallest window, and takes the line away once a daemon is reached again;
/// and it hides when the state says so.
#[test]
#[expect(
    clippy::too_many_lines,
    reason = "one window's life, in order: each step stands on the state the one before left, \
              and splitting it would start a daemon and a webview again for each"
)]
fn the_window_shows_hides_and_comes_back_from_its_daemon_with_a_second_seat() {
    if let Some(executable) = std::env::var_os(SERVES) {
        nc_daemon::run::serve(Path::new(&executable)).expect("the daemon ran");
        return;
    }
    let this = std::env::current_exe().expect("this test binary");
    let installed = Installed::new(&this);
    let built = Path::new(env!("CARGO_BIN_EXE_noctua-desktop"));
    let desktop = installed
        .layout
        .install
        .join(built.file_name().expect("a binary's name"));
    // Linked where the system allows it, and copied where it does not, as
    // the daemon's own binary is.
    if std::fs::hard_link(built, &desktop).is_err() {
        std::fs::copy(built, &desktop).expect("the desktop is copied beside the manifest");
    }
    let mut daemon = installed.spawn_as(
        &this,
        &["--exact", NAME, "--nocapture", "--test-threads=1"],
        &[(SERVES, installed.executable.as_os_str())],
    );
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("a runtime");
    drop(runtime.block_on(daemon.connected()));
    let found = nc_channel::found::beside(&installed.executable).expect("the install");
    let mut asker = nc_desktop::client::Asker::new(found);
    let mut run = |command: &str, args: Value| -> Value {
        runtime
            .block_on(asker.dispatch(command, args))
            .expect("the daemon answered")
            .unwrap_or_else(|refusal| panic!("{command} was refused: {refusal:?}"))
    };
    let display = nc_platform::testing::Display::for_a_window().expect("a display");
    let home = Home::under(installed.root());
    let mut window = Desktop::start(&desktop, &display, &home);

    // **The first run**: hidden and undecorated — what its page draws is
    // read once it is shown, since a webview a hidden window holds may not be
    // laid out at all.
    let first = window.until("its first run, hidden", |seen| seen.get("shown") == "0");
    assert_eq!(first.get("decorated"), "0", "{first:?}");
    // **No secret, so an ordinary client**: this suite started it, not its
    // daemon, and it attaches as nothing.
    assert_eq!(first.get("attached"), "0", "{first:?}");

    // **Shown by the Leader**, the keyboard on the prompt, the footer alone
    // and nothing outside the window.
    run("leader.tap", none());
    let shown = window.until("itself shown with the keyboard on its prompt", |seen| {
        seen.get("shown") == "1" && seen.get("keyboard") == "prompt" && laid_out(seen)
    });
    assert_eq!(
        (
            shown.get("decorated"),
            shown.get("shows"),
            shown.get("fits"),
            shown.get("lines"),
            shown.get("reachable"),
            shown.seats(),
        ),
        ("0", "footer", "1", "1", "1", Vec::<&str>::new()),
        "{shown:?}"
    );

    // **A page in the workspace area**, which the sidebar lists: the
    // workspace area draws no page of its own yet, so the footer is still all
    // the window draws.
    run(
        "page.open",
        Value::object([
            ("kind", Value::text("home")),
            ("in", Value::text("workspace")),
        ]),
    );
    let opened = window.until("a page opened in its workspace area", |seen| {
        laid_out(seen) && seen.get("drawn") != shown.get("drawn")
    });
    assert_eq!(
        (opened.get("shows"), opened.get("keyboard")),
        ("footer", "prompt"),
        "{opened:?}"
    );

    // **A second window attached to the same daemon draws the same state**
    // (§12.1): a second desktop started on the display, as a person may run
    // one, draws what the first draws — its markup, by its digest — and a
    // message the CLI says is drawn alike by both.
    let elsewhere = installed.root().join("second");
    nc_platform::create_private_directory(&elsewhere).expect("a second scratch");
    let mut second = Desktop::start(&desktop, &display, &Home::under(&elsewhere));
    second.until("a second window drawing what the first draws", |seen| {
        seen.get("shown") == "1" && seen.get("drawn") == opened.get("drawn")
    });
    run(
        "info.say",
        Value::object([("text", Value::text("both windows"))]),
    );
    let said = window.until("the first window drawing the message", |seen| {
        laid_out(seen) && seen.get("drawn") != opened.get("drawn")
    });
    let alike = second.until("the second window drawing what the first draws", |seen| {
        seen.get("drawn") == said.get("drawn")
    });
    run("info.clear", none());
    let cleared = window.until("the first window drawing the message cleared", |seen| {
        seen.get("drawn") == opened.get("drawn")
    });

    // **The system's focus taken by the second** (§12.8): the second took
    // it as it was shown, its page's keyboard on the prompt line where the
    // state held it, and the first, shown still, acted on the loss at once
    // (`host::away_after`) and said seat 1's keyboard left it, the state
    // holding it there then. Where the keyboard ends in the state is the
    // last of two processes' words to reach the daemon, in an order their
    // scheduling decides: the first's — the state then holds it on nothing,
    // though the first's page holds its own on the prompt line still, which
    // its engine says as no move — or the second's, that it is on its
    // prompt line, which it says only where it heard of its focus after the
    // first's word reached it, the state then holding the keyboard in no
    // part of the window (`host::back_said`). Under 16 busy loops on 16
    // cores, 5 runs in 35 ended on the prompt line, the second told of its
    // focus 17 to 23 ms after the first's word, and the rest on nothing,
    // the second told within 13 ms. So each window's line is read once it
    // settled, and the state once it stood: the first acting as one that
    // lost the focus, its last word that the keyboard left it, the second
    // as one that holds it with its keyboard on its prompt line, and the
    // keyboard on nothing or on that prompt line.
    let quiet = window.settled(cleared);
    let alike = second.settled(alike);
    assert_eq!(
        (
            quiet.get("focused"),
            quiet.get("left"),
            alike.get("focused"),
            alike.get("keyboard")
        ),
        ("0", "1", "1", "prompt"),
        "the first window, the system's focus taken by the second, did not say seat 1's keyboard \
         left it, or the second does not hold that focus with its keyboard on its prompt line:\n\
         {quiet:?}\n{alike:?}"
    );
    let both = stood("once both windows settled", &mut || {
        run("shell.read", none())
    });
    assert!(
        ["-", "prompt"].contains(&keyboard_of(&both).as_str()),
        "two windows, the second holding the system's focus, left seat 1's keyboard elsewhere \
         than on nothing or on the prompt line: {both:?}"
    );
    drop(second);

    // **A Leader tap on a window shown that holds no keyboard is rule 1's**
    // (§12.8): it focuses the window and its prompt line, and opens no leader
    // menu in a window that takes no key; and it raises the window, which
    // takes the system's focus at it, shown already (`host::takes_the_focus`).
    // Once the second has ended, X11 gives the first its focus back, which
    // it says as its keyboard back on its prompt line where the state holds
    // the keyboard in no part of it, and Windows puts the first back in
    // front with its own handle holding the keyboard and tells it nothing,
    // so it acts as one that lost the focus and its page holds no keyboard:
    // the design system's list the keyboard is put on below would take no
    // option, so the first window would say no selection, while the window
    // started again after its kill, which takes the focus as it is shown,
    // says one — in both CI runs of b7e7346 on Windows the window started
    // again drew the markup a Linux run's first window draws once it said
    // that selection, and the first drew another. So the keyboard is said on
    // nothing once the first settled, by `shell.focus` naming no part, as
    // the window says it, and the tap's ask is where the first, on Windows,
    // reads that it is in front and takes the focus
    // (`host::taken_in_front`). **On X11 the
    // focus given back is the pointer's**: the server gives it to no
    // window, `GetInputFocus` naming none, and the window under the pointer
    // takes the keys, so the tap's ask makes the focus the window's own,
    // which GTK reports as the focus lost and taken again — the window then
    // says the keyboard left it and is back, a note's round trip apart, where
    // its loop hands the two over apart (`host::away_after`,
    // `host::acts_on_a_loss`), and the state is read once it stood.
    let ended = window.settled(quiet);
    run("shell.focus", none());
    window.settled(ended);
    run("leader.tap", none());
    let tapped = stood("after the tap", &mut || run("shell.read", none()));
    assert_eq!(
        (keyboard_of(&tapped), drawer_holds_a_page(&tapped)),
        ("prompt".to_owned(), false),
        "a tap on a window shown that held no keyboard was not rule 1's: {tapped:?}"
    );
    let focused = window.until("its keyboard on its prompt line again", |_| true);
    let focused = window.settled(focused);
    assert_eq!(
        (
            focused.get("shown"),
            focused.get("keyboard"),
            focused.get("shows"),
            focused.get("drawn")
        ),
        ("1", "prompt", "footer", opened.get("drawn")),
        "{focused:?}"
    );

    // **The journal's page whole in the smallest window** (§12.16, §12.19):
    // a page of the journal, which its guardian reads, laid out inside the
    // window at its least, every control reached; then closed, and the
    // window at the size it had.
    let usual = shown.get("page").to_owned();
    run(
        "page.open",
        Value::object([
            ("kind", Value::text("dev")),
            ("topic", Value::text("journal")),
            ("in", Value::text("workspace")),
        ]),
    );
    let sized = |size: &str| {
        let (width, height) = size.split_once('x').expect("a size");
        Value::object([
            ("width", Value::Integer(width.parse().expect("a width"))),
            ("height", Value::Integer(height.parse().expect("a height"))),
        ])
    };
    run("window.resize", sized("320x240"));
    let least = window.until("the journal's page in the smallest window", |seen| {
        seen.get("page") == "320x240"
            && seen
                .get("paged")
                .split(',')
                .any(|one| one == "w:read:answered")
    });
    assert_eq!(
        (
            least.get("fits"),
            least.get("lines"),
            least.get("reachable")
        ),
        ("1", "1", "1"),
        "{least:?}"
    );
    run("page.close", none());
    run("window.resize", sized(&usual));
    window.until("the window at its size again, the journal closed", |seen| {
        seen.get("page") == usual && seen.get("drawn") == opened.get("drawn")
    });

    // **The keyboard given up to the workspace area**, where a click on
    // nothing in it gives it: the window gives its keyboard up to nothing,
    // and a tap then puts it back on the prompt line rather than open the
    // leader menu (§12.8, the first rule).
    run(
        "shell.focus",
        Value::object([("region", Value::text("workspace"))]),
    );
    window.until("its keyboard on nothing", |seen| {
        seen.get("keyboard") == "-" && seen.get("shows") == "footer"
    });
    run("leader.tap", none());
    window.until(
        "its keyboard back on the prompt, and no leader menu",
        |seen| seen.get("keyboard") == "prompt" && seen.get("shows") == "footer",
    );

    // **The leader menu**, in the drawer, the keyboard on it.
    run("leader.tap", none());
    window.until("the leader menu in its drawer", |seen| {
        seen.get("shows") == "footer,drawer" && seen.get("keyboard") == "drawer"
    });

    // **Closed by Esc's command**, the drawer's one page: the drawer then
    // shows nothing, so the keyboard goes back to the prompt line, in the
    // state as on the page — never left on the list the draw took away.
    run("drawer.back", none());
    let closed = window.until("the leader menu closed", |seen| {
        seen.get("shows") == "footer"
    });
    assert_eq!(closed.get("keyboard"), "prompt", "{closed:?}");
    assert_eq!(keyboard_of(&run("shell.read", none())), "prompt");

    // **A part the page cannot take the keyboard on**, named by the state:
    // the sidebar, hidden. The page answers with where its keyboard is, and
    // the state follows it back to the prompt line.
    run(
        "shell.focus",
        Value::object([("region", Value::text("sidebar"))]),
    );
    let deadline = Instant::now() + PATIENCE;
    while keyboard_of(&run("shell.read", none())) != "prompt" {
        assert!(
            Instant::now() < deadline,
            "the state kept the keyboard on a hidden sidebar"
        );
        window.until("a line once the state moved", |_| true);
    }

    // **The leader menu beside a page in the drawer**, closed by Esc's
    // command: the drawer still shows the page, so the keyboard stays in the
    // drawer — the menu's list taken away, on the drawer's own element — in
    // the state as on the page. The window moved after it, so the line read
    // is one drawn past the menu's closing.
    run(
        "page.open",
        Value::object([("kind", Value::text("help")), ("in", Value::text("drawer"))]),
    );
    run("leader.tap", none());
    window.until("the leader menu beside a page in its drawer", |seen| {
        seen.get("shows") == "footer,drawer" && seen.get("keyboard") == "drawer"
    });
    run("drawer.back", none());
    run(
        "window.move",
        Value::object([("x", Value::Integer(40)), ("y", Value::Integer(60))]),
    );
    let beside = window.until("the page left in its drawer", |seen| {
        seen.get("at") == "40,60"
    });
    assert_eq!(
        (beside.get("shows"), beside.get("keyboard")),
        ("footer,drawer", "drawer"),
        "{beside:?}"
    );
    assert_eq!(keyboard_of(&run("shell.read", none())), "drawer");
    run("drawer.back", none());
    let emptied = window.until("its drawer emptied", |seen| seen.get("shows") == "footer");
    assert_eq!(emptied.get("keyboard"), "prompt", "{emptied:?}");
    run("leader.tap", none());
    window.until("the leader menu in its drawer again", |seen| {
        seen.get("shows") == "footer,drawer" && seen.get("keyboard") == "drawer"
    });

    // **The leader menu's list become the command list**, by a prompt
    // another hand set: the list stays where it was, and is no stop of the
    // keyboard now, the prompt's keys walking it. The drawer still shows it,
    // so the keyboard stays in the drawer — on its own element, the list
    // taking it no longer — in the state as on the page, and is never left
    // to the webview to drop onto nothing.
    run("prompt.set", Value::object([("text", Value::text(":"))]));
    run(
        "window.move",
        Value::object([("x", Value::Integer(60)), ("y", Value::Integer(40))]),
    );
    let listed = window.until("the command list in its drawer", |seen| {
        seen.get("at") == "60,40"
    });
    // Every command, more than the drawer shows: the box that scrolls them
    // is a stop of the keyboard, the list itself being none.
    assert_eq!(
        (
            listed.get("shows"),
            listed.get("keyboard"),
            listed.get("reachable")
        ),
        ("footer,drawer", "drawer", "1"),
        "{listed:?}"
    );
    assert_eq!(keyboard_of(&run("shell.read", none())), "drawer");
    run("prompt.clear", none());
    let cleared = window.until("its prompt cleared", |seen| seen.get("shows") == "footer");
    assert_eq!(cleared.get("keyboard"), "prompt", "{cleared:?}");
    run("leader.tap", none());
    window.until("the leader menu in its drawer once more", |seen| {
        seen.get("shows") == "footer,drawer" && seen.get("keyboard") == "drawer"
    });

    // **A second seat**: its pointer over the info line's chevron and its
    // keyboard on the prompt, where the system's own seat is not, each drawn
    // by the design system's attribute and changing how its element is drawn.
    run(
        "shell.hover",
        Value::object([
            ("seat", Value::Integer(2)),
            ("by", Value::text("pointer")),
            ("target", Value::text("info.expand")),
        ]),
    );
    run(
        "shell.focus",
        Value::object([
            ("seat", Value::Integer(2)),
            ("region", Value::text("prompt")),
        ]),
    );
    let seated = window.until("a second seat's hover and keyboard", |seen| {
        seen.seats() == ["2:hover:info.expand", "2:focus:prompt"]
    });
    assert_eq!(
        (seated.get("styled"), seated.get("keyboard")),
        ("1", "drawer"),
        "a second seat is drawn as the first's states are, and moves nothing of the first's: \
         {seated:?}"
    );

    // **Its place in a list**: its keyboard in the drawer and its selection
    // on an entry of the leader menu, drawn on that option by the design
    // system's twin of the mark a walked list moves, its keyboard on the
    // list around it — where the system's own keyboard is, which it moves
    // nothing of — and back on the prompt once it leaves.
    for (region, target) in [("drawer", Some("page.shortcuts")), ("prompt", None)] {
        run(
            "shell.focus",
            Value::object([("seat", Value::Integer(2)), ("region", Value::text(region))]),
        );
        run(
            "shell.hover",
            Value::object(
                [("seat", Value::Integer(2)), ("by", Value::text("keyboard"))]
                    .into_iter()
                    .chain(target.map(|target| ("target", Value::text(target)))),
            ),
        );
        let placed = window.until("a second seat's place in a list", |seen| {
            seen.seats()
                == if target.is_some() {
                    vec![
                        "2:hover:info.expand",
                        "2:focus:drawer",
                        "2:option:page.shortcuts",
                    ]
                } else {
                    vec!["2:hover:info.expand", "2:focus:prompt"]
                }
        });
        assert_eq!(
            (placed.get("styled"), placed.get("keyboard")),
            ("1", "drawer"),
            "{placed:?}"
        );
    }

    // **The smallest window**: everything inside it, every control a target.
    run(
        "window.resize",
        Value::object([
            (
                "width",
                Value::Integer(i64::from(nc_catalog::KERNEL.shell_window_min_width)),
            ),
            (
                "height",
                Value::Integer(i64::from(nc_catalog::KERNEL.shell_window_min_height)),
            ),
        ]),
    );
    let least = format!(
        "{}x{}",
        nc_catalog::KERNEL.shell_window_min_width,
        nc_catalog::KERNEL.shell_window_min_height
    );
    let small = window.until("its page at the least size", |seen| {
        seen.get("page") == least
    });
    assert_eq!(
        (
            small.get("fits"),
            small.get("lines"),
            small.get("reachable"),
            small.get("styled")
        ),
        ("1", "1", "1", "1"),
        "{small:?}"
    );

    // **The info line expanded in the smallest window**, over the drawer
    // holding the leader menu: a message and every seat's row, more than the
    // window holds, and the footer's lines still inside it, the info line
    // scrolling what it cannot show. Expanded, its chevron runs
    // `info.collapse`, so the second seat's pointer is over nothing.
    run(
        "info.say",
        Value::object([(
            "text",
            Value::text(
                "A message long enough to wrap onto several rows of the info line in the \
                 smallest window the interface is ever drawn in, so that expanded, the line \
                 holds more than the window has room for",
            ),
        )]),
    );
    run(
        "shell.hover",
        Value::object([
            ("seat", Value::Integer(1)),
            ("by", Value::text("pointer")),
            ("target", Value::text("sidebar.cycle")),
        ]),
    );
    run("info.expand", none());
    let expanded = window.until("its info line expanded at the least size", |seen| {
        seen.get("page") == least && seen.seats() == ["2:focus:prompt"]
    });
    assert_eq!(
        (
            expanded.get("fits"),
            expanded.get("lines"),
            expanded.get("reachable"),
            expanded.get("keyboard"),
        ),
        ("1", "1", "1", "drawer"),
        "the footer's lines stay inside the smallest window: {expanded:?}"
    );
    run("info.collapse", none());
    run("info.clear", none());
    window.until("its info line one line again", |seen| {
        seen.get("page") == least && seen.seats() == ["2:hover:info.expand", "2:focus:prompt"]
    });

    // **Moved by command**: its corner where the state puts it.
    run(
        "window.move",
        Value::object([("x", Value::Integer(80)), ("y", Value::Integer(120))]),
    );
    window.until("its corner where the state put it", |seen| {
        seen.get("at") == "80,120" && seen.get("page") == least
    });

    // **A page scrolled where the state holds it** (§12.1): a help page in
    // front of the workspace area, taller than the smallest window's area,
    // scrolled by `page.scroll` as the CLI scrolls one, and the box that
    // scrolls it brought there — the place the window comes back to below.
    // That a person's own scroll is said to the state is the suite that
    // presses keys' (`the_window_draws_its_pages.rs`).
    run(
        "page.open",
        Value::object([
            ("kind", Value::text("help")),
            ("topic", Value::text("keybindings")),
            ("in", Value::text("workspace")),
        ]),
    );
    run("page.scroll", Value::object([("to", Value::Integer(120))]));
    let scrolled = window.until("its help page scrolled where the state holds it", |seen| {
        seen.get("scrolled")
            .split(',')
            .any(|one| one.ends_with("@120"))
    });
    assert_eq!(
        (
            scrolled.get("fits"),
            scrolled.get("lines"),
            scrolled.get("reachable")
        ),
        ("1", "1", "1"),
        "{scrolled:?}"
    );
    // The page opened closed the leader menu, and the keyboard went back to
    // the prompt line; a tap opens the menu again, so the window killed below
    // draws the drawer as well.
    run("leader.tap", none());
    window.until(
        "the leader menu in its drawer, over the page scrolled",
        |seen| {
            seen.get("shows") == "footer,drawer,workspace"
                && seen.get("keyboard") == "drawer"
                && seen
                    .get("scrolled")
                    .split(',')
                    .any(|one| one.ends_with("@120"))
        },
    );

    // **The sidebar**, shown and then given the keyboard, inside the
    // smallest window as well.
    run("sidebar.cycle", none());
    run("sidebar.cycle", none());
    let sidebar = window.until("the sidebar with the keyboard on it", |seen| {
        seen.get("shows") == "footer,drawer,sidebar,workspace"
            && seen.get("keyboard") == "sidebar"
            && seen.get("page") == least
    });
    // **What it settles on**, which is what it must draw again, and of which
    // everything waited for above still holds.
    let kept = window.settled(sidebar);
    assert_eq!(
        (
            kept.get("shows"),
            kept.get("keyboard"),
            kept.get("page"),
            kept.get("shown"),
            kept.get("fits"),
            kept.get("lines"),
            kept.get("reachable"),
            kept.get("styled"),
            kept.seats(),
        ),
        (
            "footer,drawer,sidebar,workspace",
            "sidebar",
            least.as_str(),
            "1",
            "1",
            "1",
            "1",
            "1",
            vec!["2:hover:info.expand", "2:focus:prompt"]
        ),
        "{kept:?}"
    );

    // **Killed**: the daemon keeps everything the window showed, changed in
    // nothing.
    let before = run("shell.read", none());
    drop(window);
    let after = run("shell.read", none());
    assert_eq!(
        before, after,
        "killing the window changed the daemon's state"
    );

    // **Started again**: it draws exactly what it drew, from the daemon —
    // its help page scrolled where it was among it.
    assert!(
        kept.get("scrolled")
            .split(',')
            .any(|one| one.ends_with("@120")),
        "{kept:?}"
    );
    let mut window = Desktop::start(&desktop, &display, &home);
    let drew = format!("exactly what it drew before it was killed, {kept:?}");
    window.until(&drew, |seen| *seen == kept);

    // **Its daemon killed**: the window runs on, and says so on its alert
    // line, below everything it drew — inside the smallest window too, its
    // control a target, the footer's lines whole.
    drop(daemon);
    let lost = window.until("its alert line", |seen| {
        seen.get("shows").split(',').any(|part| part == "alert")
    });
    assert_eq!(
        (
            lost.get("shows"),
            lost.get("page"),
            lost.get("fits"),
            lost.get("lines"),
            lost.get("reachable"),
        ),
        (
            "footer,drawer,sidebar,workspace,alert",
            least.as_str(),
            "1",
            "1",
            "1"
        ),
        "{lost:?}"
    );

    // **A daemon started again is reached again**: the line goes, and the
    // window draws the state that daemon holds.
    let mut daemon = installed.spawn_as(
        &this,
        &["--exact", NAME, "--nocapture", "--test-threads=1"],
        &[(SERVES, installed.executable.as_os_str())],
    );
    drop(runtime.block_on(daemon.connected()));
    let back = window.until("its daemon reached again", |seen| {
        !seen.get("shows").split(',').any(|part| part == "alert")
    });
    assert_eq!(back.get("attached"), "0", "{back:?}");

    // **Hidden by the state**.
    run("window.hide", none());
    let hidden = window.until("itself hidden", |seen| seen.get("shown") == "0");
    assert_eq!(hidden.get("decorated"), "0", "{hidden:?}");
    drop(window);
    drop(display);

    // **Nothing written in the home it was handed**: its webview keeps
    // nothing of its own.
    assert_eq!(
        home.written(),
        Vec::<std::path::PathBuf>::new(),
        "the window wrote in the home it was handed"
    );
}
