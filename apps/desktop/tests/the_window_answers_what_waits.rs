//! The desktop a real daemon starts: it attaches by the secret the daemon
//! handed it and stays attached while nothing is asked, shows its window for
//! a call the daemon holds and asks the person about it, the oldest first,
//! the keyboard on the question whatever the state says meanwhile and back
//! where the state says once it is answered, sends the person's own press as
//! a confirm or a decline once the question has stood to be read — and never
//! the second press of a double press as the next question's answer — says
//! its daemon is lost, counts down and restores it, and retires once the
//! daemon restored starts a desktop of its own (`NOCTUA.md §11.1`, §12.1,
//! §12.17).
//!
//! **A real daemon starts the real binary.** The daemon is a child of this
//! suite's own binary told to serve a scratch install (`nc_daemon::testing`),
//! on a display the test is handed, with the built `noctua-desktop` linked
//! beside the install's manifest under the name the install gives its
//! desktop — so the daemon starts it itself, detached, hands it its secret,
//! and writes what it prints to the install's own `desktop.err`, which this
//! suite reads as it grows. Nothing here attaches for it or answers for it:
//! the suite asks as the CLI does, on connections that are not the
//! desktop's, and **presses real keys and a real pointer's button** on the
//! display (`nc_platform::testing::Display::press`, `click`), which reach the
//! window as a hand's would.
//!
//! **It waits where a person would**: a question takes no answer until it
//! has stood for the catalog's `interface_answer_after_ms`
//! (`nc_desktop::over::ANSWER_AFTER`), so each press meant to answer comes
//! after that, and the one meant to answer nothing — a double press's second
//! — before; one held call is left to its wait's end, `confirmation_ttl_ms`,
//! and another is read for longer than `ipc_silent_after_ms` before it is
//! answered — the two waits no shorter run would meet, and the ones a
//! connection that says nothing between two requests does not survive.
//!
//! **The held call is MCP switched on** (`settings.mcp.set`), which waits for
//! the person as a call that cannot be undone does (§12.15) and is drawn by
//! the same dialog; the catalog declares no irreversible command of the
//! kernel's own, and the mark an irreversible one adds is held by
//! `nc_desktop::over`'s own tests.
//!
//! **The daemon restored is this binary too**: the install's daemon, where
//! the alert line's countdown starts it, is a script that runs this suite's
//! binary told to restore, as `noctua-daemon --restored` does.
//!
//! **It stands aside where a test may press no key** — on macOS and Windows
//! (`nc_platform::system::A_TEST_PRESSES_A_KEY`) — saying so by the system's
//! name; the Linux job runs it.
//!
//! It spawns a process, so no mutation command runs it.

use std::io::{Read as _, Seek as _};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use nc_canon::Value;
use nc_daemon::testing::{Installed, PATIENCE};
use nc_platform::testing::Display;

/// What tells a child of this binary to serve the install it names.
const SERVES: &str = "NC_DESKTOP_ANSWERS_SERVES";

/// What tells a child of this binary to serve as a restorer starts a daemon.
const RESTORES: &str = "NC_DESKTOP_ANSWERS_RESTORES";

/// The one test, by the name the harness filters it with.
const NAME: &str = "the_desktop_its_daemon_started_answers_what_waits_and_restores_it";

/// How often the file a desktop prints to is read again.
const READ_EVERY: Duration = Duration::from_millis(50);

/// What a desktop the daemon started prints, read from the file the daemon
/// gave it as its standard error, from where the last reading ended — and
/// from its start again once the daemon made the file anew for another
/// desktop.
struct Printed {
    /// The file.
    path: PathBuf,
    /// How much of it was read.
    read: u64,
    /// The end of the last line read, where it was not whole yet.
    partial: String,
    /// Every whole line read so far, for a failure to show.
    heard: Vec<String>,
    /// The lines read and not yet looked at by [`Printed::until`]: a line
    /// printed after the one a step waited for is the next step's to find.
    unseen: std::collections::VecDeque<String>,
}

