//! An install a suite runs a real daemon in, under a scratch root of its own:
//! **for tests**, behind `test-support`.
//!
//! **Never a real install's names.** Every install made here is relocated by a
//! namespace drawn from this process and a count, the two kept apart so no
//! other process's install spells it, under a scratch root the guard removes,
//! so its directories, its socket and its pipe — and every other name the
//! system sees — are its own and no developer's (`AGENTS.md`, the names'
//! security answer). Its manifest names a central log on this machine that
//! nothing answers at, so the daemon's lines reach its standard error, which
//! is a file in the profile's log directory.
//!
//! **The daemon holds none of its spawner's handles**: it is started with
//! its standard input and output null and its standard error that file, after
//! this process's own standard handles are kept from every child
//! (`nc_platform::process::keep_standard_handles_from_children`), so a daemon
//! a suite leaves behind never holds the output the suite's runner reads.
//!
//! **Every wait is bounded**, so a daemon that never answers fails the suite
//! rather than hanging it, and the guards stop what a suite started — the
//! daemon killed and waited for, the scratch removed — however it leaves.

#![cfg(any(test, feature = "test-support"))]

use std::path::{Path, PathBuf};
use std::process::Child;
use std::sync::atomic::{AtomicU32, Ordering};

use core::time::Duration;

/// How long a suite waits for a daemon to answer, to stop or to end.
pub const PATIENCE: Duration = Duration::from_secs(120);

/// The central log every scratch install names: on this machine, at port
/// zero, which nothing answers at — so every line goes to standard error.
pub const NOBODY_LISTENS: &str = "http://127.0.0.1:0/insert/jsonline";

/// A central log off this machine, which `nc_log` refuses and so a start
/// refuses: the fence a test of a start's refusals puts after the one it is
/// about.
pub const OFF_THIS_MACHINE: &str = "http://example.com:9428/insert/jsonline";

/// How many installs this process has made, so two never share a namespace.
static MADE: AtomicU32 = AtomicU32::new(0);

/// A scratch root of its own, removed however the suite leaves.
#[derive(Debug)]
struct Scratch(PathBuf);

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = nc_platform::testing::make_private(&self.0);
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

impl Scratch {
    /// A private directory under the temporary one, named for `namespace`.
    ///
    /// **Short**, because a socket's path is bounded at 103 bytes on macOS.
    fn new(namespace: &str) -> Self {
        let root = std::env::temp_dir().join(format!("nc-dmn-{namespace}"));
        let _ = nc_platform::testing::make_private(&root);
        let _ = std::fs::remove_dir_all(&root);
        nc_platform::create_private_directory(&root).expect("a scratch root");
        Self(root)
    }
}

/// A daemon's install under a scratch root: its binary copied where an
/// installer puts one, its manifest, its device and its world.
#[derive(Debug)]
pub struct Installed {
    /// The scratch root, which goes with the install.
    root: Scratch,
    /// What the manifest says.
    pub install: nc_channel::Install,
    /// The user the install runs as.
    pub user: nc_platform::User,
    /// Every name the install gives the system.
    pub layout: nc_channel::Layout,
    /// The daemon's executable, beside the manifest.
    pub executable: PathBuf,
}

/// The grant a suite's world names for `ana` in `home`.
///
/// **`g.by_policy`, the membership the pack confers, and not the kernel
/// suites' `g.current`**: those suites decide on a clock standing at
/// 2026-08-26, inside `g.current`'s window, and a daemon decides on the
/// system's, which leaves that window on 2027-01-01. This grant has begun and
/// has no end, which the core allows a grant the pack confers alone.
pub const GRANT: &str = "g.by_policy";

/// The epoch a suite's world gives `home`: the one the kernel's suites give it.
pub const EPOCH: i64 = 7;

/// A world file as an installer writes one.
///
/// It names the realm `home`, the person `ana`, the grant she holds there
/// ([`GRANT`]) and the realm's epoch ([`EPOCH`]), and holds the entities every
/// policy case is about.
#[must_use]
pub fn a_world() -> String {
    a_world_for("ana")
}

