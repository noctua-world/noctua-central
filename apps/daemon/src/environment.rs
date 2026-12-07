//! What the daemon's kernel runs on (`NOCTUA.md §11.1`): the local database
//! and its journal, the blobs on disk, the system's clock, the world the
//! profile decides as with the agents its database keeps, the central log, and
//! the transport a plugin's request is sent with.
//!
//! **Opened in the order a start needs**: the local database first, so the
//! newest unit it keeps is read before the mark is waited on; then,
//! once the minter is behind its ceiling, the journal over the same file and
//! the kernel, which recovers what a stopped process left before it opens.
//!
//! **The directory is the world and the profile's agents**
//! (`NOCTUA.md §14.6`): `nc_authz::LocalDirectory`, opened over the world
//! file and what the profile's database keeps of the agents of the world's
//! realm, bounded by `[tables.agents]` and
//! `[tables.agent_grants]` as the catalog writes them, and keeping each change
//! there through [`KeptLocally`] — never in the world file (`§5.13`). A
//! database holding rows the directory would never have written is refused,
//! and the daemon does not start over it.
//!
//! **The channel's choice of keys is its keybinding configuration**
//! (`NOCTUA.md §12.8`, §12.15), `Layout.keybindings`: [`Keybindings`] is what the kernel's shortcut
//! settings read and write, through `nc_channel::keys` and nothing else — the
//! keys in force as `effective` reads them, and a choice judged by `proposed`
//! and written by `written` only when every part of it would be in force.
//! Where the daemon is the process that asks the system for the Leader, a
//! Leader the choice changes is asked for before the file is written
//! (`crate::leader::Asking`), so one the system refuses refuses the setting,
//! and each write is told to the server, whose watched state counts them.
//!
//! **What the daemon holds open is the daemon's to say**: [`Host`] answers
//! the kernel's dev pages the agents' sessions and the connections its server
//! holds (`NOCTUA.md §12.16`), read from the server each time.
//!
//! **The central log is the manifest's**, and the daemon writes its own events
//! to the same sink the kernel writes to. **The sink keeps its newest lines
//! in memory as well** ([`sink`]): `[daemon] dev_logs_ring_lines` of them,
//! this machine's own, which `dev.logs.read` answers a page at a time — each
//! the line the store is sent, so nothing reaches the ring that the log's
//! types keep out of the store (`NOCTUA.md §15.4`). An install naming no store has its
//! lines written to the daemon's standard error alone, and a store that does
//! not answer is `nc_log`'s to handle, its lines written to the same place; but
//! an install naming a store `nc_log` refuses — one off this machine, or not
//! an endpoint at all — is refused here (`NC-DMN-0011`), rather than started
//! with its lines sent somewhere it did not name.

use std::sync::{Arc, Mutex};

use nc_ids::{Minter, Snowflake, SystemClock};
use nc_kernel::{Kernel, KernelConfig};
use nc_local::{LocalJournal, LocalStore};

use crate::Refused;

/// The environment a daemon opens its kernel in.
#[derive(Debug)]
pub struct Daemon;

impl nc_kernel::Environment for Daemon {
    type Store = LocalStore;
    type Blobs = nc_kernel::blobs::DirectoryBlobs;
    type Journal = LocalJournal;
    type Clock = SystemClock;
    type Directory = nc_authz::LocalDirectory<KeptLocally>;
    type Log = Sink;
    type Transport = nc_kernel::net::UreqTransport;
}

/// The central log, shared by the kernel and the daemon's own events.
pub type Sink = Arc<Mutex<nc_log::Log>>;

/// The daemon's sink over the log `opened`: the same log, keeping its newest
/// `[daemon] dev_logs_ring_lines` lines in memory as well.
///
/// **What [`log`] makes every daemon's sink with**, so a daemon that starts
/// keeps the ring `dev.logs.read` answers from (`NOCTUA.md §12.16`) and holds
/// it to the catalog's bound: this machine's lines, each the one line the
/// central log is sent, the oldest going first.
#[must_use]
pub fn sink(opened: nc_log::Log) -> Sink {
    let lines = usize::try_from(nc_catalog::DAEMON.dev_logs_ring_lines).unwrap_or(usize::MAX);
    Arc::new(Mutex::new(opened.keeping(lines)))
}

/// What the daemon says of itself to its kernel: the agents' sessions and
/// the connections its server holds open, which `dev.sessions.read` and
/// `dev.limits.read` answer (`NOCTUA.md §12.16`, §20.6).
///
/// Read from the server each time it is asked; a server that is gone holds
/// nothing.
#[derive(Debug)]
pub struct Host {
    /// The server asked: weak, since the server holds the kernel that holds
    /// this.
    server: std::sync::Weak<crate::server::Server>,
}

