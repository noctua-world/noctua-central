//! The shipped window hears the Leader through its own registration and
//! holds the system's focus a tap gives it: a tap shows the window hidden and
//! gives it the X server's input focus; the Leader pressed within a quarter
//! of a second of the window losing that focus is a tap once the loss
//! stands, which gives it back with the keyboard on the prompt line and
//! opens no menu; the Leader pressed again from the prompt line of the
//! window that holds that focus opens the leader menu; and the Leader held
//! with `Q`, its modifiers down first as a hand holds them, closes the page
//! in front and taps nothing (`NOCTUA.md §12.8`, §12.9). **And a window that
//! hears no Leader of its own** — whose press the daemon hears on Windows,
//! and a compositor's binding runs `noctua leader` for on Wayland, each
//! dispatching `leader.tap` at once — says seat 1's keyboard left it as soon
//! as it loses that focus, so a tap dispatched as those dispatch one, within
//! the quarter of a second a window that hears the Leader waits, is rule 1's.
//!
//! **The window's own registration, on an X server of the suite's own**: the
//! install is a test's, which asks the system for nothing, and the suite tells
//! its window to ask for the Leader as a real install's does
//! (`nc_desktop::host::ASKS_FOR_THE_LEADER`), on the `Xvfb` it is handed
//! (`nc_platform::testing::Display`), so every press reaches the window as a
//! hand's reaches a real install's: the X server's grab hands it to the
//! window's registration, never to its page. **A press of the Leader takes
//! the input focus from the window that holds it and gives it back** — the
//! grab that fires, then the keyboard let go — which ended the hold the press
//! began and said seat 1's keyboard left the window, so a tap from its prompt
//! line opened no menu; and the window asked for the focus at a tap that
//! showed it before its system held it visible, which `tao` dropped on Linux,
//! so a tap that showed the window gave it none; and the page judged a hold
//! the window told it of at once, by the keys it had seen, ahead of the
//! Leader's modifiers still on their way to it, so the Leader held with `Q`
//! was a tap; and **the page let go of the modifiers it had seen down at the
//! blur the engine passes it of that pair**, whenever its own update runs
//! between the two — measured under load — so the Leader held with `Q`, its
//! modifiers down first, was a tap there; and a press made within a quarter
//! of a second of a real loss began a hold the loss ended with no tap, the
//! press lost; and the tap such a loss made, asked while a note of the
//! window's was in flight, reached the daemon ahead of the window's word
//! that the keyboard left it, and opened the leader menu. All six are held
//! here, by what the window draws, by the state and by what the X server
//! answers of its input focus (`Display::focus`), with no window manager on
//! the display to give a window the focus on its own, the window made to
//! lose it as a person leaving it makes it (`Display::leave`); and a window
//! that hears no Leader of its own waited out the same quarter of a second
//! before it said the keyboard left, so a tap the daemon or `noctua leader`
//! dispatched within it opened the menu — held by a second install's window,
//! not told to ask, on a display of its own. The blur the engine passes on,
//! and a note in flight as a loss stands, are races an idle machine does not
//! run, so the probe holds the first as well, in the engine and every time
//! (`nc_desktop::host::Exercised::held`), and the tests of
//! `nc_desktop::host::Behind` the second.
//!
//! **A real daemon and the real binary**, as the window's other suites run
//! them: the daemon a child of this suite's own binary told to serve a
//! scratch install (`nc_daemon::testing`), and the built `noctua-desktop`
//! linked beside that install's manifest. **What the window shows is read
//! from what it says** (`nc_desktop::host::witnessed_line`), and the state
//! from the daemon, through the one client the window asks with
//! (`nc_desktop::client::Asker`).
//!
//! **It stands aside where a test may press no key** — on macOS and Windows
//! (`nc_platform::system::A_TEST_PRESSES_A_KEY`) — saying so by the system's
//! name; the Linux job runs it. It spawns a process, so no mutation command
//! runs it.

