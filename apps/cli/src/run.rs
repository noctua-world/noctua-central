//! One run of the CLI: a command line read, the daemon asked, and how it
//! ended rendered (`NOCTUA.md §20.2`).
//!
//! **In this order, and each step refuses before the next one starts**: the
//! command line is read before anything is asked ([`crate::args::read`]);
//! help on the exit codes, the verbs, the categories and the external
//! identifiers is answered without a daemon, from what this binary carries,
//! and so is help on the keybindings, from the install's own configuration
//! beside it; help
//! on everything shows the grammar and the verbs when no registry can be read,
//! beside the refusal and in its exit code; a verb that controls the daemon's
//! process is [`crate::control`]'s, which reads no registry; `mcp` is
//! [`crate::mcp`]'s, served on the streams the run was handed; `leader`
//! announces the graphical environment the run is in, where it names a
//! display, and dispatches `leader.tap`, reading no registry (`tapped`);
//! for anything
//! else the daemon is reached and proven ([`crate::client`]), its registry
//! read, the command found there and its arguments read against the schema it
//! lists and held to it, and only then is the command dispatched — so a
//! command line the CLI cannot read, a command the registry does not hold and
//! arguments the schema refuses each reach no kernel.
//!
//! **The CLI acts as the profile's person and confirms nothing** (`§11.1`):
//! a command that cannot be undone is refused by the kernel with
//! `NC-KERN-0006`, which ends the run in its own exit code, because what it
//! needs is a person in the Noctua window. `mcp` alone acts otherwise, as the
//! session of the agent it names, and confirms nothing either.
//!
//! **A refusal of a line that names `mcp` is said on standard error**, under
//! `--json` too (`renders_json`): standard output is what an MCP client
//! reads, and carries the protocol's messages alone.

use std::ffi::OsString;

use nc_catalog::{ErrorCode, Locale};
use nc_channel::found::Found;
use nc_schema::Schema;

use crate::args::{self, Asked, Read, Topic};
use crate::client::{self, Connection, Listed, Unasked};
use crate::exit::{self, Exit};
use crate::help;
use crate::render::{self, Env, Failure, Outcome};

/// Runs the command line `argv` — without the program's name — against the
/// daemon of `found`'s install, in the language `env` names, `mcp` served on
/// streams that end at once: what a suite drives.
#[must_use]
pub fn run(argv: &[OsString], found: &Found, env: &Env) -> Outcome {
    run_with(argv, found, env, crate::mcp::Streams::closed())
}

/// Runs `argv` as [`run`] does, `mcp` served on `streams`.
///
/// **The one run with streams**: `noctua`'s `main` hands it the process's own
/// standard input and output, and every other verb and command leaves them
/// unread.
#[must_use]
pub fn run_with(
    argv: &[OsString],
    found: &Found,
    env: &Env,
    streams: crate::mcp::Streams,
) -> Outcome {
    let locale = env.locale();
    let json = renders_json(argv);
    let words = match words_of(argv) {
        Ok(words) => words,
        Err(failure) => return render::failed(json, locale, &failure),
    };
    let line = match args::read(&words) {
        Ok(line) => line,
        Err(unread) => return render::failed(json, locale, &refused_by_the_cli(&unread)),
    };
    let ended = match line.asked {
        Asked::Help(Topic::ExitCodes) => Ok(render::shown(line.json, exit::table())),
        Asked::Help(Topic::Verbs) => Ok(render::shown(line.json, help::verbs())),
        Asked::Help(Topic::Categories) => Ok(render::shown(line.json, help::categories(locale))),
        Asked::Help(Topic::ExternalIdentifiers) => {
            Ok(render::shown(line.json, help::external_identifiers(locale)))
        }
        Asked::Help(Topic::Keybindings) => Ok(render::shown(
            line.json,
            help::keybindings(&nc_channel::keys::effective(found), locale),
        )),
        Asked::Help(Topic::Everything) => {
            on_a_runtime(found, line.json, env, Asked::Help(Topic::Everything))
                .or_else(|failure| Ok(unlisted(found, line.json, locale, &failure)))
        }
        // **Answered with no daemon**: the checkouts are found on disk, and
        // choosing one changes a name outside every profile.
        Asked::Checkouts(digest) => Ok(crate::checkouts::answered(
            found,
            line.json,
            env,
            digest.as_deref(),
        )),
        Asked::Mcp(agent) => Ok(crate::mcp::served(found, agent, env, streams)),
        asked => on_a_runtime(found, line.json, env, asked),
    };
    ended.unwrap_or_else(|failure| render::failed(line.json, locale, &failure))
}

/// Help on everything with no registry to read: the grammar and the verbs, which
/// need no daemon, on standard output, and the refusal, in its code, on standard error.
fn unlisted(found: &Found, json: bool, locale: Locale, failure: &Failure) -> Outcome {
    let refused = render::failed(json, locale, failure);
    if json {
        // `--json` writes one document, and a program reads the refusal.
        return refused;
    }
    Outcome {
        stdout: help::unlisted(&found.layout.cli),
        ..refused
    }
}

/// Whether the options before the command ask for `--json`, read before the
/// rest of the line is, so a refusal of the line is rendered as it asks.
fn asks_for_json(argv: &[OsString]) -> bool {
    argv.iter()
        .take_while(|word| word.to_str().is_some_and(|word| word.starts_with('-')))
        .any(|word| word == "--json")
}

/// Whether a refusal of `argv` before its line is read is rendered as one JSON
/// document: when its options ask for `--json`, unless it names `mcp`, whose
/// standard output is the protocol's.
pub(crate) fn renders_json(argv: &[OsString]) -> bool {
    asks_for_json(argv) && !names_mcp(argv)
}

/// Whether the first word of `argv` that is not an option is `mcp`.
fn names_mcp(argv: &[OsString]) -> bool {
    argv.iter()
        .find(|word| !word.to_str().is_some_and(|word| word.starts_with('-')))
        .is_some_and(|word| word == crate::args::MCP)
}