impl Host {
    /// The host that answers for `server`.
    #[must_use]
    pub const fn new(server: std::sync::Weak<crate::server::Server>) -> Self {
        Self { server }
    }
}

impl nc_kernel::Hosting for Host {
    fn sessions(&self) -> Vec<Snowflake> {
        self.server
            .upgrade()
            .map_or_else(Vec::new, |server| server.open_sessions())
    }

    fn connections(&self) -> u64 {
        self.server
            .upgrade()
            .map_or(0, |server| server.open_connections())
    }
}

/// Where the daemon's kernel keeps its channel's choice of keys: the
/// install's keybinding configuration (`Layout.keybindings`), read and
/// written through `nc_channel::keys`.
///
/// **Nothing is written that its reader would refuse any part of**
/// (`nc_channel::keys::proposed`), and nothing at all by a set that is
/// refused. **A Leader the system refuses is never written**: where this
/// daemon asks the system for the Leader, a set of the Leader asks for the
/// chord chosen first, with the Leader held still held, and keeps it in its
/// place only once the file is written — a write that fails gives it back.
/// **Only a set of the Leader asks**: the chord modifier, the menu's keys and
/// the chords leave the Leader as it is, so none of them asks the system for
/// anything, and a Leader the system refused when the daemon started keeps
/// none of them from being written.
#[derive(Debug)]
pub struct Keybindings {
    /// The install whose configuration this is.
    found: nc_channel::found::Found,
    /// The server that is told of each write, and asked for the thread that
    /// holds the Leader: weak, since the server holds the kernel that holds
    /// this.
    server: std::sync::Weak<crate::server::Server>,
}

impl Keybindings {
    /// The keeper of `found`'s install's keybinding configuration, which
    /// tells `server` of each write.
    #[must_use]
    pub const fn new(
        found: nc_channel::found::Found,
        server: std::sync::Weak<crate::server::Server>,
    ) -> Self {
        Self { found, server }
    }

    /// What `shortcut` would put in force, judged over the file as it stands
    /// and written nowhere.
    fn judged(
        &self,
        shortcut: &nc_kernel::Shortcut,
    ) -> Result<nc_channel::keys::Proposed, nc_kernel::Refusal> {
        use nc_channel::keys::Change;
        let change = match shortcut {
            nc_kernel::Shortcut::Leader(leader) => Change::Leader(*leader),
            nc_kernel::Shortcut::Chord(chord) => Change::Chord(*chord),
            nc_kernel::Shortcut::Menu(keys) => Change::Menu(keys.clone()),
            nc_kernel::Shortcut::Held(keys) => Change::Held(keys.clone()),
        };
        let catalog = nc_channel::keys::catalog_bindings();
        nc_channel::keys::proposed(&self.found, &change, &catalog).map_err(|refused| {
            let code = refused.code_of_a_choice();
            let kind = if code == nc_catalog::ErrorCode::ChannelShortcutsUnsaved {
                nc_kernel::RefusalKind::Unavailable
            } else {
                nc_kernel::RefusalKind::Conflict
            };
            nc_kernel::Refusal::new(kind, code, refused.of_a_choice())
        })
    }
}

/// The keys `effective` puts in force, as the kernel's settings answer them:
/// **every warning they raise among them**, each beside its code, as the
/// judge raised it (`NOCTUA.md §12.8`: a binding the system uses "is accepted
/// with a warning that names the system shortcut").
fn in_force(effective: &nc_channel::keys::Effective) -> nc_kernel::Keys {
    nc_kernel::Keys {
        leader: effective.leader,
        chord: effective.chord,
        tables: effective.tables.clone(),
        warnings: effective
            .warnings
            .iter()
            .map(|warned| (warned.code(), warned.warning))
            .collect(),
    }
}

impl nc_kernel::Shortcuts for Keybindings {
    fn read(&self) -> Result<nc_kernel::Keys, nc_kernel::Refusal> {
        Ok(in_force(&nc_channel::keys::effective(&self.found)))
    }

    fn proposed(&self, shortcut: &nc_kernel::Shortcut) -> Result<(), nc_kernel::Refusal> {
        self.judged(shortcut).map(drop)
    }