use std::io::BufRead as _;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

use nc_canon::Value;
use nc_daemon::testing::{Installed, PATIENCE};
use nc_platform::testing::Display;
use nc_schema::keys::{Key, Modifier};

/// What tells a child of this binary to serve the install it names.
const SERVES: &str = "NC_DESKTOP_LEADER_SERVES";

/// The one test, by the name the harness filters it with.
const NAME: &str = "the_window_hears_its_own_leader_and_holds_the_focus_a_tap_gives_it";

/// The keys a keyboard's left Control, Alt, Shift and Super are, its Space
/// and its `Q`, as an X server numbers them: the Linux kernel's codes for the
/// keys, plus 8.
const CONTROL: u8 = 37;
/// The left Alt.
const ALT: u8 = 64;
/// The left Shift.
const SHIFT: u8 = 50;
/// The left Super.
const SUPER: u8 = 133;
/// Space.
const SPACE: u8 = 65;
/// `Q`.
const KEY_Q: u8 = 24;

/// How often the daemon and the display are asked again while the suite
/// waits for what they hold to move.
const READ_EVERY: Duration = Duration::from_millis(50);

/// How long after the window loses the input focus the Leader is pressed:
/// past the few milliseconds the window takes to hear the loss, and well
/// within the wait before it acts on it (`nc_desktop::host::AWAY_AFTER`).
const LEFT_FOR: Duration = Duration::from_millis(100);

/// How often the daemon is asked again while the suite waits for the word
/// that the keyboard left a window: often, since a quarter of a second is
/// the whole of what it may take.
const SOON: Duration = Duration::from_millis(10);

/// How long the state holds seat 1's keyboard on one part, read every
/// [`SOON`], before the suite takes it as the window left it ([`settled`]).
///
/// Far past the few milliseconds after the X server's word that it holds the
/// input focus in which a window that acts on a loss at once can say the
/// keyboard left it and came back — back within ten milliseconds of the
/// events that made it, measured under a load of about 1.8.
const SETTLED: Duration = Duration::from_millis(500);

/// How long a hand holds the Leader's modifiers before it presses its key:
/// long enough for the page to have seen them go down, which the engine
/// hands it within a few milliseconds.
const SEEN_FOR: Duration = Duration::from_millis(400);

/// How long the Leader is held before `Q` is pressed with it: time for the
/// window to hear the press and tell its page the Leader is held, a few
/// milliseconds measured, on a machine under load — and past the quarter of
/// a second after which the page ends a hold whose modifiers it has not
/// seen go down (`LATE` in `apps/desktop/src/page.rs`).
const HELD_FOR: Duration = Duration::from_millis(500);

