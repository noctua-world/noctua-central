//! The desktop a real daemon starts: it attaches by the secret the daemon
//! handed it, asks the person about a call the daemon holds, sends the
//! person's own press as a confirm or a decline, says its daemon is lost,
//! counts down and restores it, and retires once the daemon restored starts a
//! desktop of its own (`NOCTUA.md §11.1`, §12.1, §12.17).
//!
//! **A real daemon starts the real binary.** The daemon is a child of this
//! suite's own binary told to serve a scratch install (`nc_daemon::testing`),
//! on a display the test is handed, with the built `noctua-desktop` linked
//! beside the install's manifest under the name the install gives its
//! desktop — so the daemon starts it itself, detached, hands it its secret,
//! and writes what it prints to the install's own `desktop.err`, which this
//! suite reads as it grows. Nothing here attaches for it or answers for it:
//! the suite asks as the CLI does, on connections that are not the
//! desktop's, and **presses real keys** on the display
//! (`nc_platform::testing::Display::press`), which reach the window that has
//! the keyboard as a hand's would.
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
}

impl Printed {
    /// What is printed to `path`, none of it read yet.
    fn at(path: &Path) -> Self {
        Self {
            path: path.to_owned(),
            read: 0,
            partial: String::new(),
            heard: Vec::new(),
        }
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

    /// The first line printed from now on that `wanted` holds of, within
    /// [`PATIENCE`]; the suite fails naming `what`, with everything printed,
    /// otherwise.
    fn until(&mut self, what: &str, wanted: impl Fn(&str) -> bool) -> String {
        let deadline = Instant::now() + PATIENCE;
        loop {
            if let Some(line) = self.lines().into_iter().find(|line| wanted(line)) {
                return line;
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

/// Whether the witnessed line `line` shows the part `part`.
fn shows(line: &str, part: &str) -> bool {
    line.split(' ')
        .find_map(|word| word.strip_prefix("shows="))
        .is_some_and(|parts| parts.split(',').any(|shown| shown == part))
}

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

/// The daemon starts the desktop, which attaches; a call held for the person
/// is asked in the window and confirmed by Tab and Enter, another declined by
/// Enter where the keyboard starts, a third by Escape; the daemon killed is
/// said lost, counted down and restored by the window; and the window the
/// first daemon started retires once the second starts its own, which
/// attaches in its turn.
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

    // **The daemon started the desktop, and it attached** by the secret it
    // was handed: nothing here started it or proved anything for it.
    let mut printed = Printed::at(&layout.desktop_err);
    printed.until("itself attached", |line| says(line, "attached=1"));

    // **Shown by the Leader**, so the window has the keyboard.
    run("leader.tap", none());
    printed.until("itself shown", |line| {
        says(line, "shown=1") && says(line, "keyboard=prompt")
    });
    assert!(mcp_is(&mut run).contains(r#""on":false"#), "MCP begins off");

    // **A held call is asked in the window, and confirmed by the person's
    // own keys**: Tab from declining, where the keyboard starts, to
    // confirming, and Enter.
    let held = switching_mcp_on(&found);
    printed.until("the question for the call held", |line| {
        shows(line, "question")
    });
    assert!(!held.is_finished(), "the call was answered before any key");
    display
        .press(&[Display::TAB, Display::ENTER])
        .expect("Tab and Enter are pressed");
    held.join()
        .expect("the call was answered")
        .unwrap_or_else(|refusal| panic!("a call confirmed was refused: {refusal:?}"));
    assert!(
        mcp_is(&mut run).contains(r#""on":true"#),
        "confirmed, MCP is on"
    );
    printed.until("the question taken away", |line| {
        says(line, "attached=1") && !shows(line, "question")
    });

    // **Declined by Enter where the keyboard starts**, which is on
    // declining: a stray Enter never confirms.
    run(
        "settings.mcp.set",
        Value::object([("on", Value::Bool(false))]),
    );
    let held = switching_mcp_on(&found);
    printed.until("the question for the second call", |line| {
        shows(line, "question")
    });
    display.press(&[Display::ENTER]).expect("Enter is pressed");
    let declined = held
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
    printed.until("the second question taken away", |line| {
        says(line, "attached=1") && !shows(line, "question")
    });

    // **And declined by Escape.**
    let held = switching_mcp_on(&found);
    printed.until("the question for the third call", |line| {
        shows(line, "question")
    });
    display
        .press(&[Display::ESCAPE])
        .expect("Escape is pressed");
    let declined = held
        .join()
        .expect("the call was answered")
        .expect_err("a call declined by Escape ran");
    assert_eq!(
        declined.code,
        nc_catalog::ErrorCode::KernelMcpDeclined,
        "{declined:?}"
    );
    printed.until("the third question taken away", |line| {
        says(line, "attached=1") && !shows(line, "question")
    });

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