    fn written(
        &self,
        shortcut: &nc_kernel::Shortcut,
    ) -> Result<nc_kernel::Keys, nc_kernel::Refusal> {
        let proposed = self.judged(shortcut)?;
        let server = self.server.upgrade();
        let asking = server
            .as_ref()
            .filter(|_| matches!(shortcut, nc_kernel::Shortcut::Leader(_)))
            .and_then(|server| server.leader_asking());
        let leader = proposed.effective().leader;
        if let Some(asking) = &asking {
            asking.tried(leader).map_err(|refused| {
                nc_kernel::Refusal::new(
                    match refused.kind {
                        nc_ipc::RefusalKind::Conflict => nc_kernel::RefusalKind::Conflict,
                        _ => nc_kernel::RefusalKind::Unavailable,
                    },
                    nc_catalog::ErrorCode::ChannelShortcutLeaderUndelivered,
                    format!(
                        "the system did not grant the Leader `{}`: {} [{}], so nothing was \
                         written and the Leader stands as it was",
                        leader.written(),
                        refused.sentence,
                        refused.code.code()
                    ),
                )
            })?;
        }
        match nc_channel::keys::written(&self.found, &proposed) {
            Ok(()) => {
                if let Some(asking) = &asking {
                    asking.kept();
                }
                if let Some(server) = &server {
                    server.keys_written();
                }
                Ok(in_force(proposed.effective()))
            }
            Err(unwritten) => {
                if let Some(asking) = &asking {
                    asking.dropped();
                }
                Err(nc_kernel::Refusal::new(
                    nc_kernel::RefusalKind::Unavailable,
                    unwritten.code(),
                    unwritten.to_string(),
                ))
            }
        }
    }
}

/// Where the daemon's directory keeps the agents a person makes: the
/// profile's own database (`nc_local::LocalAgents`).
///
/// Each change kept whole or not at all, in the database's own words and
/// code; a table at its bound is `[NC-AI-0003]`, as the directory says it.
#[derive(Debug)]
pub struct KeptLocally(nc_local::LocalAgents);

impl nc_authz::Keeper for KeptLocally {
    async fn keep(&self, kept: &nc_authz::Kept) -> Result<(), nc_authz::Unkept> {
        match kept {
            nc_authz::Kept::Agent(record) => self
                .0
                .keep_agent(&nc_local::AgentRow {
                    agent: record.agent,
                    realm: record.realm.clone(),
                    operator: record.operator.clone(),
                    label: record.label.clone(),
                    budget: record.budget,
                })
                .await
                .map_err(|refused| unkept(&refused)),
            // **The grant it replaces ended where it begins, by its
            // giver**, in the transaction that keeps it.
            nc_authz::Kept::Grant { record, ends } => self
                .0
                .keep_grant(
                    &nc_local::GrantRow {
                        grant: record.grant,
                        agent: record.agent,
                        realm: record.realm.clone(),
                        scope_type: record.scope.type_name.clone(),
                        scope_id: record.scope.id.clone(),
                        granted_by: record.granted_by.clone(),
                        reason: record.reason.clone(),
                        valid_from_ms: record.valid_from_ms,
                        valid_until_ms: record.valid_until_ms,
                    },
                    ends.map(|ended| (ended, record.valid_from_ms, &record.granted_by)),
                )
                .await
                .map_err(|refused| unkept(&refused)),
            nc_authz::Kept::Ended { grants, at_ms, by } => self
                .0
                .end_grants(grants, *at_ms, by)
                .await
                .map_err(|refused| nc_authz::Unkept {
                    code: refused.code(),
                    why: refused.to_string(),
                }),
        }
    }
}

/// What the database's refusal to keep an agent or a grant is to the directory.
///
/// `[NC-AI-0003]` for a table at its bound, and the store's own code
/// otherwise.
fn unkept(refused: &nc_local::KeepError) -> nc_authz::Unkept {
    nc_authz::Unkept {
        code: match refused {
            nc_local::KeepError::Full { .. } => nc_catalog::ErrorCode::AiAgentsFull,
            nc_local::KeepError::Store(error) => error.code(),
        },
        why: refused.to_string(),
    }
}

/// What the database keeps of a realm's agents, as the directory reads it.
///
/// A grant's scope is the type and the identifier the row holds, which the
/// directory judges as it opens; nothing here judges a row. The counts are
/// the whole tables', every realm's rows among them, which is what each bound
/// counts.
fn records(kept: nc_local::AgentsKept) -> nc_authz::Records {
    nc_authz::Records {
        agents: kept
            .agents
            .into_iter()
            .map(|row| nc_authz::AgentRecord {
                agent: row.agent,
                realm: row.realm,
                operator: row.operator,
                label: row.label,
                budget: row.budget,
            })
            .collect(),
        agents_kept: kept.agents_kept,
        live: kept
            .live
            .into_iter()
            .map(|row| nc_authz::GrantRecord {
                grant: row.grant,
                agent: row.agent,
                realm: row.realm,
                scope: nc_authz::EntityRef {
                    type_name: row.scope_type,
                    id: row.scope_id,
                },
                granted_by: row.granted_by,
                reason: row.reason,
                valid_from_ms: row.valid_from_ms,
                valid_until_ms: row.valid_until_ms,
            })
            .collect(),
        grants_kept: kept.grants_kept,
    }
}