/// What the desktop printed is shown with any failure of the suite, not only
/// one of a step that waited for a line: an answer the call did not get is
/// read off what the window drew around it.
impl Drop for Printed {
    /// Every line read so far, printed where the suite is failing.
    fn drop(&mut self) {
        if std::thread::panicking() {
            self.lines();
            println!("the desktop printed:\n{}", self.heard.join("\n"));
        }
    }
}

impl Printed {
    /// What is printed to `path`, none of it read yet.
    fn at(path: &Path) -> Self {
        Self {
            path: path.to_owned(),
            read: 0,
            partial: String::new(),
            heard: Vec::new(),
            unseen: std::collections::VecDeque::new(),
        }
    }

    /// Everything printed so far set aside, so the next [`Printed::until`]
    /// looks only at what is printed from now on: where a line printed before
    /// a step would hold of what the step waits for.
    fn fresh(&mut self) {
        self.lines();
        self.unseen.clear();
    }

    /// The whole lines printed since the last reading.
    fn lines(&mut self) -> Vec<String> {
        let Ok(mut file) = std::fs::File::open(&self.path) else {
            return Vec::new();
        };
        let length = file.metadata().map_or(0, |metadata| metadata.len());
        if length < self.read {
            self.read = 0;
            self.partial.clear();
        }
        let mut text = String::new();
        if file.seek(std::io::SeekFrom::Start(self.read)).is_err()
            || file.read_to_string(&mut text).is_err()
        {
            return Vec::new();
        }
        self.read += u64::try_from(text.len()).expect("a length");
        self.partial.push_str(&text);
        let mut lines = Vec::new();
        while let Some((line, rest)) = self.partial.split_once('\n') {
            lines.push(line.to_owned());
            self.partial = rest.to_owned();
        }
        self.heard.extend(lines.iter().cloned());
        lines
    }

    /// The first line not looked at yet that `wanted` holds of, within
    /// [`PATIENCE`] — those before it looked at and passed, those after it
    /// kept for the next step; the suite fails naming `what`, with everything
    /// printed, otherwise.
    fn until(&mut self, what: &str, wanted: impl Fn(&str) -> bool) -> String {
        let deadline = Instant::now() + PATIENCE;
        loop {
            while let Some(line) = self.unseen.pop_front() {
                if wanted(&line) {
                    return line;
                }
            }
            let read = self.lines();
            self.unseen.extend(read);
            if !self.unseen.is_empty() {
                continue;
            }
            assert!(
                Instant::now() < deadline,
                "the desktop never printed {what} within {PATIENCE:?}; it printed:\n{}",
                self.heard.join("\n")
            );
            std::thread::sleep(READ_EVERY);
        }
    }
}

/// Whether the witnessed line `line` says `word`.
fn says(line: &str, word: &str) -> bool {
    line.starts_with("noctua-desktop: witnessed ") && line.split(' ').any(|said| said == word)
}

/// What the witnessed line `line` says of `name`, as its `name=value` word;
/// nothing where it says none.
fn word<'a>(line: &'a str, name: &str) -> &'a str {
    line.split(' ')
        .find_map(|word| word.strip_prefix(name)?.strip_prefix('='))
        .unwrap_or("")
}

/// Whether the witnessed line `line` shows the part `part`.
fn shows(line: &str, part: &str) -> bool {
    word(line, "shows").split(',').any(|shown| shown == part)
}

/// Whether the witnessed line `line` shows no question, the window attached
/// and the keyboard on the prompt line, where the state puts it.
fn answered(line: &str) -> bool {
    says(line, "attached=1") && !shows(line, "question") && says(line, "keyboard=prompt")
}