/// A world file as [`a_world`] writes one, naming `person` instead of
/// `ana`: another of the world's people — `bruno` and `carla`, of the realm
/// and no guardian, or `dora`, whose account is suspended — holding the same
/// grant.
#[must_use]
pub fn a_world_for(person: &str) -> String {
    let mut fields = std::collections::BTreeMap::new();
    fields.insert("realm".to_owned(), nc_canon::Value::text("home"));
    fields.insert("person".to_owned(), nc_canon::Value::text(person));
    fields.insert("grant".to_owned(), nc_canon::Value::text(GRANT));
    fields.insert("epoch".to_owned(), nc_canon::Value::Integer(EPOCH));
    fields.insert(
        "world".to_owned(),
        nc_canon::parse(include_str!("../../../policy/world.json"))
            .unwrap_or(nc_canon::Value::Null),
    );
    nc_canon::Value::Object(fields).to_canonical()
}

impl Installed {
    /// A staging install of `binary` under a scratch root of its own,
    /// initialized as the installer initializes one.
    ///
    /// # Panics
    ///
    /// When the scratch, the copy, the manifest or the profile could not be
    /// made: a suite cannot run without them.
    #[must_use]
    pub fn new(binary: &Path) -> Self {
        install_at(binary, "ana")
    }

    /// An install as [`Installed::new`] makes one, its profile's person
    /// `person` ([`a_world_for`]).
    ///
    /// # Panics
    ///
    /// As [`Installed::new`] does.
    #[must_use]
    pub fn for_person(binary: &Path, person: &str) -> Self {
        install_at(binary, person)
    }

    /// Rewrites the install's manifest to name no central log, so the
    /// daemon writes its lines to its standard error alone.
    ///
    /// # Panics
    ///
    /// When the manifest could not be rewritten.
    pub fn without_a_central_log(&self) {
        self.rewritten(None);
    }

    /// Rewrites the install's manifest to name a central log off this
    /// machine, [`OFF_THIS_MACHINE`], which a start refuses: a fence a test of
    /// a start's refusals puts after the one it is about.
    ///
    /// # Panics
    ///
    /// When the manifest could not be rewritten.
    pub fn with_a_central_log_refused(&self) {
        self.rewritten(Some(OFF_THIS_MACHINE));
    }

    /// The install's manifest, written again naming `log_endpoint`.
    fn rewritten(&self, log_endpoint: Option<&str>) {
        let mut install = self.install.clone();
        install.log_endpoint = log_endpoint.map(str::to_owned);
        std::fs::remove_file(&self.layout.manifest).expect("the manifest is removed");
        written(&self.layout.manifest, &install.to_canonical());
    }

    /// Installs the plugin `manifest` describes as `name`.
    ///
    /// In the profile's plugins directory, with `entries` beside it and
    /// `component`'s bytes. Each of `entries` is a path relative to the
    /// plugin's directory and its text — [`entries_of`] answers a plugin's
    /// own, as an installer copies them — written private, its directory
    /// made private first.
    ///
    /// # Panics
    ///
    /// When its directory or a file of it could not be made.
    pub fn install_plugin(
        &self,
        name: &str,
        manifest: &str,
        entries: &[(PathBuf, String)],
        component: &[u8],
    ) {
        let directory = self.layout.plugins.join(name);
        nc_platform::create_private_directory(&directory).expect("a plugin's directory");
        written(&directory.join(crate::plugins::MANIFEST), manifest);
        for (file, text) in entries {
            let path = directory.join(file);
            if let Some(parent) = path.parent().filter(|parent| !parent.exists()) {
                nc_platform::create_private_directory(parent).expect("a directory of the plugin's");
            }
            written(&path, text);
        }
        let mut file = nc_platform::create_private(&directory.join(crate::plugins::COMPONENT))
            .expect("a component");
        std::io::Write::write_all(&mut file, component).expect("written");
    }

    /// The daemon of this install, started as its spawner starts it.
    ///
    /// # Panics
    ///
    /// When it could not be started.
    #[must_use]
    pub fn spawn(&self) -> Running {
        Running {
            child: start(&self.executable, &self.layout.daemon_err),
            installed: Reached {
                layout: self.layout.clone(),
                user: self.user.clone(),
            },
        }
    }