/// How many agents and grants a profile keeps at most.
///
/// `max_rows` of `[tables.agents]` and `[tables.agent_grants]`, as the catalog
/// writes them. **None, for a table the catalog bounds nowhere**, so a build that lost the
/// entry refuses every new row rather than holding none to a bound.
fn bounds() -> nc_authz::Bounds {
    let max_rows = |table: &str| {
        nc_catalog::TABLES
            .iter()
            .find(|declared| declared.name == table)
            .and_then(|declared| declared.max_rows)
            .unwrap_or(0)
    };
    nc_authz::Bounds {
        agents: max_rows("agents"),
        grants: max_rows("agent_grants"),
    }
}

/// The version every line the daemon logs carries: this build's.
struct Version;

impl nc_log::Source for Version {
    const TEXT: &'static str = env!("CARGO_PKG_VERSION");
}

/// Who the daemon's lines say they come from.
#[must_use]
pub fn origin() -> nc_log::Origin {
    nc_log::Origin {
        service: nc_log::literal!("noctua-daemon"),
        version: nc_log::Literal::of::<Version>(),
    }
}

/// The central log `install` names, or the daemon's standard error alone for
/// an install naming none.
///
/// # Errors
///
/// [`Refused::NoCentralLog`] for an install naming a store `nc_log` refuses
/// to speak to.
pub fn log(install: &nc_channel::Install) -> Result<Sink, Refused> {
    let opened = match install.log_endpoint.as_deref() {
        None => nc_log::Log::to_standard_error(origin()),
        Some(endpoint) => {
            nc_log::Log::open(origin(), endpoint).map_err(|why| Refused::NoCentralLog {
                why: format!("the install's central log is refused: {why}"),
            })?
        }
    };
    Ok(sink(opened))
}

/// The local database in the profile's data directory, and the newest unit
/// it keeps, which a start resumes its identifiers above.
///
/// **Every unit the kernel minted**: the larger of the newest its journal
/// names and the newest the store committed, since a reversal's unit is one
/// the kernel mints itself and no journal entry names.
///
/// # Errors
///
/// [`Refused::Store`] when the database did not open or could not say its
/// newest unit, and [`Refused::Journal`] when its journal could not.
pub async fn store(
    layout: &nc_channel::Layout,
) -> Result<(LocalStore, Option<Snowflake>), Refused> {
    let store = LocalStore::open(&layout.data)
        .await
        .map_err(Refused::Store)?;
    match newest_kept(&store).await {
        Ok(newest) => Ok((store, newest)),
        Err(refused) => {
            store.close().await;
            Err(refused)
        }
    }
}

/// The newest unit `store` keeps: its journal's newest, or the store's own
/// when that is newer.
async fn newest_kept(store: &LocalStore) -> Result<Option<Snowflake>, Refused> {
    let journaled = store
        .journal()
        .newest_unit()
        .await
        .map_err(Refused::Journal)?;
    let committed = store.newest_unit().await.map_err(Refused::Store)?;
    Ok(journaled.max(committed))
}

/// What a kernel is opened over, besides the store.
#[derive(Debug)]
pub struct Opening {
    /// The world the profile decides as.
    pub world: nc_authz::LocalWorld,
    /// The decision point of the pack the world's realm selects.
    pub pdp: nc_authz::Pdp,
    /// The journal's keeper: the device's.
    pub keeper: nc_ids::OpaqueId,
    /// The one minter every unit of the profile is minted by, behind its mark.
    pub minter: Arc<Mutex<Minter<SystemClock>>>,
    /// The central log.
    pub log: Sink,
}