/// The command line as text, each word whole.
fn words_of(argv: &[OsString]) -> Result<Vec<String>, Failure> {
    argv.iter()
        .map(|word| {
            word.to_str().map(str::to_owned).ok_or_else(|| Failure {
                code: ErrorCode::CliCommandLineUnreadable,
                exit: Exit::Invalid,
                detail: format!(
                    "`{}` is not text this CLI reads: a command line is UTF-8",
                    render::escaped(&word.to_string_lossy())
                ),
            })
        })
        .collect()
}

/// A command line the CLI refused, as a failure.
fn refused_by_the_cli(unread: &args::Unread) -> Failure {
    Failure {
        code: unread.code(),
        exit: Exit::Invalid,
        detail: unread.detail().to_owned(),
    }
}

/// The failure a step that asked nothing, or read no answer, ends in.
fn unasked(unasked: &Unasked) -> Failure {
    Failure {
        code: unasked.code(),
        exit: client::exit_of(unasked),
        detail: unasked.detail(),
    }
}

/// What `asked` comes to, on a runtime of its own for the one connection it
/// makes.
fn on_a_runtime(found: &Found, json: bool, env: &Env, asked: Asked) -> Result<Outcome, Failure> {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_io()
        .enable_time()
        .build()
        .map_err(|error| unasked(&Unasked::Runtime(error)))?;
    runtime.block_on(answered(found, json, env, asked))
}

/// What `asked` comes to, over one connection to the daemon.
async fn answered(found: &Found, json: bool, env: &Env, asked: Asked) -> Result<Outcome, Failure> {
    // A verb that controls the daemon asks no registry, and starts a daemon
    // that is down, so it is answered before any connection is made.
    if let Asked::Control(verb) = asked {
        return match crate::control::controlled(found, verb).await? {
            crate::control::Done::Said(said) => Ok(render::shown(json, said)),
            crate::control::Done::Status(status) => Ok(render::answered(json, &status)),
        };
    }
    if let Asked::Leader { tap } = asked {
        return tapped(found, json, env, tap).await;
    }
    let cli = found.layout.cli.as_str();
    let mut connection = client::connect(found)
        .await
        .map_err(|refused| unasked(&refused))?;
    // **In the environment's language**: the daemon resolves every command's
    // texts, the catalog's as much as a plugin's, and help shows them as sent.
    let registry = connection
        .registry(env.locale())
        .await
        .map_err(|refused| unasked(&refused))?;
    match asked {
        Asked::Help(Topic::Command(name)) => {
            let (listed, schema) = registered(&registry, &name, cli)?;
            Ok(render::shown(json, help::command(cli, listed, &schema)))
        }
        Asked::Command { name, words } => {
            let (listed, schema) = registered(&registry, &name, cli)?;
            match args::arguments(&schema, &name, &words) {
                Err(unread) => Err(refused_by_the_cli(&unread)),
                Ok(Read::Help) => Ok(render::shown(json, help::command(cli, listed, &schema))),
                Ok(Read::Arguments(value)) => dispatched(&mut connection, &name, value, json).await,
            }
        }
        // Help on everything; a verb that controls the daemon was answered
        // above, before the connection, and the checkouts and `mcp` before
        // any.
        Asked::Help(_)
        | Asked::Control(_)
        | Asked::Checkouts(_)
        | Asked::Mcp(_)
        | Asked::Leader { .. } => Ok(render::shown(json, help::everything(cli, &registry))),
    }
}

/// `noctua leader`: the graphical environment `env` names announced to the
/// daemon of `found`'s install where it names a display, then the Leader
/// tapped (`nc_ipc::leader::TAP`) when `tap` says so, its answer rendered as
/// the command's is.
///
/// **In order, the first refusal the end**: the environment read — one the
/// protocol would refuse is refused before anything is sent, with exit 2, and
/// one that names no display, as on macOS, on Windows or at a console,
/// announces nothing; the daemon reached, never started, so a person's stop
/// stands and a stopped daemon ends the run in exit 9; the environment
/// announced; and the tap dispatched as the person, with the token of a
/// compositor's activation `env` was handed where it is one
/// (`nc_ipc::leader::tap_with`), a refusal of it ending the run as a
/// command's does. **`--announce` taps nothing**: it answers
/// `{"announced":true}` once the environment is announced, and
/// `{"announced":false}` with no daemon reached where it names no display.
async fn tapped(found: &Found, json: bool, env: &Env, tap: bool) -> Result<Outcome, Failure> {
    let environment = announced(env)?;
    if !tap && environment.is_none() {
        return Ok(render::answered(
            json,
            &nc_canon::Value::object([("announced", nc_canon::Value::Bool(false))]),
        ));
    }
    let mut connection = client::connect(found)
        .await
        .map_err(|refused| unasked(&refused))?;
    if let Some(environment) = environment {
        connection
            .display(environment)
            .await
            .map_err(|refused| unasked(&refused))?;
    }
    if !tap {
        return Ok(render::answered(
            json,
            &nc_canon::Value::object([("announced", nc_canon::Value::Bool(true))]),
        ));
    }
    dispatched(
        &mut connection,
        nc_ipc::leader::TAP,
        nc_ipc::leader::tap_with(env.activation()),
        json,
    )
    .await
}

/// The graphical environment `env` names, as the daemon is told of it: none
/// where it names no display.
///
/// **Read by the protocol's own rule** (`nc_ipc::Graphical::new`), so a
/// value the daemon would refuse is refused here, with nothing sent.
fn announced(env: &Env) -> Result<Option<nc_ipc::Graphical>, Failure> {
    let named = env.graphical();
    if !named
        .iter()
        .any(|(name, _)| nc_ipc::Graphical::DISPLAYS.contains(name))
    {
        return Ok(None);
    }
    nc_ipc::Graphical::new(named)
        .map(Some)
        .map_err(|refused| Failure {
            code: refused.code(),
            exit: Exit::Invalid,
            detail: format!(
                "the graphical environment this runs in is not one the daemon is told of, so \
             nothing was sent: {}",
                render::without_code(&refused.to_string(), refused.code())
            ),
        })
}