    /// `program` started with `arguments` and `environment`, as its spawner
    /// starts the daemon of this install: a child of a test binary told to
    /// serve it, which a unit test the mutation runner judges starts.
    ///
    /// # Panics
    ///
    /// When it could not be started, or the file its standard error is
    /// written to could not be opened.
    #[must_use]
    pub fn spawn_as(
        &self,
        program: &Path,
        arguments: &[&str],
        environment: &[(&str, &std::ffi::OsStr)],
    ) -> Running {
        Running {
            child: start_with(program, arguments, environment, &self.layout.daemon_err),
            installed: Reached {
                layout: self.layout.clone(),
                user: self.user.clone(),
            },
        }
    }

    /// The scratch root the install is under, removed with it.
    #[must_use]
    pub fn root(&self) -> &Path {
        &self.root.0
    }

    /// What the daemon wrote to its standard error, every run of it.
    #[must_use]
    pub fn standard_error(&self) -> String {
        std::fs::read_to_string(&self.layout.daemon_err).unwrap_or_default()
    }

    /// The daemon `pid` of this install, reached through its endpoint, once
    /// its record names it: for a daemon some other process started.
    ///
    /// # Panics
    ///
    /// When it does not answer within [`PATIENCE`].
    pub async fn reach(&self, pid: u32) -> (nc_ipc::Client, nc_ipc::Welcome) {
        Reached {
            layout: self.layout.clone(),
            user: self.user.clone(),
        }
        .connected(pid, &mut || {})
        .await
    }
}

/// A staging install of `binary` under a scratch root of its own, initialized
/// as the installer initializes one for `person`: what [`Installed::new`]
/// hands out.
fn install_at(binary: &Path, person: &str) -> Installed {
    let made = MADE.fetch_add(1, Ordering::SeqCst);
    let namespace = namespace_of(std::process::id(), made);
    let root = Scratch::new(&namespace);
    let base = |name: &str| {
        let base = root.0.join(name);
        nc_platform::create_private_directory(&base).expect("a base");
        base
    };
    let install = nc_channel::Install {
        channel: nc_channel::Channel::Staging,
        bases: nc_channel::Bases::new(base("d"), base("c"), base("k"), base("s"))
            .expect("the scratch's bases are plain absolute paths"),
        namespace: Some(nc_channel::Namespace::parse(&namespace).expect("a namespace")),
        log_endpoint: Some(NOBODY_LISTENS.to_owned()),
    };
    let user = nc_platform::user_in(&root.0).expect("the scratch is private");
    let layout = nc_channel::layout(&install, &user.to_string());
    nc_platform::create_private_directory(&layout.state).expect("the state directory");
    nc_platform::create_private_directory(&layout.install).expect("the install directory");
    let executable = layout
        .install
        .join(binary.file_name().expect("a binary's name"));
    // Linked where the system allows it — a debug daemon is hundreds of
    // megabytes, and a suite installs one per test — and copied where it
    // does not, across volumes; either way a file of the install's own.
    if std::fs::hard_link(binary, &executable).is_err() {
        std::fs::copy(binary, &executable)
            .expect("the binary is copied where an installer puts it");
    }
    written(&layout.manifest, &install.to_canonical());
    let world = root.0.join("world.json");
    written(&world, &a_world_for(person));
    crate::initialize(&executable, Some(&world)).expect("the profile is initialized");
    Installed {
        root,
        install,
        user,
        layout,
        executable,
    }
}

/// The namespace of the install the process `pid` made `made`-th.
///
/// **The two numbers kept apart by a letter no hexadecimal digit is**: run
/// together, the process `0x1a`'s eleventh install and the process `0x1a1`'s
/// first are one namespace, and the second scratch root made removes the
/// first's while its daemon runs.
pub(crate) fn namespace_of(pid: u32, made: u32) -> String {
    format!("t{pid:x}n{made}")
}

/// The entries of `plugins/<plugin>` an installer copies beside its manifest.
///
/// Read from this source tree: every file `nc_channel::plugin_files` lists
/// but the manifest, each relative to the plugin's directory, with its text.
///
/// # Panics
///
/// When a file of them cannot be read.
#[must_use]
pub fn entries_of(plugin: &str) -> Vec<(PathBuf, String)> {
    let source = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../plugins")
        .join(plugin);
    nc_channel::plugin_files()
        .into_iter()
        .filter(|file| file != Path::new(nc_channel::PLUGIN_MANIFEST))
        .map(|file| {
            let text = std::fs::read_to_string(source.join(&file)).unwrap_or_else(|error| {
                panic!(
                    "`plugins/{plugin}/{}` cannot be read: {error}",
                    file.display()
                )
            });
            (file, text)
        })
        .collect()
}