/// The kernel over `store`, opened with what `opening` holds: the journal
/// over the same file, sharing the minter, the blobs in the profile, and the
/// directory of the world and the agents the profile keeps.
///
/// **Recovery runs before it answers** (`Kernel::open`): what a stopped
/// process left committed in the store and open in the journal is reverted
/// first, or the kernel does not open.
///
/// # Errors
///
/// [`Refused::Blobs`] for a blobs' directory that is refused,
/// [`Refused::Store`] for agents the database could not read or holds as no
/// change of this build's would have written them, [`Refused::Engine`] for an
/// engine wasmtime refuses, and [`Refused::Unrecovered`] for a unit left open
/// that was not recovered.
pub async fn kernel(
    layout: &nc_channel::Layout,
    store: LocalStore,
    opening: Opening,
) -> Result<Kernel<Daemon>, Refused> {
    let Opening {
        world,
        pdp,
        keeper,
        minter,
        log,
    } = opening;
    let blobs = nc_kernel::blobs::DirectoryBlobs::open(&layout.blobs).map_err(Refused::Blobs)?;
    let realm = world.realm().clone();
    let agents = store.agents();
    let kept = agents.kept(&realm).await.map_err(Refused::Store)?;
    let directory = nc_authz::LocalDirectory::open(
        realm.clone(),
        world.into_directory(),
        records(kept),
        KeptLocally(agents),
        bounds(),
    )
    .map_err(|refused| {
        Refused::Store(nc_local::LocalError::Unexpected(format!(
            "the profile's agents are not ones this build keeps: {refused}"
        )))
    })?;
    let journal = nc_journal::Journal::sharing(store.journal(), realm, keeper, minter);
    let config = KernelConfig::<Daemon> {
        store,
        blobs,
        pdp: Ok(pdp),
        journal,
        directory,
        clock: SystemClock,
        log,
        transport: nc_kernel::net::UreqTransport::new(),
    };
    Kernel::open(config).await.map_err(|refused| match refused {
        nc_kernel::OpenError::Engine(engine) => Refused::Engine(engine.to_string()),
        nc_kernel::OpenError::Unrecovered(refusal) => Refused::Unrecovered(refusal),
    })
}

#[cfg(test)]
mod tests {
    use nc_catalog::ErrorCode;

    fn an_install(log_endpoint: Option<&str>) -> nc_channel::Install {
        // Bases absolute on every system and never made: only the install's
        // central log is read.
        let nowhere = std::env::current_exe()
            .expect("this test binary")
            .with_file_name("nowhere");
        nc_channel::Install {
            channel: nc_channel::Channel::Staging,
            bases: nc_channel::Bases::new(
                nowhere.join("data"),
                nowhere.join("config"),
                nowhere.join("cache"),
                nowhere.join("state"),
            )
            .expect("plain bases"),
            namespace: None,
            log_endpoint: log_endpoint.map(str::to_owned),
        }
    }

    /// An install naming a store off this machine, or no endpoint at all, is
    /// refused; one naming a store on this machine opens, whether or not
    /// anything answers there, and one naming none opens to the daemon's
    /// standard error.
    #[test]
    fn an_install_naming_a_central_log_it_cannot_speak_to_is_refused() {
        for endpoint in ["http://example.com:9428/insert", "not an endpoint"] {
            let refused = super::log(&an_install(Some(endpoint))).expect_err("refused");
            assert_eq!(refused.code(), ErrorCode::DaemonNoCentralLog, "{refused}");
            assert!(refused.to_string().contains("is refused"), "{refused}");
        }
        super::log(&an_install(Some("http://127.0.0.1:0/insert")))
            .expect("a store on this machine, answering or not");
        super::log(&an_install(None)).expect("no store named: the standard error alone");
    }

    /// The daemon's sink keeps its newest lines within the catalog's bound,
    /// and the log an install opens is one that keeps them.
    ///
    /// **Past the bound by three**: the three oldest lines are gone, the
    /// rest kept under the serials they were recorded at, each the line the
    /// store is sent — and what `log` opens keeps the line it records, so no
    /// daemon starts with a log that answers its dev pages nothing.
    #[test]
    fn the_daemons_sink_keeps_its_newest_lines_within_the_catalogs_bound() {
        let bound = u64::from(nc_catalog::DAEMON.dev_logs_ring_lines);
        let event = nc_log::events::DaemonSessionRefused {
            code: ErrorCode::DaemonMcpOff,
        };
        let sink = super::sink(
            nc_log::Log::open(super::origin(), crate::testing::NOBODY_LISTENS)
                .expect("a store on this machine"),
        );
        let log = sink.lock().expect("nothing panics holding it");
        for _ in 0..bound + 3 {
            log.record(&event);
        }
        let kept = log.kept(0, usize::MAX);
        assert_eq!(
            (
                u64::try_from(kept.lines.len()).expect("fits"),
                kept.held,
                kept.next
            ),
            (bound, bound, bound + 4)
        );
        assert_eq!(
            kept.lines.first(),
            Some(&(4, log.line(&event))),
            "the three oldest went, and the line kept is the one the store is sent"
        );
        drop(log);
        let opened = super::log(&an_install(Some("http://127.0.0.1:0/insert")))
            .expect("a store on this machine, answering or not");
        let opened = opened.lock().expect("nothing panics holding it");
        opened.record(&event);
        assert_eq!(opened.kept(0, usize::MAX).lines.len(), 1);
    }