/// The two numbers `pair` writes as `<x>,<y>`.
fn pair(pair: &str) -> Option<(i16, i16)> {
    let (across, down) = pair.split_once(',')?;
    Some((across.parse().ok()?, down.parse().ok()?))
}

/// The call whose question the witnessed line `line` shows open, by its
/// serial, and where its control that confirms has its middle on the screen:
/// the window's corner and the control's place in its page, one CSS pixel
/// being one of the screen's on a display of the test's own.
fn asked(line: &str) -> (u64, (i16, i16)) {
    let (serial, middle) = word(line, "asked")
        .split_once('@')
        .expect("a question open");
    let (left, top) = pair(word(line, "at")).expect("the window's corner");
    let (across, down) = pair(middle).expect("the confirming control's middle");
    (
        serial.parse().expect("a serial"),
        (left + across, top + down),
    )
}

/// The serials of the calls the daemon holds, as `confirmations.list`
/// answers them, oldest first.
fn held(listed: &Value) -> Vec<u64> {
    let mut serials: Vec<u64> = listed
        .to_canonical()
        .split("\"serial\":")
        .skip(1)
        .filter_map(|after| {
            let digits: String = after.chars().take_while(char::is_ascii_digit).collect();
            digits.parse().ok()
        })
        .collect();
    serials.sort_unstable();
    serials
}

/// How long a question is left to stand before this suite answers it: what
/// the window holds an answer to (`nc_desktop::over::ANSWER_AFTER`, the
/// catalog's `interface_answer_after_ms`), and a margin for the page's own
/// clock, which starts when it draws the question.
fn stands() -> Duration {
    nc_desktop::over::ANSWER_AFTER + Duration::from_millis(400)
}

/// How far apart the two presses of a double press are pressed: the longest
/// pause a system's default takes as one (GTK's 400 ms, Windows' and macOS's
/// 500 ms) less a tenth, and well inside the time a question stands.
const DOUBLE_PRESS: Duration = Duration::from_millis(400);

/// An empty object: a command's arguments where it takes none.
fn none() -> Value {
    Value::object(Vec::<(&str, Value)>::new())
}

/// The variables the daemon is started with, so the desktop it starts has
/// them: the display the test is handed and a home of its own under
/// `scratch`, each read off a command they were handed to — a variable taken
/// away written as empty, which names no display — and `GDK`'s backend the X
/// server's, so no window reaches a session of the person's.
fn environment(display: &Display, scratch: &Path) -> Vec<(String, std::ffi::OsString)> {
    #[expect(
        clippy::disallowed_methods,
        reason = "a command never started: the display's variables are read off it, since the \
                  display hands them to a command and to nothing else"
    )]
    let mut command = std::process::Command::new("never-started");
    display.handed_to(&mut command);
    let mut variables: Vec<(String, std::ffi::OsString)> = command
        .get_envs()
        .map(|(name, value)| {
            (
                name.to_string_lossy().into_owned(),
                value.map(std::ffi::OsStr::to_owned).unwrap_or_default(),
            )
        })
        .collect();
    let home = scratch.join("home");
    nc_platform::create_private_directory(&home).expect("a home");
    for (variable, directory) in [
        ("HOME", "."),
        ("XDG_DATA_HOME", "data"),
        ("XDG_CACHE_HOME", "cache"),
        ("XDG_CONFIG_HOME", "config"),
        ("XDG_STATE_HOME", "state"),
    ] {
        let path = home.join(directory);
        if !path.is_dir() {
            nc_platform::create_private_directory(&path).expect("a base directory");
        }
        variables.push((variable.to_owned(), path.into_os_string()));
    }
    variables.push(("GDK_BACKEND".to_owned(), "x11".into()));
    variables.push(("MESA_SHADER_CACHE_DISABLE".to_owned(), "true".into()));
    variables
}

/// The daemon the window restores, which is no child of this suite's:
/// stopped however the suite leaves, its mark written first as `noctua stop`
/// writes it, so no window that outlives it restores it again.
struct Restored {
    /// The install.
    found: nc_channel::found::Found,
}