/// How long the state is watched not flipping where the next page goes once
/// the Leader held with `Q` closed the page in front: well past the time a
/// tap the window heard takes to reach the state, which the suite's own
/// steps measured under a few hundred milliseconds.
const STANDS: Duration = Duration::from_millis(1_500);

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
    /// `binary` started on `display`, its home and every base directory
    /// under `home`, its standard error piped, its webview started as the
    /// daemon starts a desktop's (`nc_platform::webview_environment`), and
    /// told to ask the system for the Leader where it `asks`.
    fn start(binary: &Path, display: &Display, home: &Path, asks: bool) -> Self {
        nc_platform::process::keep_standard_handles_from_children()
            .expect("this process's standard handles are kept from its children");
        #[expect(
            clippy::disallowed_methods,
            reason = "the binary under test, its standard error read by this suite, so nothing \
                      it writes reaches the gate's output"
        )]
        let mut command = Command::new(binary);
        display.handed_to(&mut command);
        for (variable, directory) in [
            ("HOME", ""),
            ("XDG_DATA_HOME", "xdg_data_home"),
            ("XDG_CACHE_HOME", "xdg_cache_home"),
            ("XDG_CONFIG_HOME", "xdg_config_home"),
            ("XDG_STATE_HOME", "xdg_state_home"),
        ] {
            let path = home.join(directory);
            nc_platform::create_private_directory(&path).expect("a base directory");
            command.env(variable, path);
        }
        if asks {
            command.env(nc_desktop::host::ASKS_FOR_THE_LEADER, "1");
        }
        command
            .env("MESA_SHADER_CACHE_DISABLE", "true")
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

    /// The first line it prints from now on of what it shows that `wanted`
    /// holds of, within [`PATIENCE`]; the suite fails naming `what`, with
    /// everything it printed, otherwise.
    fn until(&mut self, what: &str, wanted: impl Fn(&str) -> bool) -> String {
        let deadline = Instant::now() + PATIENCE;
        loop {
            let left = deadline.saturating_duration_since(Instant::now());
            match self.lines.recv_timeout(left) {
                Ok(line) => {
                    let witnessed = line.starts_with("noctua-desktop: witnessed ");
                    self.heard.push(line.clone());
                    if witnessed && wanted(&line) {
                        return line;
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
}

/// What the witnessed line `line` says of `name`, as its `name=value` word;
/// nothing where it says none.
fn word<'a>(line: &'a str, name: &str) -> &'a str {
    line.split(' ')
        .find_map(|word| word.strip_prefix(name)?.strip_prefix('='))
        .unwrap_or("")
}

/// Every key the witnessed line `line` says the page draws by its label, and
/// what it says of its keys' labels and its warnings, each as
/// `<kind>:<name>=<said>` (`nc_desktop::host::Witnessed::labelled`).
fn labelled(line: &str) -> Vec<&str> {
    word(line, "labelled")
        .split(';')
        .filter(|one| *one != "-")
        .collect()
}

/// The field `name` of the object `value` is.
fn field_of(value: &Value, name: &str) -> Option<Value> {
    match value {
        Value::Object(fields) => fields.get(name).cloned(),
        _ => None,
    }
}

/// An empty object: a command's arguments where it takes none.
fn none() -> Value {
    Value::object(Vec::<(&str, Value)>::new())
}

/// How many help pages the state holds open, as `shell.read` answers it in
/// `read`.
fn help_pages(read: &Value) -> usize {
    match field_of(read, "shell").and_then(|shell| field_of(&shell, "pages")) {
        Some(Value::Array(ref pages)) => pages
            .iter()
            .filter(|page| field_of(page, "kind") == Some(Value::text("help")))
            .count(),
        _ => 0,
    }
}

/// The part seat 1's keyboard is on, as `shell.read` answers it in `read`;
/// none where the state holds it on no part.
fn keyboard_of(read: &Value) -> Option<Value> {
    match field_of(read, "shell").and_then(|shell| field_of(&shell, "seats")) {
        Some(Value::Array(ref seats)) => seats
            .iter()
            .find(|seat| field_of(seat, "seat") == Some(Value::Integer(1)))
            .and_then(|seat| field_of(seat, "focus"))
            .and_then(|focus| field_of(&focus, "region")),
        _ => None,
    }
}

/// The state as `read` answers it, read every [`SOON`] until it has held
/// seat 1's keyboard on one part for [`SETTLED`] with no read in between
/// holding it on none, within [`PATIENCE`]; the suite fails naming `what`
/// otherwise.
///
/// **A window that acts on a loss of the system's focus at once can say the
/// keyboard left it as a show gives it that focus, and then that it is
/// back, where its loop hands the two over apart**
/// (`nc_desktop::host::away_after`, `nc_desktop::host::acts_on_a_loss`): GTK
/// reports the focus taken, lost and taken again within half a millisecond
/// as this suite's `Xvfb` gives a window just shown the input focus, so where
/// no note of the window's is in flight the state can hold the keyboard on no
/// part for a note's round trip, a few milliseconds after the X server says
/// the window holds that focus; a loss and a return the loop hands over
/// together move nothing, and neither word is said. Before a loss was acted
/// on only once the loop had handed over every event it held, the state read
/// once then held the keyboard on none in 4 of 30 runs under a load of about
/// 1.8 — and in 3 of 3 with the word that it is back planted 300 ms late and
/// the read 50 ms late, where read so the suite passed 3 of 3. Read until it
/// has stood, whatever pair is said is said and answered before the suite
/// takes the focus away, so the word that the keyboard left that it times
/// next is the one its own loss makes.
fn settled(what: &str, read: &mut dyn FnMut() -> Value) -> Value {
    let deadline = Instant::now() + PATIENCE;
    let mut stood: Option<(Instant, Value)> = None;
    loop {
        let state = read();
        stood = match (keyboard_of(&state), stood) {
            (None, _) => None,
            (Some(part), Some((since, on))) if part == on => Some((since, on)),
            (Some(part), _) => Some((Instant::now(), part)),
        };
        if stood
            .as_ref()
            .is_some_and(|(since, _)| since.elapsed() >= SETTLED)
        {
            return state;
        }
        assert!(
            Instant::now() < deadline,
            "the state never held seat 1's keyboard on one part for {SETTLED:?} {what}, within \
             {PATIENCE:?}; it holds it on {:?}",
            keyboard_of(&state)
        );
        std::thread::sleep(SOON);
    }
}

/// Whether the leader menu is open, as `shell.read` answers it in `read`:
/// the page in focus in the drawer, the drawer unfolded, is a leader menu.
fn leader_open(read: &Value) -> bool {
    let Some(shell) = field_of(read, "shell") else {
        return false;
    };
    let Some(drawer) = field_of(&shell, "drawer") else {
        return false;
    };
    let (Some(focused), Some(Value::Array(ref pages))) =
        (field_of(&drawer, "focused"), field_of(&shell, "pages"))
    else {
        return false;
    };
    field_of(&drawer, "collapsed") == Some(Value::Bool(false))
        && pages.iter().any(|page| {
            field_of(page, "id").as_ref() == Some(&focused)
                && field_of(page, "kind") == Some(Value::text("leader"))
        })
}

/// Whether the drawer sends the next page to the other region, as
/// `shell.read` answers it in `read`.
fn flipped(read: &Value) -> bool {
    field_of(read, "shell")
        .and_then(|shell| field_of(&shell, "drawer"))
        .and_then(|drawer| field_of(&drawer, "flipped"))
        == Some(Value::Bool(true))
}

/// The keys the install's Leader is held and pressed by, as this display
/// numbers them: its modifiers, and its key.
fn keys_of(leader: nc_schema::keys::Leader) -> (Vec<u8>, u8) {
    let held = leader
        .modifiers()
        .into_iter()
        .map(|modifier| match modifier {
            Modifier::Control => CONTROL,
            Modifier::Alt => ALT,
            Modifier::Shift => SHIFT,
            Modifier::Super => SUPER,
        })
        .collect();
    let key = match leader.key() {
        Key::Space => SPACE,
        other => panic!("a Leader on a key this suite does not press: {other:?}"),
    };
    (held, key)
}

/// A tap shows the hidden window and gives it the input focus; the Leader
/// pressed within a quarter of a second of the window losing it is a tap once
/// the loss stands; the Leader pressed from the prompt line of the window
/// holding it opens the leader menu; and held with `Q`, it closes the page in
/// front and taps nothing. Then a window that hears no Leader of its own
/// says the keyboard left at once, so a tap dispatched once it was left is
/// rule 1's.
#[test]
#[expect(
    clippy::too_many_lines,
    reason = "one window's taps, in order: each stands on the state the one before left, and \
              splitting them would start a daemon and a webview again for each"
)]
fn the_window_hears_its_own_leader_and_holds_the_focus_a_tap_gives_it() {
    if let Some(executable) = std::env::var_os(SERVES) {
        nc_daemon::run::serve(Path::new(&executable)).expect("the daemon ran");
        return;
    }
    if !nc_platform::system::A_TEST_PRESSES_A_KEY {
        println!(
            "skipped, not applicable on {}: no test here may press a key in a window on a \
             display of its own, and the Leader is pressed here as a hand presses it; the \
             Linux job runs it",
            std::env::consts::OS
        );
        return;
    }
    let this = std::env::current_exe().expect("this test binary");
    let installed = Installed::for_person(&this, "carla");
    let built = Path::new(env!("CARGO_BIN_EXE_noctua-desktop"));
    let desktop = installed
        .layout
        .install
        .join(built.file_name().expect("a binary's name"));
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
    let (held, key) = keys_of(nc_channel::keys::effective(&found).leader);
    let mut asker = nc_desktop::client::Asker::new(found);
    let mut ask = |command: &str, args: Value| runtime.block_on(asker.dispatch(command, args));
    // A daemon that answers before its kernel runs refuses every command
    // until it does, which a machine under load lets the suite meet: the
    // Leader is pressed once it runs, so a tap is never refused.
    let deadline = Instant::now() + PATIENCE;
    while let Err(refused) = ask(
        "page.open",
        Value::object([
            ("kind", Value::text("help")),
            ("topic", Value::text("keybindings")),
            ("in", Value::text("workspace")),
        ]),
    )
    .expect("the daemon answered")
    {
        assert!(
            refused.code == nc_catalog::ErrorCode::DaemonNotRunning && Instant::now() < deadline,
            "a help page opened: {refused:?}"
        );
        std::thread::sleep(READ_EVERY);
    }
    let display = Display::for_a_window().expect("a display");
    let mut window = Desktop::start(&desktop, &display, &installed.root().join("home"), true);
    window.until("its first run, hidden", |line| word(line, "shown") == "0");

    // **A tap shows the hidden window and gives it the input focus**: heard
    // by the window's registration while it shows nothing, it is a tap at
    // once, and the window it shows asks for the focus once its system
    // holds it visible — no window manager here gives it one.
    display.chord(&held, key).expect("the Leader pressed");
    window.until(
        "itself shown by the Leader, its keyboard on the prompt",
        |line| word(line, "shown") == "1" && word(line, "keyboard") == "prompt",
    );
    let shown = display
        .window_titled(nc_desktop::host::TITLE)
        .expect("the display answers")
        .expect("the window is on the display");
    let deadline = Instant::now() + PATIENCE;
    loop {
        let focus = display.focus().expect("the display answers");
        if focus == Some(shown) {
            break;
        }
        assert!(
            Instant::now() < deadline,
            "the window a tap showed never held the input focus, which is on {focus:?}"
        );
        std::thread::sleep(READ_EVERY);
    }

    // **The Leader pressed within a quarter of a second of the window losing
    // the input focus is a tap once the loss stands** (§12.8, rule 1): the
    // window holds the focus, as it acts, while the loss waits, so the press
    // begins a hold whose keys reach no window of its own, and nothing will
    // tell it went up. At the window's word that the loss stood, that hold is
    // a tap, which puts seat 1's keyboard on the prompt line and gives the
    // window the input focus again — not one that ends the hold and taps
    // nothing, the press lost; and asked behind the window's word that the
    // keyboard left it, so it opens no menu, as one asked ahead of it did
    // under load.
    assert!(
        LEFT_FOR * 2 <= nc_desktop::host::AWAY_AFTER,
        "the Leader is pressed while the loss waits"
    );
    display
        .leave(shown)
        .expect("the input focus taken from the window");
    assert_eq!(
        display.focus().expect("the display answers"),
        None,
        "the input focus is on no window"
    );
    std::thread::sleep(LEFT_FOR);
    display
        .chord(&held, key)
        .expect("the Leader pressed away from the window");
    let deadline = Instant::now() + PATIENCE;
    loop {
        let focus = display.focus().expect("the display answers");
        if focus == Some(shown) {
            break;
        }
        assert!(
            Instant::now() < deadline,
            "the Leader pressed within a quarter of a second of the window losing the input \
             focus was no tap: the input focus is on {focus:?}"
        );
        std::thread::sleep(READ_EVERY);
    }
    let state = ask("shell.read", none())
        .expect("the daemon answered")
        .expect("the state read");
    assert!(
        !leader_open(&state),
        "the tap the loss made opened the leader menu, rule 2's"
    );
    assert_eq!(
        keyboard_of(&state),
        Some(Value::text("prompt")),
        "the tap the loss made is rule 1's, the keyboard on the prompt line"
    );

    // **The Leader pressed from the prompt line of the window holding the
    // focus opens the leader menu** (§12.8, rule 2): the grab the press
    // fires takes that focus from the window and gives it back, which moves
    // nothing — the hold the press began is a tap once its keys go up.
    display.chord(&held, key).expect("the Leader pressed again");
    window.until(
        "the leader menu, by the Leader pressed from the prompt",
        |line| word(line, "keyboard") == "drawer" && !labelled(line).is_empty(),
    );

    // **Held with `Q`, it closes the page in front and taps nothing** —
    // with the menu open a tap would send the next page to the other region.
    // Pressed as a hand presses it: its modifiers down first, seen by the
    // page, then its key, which fires the grab — the input focus taken from
    // the window and given back, which the engine may pass to the page as a
    // blur and a focus, and which leaves the modifiers it saw down — then
    // held past the page's own bound before `Q`.
    let read = |ask: &mut dyn FnMut(&str, Value) -> Result<Value, nc_ipc::Refusal>| {
        ask("shell.read", none()).expect("the state read")
    };
    let mut ask = |command: &str, args: Value| ask(command, args).expect("the daemon answered");
    let before = read(&mut ask);
    assert!(
        leader_open(&before),
        "the menu the Leader opened is read so"
    );
    assert_eq!(help_pages(&before), 1, "the help page is open");
    display.down(&held).expect("the Leader's modifiers held");
    std::thread::sleep(SEEN_FOR);
    display.down(&[key]).expect("the Leader held");
    std::thread::sleep(HELD_FOR);
    display
        .press(&[KEY_Q])
        .expect("Q pressed with the Leader held");
    let mut let_go: Vec<u8> = held.iter().copied().chain([key]).collect();
    let_go.reverse();
    display.up(&let_go).expect("the Leader let go");
    let deadline = Instant::now() + PATIENCE;
    let mut closed = None;
    loop {
        let state = read(&mut ask);
        assert!(
            !flipped(&state),
            "the Leader held with Q was a tap, which sent the next page to the other region"
        );
        if help_pages(&state) == 0 {
            closed = closed.or_else(|| Some(Instant::now()));
        }
        if closed.is_some_and(|closed| closed.elapsed() >= STANDS) {
            break;
        }
        assert!(
            Instant::now() < deadline,
            "the Leader held with Q never closed the page in front"
        );
        std::thread::sleep(READ_EVERY);
    }
    drop(window);
    drop(display);
    drop(daemon);
    a_window_that_hears_no_leader_of_its_own_says_its_keyboard_left_at_once(&this, built);
}