    /// A scratch directory for one test, removed however the test leaves.
    struct Scratch(std::path::PathBuf);

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = nc_platform::testing::make_private(&self.0);
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    impl Scratch {
        fn new(name: &str) -> Self {
            let root = std::env::temp_dir().join(format!(
                "nc-daemon-environment-{}-{name}",
                std::process::id()
            ));
            let _ = std::fs::remove_dir_all(&root);
            nc_platform::create_private_directory(&root).expect("a scratch directory");
            Self(root)
        }
    }

    /// A unit of `kind` as the kernel commits one, writing nothing.
    ///
    /// Committed by the store alone, as a reversal is: no journal entry names
    /// it.
    fn committed(unit: nc_ids::Snowflake, kind: nc_local::UnitKind) -> nc_local::UnitRecord {
        nc_local::UnitRecord {
            unit,
            meta: nc_local::UnitMeta {
                realm: nc_ids::OpaqueId::of_device_key(&[7; 32]),
                principal: nc_ids::OpaqueId::of_device_key(&[8; 32]),
                kind,
                label: "a unit".to_owned(),
                committed_at_ms: 1_767_225_600_001,
            },
            writes: Vec::new(),
            blobs: Vec::new(),
            notes: Vec::new(),
            unpinned: Vec::new(),
            marks: Vec::new(),
        }
    }

    /// The local database a start opens is the profile's.
    ///
    /// The newest unit it reads is the newest it keeps — the largest its
    /// journal names, or a reversal's the store committed, which no entry
    /// names — and none in a new profile.
    #[tokio::test]
    async fn a_start_reads_the_newest_unit_its_journal_holds() {
        use nc_journal::Store as _;

        let scratch = Scratch::new("store");
        let base = |name: &str| {
            let base = scratch.0.join(name);
            nc_platform::create_private_directory(&base).expect("a base");
            base
        };
        let install = nc_channel::Install {
            channel: nc_channel::Channel::Staging,
            bases: nc_channel::Bases::new(base("d"), base("c"), base("k"), base("s"))
                .expect("plain bases"),
            namespace: Some(nc_channel::Namespace::parse("e1").expect("a namespace")),
            log_endpoint: None,
        };
        let layout = nc_channel::layout(&install, "1000");
        nc_platform::create_private_directory(&layout.data).expect("the data directory");
        let (store, newest) = super::store(&layout).await.expect("opened");
        assert_eq!(newest, None, "a new profile's journal holds a unit");
        // Minted and derived, as the daemon's own are: nothing here is built
        // out of text.
        let flake = nc_ids::MachineFlake::from_value(3).expect("a flake");
        let mut minter = nc_ids::Minter::new(flake, nc_ids::SystemClock);
        let step = minter.mint().expect("a unit");
        let unit = minter.mint().expect("a unit");
        assert!(step < unit, "minted before the journal's");
        let quotas = nc_local::Quotas {
            entries_per_plugin: 1,
            lowered: std::collections::BTreeMap::new(),
            blobs: 1,
            writes_per_unit: 1,
            notes_per_unit: 1,
        };
        // **A step the store committed before the journal's unit**, which the
        // journal's must beat: the state after any dispatch that opened a
        // unit and committed nothing. Found by a review: a start that read the
        // journal only where the store held nothing passed every test.
        store
            .commit(&committed(step, nc_local::UnitKind::Step), &quotas)
            .await
            .expect("committed");
        let someone = nc_ids::OpaqueId::of_device_key(&[7; 32]);
        let mut record = nc_journal::Record::new(
            someone.clone(),
            nc_journal::unit::OPENS,
            nc_canon::Value::object([("kind", nc_canon::Value::text("realm"))]),
            nc_journal::Outcome::UnitBegun,
            1_767_225_600_000,
        );
        record.realm = someone;
        record.work_unit = Some(unit);
        let mut journal = store.journal();
        journal
            .append(nc_journal::Entry::chain(0, None, record))
            .await
            .expect("appended");
        store.close().await;
        let (store, newest) = super::store(&layout).await.expect("opened again");
        assert_eq!(
            newest,
            Some(unit),
            "the journal's unit was passed over for an older one the store committed"
        );
        // **A reversal's unit, which no entry names**, is newer than every
        // unit the journal holds once the kernel commits it; the start reads
        // it all the same. Found by a review: read from the journal alone,
        // a mark lost or rolled back let a start mint it again.
        let reversal = nc_ids::Minter::new(flake, nc_ids::SystemClock)
            .mint()
            .expect("a unit");
        assert!(reversal > unit, "minted after the journal's");
        store
            .commit(
                &committed(reversal, nc_local::UnitKind::Undo { target: unit }),
                &quotas,
            )
            .await
            .expect("committed");
        store.close().await;
        let (store, newest) = super::store(&layout).await.expect("opened a third time");
        assert_eq!(
            newest,
            Some(reversal),
            "a unit the store committed was passed over"
        );
        store.close().await;
    }