/// `text`, written to a new private file at `path`.
fn written(path: &Path, text: &str) {
    let mut file = nc_platform::create_private(path).expect("a private file");
    std::io::Write::write_all(&mut file, text.as_bytes()).expect("written");
}

/// `executable` started with no argument, its standard input and output null
/// and its standard error appended to `standard_error`, holding none of this
/// process's handles: the daemon as every suite starts it.
///
/// # Panics
///
/// When it could not be started.
#[must_use]
pub fn start(executable: &Path, standard_error: &Path) -> Child {
    start_with(executable, &[], &[], standard_error)
}

/// `program` started with `arguments` and `environment`, as [`start`] starts
/// the daemon's binary.
#[expect(
    clippy::disallowed_methods,
    reason = "the daemon's binary started as its spawner starts it: its standard handles \
              null or a file in its profile, never this process's"
)]
fn start_with(
    program: &Path,
    arguments: &[&str],
    environment: &[(&str, &std::ffi::OsStr)],
    standard_error: &Path,
) -> Child {
    nc_platform::process::keep_standard_handles_from_children()
        .expect("this process's standard handles are kept from its children");
    let error = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(standard_error)
        .expect("the daemon's standard error");
    std::process::Command::new(program)
        .args(arguments)
        .envs(environment.iter().copied())
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(error)
        .spawn()
        .expect("the daemon starts")
}

/// The last lines of the file at `path`, joined by ` | `, or what kept it
/// from being read: what a daemon that ended before it answered wrote last.
fn last_lines(path: &Path) -> String {
    /// How many lines are shown.
    const LINES: usize = 12;
    match std::fs::read_to_string(path) {
        Ok(text) => {
            let lines: Vec<&str> = text.lines().collect();
            lines[lines.len().saturating_sub(LINES)..].join(" | ")
        }
        Err(error) => format!("unread ({error})"),
    }
}

/// A daemon a suite started, killed and waited for however the suite leaves.
#[derive(Debug)]
pub struct Running {
    child: Child,
    installed: Reached,
}

impl Drop for Running {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

impl Running {
    /// The daemon's process id.
    #[must_use]
    pub fn pid(&self) -> u32 {
        self.child.id()
    }

    /// The daemon's endpoint.
    #[must_use]
    pub fn endpoint(&self) -> nc_platform::ipc::Endpoint {
        self.installed.endpoint()
    }

    /// The user the daemon runs as.
    #[must_use]
    pub fn user(&self) -> nc_platform::User {
        self.installed.user.clone()
    }

    /// A connection to the daemon, through its endpoint and its handshake.
    ///
    /// # Panics
    ///
    /// When it does not answer within [`PATIENCE`], or ends first: saying
    /// then the last lines it wrote to its standard error, where a refused
    /// start says why.
    pub async fn connected(&mut self) -> (nc_ipc::Client, nc_ipc::Welcome) {
        let pid = self.child.id();
        let child = &mut self.child;
        let written = self.installed.layout.daemon_err.clone();
        self.installed
            .connected(pid, &mut || {
                let ended = child.try_wait().expect("the daemon is asked");
                assert!(
                    ended.is_none(),
                    "the daemon ended as {ended:?} before it answered, its standard error \
                     ending: {}",
                    last_lines(&written)
                );
            })
            .await
    }

    /// A connection to the daemon acting as `agent`: the session opened on it.
    ///
    /// # Panics
    ///
    /// When the daemon does not answer within [`PATIENCE`], or answers the
    /// session with anything but that it opened.
    pub async fn session(&mut self, agent: nc_ids::Snowflake) -> nc_ipc::Client {
        let (mut client, _) = self.connected().await;
        match asked(&mut client, nc_ipc::Request::Session { agent }).await {
            nc_ipc::Answer::Session => client,
            other => panic!("the session of {agent} was answered with {other:?}"),
        }
    }