impl Drop for Restored {
    fn drop(&mut self) {
        // Left as it is where the mark is there and no daemon answers.
        drop(nc_platform::create_private(&self.found.layout.stopped));
        if let Ok(runtime) = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
        {
            runtime.block_on(async {
                if let Ok(mut connection) = nc_ipc::client::connect(&self.found).await {
                    let _ = connection.ask(&nc_ipc::Request::Stop).await;
                }
            });
        }
    }
}

/// Switches MCP on as the CLI does, on a connection of its own that is not
/// the desktop's, on a thread of its own, since the call waits for the
/// person: what it was answered.
fn switching_mcp_on(
    found: &nc_channel::found::Found,
) -> std::thread::JoinHandle<Result<Value, nc_ipc::Refusal>> {
    let found = found.clone();
    std::thread::spawn(move || {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("a runtime");
        let mut asker = nc_desktop::client::Asker::new(found);
        runtime
            .block_on(asker.dispatch(
                "settings.mcp.set",
                Value::object([("on", Value::Bool(true))]),
            ))
            .expect("the daemon answered")
    })
}

/// The daemon starts the desktop, which attaches, hidden. A call held shows
/// the window and is asked in it, the keyboard on the question, at the least
/// size as at any; the state moving the keyboard meanwhile leaves it on the
/// question; declined by Enter where the keyboard starts, the keyboard is
/// then where the state put it. Of three calls held the oldest is asked first
/// and confirmed by the pointer, the next asked at once in its place, where
/// the double press's second press lands and answers nothing; Escape
/// declines it. The last, nobody answering it, ends by its wait, its question
/// taken away, the desktop attached all the while; the next is held, read for
/// longer than a silent connection lasts, and confirmed by Tab and Enter. The
/// daemon killed is said lost, counted down and restored by the window; and
/// the window the first daemon started retires once the second starts its
/// own, which attaches in its turn.
#[test]
#[expect(
    clippy::too_many_lines,
    reason = "one desktop's life under two daemons, in order: each step stands on what the one \
              before left, and splitting it would start a daemon and a webview again for each"
)]
fn the_desktop_its_daemon_started_answers_what_waits_and_restores_it() {
    if let Some(executable) = std::env::var_os(SERVES) {
        if std::env::var_os(RESTORES).is_some() {
            nc_daemon::run::restore(Path::new(&executable)).expect("the daemon restored ran");
        } else {
            nc_daemon::run::serve(Path::new(&executable)).expect("the daemon ran");
        }
        return;
    }
    if !nc_platform::system::A_TEST_PRESSES_A_KEY {
        println!(
            "skipped, not applicable on {}: no test here may press a key in a window on a \
             display of its own, and a held call is answered by nothing else; the Linux job \
             runs it",
            std::env::consts::OS
        );
        return;
    }
    let this = std::env::current_exe().expect("this test binary");
    let installed = Installed::new(&this);
    let layout = &installed.layout;
    let built = Path::new(env!("CARGO_BIN_EXE_noctua-desktop"));
    let desktop = layout.install.join(format!(
        "{}{}",
        layout.desktop,
        nc_platform::EXECUTABLE_SUFFIX
    ));
    if std::fs::hard_link(built, &desktop).is_err() {
        std::fs::copy(built, &desktop).expect("the desktop is copied beside the manifest");
    }
    // **The install's daemon, as the alert line's countdown starts it**: this
    // binary, told to restore.
    let restorer = nc_ipc::alert::Run::restorer(layout);
    {
        use std::io::Write as _;
        let mut script =
            nc_platform::create_private_executable(&restorer.program).expect("the restorer");
        write!(
            script,
            "#!/bin/sh\n{RESTORES}=1 exec '{}' --exact {NAME} --nocapture --test-threads=1\n",
            this.display()
        )
        .expect("the restorer is written");
    }
    let display = Display::for_a_window().expect("a display");
    let variables = environment(&display, installed.root());
    let mut handed: Vec<(&str, &std::ffi::OsStr)> = variables
        .iter()
        .map(|(name, value)| (name.as_str(), value.as_os_str()))
        .collect();
    handed.push((SERVES, installed.executable.as_os_str()));
    let mut daemon = installed.spawn_as(
        &this,
        &["--exact", NAME, "--nocapture", "--test-threads=1"],
        &handed,
    );
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("a runtime");
    let (_, first) = runtime.block_on(daemon.connected());
    let found = nc_channel::found::beside(&installed.executable).expect("the install");
    let mut asker = nc_desktop::client::Asker::new(found.clone());
    let mut run = |command: &str, args: Value| -> Value {
        runtime
            .block_on(asker.dispatch(command, args))
            .expect("the daemon answered")
            .unwrap_or_else(|refusal| panic!("{command} was refused: {refusal:?}"))
    };
    let mcp_is =
        |run: &mut dyn FnMut(&str, Value) -> Value| run("settings.mcp.read", none()).to_canonical();
    let sized = |width: u32, height: u32| {
        Value::object([
            ("width", Value::Integer(i64::from(width))),
            ("height", Value::Integer(i64::from(height))),
        ])
    };

    // **The daemon started the desktop, and it attached** by the secret it
    // was handed: nothing here started it or proved anything for it. Its
    // window is hidden, as the first run leaves it.
    let mut printed = Printed::at(&layout.desktop_err);
    let hidden = printed.until("itself attached", |line| says(line, "attached=1"));
    assert!(says(&hidden, "shown=0"), "{hidden}");
    assert!(mcp_is(&mut run).contains(r#""on":false"#), "MCP begins off");

    // **A call held while the window is hidden shows the window**, which
    // nothing here asked for: the question is asked where a person sees it,
    // the keyboard on it.
    let held_first = switching_mcp_on(&found);
    let question = printed.until("its window shown for the call held", |line| {
        says(line, "shown=1") && shows(line, "question") && !word(line, "page").starts_with("0x")
    });
    assert!(
        !held_first.is_finished(),
        "the call was answered before any key: {question}"
    );
    assert!(says(&question, "keyboard=question"), "{question}");
    let usual = word(&question, "page").to_owned();

    // **At the least size**, the question and the footer inside the window
    // and every control a touch can reach — and back at its usual size
    // before any key is pressed: with no window manager on the display, a key
    // goes to the window the pointer is in, and the pointer is not in the
    // smallest one.
    let (least_width, least_height) = (
        nc_catalog::KERNEL.shell_window_min_width,
        nc_catalog::KERNEL.shell_window_min_height,
    );
    let least = format!("{least_width}x{least_height}");
    run("window.resize", sized(least_width, least_height));
    let small = printed.until("the question at the least size", |line| {
        word(line, "page") == least && shows(line, "question")
    });
    assert_eq!(
        (
            word(&small, "fits"),
            word(&small, "lines"),
            word(&small, "reachable")
        ),
        ("1", "1", "1"),
        "{small}"
    );
    let (width, height) = usual.split_once('x').expect("a size");
    run(
        "window.resize",
        sized(
            width.parse().expect("a width"),
            height.parse().expect("a height"),
        ),
    );
    printed.until("the question at its usual size again", |line| {
        word(line, "page") == usual && shows(line, "question")
    });

    // **The state moves the keyboard while the question stands**, to nothing
    // and then to the prompt line, as another client may: the question keeps
    // it, since nothing else is to be pressed while it is asked.
    for region in ["workspace", "prompt"] {
        printed.fresh();
        run(
            "shell.focus",
            Value::object([("region", Value::text(region))]),
        );
        let kept = printed.until("the question once the state moved the keyboard", |line| {
            shows(line, "question")
        });
        assert!(
            says(&kept, "keyboard=question"),
            "the state's {region} took the keyboard off the question: {kept}"
        );
    }

    // **Declined by Enter where the keyboard starts**, which is on
    // declining: a stray Enter never confirms. Once the question is taken
    // away, the keyboard is where the state put it meanwhile — the prompt
    // line — and not on the nothing the question opened over.
    std::thread::sleep(stands());
    display.press(&[Display::ENTER]).expect("Enter is pressed");
    let declined = held_first
        .join()
        .expect("the call was answered")
        .expect_err("a call declined ran");
    assert_eq!(
        declined.code,
        nc_catalog::ErrorCode::KernelMcpDeclined,
        "{declined:?}"
    );
    assert!(
        mcp_is(&mut run).contains(r#""on":false"#),
        "declined, MCP stays off"
    );
    printed.until(
        "the question taken away and the keyboard where the state put it",
        answered,
    );

    // **Three calls held, and one double press of the pointer on confirming
    // the oldest**: the oldest is asked first, and confirmed by the first
    // press; the next is asked at once, drawn where the first was, and the
    // second press — as far behind the first as a double press goes — lands
    // on its confirming control and answers nothing: a question takes no
    // answer before it has stood to be read.
    assert!(DOUBLE_PRESS < nc_desktop::over::ANSWER_AFTER);
    let oldest = switching_mcp_on(&found);
    printed.until("the question for the oldest call", |line| {
        shows(line, "question")
    });
    // Each held before the next is asked, so the calls' serials are in the
    // order of the threads that wait for them.
    let mut holding = |count: usize| {
        let deadline = Instant::now() + PATIENCE;
        loop {
            let serials = held(&run("confirmations.list", none()));
            if serials.len() == count {
                break serials;
            }
            assert!(Instant::now() < deadline, "{count} calls were never held");
            std::thread::sleep(READ_EVERY);
        }
    };
    let next = switching_mcp_on(&found);
    holding(2);
    let newest = switching_mcp_on(&found);
    let serials = holding(3);
    run(
        "window.move",
        Value::object([("x", Value::Integer(30)), ("y", Value::Integer(20))]),
    );
    let before = printed.until("the oldest call's question, two behind it", |line| {
        word(line, "at") == "30,20" && shows(line, "question")
    });
    let (asked_first, confirm) = asked(&before);
    assert_eq!(
        asked_first, serials[0],
        "the oldest is asked first: {before}"
    );
    std::thread::sleep(stands());
    display.click(confirm).expect("the pointer's first press");
    std::thread::sleep(DOUBLE_PRESS);
    display.click(confirm).expect("the pointer's second press");
    oldest
        .join()
        .expect("the call was answered")
        .unwrap_or_else(|refusal| panic!("the oldest call, confirmed, was refused: {refusal:?}"));
    assert!(
        mcp_is(&mut run).contains(r#""on":true"#),
        "confirmed, MCP is on"
    );
    let after = printed.until("the next call's question", |line| {
        shows(line, "question") && asked(line).0 != asked_first
    });
    assert_eq!(
        asked(&after),
        (serials[1], confirm),
        "the next call is asked, its confirming control where the second press landed: \
         {after}"
    );
    std::thread::sleep(stands());
    assert!(
        !next.is_finished(),
        "the second press of a double press answered the next call"
    );

    // **And declined by Escape**, the last call asked then.
    display
        .press(&[Display::ESCAPE])
        .expect("Escape is pressed");
    let declined = next
        .join()
        .expect("the call was answered")
        .expect_err("a call declined by Escape ran");
    assert_eq!(
        declined.code,
        nc_catalog::ErrorCode::KernelMcpDeclined,
        "{declined:?}"
    );

    // **A call nobody answers ends by its wait**, and its question is taken
    // away with it, the keyboard where the state says; the desktop, which
    // asked the daemon nothing all that while, is attached still.
    let third = printed.until("the last call's question", |line| {
        shows(line, "question") && asked(line).0 == serials[2]
    });
    assert!(says(&third, "attached=1"), "{third}");
    let unanswered = newest
        .join()
        .expect("the call was answered")
        .expect_err("a call nobody answered ran");
    assert_eq!(
        unanswered.code,
        nc_catalog::ErrorCode::KernelMcpNotConfirmedInTime,
        "{unanswered:?}"
    );
    printed.until(
        "the question of a call whose wait ended taken away",
        answered,
    );

    // **Held all the same after that silence, read for longer than a silent
    // connection lasts, and confirmed by the person's own keys**: Tab from
    // declining, where the keyboard starts, to confirming, and Enter.
    run(
        "settings.mcp.set",
        Value::object([("on", Value::Bool(false))]),
    );
    let held_last = switching_mcp_on(&found);
    let question = printed.until(
        "the question for a call made after a long silence",
        |line| shows(line, "question"),
    );
    assert!(
        !held_last.is_finished(),
        "a call made once the desktop had asked nothing for a while was not held: {question}"
    );
    std::thread::sleep(Duration::from_millis(
        nc_catalog::DAEMON.ipc_silent_after_ms + 2_000,
    ));
    assert!(
        !held_last.is_finished(),
        "the call was answered before any key"
    );
    display
        .press(&[Display::TAB, Display::ENTER])
        .expect("Tab and Enter are pressed");
    held_last
        .join()
        .expect("the call was answered")
        .unwrap_or_else(|refusal| panic!("a call confirmed was refused: {refusal:?}"));
    assert!(
        mcp_is(&mut run).contains(r#""on":true"#),
        "confirmed, MCP is on"
    );
    printed.until("the question taken away", answered);

    // **The daemon killed**: the window says so on its alert line, and stays.
    let stops_it = Restored {
        found: found.clone(),
    };
    drop(daemon);
    let lost = Instant::now();
    printed.until("its alert line", |line| shows(line, "alert"));

    // **Counted down and restored by the window**, as a restorer starts the
    // daemon; the daemon restored starts a desktop of its own, which
    // attaches, and the first daemon's window, its secret refused, retires.
    let retired = Printed::at(&layout.desktop_err).path.clone();
    let mut old = std::fs::File::open(&retired).expect("the first desktop's standard error");
    printed.until("the second daemon's desktop attached", |line| {
        says(line, "attached=1") && !shows(line, "alert")
    });
    assert!(
        lost.elapsed() >= Duration::from_millis(nc_catalog::DAEMON.interface_restore_countdown_ms),
        "the daemon was restored before the countdown ended"
    );
    let (_, second) = runtime.block_on(async {
        let record = nc_daemon::pidfile::read(&layout.pid_file, &installed.user)
            .expect("the daemon's record");
        installed.reach(record.pid).await
    });
    assert_ne!(
        second.instance, first.instance,
        "the daemon the window restored is not a new start"
    );
    let deadline = Instant::now() + PATIENCE;
    let mut said = String::new();
    while !said
        .lines()
        .any(|line| line == format!("noctua-desktop: {}", nc_desktop::host::RETIRED))
    {
        assert!(
            Instant::now() < deadline,
            "the first daemon's desktop never retired; it printed last:\n{said}"
        );
        std::thread::sleep(READ_EVERY);
        old.seek(std::io::SeekFrom::Start(0)).expect("read again");
        said.clear();
        old.read_to_string(&mut said).expect("what it printed");
    }

    // **The daemon restored is stopped**, its mark written first as `noctua
    // stop` writes it, so the window that outlives it says stopped and
    // restores nothing; and the display's end ends that window.
    drop(stops_it);
    assert!(layout.stopped.is_file(), "the mark was not written");
    printed.until("its line saying stopped", |line| shows(line, "alert"));
    drop(display);
}