    /// The world the policy cases are about, as a development install decides
    /// as it.
    fn the_world() -> nc_authz::MemoryDirectory {
        let pack = nc_authz::Pdp::embedded("family").expect("the family pack is carried");
        nc_authz::MemoryDirectory::from_world(include_str!("../../../policy/world.json"), &pack)
            .expect("the world loads")
    }

    /// A directory over the world and what `store` keeps of `realm`'s agents,
    /// keeping each change there, as a daemon opens one.
    async fn kept_in(
        store: &nc_local::LocalStore,
        realm: &nc_ids::OpaqueId,
    ) -> nc_authz::LocalDirectory<super::KeptLocally> {
        let kept = store
            .agents()
            .kept(realm)
            .await
            .expect("the agents are read");
        nc_authz::LocalDirectory::open(
            realm.clone(),
            the_world(),
            super::records(kept),
            super::KeptLocally(store.agents()),
            super::bounds(),
        )
        .expect("a directory opens over what was kept")
    }

    /// How many grants `store` keeps, and each ended one of `realm`.
    ///
    /// Each named by the reason it was given for, with when and by whom it
    /// ended.
    async fn ends_in(
        store: &nc_local::LocalStore,
        realm: &nc_ids::OpaqueId,
    ) -> (u64, Vec<(String, u64, nc_ids::OpaqueId)>) {
        let agents = store.agents();
        let kept = agents.kept(realm).await.expect("the agents are read");
        let ended = agents
            .ended_grants(realm)
            .await
            .expect("the ended grants are read");
        (
            kept.grants_kept,
            ended
                .into_iter()
                .map(|one| (one.grant.reason, one.ended_at_ms, one.ended_by))
                .collect(),
        )
    }

    /// What the daemon's keeper keeps is what a directory opened again holds.
    ///
    /// **Through the profile's own database**: an agent made, granted naming
    /// and finding, its naming grant replaced by a new one and its finding
    /// grant ended, each change kept through the daemon's keeper; a directory
    /// opened again over what is read back answers the same agent, its budget
    /// and its one live grant, every grant given is counted, the ended ones
    /// among them, and each ended one ended where it was asked, by its asker.
    #[tokio::test]
    async fn what_the_daemons_keeper_keeps_is_what_a_directory_opened_again_holds() {
        use nc_authz::Directory as _;

        let scratch = Scratch::new("agents");
        let data = scratch.0.join("data");
        nc_platform::create_private_directory(&data).expect("a data directory");
        let store = nc_local::LocalStore::open(&data)
            .await
            .expect("the database opens");
        let world = the_world();
        let realm = world.realm_id("home").expect("home is a realm");
        let ana = world
            .principal(nc_authz::PrincipalKind::User, "ana")
            .expect("ana is a person of the world");
        let directory = kept_in(&store, &realm).await;
        let mut minter = nc_ids::Minter::new(
            nc_ids::MachineFlake::from_value(5).expect("a flake"),
            nc_ids::SystemClock,
        );
        let agent = minter.mint().expect("an identifier");
        let at = 1_787_702_400_000;
        let feature = |id: &str| nc_authz::EntityRef {
            type_name: "Feature".to_owned(),
            id: id.to_owned(),
        };
        let mut granting = |scope: &str, reason: &str, from_ms: u64| nc_authz::Change::Grant {
            grant: minter.mint().expect("an identifier"),
            agent: agent.to_crockford(),
            scope: feature(scope),
            by: ana.clone(),
            reason: reason.to_owned(),
            from_ms,
            until_ms: from_ms + 60_000,
        };
        let changes = [
            nc_authz::Change::Make {
                agent,
                operator: ana.clone(),
                label: "kept".to_owned(),
                budget: 7,
            },
            granting("naming", "first", at),
            granting("registry", "finding", at),
            granting("naming", "second", at + 1),
            nc_authz::Change::End {
                agent: agent.to_crockford(),
                scope: Some(feature("registry")),
                by: ana.clone(),
                at_ms: at + 2,
            },
        ];
        for change in &changes {
            directory
                .change(realm.as_str(), change)
                .await
                .unwrap_or_else(|refused| panic!("{change:?}: {refused}"));
        }
        let held = directory
            .agents(realm.as_str(), &ana.entity())
            .await
            .expect("the agents are listed");
        assert_eq!(
            held.iter()
                .map(|one| (
                    one.budget,
                    one.grants
                        .iter()
                        .map(|grant| grant.reason.as_str())
                        .collect::<Vec<_>>()
                ))
                .collect::<Vec<_>>(),
            [(7, vec!["second"])]
        );
        let again = kept_in(&store, &realm).await;
        assert_eq!(
            again
                .agents(realm.as_str(), &ana.entity())
                .await
                .expect("the agents are listed"),
            held,
            "a directory opened again holds another agent than the one kept"
        );
        assert_eq!(
            ends_in(&store, &realm).await,
            (
                3,
                vec![
                    ("first".to_owned(), at + 1, ana.id().clone()),
                    ("finding".to_owned(), at + 2, ana.id().clone()),
                ]
            ),
            "every grant given is kept, the ended ones among them, a replaced one ended where \
             its replacement begins and an ending when it was asked, each by its asker"
        );
        store.close().await;
    }