/// The entry `name` has in `registry`, and its schema compiled.
fn registered<'a>(
    registry: &'a [Listed],
    name: &str,
    cli: &str,
) -> Result<(&'a Listed, Schema), Failure> {
    let listed = registry
        .iter()
        .find(|listed| listed.name == name)
        .ok_or_else(|| Failure {
            code: ErrorCode::KernelUnknownCommand,
            exit: Exit::NotFound,
            detail: format!(
                "the daemon's registry holds no command `{name}`; `{cli} help` lists every one it \
                 holds"
            ),
        })?;
    let schema = Schema::compile(&listed.args_schema).map_err(|refused| {
        unasked(&Unasked::Unread(format!(
            "the registry lists `{name}` with an argument schema this build does not read: \
             {refused}"
        )))
    })?;
    Ok((listed, schema))
}

/// The command `name` run with `value`, and its answer rendered.
async fn dispatched(
    connection: &mut Connection,
    name: &str,
    value: nc_canon::Value,
    json: bool,
) -> Result<Outcome, Failure> {
    match connection
        .dispatch(name, value)
        .await
        .map_err(|refused| unasked(&refused))?
    {
        Ok(payload) => Ok(render::answered(json, &payload)),
        Err(refusal) => Err(Failure {
            code: refusal.code,
            exit: Exit::of_refusal(&refusal),
            detail: refusal.sentence,
        }),
    }
}

#[cfg(test)]
mod tests {
    use std::ffi::OsString;

    use nc_canon::Value;
    use nc_catalog::{ErrorCode, Locale};
    use nc_ipc::{Answer, Refusal, RefusalKind, Request, Token};
    use std::io::Write as _;

    use crate::exit::Exit;
    use crate::render::Env;
    use nc_ipc::testing::{Scratch, Script, Scripted, entry};

    fn argv(line: &[&str]) -> Vec<OsString> {
        line.iter().map(OsString::from).collect()
    }

    fn english() -> Env {
        Env::of(|_| None)
    }

    const VERIFY: &str = r#"{"type":"object","properties":{"from":{"type":"integer","minimum":0}},"additionalProperties":false}"#;