/// A window that hears no Leader of its own says seat 1's keyboard left it
/// as soon as it loses the input focus (§12.8, rule 1).
///
/// **Its press is dispatched at once by what hears it**: the daemon on
/// Windows, and `noctua leader` run by a compositor's binding on Wayland, each
/// sending `leader.tap` straight to the kernel. So a tap dispatched as they
/// dispatch one, within the quarter of a second a window that hears the
/// Leader waits (`nc_desktop::host::AWAY_AFTER`), focuses the window and its
/// prompt line and opens no menu — it opened the menu where every window
/// waited, its keyboard still on the prompt line of a window shown. A second
/// install of the suite's own, its window not told to ask for the Leader, as
/// a test's install asks for nothing, over a daemon and on a display of its
/// own; and since such a window can say the keyboard left and came back as a
/// show gives it the input focus, the state is read then once the keyboard
/// has stood ([`settled`]).
fn a_window_that_hears_no_leader_of_its_own_says_its_keyboard_left_at_once(
    this: &Path,
    built: &Path,
) {
    let installed = Installed::for_person(this, "carla");
    let desktop = installed
        .layout
        .install
        .join(built.file_name().expect("a binary's name"));
    if std::fs::hard_link(built, &desktop).is_err() {
        std::fs::copy(built, &desktop).expect("the desktop is copied beside the manifest");
    }
    let mut daemon = installed.spawn_as(
        this,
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
    let mut ask = |command: &str, args: Value| {
        runtime
            .block_on(asker.dispatch(command, args))
            .expect("the daemon answered")
    };
    let display = Display::for_a_window().expect("a display");
    let mut window = Desktop::start(&desktop, &display, &installed.root().join("home"), false);
    window.until("its first run, hidden", |line| word(line, "shown") == "0");

    // **Shown by a tap it did not hear**, dispatched as the daemon and
    // `noctua leader` dispatch one, asked again while the kernel does not
    // run yet; it takes the input focus once its system holds it visible,
    // and the state is read once the keyboard has stood, past the word that
    // it left and came back which that focus can make it say (`settled`).
    let deadline = Instant::now() + PATIENCE;
    while let Err(refused) = ask(nc_ipc::leader::TAP, nc_ipc::leader::tap()) {
        assert!(
            refused.code == nc_catalog::ErrorCode::DaemonNotRunning && Instant::now() < deadline,
            "a tap ran: {refused:?}"
        );
        std::thread::sleep(READ_EVERY);
    }
    window.until(
        "itself shown by a tap, its keyboard on the prompt",
        |line| word(line, "shown") == "1" && word(line, "keyboard") == "prompt",
    );
    let shown = display
        .window_titled(nc_desktop::host::TITLE)
        .expect("the display answers")
        .expect("the window is on the display");
    let focused = || {
        let deadline = Instant::now() + PATIENCE;
        loop {
            let focus = display.focus().expect("the display answers");
            if focus == Some(shown) {
                break;
            }
            assert!(
                Instant::now() < deadline,
                "the window a tap showed never held the input focus, which is on {focus:?}"
            );
            std::thread::sleep(READ_EVERY);
        }
    };
    focused();
    let state = settled("once the window held the input focus", &mut || {
        ask("shell.read", none()).expect("the state read")
    });
    assert_eq!(
        keyboard_of(&state),
        Some(Value::text("prompt")),
        "the keyboard on the prompt line of the window holding the focus"
    );

    // **Left, it says the keyboard left at once**, well within the quarter
    // of a second, and a tap dispatched then is rule 1's.
    display
        .leave(shown)
        .expect("the input focus taken from the window");
    let left = Instant::now();
    while keyboard_of(&ask("shell.read", none()).expect("the state read")).is_some()
        && left.elapsed() < nc_desktop::host::AWAY_AFTER
    {
        std::thread::sleep(SOON);
    }
    assert!(
        left.elapsed() < nc_desktop::host::AWAY_AFTER,
        "a window that hears no Leader of its own said seat 1's keyboard left it no sooner than \
         a quarter of a second after it lost the input focus, so a tap the daemon or `noctua \
         leader` dispatched within it was rule 2's"
    );
    ask(nc_ipc::leader::TAP, nc_ipc::leader::tap()).expect("the tap ran");
    let state = ask("shell.read", none()).expect("the state read");
    assert!(
        !leader_open(&state),
        "the tap dispatched once the window was left opened the leader menu, rule 2's"
    );
    assert_eq!(
        keyboard_of(&state),
        Some(Value::text("prompt")),
        "the tap dispatched once the window was left is rule 1's, the keyboard on the prompt line"
    );
    focused();
    drop(window);
    drop(display);
    drop(daemon);
}