    /// Another realm's agents count against the agents' bound.
    ///
    /// **The bound is the whole table's**: with as many agents kept in another
    /// realm as `[tables.agents]` allows, a directory opened over this realm
    /// refuses one more agent as it rehearses the change, before anything
    /// could be journaled, refuses it again as it would make it, and the
    /// database keeps nothing more.
    #[tokio::test]
    async fn another_realms_agents_count_against_the_agents_bound() {
        use nc_authz::Directory as _;

        let scratch = Scratch::new("bound");
        let data = scratch.0.join("data");
        nc_platform::create_private_directory(&data).expect("a data directory");
        let store = nc_local::LocalStore::open(&data)
            .await
            .expect("the database opens");
        let world = the_world();
        let home = world.realm_id("home").expect("home is a realm");
        let elsewhere = nc_ids::OpaqueId::of_device_key(&[9; 32]);
        let ana = world
            .principal(nc_authz::PrincipalKind::User, "ana")
            .expect("ana is a person of the world");
        let mut minter = nc_ids::Minter::new(
            nc_ids::MachineFlake::from_value(5).expect("a flake"),
            nc_ids::SystemClock,
        );
        let agents = store.agents();
        let bound = super::bounds().agents;
        for _ in 0..bound {
            agents
                .keep_agent(&nc_local::AgentRow {
                    agent: minter.mint().expect("an identifier"),
                    realm: elsewhere.clone(),
                    operator: ana.id().clone(),
                    label: "elsewhere".to_owned(),
                    budget: 1,
                })
                .await
                .expect("kept");
        }
        let directory = kept_in(&store, &home).await;
        let one_more = nc_authz::Change::Make {
            agent: minter.mint().expect("an identifier"),
            operator: ana.clone(),
            label: "one more".to_owned(),
            budget: 1,
        };
        let full = Err(nc_authz::ChangeRefused::Full { table: "agents" });
        assert_eq!(directory.rehearse(home.as_str(), &one_more).await, full);
        assert_eq!(directory.change(home.as_str(), &one_more).await, full);
        let kept = agents.kept(&home).await.expect("the agents are read");
        assert_eq!((kept.agents.len(), kept.agents_kept), (0, bound));
        store.close().await;
    }

    /// A table at its bound is the agents' own refusal, and any other the
    /// store's.
    #[test]
    fn a_table_at_its_bound_is_the_agents_refusal_and_any_other_the_stores() {
        let full = super::unkept(&nc_local::KeepError::Full { table: "agents" });
        assert_eq!(full.code, ErrorCode::AiAgentsFull);
        let store = nc_local::LocalError::Unexpected("a row this build did not write".to_owned());
        assert_eq!(
            super::unkept(&nc_local::KeepError::Store(store.clone())).code,
            store.code()
        );
    }

    /// The directory is bounded by the catalog's tables, each by its own.
    #[test]
    fn the_directory_is_bounded_by_the_catalogs_tables() {
        let bound_of = |table: &str| {
            nc_catalog::TABLES
                .iter()
                .find(|declared| declared.name == table)
                .and_then(|declared| declared.max_rows)
                .unwrap_or_else(|| panic!("`{table}` is bounded"))
        };
        assert_eq!(
            super::bounds(),
            nc_authz::Bounds {
                agents: bound_of("agents"),
                grants: bound_of("agent_grants"),
            }
        );
        assert_ne!(bound_of("agents"), bound_of("agent_grants"));
    }

    /// The daemon's lines say they come from the daemon, at this build's
    /// version.
    #[test]
    fn the_daemons_lines_name_the_daemon_and_this_build() {
        let origin = super::origin();
        assert_eq!(origin.service.get(), "noctua-daemon");
        assert_eq!(origin.version.get(), env!("CARGO_PKG_VERSION"));
    }
}