    /// MCP switched `on` in the daemon's channel: off by its person, over a
    /// connection of its own — `settings.mcp.set`, answered as it now stands —
    /// and on as a process running as the person can switch it with nobody to
    /// confirm it, its entry kept in the profile's store outside every unit.
    ///
    /// **On waits for the person's confirmation in the Noctua window**, which
    /// no suite here starts — `crate::desktop`'s own test is where a desktop
    /// confirms it — so the person's own switch on is asked first and must be
    /// refused with `NC-KERN-0032`: a daemon that let it through fails every
    /// suite that switches MCP on. What a process of the same user can do to
    /// the profile's database is not claimed against (`NOCTUA.md §11.1`).
    ///
    /// # Panics
    ///
    /// When the daemon does not answer within [`PATIENCE`], refuses the
    /// switch off, lets the person's switch on through unconfirmed, or the
    /// profile's store does not keep the entry.
    pub async fn switch_mcp(&mut self, on: bool) {
        let asked_for = nc_canon::Value::object([("on", nc_canon::Value::Bool(on))]);
        if !on {
            let answered = self.dispatched("settings.mcp.set", asked_for.clone()).await;
            assert_eq!(
                answered, asked_for,
                "the switch was answered with what it was not asked"
            );
            return;
        }
        let (mut client, _) = self.connected().await;
        let request = nc_ipc::Request::Dispatch {
            command: "settings.mcp.set".to_owned(),
            args: asked_for.clone(),
        };
        match asked(&mut client, request).await {
            nc_ipc::Answer::Refused(refusal)
                if refusal.code == nc_catalog::ErrorCode::KernelMcpUnconfirmed => {}
            other => panic!("the person's switch on, unconfirmed, was answered with {other:?}"),
        }
        kept_mcp_on(&self.installed.layout, &self.installed.user).await;
    }

    /// An agent the daemon's person made with `label` and `budget`, over a
    /// connection of its own: `agents.create`, by the identifier the daemon's
    /// minter gave it.
    ///
    /// # Panics
    ///
    /// When the daemon does not answer, refuses, or answers no identifier as
    /// one is written.
    pub async fn agent(&mut self, label: &str, budget: u32) -> nc_ids::Snowflake {
        let answered = self
            .dispatched(
                "agents.create",
                nc_canon::Value::object([
                    ("budget", nc_canon::Value::Integer(i64::from(budget))),
                    ("label", nc_canon::Value::text(label)),
                ]),
            )
            .await;
        the_agent_made(&answered)
    }

    /// `agent` granted `feature` for `minutes` by the daemon's person, over a
    /// connection of its own: `agents.grant`, answered with the grant's own
    /// identifier.
    ///
    /// # Panics
    ///
    /// When the daemon does not answer within [`PATIENCE`], or refuses the
    /// grant.
    pub async fn grant(&mut self, agent: nc_ids::Snowflake, feature: &str, minutes: u32) -> String {
        let answered = self
            .dispatched(
                "agents.grant",
                nc_canon::Value::object([
                    ("agent", nc_canon::Value::text(agent.to_crockford())),
                    ("feature", nc_canon::Value::text(feature)),
                    ("minutes", nc_canon::Value::Integer(i64::from(minutes))),
                    ("reason", nc_canon::Value::text("a suite's agent")),
                ]),
            )
            .await;
        answered
            .into_object()
            .and_then(|mut fields| fields.remove("grant"))
            .and_then(nc_canon::Value::into_text)
            .expect("a grant is answered with its identifier")
    }

    /// What `command` with `args` answered, dispatched by the daemon's person
    /// over a connection of its own.
    async fn dispatched(&mut self, command: &str, args: nc_canon::Value) -> nc_canon::Value {
        let (mut client, _) = self.connected().await;
        let request = nc_ipc::Request::Dispatch {
            command: command.to_owned(),
            args,
        };
        match asked(&mut client, request).await {
            nc_ipc::Answer::Result(answered) => answered,
            other => panic!("{command} was answered with {other:?}"),
        }
    }