    /// The registry a scripted daemon lists: one catalog command, and one
    /// irreversible command of a plugin's taking a required note.
    fn registry() -> Answer {
        Answer::Registry(vec![
            entry("journal.verify", "Verify activity history", VERIFY),
            entry(
                "reference.irreversible.do",
                "Do something that cannot be undone",
                r#"{"type":"object","additionalProperties":false,
                    "properties":{"note":{"type":"string","maxLength":128,"x-entity":"Content"}},
                    "required":["note"]}"#,
            ),
        ])
    }

    /// An install whose daemon answers each connection as `connections` says,
    /// after its registry.
    fn serving(tag: &str, connections: Vec<Vec<Answer>>) -> (Scratch, Scripted) {
        let installed = Scratch::new(tag);
        let token = Token::fresh().expect("a token");
        installed.token(&token);
        let daemon = Scripted::serve(
            &installed,
            Script {
                token,
                welcome: installed.welcome(),
                connections: connections
                    .into_iter()
                    .map(|answers| std::iter::once(registry()).chain(answers).collect())
                    .collect(),
            },
        );
        (installed, daemon)
    }

    fn refusal(code: ErrorCode, kind: RefusalKind) -> Refusal {
        Refusal {
            code,
            kind,
            sentence: format!("refused as {}", kind.word()),
        }
    }

    /// The exit codes and the verbs are answered with no daemon to ask: no
    /// token, no listener, and still exit 0 with the table itself.
    #[test]
    fn help_on_the_exit_codes_and_the_verbs_needs_no_daemon() {
        let installed = Scratch::new("nod");
        let outcome = super::run(&argv(&["help", "exit-codes"]), &installed.found, &english());
        assert_eq!(outcome.exit, Exit::Success, "{outcome:?}");
        assert_eq!(outcome.stdout, crate::exit::table());
        let outcome = super::run(
            &argv(&["--json", "help", "exit-codes"]),
            &installed.found,
            &english(),
        );
        assert_eq!(
            outcome.stdout,
            format!(
                "{}\n",
                Value::object([("ok", Value::text(crate::exit::table()))]).to_canonical()
            )
        );
        let outcome = super::run(&argv(&["help", "help"]), &installed.found, &english());
        assert_eq!(outcome.stdout, crate::help::verbs());
    }

    /// Help on the catalog's registries is answered with no daemon to ask.
    ///
    /// The categories and the external identifiers, with no token and no
    /// listener: each in the environment's language, and the same in one
    /// canonical document under `--json`.
    #[test]
    fn help_on_the_registries_needs_no_daemon() {
        let installed = Scratch::new("reg");
        let portuguese = Env::of(|name| (name == "LANG").then(|| "pt_BR.UTF-8".to_owned()));
        for (env, locale) in [(english(), Locale::En), (portuguese, Locale::PtBR)] {
            for (topic, said, key) in [
                (
                    "categories",
                    crate::help::categories(locale),
                    "category.noctua.history.title",
                ),
                (
                    "external-identifiers",
                    crate::help::external_identifiers(locale),
                    "external-identifier.google-chrome.description",
                ),
            ] {
                let outcome = super::run(&argv(&["help", topic]), &installed.found, &env);
                assert_eq!(outcome.exit, Exit::Success, "{topic}: {outcome:?}");
                assert_eq!(outcome.stdout, said, "{topic}");
                assert_eq!(outcome.stderr, "", "{topic}");
                let shown = nc_catalog::message(key, locale).expect("the catalog's text");
                assert!(
                    outcome.stdout.contains(shown),
                    "{topic}, {locale:?}: {}",
                    outcome.stdout
                );
                let outcome = super::run(&argv(&["--json", "help", topic]), &installed.found, &env);
                assert_eq!(
                    outcome.stdout,
                    format!(
                        "{}\n",
                        Value::object([("ok", Value::text(said))]).to_canonical()
                    ),
                    "{topic}"
                );
            }
        }
    }

    /// `channel` installed beside `installed`, under its bases and namespace:
    /// its manifest where its binaries read it, so the reader counts it.
    fn installed_beside(installed: &Scratch, channel: nc_channel::Channel) {
        let install = nc_channel::Install {
            channel,
            ..installed.found.install.clone()
        };
        let names = nc_channel::layout(&install, "scratch");
        for directory in [&names.state, &names.install] {
            nc_platform::create_private_directory(directory).expect("a directory");
        }
        nc_platform::create_private(&names.manifest)
            .expect("a manifest")
            .write_all(install.to_canonical().as_bytes())
            .expect("written");
    }

    /// `text` as `installed`'s keybinding configuration, private as a writer
    /// leaves one.
    fn configured(installed: &Scratch, text: &str) {
        let layout = &installed.found.layout;
        for directory in [installed.path("c"), layout.config.clone()] {
            nc_platform::create_private_directory(&directory).expect("a directory");
        }
        nc_platform::create_private(&layout.keybindings)
            .expect("a configuration")
            .write_all(text.as_bytes())
            .expect("written");
    }

    /// Help on the keybindings is answered with no daemon to ask.
    ///
    /// No token, no listener: exit 0 and the keys in force, in the environment's
    /// language, and the same in one canonical document under `--json`.
    #[test]
    fn help_on_the_keybindings_needs_no_daemon() {
        let installed = Scratch::new("keys");
        let portuguese = Env::of(|name| (name == "LANG").then(|| "pt_BR.UTF-8".to_owned()));
        for (env, locale) in [(english(), Locale::En), (portuguese, Locale::PtBR)] {
            let said =
                crate::help::keybindings(&nc_channel::keys::effective(&installed.found), locale);
            let outcome = super::run(&argv(&["help", "keybindings"]), &installed.found, &env);
            assert_eq!(outcome.exit, Exit::Success, "{outcome:?}");
            assert_eq!(outcome.stdout, said);
            assert_eq!(outcome.stderr, "");
            assert!(
                outcome.stdout.contains("Ctrl+Alt+Space"),
                "{}",
                outcome.stdout
            );
            let outcome = super::run(
                &argv(&["--json", "help", "keybindings"]),
                &installed.found,
                &env,
            );
            assert_eq!(
                outcome.stdout,
                format!(
                    "{}\n",
                    Value::object([("ok", Value::text(said))]).to_canonical()
                )
            );
        }
    }

    /// Help on the keybindings says why a configuration was refused — each
    /// rule by its code and its message — and shows the defaults that stand.
    ///
    /// Staging configured with production's Leader, beside an installed
    /// production, and with one key bound to two commands: both parts are
    /// refused, the run still ends in 0, and the Leader shown is staging's own.
    #[test]
    fn help_on_the_keybindings_says_why_a_configuration_was_refused_and_shows_the_defaults() {
        let installed = Scratch::new("kref");
        installed_beside(&installed, nc_channel::Channel::Production);
        configured(
            &installed,
            r#"{"bindings":{"kernel.redo":["Leader+KeyZ"],"kernel.undo":["Leader+KeyZ"]},"format":1,"leader":"Alt+Space"}"#,
        );
        let portuguese = Env::of(|name| (name == "LANG").then(|| "pt_BR.UTF-8".to_owned()));
        for (env, locale) in [(english(), Locale::En), (portuguese, Locale::PtBR)] {
            let outcome = super::run(&argv(&["help", "keybindings"]), &installed.found, &env);
            assert_eq!(outcome.exit, Exit::Success, "{outcome:?}");
            let shown = &outcome.stdout;
            for code in [
                ErrorCode::ChannelLeaderOfAnotherChannel,
                ErrorCode::ChannelKeyBoundTwice,
            ] {
                let message = nc_catalog::message(code.message_key(), locale).expect("a message");
                assert!(
                    shown.contains(&format!("  {}: {message}\n", code.code())),
                    "{}: {shown}",
                    code.code()
                );
            }
            for said in [
                "no two channels share a Leader",
                "it meets production's",
                "the channel's default Leader and chord modifier stand",
                "`kernel.undo` and `kernel.redo` are both bound to `Leader+KeyZ`",
                "the catalog's bindings stand",
                "The Leader, the channel's default,",
                "  Linux    Ctrl+Alt+Space",
                "  macOS    Control+Option+Space",
                "Bindings, the catalog's:\n  Leader ",
            ] {
                assert!(shown.contains(said), "{said}: {shown}");
            }
        }
    }

    /// The development checkout `digest` installed at `at` beside `installed`,
    /// under its bases and namespace, with `noctua-dev` pointed at its CLI.
    fn checkout_beside(installed: &Scratch, digest: &str, at: i64) -> crate::install::Installed {
        let stand_in = installed.path("noctua");
        let plan = crate::install::Plan {
            install: nc_channel::Install {
                channel: nc_channel::Channel::Development(
                    nc_channel::Checkout::parse(digest).expect("a digest"),
                ),
                ..installed.found.install.clone()
            },
            cli: &stand_in,
            daemon: &stand_in,
            desktop: &stand_in,
            world: "{}",
            plugins: Vec::new(),
            restorer: false,
            chosen: Some(crate::install::Chosen {
                bin: installed.path("bin"),
                directory: installed.path(&format!("checkout-{digest}")),
                installed: at,
            }),
        };
        crate::install::install_with(&plan, |_: &std::path::Path, _: &std::path::Path| Ok(()))
            .expect("installed")
    }

    /// The checkouts are listed, and one chosen, with no daemon to ask.
    ///
    /// No token, no listener: the development checkouts installed beside the
    /// install are one document with `--json` and with no terminal, the one
    /// installed last the one `noctua-dev` reaches, and one chosen by its digest
    /// is what `noctua-dev` reaches next, its CLI's path printed.
    #[test]
    fn the_checkouts_are_listed_and_chosen_with_no_daemon() {
        let installed = Scratch::new("cko");
        let older = checkout_beside(&installed, "0000000a", 1_000);
        let newest = checkout_beside(&installed, "0000000b", 2_000);
        let link = newest.link.clone().expect("pointed");
        let found = &installed.found;
        let listed = nc_channel::checkouts::listed(&found.install, &found.user).expect("listed");
        assert_eq!(
            listed
                .iter()
                .map(|one| one.checkout.to_string())
                .collect::<Vec<_>>(),
            ["0000000a", "0000000b"]
        );
        let listing = crate::checkouts::listing(
            &listed,
            Some(&link),
            nc_channel::Checkout::parse("0000000b").ok(),
        );
        for (line, document) in [
            (
                &["--json", "checkouts"][..],
                Value::object([("ok", listing.clone())]),
            ),
            (&["checkouts"], listing),
        ] {
            let outcome = super::run(&argv(line), found, &english());
            assert_eq!(outcome.exit, Exit::Success, "{line:?}: {outcome:?}");
            assert_eq!(
                nc_canon::parse(outcome.stdout.trim_end()).ok(),
                Some(document),
                "{line:?}: {outcome:?}"
            );
        }
        let chose = super::run(&argv(&["checkouts", "0000000a"]), found, &english());
        assert_eq!(chose.exit, Exit::Success, "{chose:?}");
        assert_eq!(chose.stdout, format!("{}\n", older.cli.display()));
        assert_eq!(
            crate::chosen::pointed(&link, nc_platform::REACH, &found.user),
            Ok(Some(older.cli.clone()))
        );
    }

    /// Help on everything with no registry to read still shows the grammar
    /// and the verbs, and ends in the refusal's own code.
    ///
    /// Nothing listening is 9 and a handshake proving nobody 10, as a command
    /// would end; under `--json` the one document is the refusal. A person
    /// whose daemon is down reads the grammar this way, the way a verb that
    /// starts the daemon will be found.
    #[test]
    fn help_with_no_daemon_shows_the_grammar_and_the_verbs() {
        let installed = Scratch::new("hnd");
        installed.token(&Token::fresh().expect("a token"));
        let grammar = crate::help::unlisted(&installed.found.layout.cli);
        let unreachable = ErrorCode::IpcUnreachable.code();
        for line in [&[][..], &["help"], &["--help"]] {
            let outcome = super::run(&argv(line), &installed.found, &english());
            assert_eq!(outcome.exit, Exit::Unreachable, "{line:?}: {outcome:?}");
            assert_eq!(outcome.stdout, grammar, "{line:?}");
            assert!(
                outcome.stderr.starts_with(&format!("error[{unreachable}]")),
                "{line:?}: {}",
                outcome.stderr
            );
        }
        let outcome = super::run(&argv(&["--json", "help"]), &installed.found, &english());
        assert_eq!(outcome.exit, Exit::Unreachable, "{outcome:?}");
        let document = nc_canon::parse(outcome.stdout.trim_end()).expect("one document");
        assert_eq!(document.to_canonical(), outcome.stdout.trim_end());
        assert!(
            outcome.stdout.starts_with("{\"error\":"),
            "{}",
            outcome.stdout
        );
        assert_eq!(outcome.stderr, "");
        let daemon = Scripted::serve(
            &installed,
            Script {
                token: Token::fresh().expect("another token"),
                welcome: installed.welcome(),
                connections: vec![Vec::new()],
            },
        );
        let outcome = super::run(&argv(&["help"]), &installed.found, &english());
        assert_eq!(outcome.exit, Exit::Refused, "{outcome:?}");
        assert_eq!(outcome.stdout, grammar);
        assert!(!outcome.stderr.is_empty(), "{outcome:?}");
        assert_eq!(daemon.heard(), [] as [Request; 0]);
    }

    /// A command line the CLI cannot read is refused before anything is
    /// asked — no daemon is needed to refuse it — with exit 2.
    #[test]
    fn a_command_line_the_cli_cannot_read_reaches_no_daemon() {
        let installed = Scratch::new("bad");
        for line in [
            &["begin"][..],
            &["stop", "now"],
            &["--verbose"],
            &["--json", "Journal.Verify"],
        ] {
            let outcome = super::run(&argv(line), &installed.found, &english());
            assert_eq!(outcome.exit, Exit::Invalid, "{line:?}: {outcome:?}");
            let written = format!("{}{}", outcome.stdout, outcome.stderr);
            let code = ErrorCode::CliCommandLineUnreadable.code();
            assert!(written.contains(code), "{written}");
        }
        // `--json` after the command's name is the command's own flag, never
        // the CLI's option, so the refusal is written for a person.
        let outcome = super::run(
            &argv(&["Journal.Verify", "--json"]),
            &installed.found,
            &english(),
        );
        assert_eq!(outcome.exit, Exit::Invalid, "{outcome:?}");
        assert_eq!(outcome.stdout, "", "{outcome:?}");
        let code = ErrorCode::CliCommandLineUnreadable.code();
        assert!(
            outcome.stderr.starts_with(&format!("error[{code}]")),
            "{}",
            outcome.stderr
        );
    }

    /// The registry in English, as a client asks for it.
    const IN_ENGLISH: Request = Request::Registry {
        locale: nc_catalog::Locale::En,
    };

    /// Help lists every command the registry holds by its name, display name
    /// and line, and help on one shows the arguments its schema declares.
    #[test]
    fn help_reads_the_registry() {
        let (installed, daemon) = serving("hlp", vec![Vec::new(), Vec::new(), Vec::new()]);
        let everything = super::run(&argv(&["help"]), &installed.found, &english());
        assert_eq!(everything.exit, Exit::Success, "{everything:?}");
        for said in [
            "journal.verify",
            "Verify activity history",
            "reference.irreversible.do",
        ] {
            assert!(everything.stdout.contains(said), "{}", everything.stdout);
        }
        let one = super::run(
            &argv(&["help", "journal.verify"]),
            &installed.found,
            &english(),
        );
        assert!(
            one.stdout.contains("--from <whole number, at least 0>"),
            "{}",
            one.stdout
        );
        let flag = super::run(
            &argv(&["journal.verify", "--help"]),
            &installed.found,
            &english(),
        );
        assert_eq!(flag.stdout, one.stdout);
        assert_eq!(
            daemon.heard(),
            [IN_ENGLISH, IN_ENGLISH, IN_ENGLISH],
            "help dispatched something"
        );
    }

    /// The registry is asked in the environment's language, so the daemon
    /// answers every command's texts in it.
    #[test]
    fn the_registry_is_asked_in_the_environments_language() {
        let (installed, daemon) = serving("lng", vec![Vec::new(), Vec::new()]);
        for (variable, value) in [("LANG", "pt_BR.UTF-8"), ("LC_ALL", "en_US.UTF-8")] {
            let env = Env::of(|asked| (asked == variable).then(|| value.into()));
            let outcome = super::run(&argv(&["help"]), &installed.found, &env);
            assert_eq!(outcome.exit, Exit::Success, "{outcome:?}");
        }
        assert_eq!(
            daemon.heard(),
            [
                Request::Registry {
                    locale: nc_catalog::Locale::PtBR
                },
                IN_ENGLISH
            ]
        );
    }

    /// A command is run with the arguments its flags give, and its answer is
    /// shown — as one canonical document under `--json`.
    #[test]
    fn a_command_runs_with_the_arguments_its_flags_give() {
        let (installed, daemon) = serving(
            "run",
            vec![
                vec![Answer::Result(Value::text("intact"))],
                vec![Answer::Result(Value::Integer(3))],
            ],
        );
        let outcome = super::run(
            &argv(&["journal.verify", "--from=7"]),
            &installed.found,
            &english(),
        );
        assert_eq!(outcome.exit, Exit::Success, "{outcome:?}");
        assert_eq!(outcome.stdout, "\"intact\"\n");
        let outcome = super::run(
            &argv(&["--json", "journal.verify", "--", r#"{"from":0}"#]),
            &installed.found,
            &english(),
        );
        assert_eq!(outcome.stdout, "{\"ok\":3}\n");
        let heard = daemon.heard();
        assert_eq!(
            heard,
            [
                IN_ENGLISH,
                Request::Dispatch {
                    command: "journal.verify".to_owned(),
                    args: Value::object([("from", Value::Integer(7))])
                },
                IN_ENGLISH,
                Request::Dispatch {
                    command: "journal.verify".to_owned(),
                    args: Value::object([("from", Value::Integer(0))])
                },
            ]
        );
    }

    /// Each refusal the kernel answers with ends the run in its row of the table.
    ///
    /// A command that cannot be undone ends it in exit 4, with `NC-KERN-0006`:
    /// the code saying a person must confirm it in the Noctua window, shown in
    /// the environment's language.
    #[test]
    fn each_refusal_ends_the_run_in_its_row_and_a_confirmation_in_four() {
        let rows = [
            (
                refusal(ErrorCode::PolicyDenied, RefusalKind::Denied),
                Exit::Denied,
            ),
            (
                refusal(ErrorCode::KernelUnconfirmed, RefusalKind::Denied),
                Exit::NeedsTheInterface,
            ),
            (
                refusal(ErrorCode::KernelUnknownCommand, RefusalKind::NotFound),
                Exit::NotFound,
            ),
            (
                refusal(ErrorCode::ValidationArgumentsInvalid, RefusalKind::Invalid),
                Exit::Invalid,
            ),
            (
                refusal(ErrorCode::KernelUndoConflict, RefusalKind::Conflict),
                Exit::Conflict,
            ),
            (
                refusal(ErrorCode::KernelDeadline, RefusalKind::Unavailable),
                Exit::Unavailable,
            ),
            (
                refusal(ErrorCode::PluginTrapped, RefusalKind::Internal),
                Exit::Internal,
            ),
        ];
        let (installed, daemon) = serving(
            "kinds",
            rows.iter()
                .map(|(refusal, _)| vec![Answer::Refused(refusal.clone())])
                .chain([vec![Answer::Stopping]])
                .collect(),
        );
        let portuguese = Env::of(|name| (name == "LANG").then(|| "pt_BR.UTF-8".to_owned()));
        for (refusal, exit) in &rows {
            let outcome = super::run(
                &argv(&["reference.irreversible.do", "--note", "n1"]),
                &installed.found,
                &portuguese,
            );
            assert_eq!(outcome.exit, *exit, "{refusal:?}: {outcome:?}");
            assert!(
                outcome
                    .stderr
                    .starts_with(&format!("error[{}]", refusal.code.code())),
                "{}",
                outcome.stderr
            );
            assert!(
                outcome.stderr.contains(&refusal.sentence),
                "{}",
                outcome.stderr
            );
        }
        let unconfirmed = super::run(
            &argv(&["reference.irreversible.do", "--note", "n1"]),
            &installed.found,
            &portuguese,
        );
        assert_eq!(
            unconfirmed.exit,
            Exit::Internal,
            "an answer of another kind: {unconfirmed:?}"
        );
        assert!(
            unconfirmed
                .stderr
                .contains(ErrorCode::CliAnswerUnreadable.code()),
            "{}",
            unconfirmed.stderr
        );
        let heard = daemon.heard();
        assert_eq!(heard.len(), 2 * (rows.len() + 1));
        let message =
            nc_catalog::message("error.kernel.unconfirmed", Locale::PtBR).expect("a message");
        assert!(message.contains("janela do Noctua"), "{message}");
    }

    /// Arguments the schema refuses, and a command the registry does not hold,
    /// are refused before a dispatch is sent: exit 2 and exit 5.
    #[test]
    fn what_the_registry_and_the_schema_refuse_is_never_dispatched() {
        let (installed, daemon) = serving("pre", vec![Vec::new(), Vec::new(), Vec::new()]);
        let outcome = super::run(
            &argv(&["journal.verify", "--from", "-1"]),
            &installed.found,
            &english(),
        );
        assert_eq!(outcome.exit, Exit::Invalid, "{outcome:?}");
        let code = ErrorCode::ValidationArgumentsInvalid.code();
        assert!(outcome.stderr.contains(code), "{}", outcome.stderr);
        let outcome = super::run(
            &argv(&["reference.irreversible.do"]),
            &installed.found,
            &english(),
        );
        assert_eq!(
            outcome.exit,
            Exit::Invalid,
            "a required argument left out: {outcome:?}"
        );
        let outcome = super::run(
            &argv(&["--json", "nowhere.to.go"]),
            &installed.found,
            &english(),
        );
        assert_eq!(outcome.exit, Exit::NotFound, "{outcome:?}");
        assert!(
            outcome
                .stdout
                .contains(ErrorCode::KernelUnknownCommand.code()),
            "{}",
            outcome.stdout
        );
        assert_eq!(outcome.stderr, "");
        assert!(
            daemon.heard().iter().all(|request| *request == IN_ENGLISH),
            "something refused before it was sent was dispatched"
        );
    }

    /// Nothing listening ends the run in exit 9, and a daemon that cannot
    /// prove it holds the token in exit 10.
    #[test]
    fn nothing_listening_is_nine_and_a_refused_handshake_ten() {
        let installed = Scratch::new("dwn");
        installed.token(&Token::fresh().expect("a token"));
        let outcome = super::run(&argv(&["journal.verify"]), &installed.found, &english());
        assert_eq!(outcome.exit, Exit::Unreachable, "{outcome:?}");
        let code = ErrorCode::IpcUnreachable.code();
        assert!(outcome.stderr.contains(code), "{}", outcome.stderr);
        let daemon = Scripted::serve(
            &installed,
            Script {
                token: Token::fresh().expect("another token"),
                welcome: installed.welcome(),
                connections: vec![Vec::new()],
            },
        );
        let outcome = super::run(&argv(&["journal.verify"]), &installed.found, &english());
        assert_eq!(outcome.exit, Exit::Refused, "{outcome:?}");
        assert_eq!(daemon.heard(), [] as [Request; 0]);
    }

    /// `leader` announces the graphical environment it runs in, where it
    /// names a display, then taps the Leader, asking no registry.
    ///
    /// **In the order a compositor's binding needs**: an environment naming
    /// an X display, a Wayland display and its runtime directory — and an
    /// authority file set to nothing, which names none — is announced as
    /// those three, then `leader.tap` is dispatched with the token of its
    /// activation the compositor handed it, its answer one document under
    /// `--json`; a token that is not one is dropped and the tap still made,
    /// with no argument; an environment naming no display, as on macOS, on
    /// Windows or at a console, announces nothing and still taps; a tap the
    /// kernel denies ends in exit 3. One naming a display
    /// beside a path the protocol refuses is refused with exit 2 before any
    /// daemon is reached, and a daemon that does not answer ends the run in
    /// 9.
    #[test]
    fn leader_announces_the_environment_it_runs_in_then_taps() {
        let installed = Scratch::new("ldr");
        let token = Token::fresh().expect("a token");
        installed.token(&token);
        let tapped = Value::object([("shell", Value::object([("footer", Value::Bool(true))]))]);
        let daemon = Scripted::serve(
            &installed,
            Script {
                token,
                welcome: installed.welcome(),
                connections: vec![
                    vec![Answer::Displayed, Answer::Result(tapped.clone())],
                    vec![Answer::Result(tapped.clone())],
                    vec![Answer::Result(tapped.clone())],
                    vec![Answer::Refused(refusal(
                        ErrorCode::PolicyDenied,
                        RefusalKind::Denied,
                    ))],
                ],
            },
        );
        let wayland = Env::of(|name| {
            match name {
                "DISPLAY" => Some(":0"),
                "WAYLAND_DISPLAY" => Some("wayland-1"),
                "XDG_RUNTIME_DIR" => Some("/run/user/1000"),
                "XAUTHORITY" => Some(""),
                "XDG_ACTIVATION_TOKEN" => Some("dGVzdA0123"),
                _ => None,
            }
            .map(str::to_owned)
        });
        let outcome = super::run(&argv(&["--json", "leader"]), &installed.found, &wayland);
        assert_eq!(outcome.exit, Exit::Success, "{outcome:?}");
        assert_eq!(
            outcome.stdout,
            format!("{}\n", Value::object([("ok", tapped)]).to_canonical())
        );
        let not_one = Env::of(|name| (name == "XDG_ACTIVATION_TOKEN").then(|| "a b".to_owned()));
        let outcome = super::run(&argv(&["leader"]), &installed.found, &not_one);
        assert_eq!(outcome.exit, Exit::Success, "{outcome:?}");
        let outcome = super::run(&argv(&["leader"]), &installed.found, &english());
        assert_eq!(outcome.exit, Exit::Success, "{outcome:?}");
        let outcome = super::run(&argv(&["leader"]), &installed.found, &english());
        assert_eq!(outcome.exit, Exit::Denied, "{outcome:?}");
        let tap = || Request::Dispatch {
            command: "leader.tap".to_owned(),
            args: Value::object(Vec::<(&str, Value)>::new()),
        };
        let announced = nc_ipc::Graphical::new([
            ("DISPLAY", ":0"),
            ("WAYLAND_DISPLAY", "wayland-1"),
            ("XDG_RUNTIME_DIR", "/run/user/1000"),
        ])
        .expect("an environment");
        let handed = Request::Dispatch {
            command: "leader.tap".to_owned(),
            args: Value::object([("activation", Value::text("dGVzdA0123"))]),
        };
        assert_eq!(
            daemon.heard(),
            [Request::Display(announced), handed, tap(), tap(), tap()]
        );
        let unreadable = Env::of(|name| {
            match name {
                "DISPLAY" => Some(":0"),
                "XAUTHORITY" => Some("relative/.Xauthority"),
                _ => None,
            }
            .map(str::to_owned)
        });
        let nobody = Scratch::new("ldrn");
        nobody.token(&Token::fresh().expect("a token"));
        let outcome = super::run(&argv(&["leader"]), &nobody.found, &unreadable);
        assert_eq!(outcome.exit, Exit::Invalid, "{outcome:?}");
        assert!(
            outcome.stderr.contains(ErrorCode::IpcMalformed.code())
                && outcome.stderr.contains("nothing was sent"),
            "{}",
            outcome.stderr
        );
        let outcome = super::run(&argv(&["leader"]), &nobody.found, &wayland);
        assert_eq!(outcome.exit, Exit::Unreachable, "{outcome:?}");
    }

    /// `leader --announce` announces the graphical environment it runs in
    /// and taps nothing.
    ///
    /// **What the unit a graphical session starts runs**: an environment
    /// naming a Wayland display is announced, and nothing is dispatched, the
    /// answer `{"announced":true}`; one naming no display reaches no daemon
    /// and answers `{"announced":false}`, ending well, so a session that
    /// comes up with nothing to tell shows no failure.
    #[test]
    fn leader_announce_tells_the_environment_and_taps_nothing() {
        let installed = Scratch::new("ldra");
        let token = Token::fresh().expect("a token");
        installed.token(&token);
        let daemon = Scripted::serve(
            &installed,
            Script {
                token,
                welcome: installed.welcome(),
                connections: vec![vec![Answer::Displayed]],
            },
        );
        let wayland = Env::of(|name| {
            match name {
                "WAYLAND_DISPLAY" => Some("wayland-1"),
                "XDG_RUNTIME_DIR" => Some("/run/user/1000"),
                _ => None,
            }
            .map(str::to_owned)
        });
        let announced = |was: bool| {
            format!(
                "{}\n",
                Value::object([("ok", Value::object([("announced", Value::Bool(was))]))])
                    .to_canonical()
            )
        };
        let outcome = super::run(
            &argv(&["--json", "leader", "--announce"]),
            &installed.found,
            &wayland,
        );
        assert_eq!(outcome.exit, Exit::Success, "{outcome:?}");
        assert_eq!(outcome.stdout, announced(true));
        let outcome = super::run(
            &argv(&["--json", "leader", "--announce"]),
            &installed.found,
            &english(),
        );
        assert_eq!(outcome.exit, Exit::Success, "{outcome:?}");
        assert_eq!(outcome.stdout, announced(false));
        assert_eq!(
            daemon.heard(),
            [Request::Display(
                nc_ipc::Graphical::new([
                    ("WAYLAND_DISPLAY", "wayland-1"),
                    ("XDG_RUNTIME_DIR", "/run/user/1000"),
                ])
                .expect("an environment")
            )]
        );
    }

    /// A refused line that names `mcp` is said on standard error, whatever
    /// its options ask.
    ///
    /// **Standard output is the protocol's**: `--json` before `mcp`, with an
    /// agent, with none and with a word after it, and `mcp` alone, each end in
    /// exit 2 with the CLI's code on standard error and nothing on standard
    /// output, with no install as with one; a line that names no `mcp` is
    /// still one document there under `--json`.
    #[test]
    fn a_refused_mcp_line_is_said_on_standard_error_whatever_its_options_ask() {
        let installed = Scratch::new("mcpl");
        let flake = nc_ids::MachineFlake::from_value(3).expect("a flake");
        let agent = nc_ids::Minter::new(flake, nc_ids::SystemClock)
            .mint()
            .expect("minted")
            .to_crockford();
        let code = ErrorCode::CliCommandLineUnreadable.code();
        for line in [
            &["--json", "mcp"][..],
            &["--json", "mcp", &agent],
            &["--json", "mcp", "extra"],
            &["--json", "mcp", &agent, "extra"],
            &["mcp"],
        ] {
            let outcome = super::run(&argv(line), &installed.found, &english());
            assert_eq!(outcome.exit, Exit::Invalid, "{line:?}: {outcome:?}");
            assert_eq!(outcome.stdout, "", "{line:?}");
            assert!(
                outcome.stderr.starts_with(&format!("error[{code}]")),
                "{line:?}: {}",
                outcome.stderr
            );
        }
        let missing = nc_channel::found::beside(&installed.path("absent").join("noctua"))
            .expect_err("nothing is there");
        let outcome = crate::unfound(&argv(&["--json", "mcp", &agent]), &missing, &english());
        assert_eq!(outcome.exit, Exit::NoInstall, "{outcome:?}");
        assert_eq!(outcome.stdout, "", "{outcome:?}");
        let outcome = super::run(
            &argv(&["--json", "Journal.Verify"]),
            &installed.found,
            &english(),
        );
        assert!(
            outcome.stdout.starts_with("{\"error\":"),
            "{}",
            outcome.stdout
        );
    }

    /// A run handed no streams serves a session that ends at once.
    ///
    /// **`run` is `run_with` on streams that end at once**: `mcp` with an
    /// agent's identifier ends in 0, nothing said on either stream, and asks
    /// nothing of a daemon that is not there.
    #[test]
    fn a_run_handed_no_streams_serves_a_session_that_ends_at_once() {
        let installed = Scratch::new("mcpr");
        installed.token(&Token::fresh().expect("a token"));
        let flake = nc_ids::MachineFlake::from_value(2).expect("a flake");
        let agent = nc_ids::Minter::new(flake, nc_ids::SystemClock)
            .mint()
            .expect("minted")
            .to_crockford();
        let outcome = super::run(&argv(&["mcp", &agent]), &installed.found, &english());
        assert_eq!(
            outcome,
            crate::render::Outcome {
                exit: Exit::Success,
                stdout: String::new(),
                stderr: String::new()
            }
        );
    }

    /// No install beside the executable ends the run in exit 12 with the
    /// manifest's code, rendered as the command line asks.
    #[test]
    fn no_install_is_twelve_with_the_manifests_code() {
        let installed = Scratch::new("nin");
        let missing = nc_channel::found::beside(&installed.path("absent").join("noctua"))
            .expect_err("nothing is there");
        let outcome = crate::unfound(&argv(&["journal.verify"]), &missing, &english());
        assert_eq!(outcome.exit, Exit::NoInstall);
        assert_eq!(outcome.code(), 12);
        assert!(
            outcome
                .stderr
                .starts_with(&format!("error[{}]", missing.code().code()))
        );
        // `--json` after the command's name is the command's, not the CLI's.
        let outcome = crate::unfound(&argv(&["journal.verify", "--json"]), &missing, &english());
        assert_eq!(outcome.stdout, "", "{outcome:?}");
        assert!(
            outcome
                .stderr
                .starts_with(&format!("error[{}]", missing.code().code())),
            "{}",
            outcome.stderr
        );
        let outcome = crate::unfound(&argv(&["--json", "help"]), &missing, &english());
        let document = nc_canon::parse(outcome.stdout.trim_end()).expect("one document");
        assert_eq!(
            document.to_canonical(),
            outcome.stdout.trim_end(),
            "not the canonical text"
        );
        assert_eq!(outcome.stderr, "");
        assert!(outcome.stdout.contains("\"exit\":12"), "{}", outcome.stdout);
    }
}