    /// Waits for the daemon to end, [`PATIENCE`] at most, and answers its
    /// exit code.
    ///
    /// # Panics
    ///
    /// When it has not ended by then.
    pub async fn ended(&mut self) -> Option<i32> {
        let deadline = tokio::time::Instant::now() + PATIENCE;
        loop {
            if let Some(status) = self.child.try_wait().expect("the daemon is asked") {
                return status.code();
            }
            assert!(
                tokio::time::Instant::now() < deadline,
                "the daemon did not end within {PATIENCE:?}"
            );
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    }
}

/// MCP switched on in the profile `layout` names, as a process running as its
/// person `user` can switch it with nobody to confirm it: the kernel's entry
/// kept in the profile's store, outside every unit, beside a daemon that runs
/// or before one does.
///
/// **What a suite does where the person's own switch on waits for the Noctua
/// window**, which no suite but `crate::desktop`'s starts. What a process of
/// the same user can do to the profile's database is not claimed against
/// (`NOCTUA.md §11.1`), and this is that.
///
/// # Panics
///
/// When the profile's world does not read, its store does not open, or it
/// refuses the entry — one a unit wrote already, a switch the person made.
pub async fn kept_mcp_on(layout: &nc_channel::Layout, user: &nc_platform::User) {
    let world = crate::profile::world(layout, user).expect("the profile's world reads");
    let store = nc_local::LocalStore::open(&layout.data)
        .await
        .expect("the profile's store opens beside its daemon");
    let kept = store
        .keep(world.realm(), "settings.mcp", r#"{"on":true}"#)
        .await;
    store.close().await;
    kept.expect("the entry is kept");
}

/// `request`, answered within [`PATIENCE`].
///
/// # Panics
///
/// When it is not answered within [`PATIENCE`], or the connection it is
/// asked on fails.
async fn asked(client: &mut nc_ipc::Client, request: nc_ipc::Request) -> nc_ipc::Answer {
    tokio::time::timeout(PATIENCE, client.ask(&request))
        .await
        .expect("answered in time")
        .expect("answered")
}

/// The agent an `agents.create` answer names, as the daemon's minter gave it.
///
/// **The one place a suite turns text into an identifier**, and only the text
/// the daemon wrote: an answer naming no agent, or naming one in any spelling
/// but the one `to_crockford` writes, fails the suite rather than being read
/// as some other agent.
///
/// # Panics
///
/// When `answered` names no agent, or names one in a spelling other than
/// the one `to_crockford` writes.
#[must_use]
pub fn the_agent_made(answered: &nc_canon::Value) -> nc_ids::Snowflake {
    let text = answered
        .clone()
        .into_object()
        .and_then(|mut fields| fields.remove("agent"))
        .and_then(nc_canon::Value::into_text)
        .expect("an agent is answered with its identifier");
    let agent = nc_ids::Snowflake::from_crockford(&text).expect("an identifier"); // allow-logging: from_crockford of the identifier the daemon minted and answered
    assert_eq!(
        agent.to_crockford(),
        text,
        "the agent is not named as its identifier is written"
    );
    agent
}

/// What a client needs to reach an install's daemon.
#[derive(Debug)]
struct Reached {
    layout: nc_channel::Layout,
    user: nc_platform::User,
}

impl Reached {
    /// The daemon's endpoint.
    fn endpoint(&self) -> nc_platform::ipc::Endpoint {
        nc_platform::ipc::Endpoint::new(
            self.layout.runtime.clone(),
            self.layout.socket.clone(),
            self.layout.pipe.clone(),
        )
    }

    /// The daemon `pid`, once its record names it and the token beside it is
    /// written, through its endpoint and its handshake; `alive` is asked
    /// between tries, and panics when the daemon is gone.
    async fn connected(
        &self,
        pid: u32,
        alive: &mut dyn FnMut(),
    ) -> (nc_ipc::Client, nc_ipc::Welcome) {
        let endpoint = self.endpoint();
        let deadline = tokio::time::Instant::now() + PATIENCE;
        loop {
            // The record is written after the token, so one naming `pid`
            // says the token beside it is that start's.
            let named = crate::pidfile::read(&self.layout.pid_file, &self.user)
                .is_ok_and(|record| record.pid == pid);
            let token = std::fs::read_to_string(&self.layout.token)
                .ok()
                .and_then(|text| nc_ipc::Token::from_text(&text));
            if named
                && let Some(token) = token
                && let Ok((stream, peer)) = nc_platform::ipc::connect(&endpoint, &self.user).await
            {
                let (client, welcome) =
                    tokio::time::timeout(PATIENCE, nc_ipc::connect(stream, &token))
                        .await
                        .expect("the handshake ends")
                        .expect("the daemon proves itself");
                assert_eq!(peer.pid, pid, "the endpoint is another process's");
                return (client, welcome);
            }
            alive();
            assert!(
                tokio::time::Instant::now() < deadline,
                "the daemon did not answer within {PATIENCE:?}"
            );
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    }
}
