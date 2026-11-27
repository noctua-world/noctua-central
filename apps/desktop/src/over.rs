//! What stands over the interface: the confirmation of a call the daemon
//! holds for the person (`NOCTUA.md §11.1`, §12.1), and the daemon alert line
//! (§12.17) — the design system's `Dialog`, as an alert, and its `MessageBar`
//! in its line form.
//!
//! **A held call is drawn as the question it is** ([`Pending`], [`view`]):
//! the command by its display name, the command's name and its arguments as
//! the kernel holds them, who asks — an agent, by its identifier, or the
//! person's own call from outside this window — and, for a command declared
//! irreversible, the mark that says so in words beside a glyph. A held switch
//! of MCP to on is drawn the same way, without that mark, since undo takes it
//! back. Declining is where the keyboard starts, and Escape declines: both
//! are the design system's (`dialog.js`).
//!
//! **Only an attached window asks it.** A window the daemon did not start
//! holds no secret, attaches nothing and can answer nothing
//! ([`crate::client::Standing`]), so it draws no question it could not take
//! the answer to. One call is asked at a time, the oldest held first.
//!
//! **The answer is the person's own press, and nothing else gives it.** The
//! page says an answer only for a press the engine reports as the person's
//! own on the dialog's own control, or its own Escape
//! ([`crate::page::SCRIPT`]); the window takes it only for the serial of the
//! question it is drawing, once ([`answered`]); and what it sends is a
//! confirm or a decline on its attached connection — no command, so no
//! binding, list, control, plugin's surface or dispatched command reaches it
//! ([`crate::host`]).
//!
//! **The alert line is the client's, drawn here** ([`line()`]): what
//! `nc_ipc::alert` decided at this moment — what it says, what it offers, and
//! the deadline its countdown ends at, an absolute time the design system's
//! line counts down to and acts on nothing. The window keeps the timer and
//! runs what the line decides ([`crate::host`]).
//!
//! **Decided here, where `NOCTUA.md` is silent**: the texts of both — the
//! dialog's two answers, its mark and who asks, and the line's two sentences,
//! its two offers and its countdown — are this module's own table ([`Text`]),
//! in both locales, until the interface's text registry exists in the
//! catalog, when each row moves there; and what the next
//! undo takes back is said on the info line as the step's label, and the
//! agent whose call kept it where one did ([`step_said`]).

use dioxus::prelude::*;
use nc_canon::Value;
use nc_catalog::Locale;
use nc_ipc::alert::{Line, Offer, Said};
use noctua_design::{Dialog, DialogSize, MessageBar, MessageBarPresentation};

/// The region's id in the document, which a draw brings it by.
pub const ID: &str = "noctua-over";

/// What a dialog asking for a confirmation is named before its call's
/// serial, so the page reads which call an answer is for off the dialog
/// itself.
pub const ASKS: &str = "confirm-";

/// A text of this module's own, until the interface's text registry holds
/// it: each row moves to the catalog then.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Text {
    /// The dialog's control that confirms.
    Confirm,
    /// The dialog's control that declines.
    Decline,
    /// The mark of a call that cannot be taken back.
    Irreversible,
    /// Who asks, an agent: its identifier follows.
    AskedByAgent,
    /// Who asks, the person's own call from outside this window.
    AskedByPerson,
    /// The line: the local server is not running.
    NotRunning,
    /// The line: the local server is stopped.
    Stopped,
    /// The line's offer: restore now.
    RestoreNow,
    /// The line's offer: start.
    Start,
    /// The line's countdown, in the design system's two forms.
    Countdown,
    /// What the next undo takes back: the step's label follows.
    UndoTakesBack,
    /// The step was kept by an agent: its identifier follows.
    KeptByAgent,
    /// There is no step to undo.
    NothingToUndo,
}

impl Text {
    /// Every text, in the order declared.
    pub const ALL: [Self; 13] = [
        Self::Confirm,
        Self::Decline,
        Self::Irreversible,
        Self::AskedByAgent,
        Self::AskedByPerson,
        Self::NotRunning,
        Self::Stopped,
        Self::RestoreNow,
        Self::Start,
        Self::Countdown,
        Self::UndoTakesBack,
        Self::KeptByAgent,
        Self::NothingToUndo,
    ];

    /// The text in `locale`.
    #[must_use]
    pub fn said(self, locale: Locale) -> String {
        let (english, portuguese) = match self {
            Self::Confirm => ("Confirm", "Confirmar"),
            Self::Decline => ("Decline", "Recusar"),
            Self::Irreversible => ("This cannot be undone", "Isto não pode ser desfeito"),
            Self::AskedByAgent => ("Asked by the agent", "Pedido pelo agente"),
            Self::AskedByPerson => (
                "Asked by you, from outside this window",
                "Pedido por você, de fora desta janela",
            ),
            Self::NotRunning => (
                "The local server is not running",
                "O servidor local não está em execução",
            ),
            Self::Stopped => (
                "The local server is stopped",
                "O servidor local está parado",
            ),
            Self::RestoreNow => ("Restore now", "Restaurar agora"),
            Self::Start => ("Start", "Iniciar"),
            Self::Countdown => (
                "one:Restoring in {count} second|other:Restoring in {count} seconds",
                "one:Restaurando em {count} segundo|other:Restaurando em {count} segundos",
            ),
            Self::UndoTakesBack => ("Undo takes back", "Desfazer reverte"),
            Self::KeptByAgent => ("made by the agent", "feito pelo agente"),
            Self::NothingToUndo => ("There is nothing to undo", "Não há nada para desfazer"),
        };
        match locale {
            Locale::En => english.to_owned(),
            Locale::PtBR => portuguese.to_owned(),
        }
    }
}

/// A call the kernel holds for the person's confirmation, as
/// `confirmations.read` answers it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pending {
    /// The serial it is held as, which an answer names.
    pub serial: u64,
    /// The command called.
    pub command: String,
    /// The agent whose session called it; none for the person's own call.
    pub agent: Option<String>,
    /// Whether the command is declared irreversible.
    pub irreversible: bool,
    /// Its arguments, in their canonical form.
    pub args: String,
}

impl Pending {
    /// The call `answered` is, read strictly: the seven fields
    /// `confirmations.read` writes and no other, each of its kind, the
    /// reversibility one of the kernel's three words.
    #[must_use]
    pub fn read(answered: &Value) -> Option<Self> {
        let Value::Object(fields) = answered else {
            return None;
        };
        if fields.len() != 7 {
            return None;
        }
        let serial = match fields.get("serial")? {
            Value::Integer(serial) => u64::try_from(*serial).ok()?,
            _ => return None,
        };
        let Value::Text(command) = fields.get("command")? else {
            return None;
        };
        let Value::Text(_) = fields.get("person")? else {
            return None;
        };
        let agent = match fields.get("agent")? {
            Value::Null => None,
            Value::Text(agent) => Some(agent.clone()),
            _ => return None,
        };
        let irreversible = match fields.get("reversibility")? {
            Value::Text(word) if word == "irreversible" => true,
            Value::Text(word) if word == "write" || word == "read" => false,
            _ => return None,
        };
        let Value::Integer(_) = fields.get("deadline_ms")? else {
            return None;
        };
        let args = fields.get("args")?.to_canonical();
        Some(Self {
            serial,
            command: command.clone(),
            agent,
            irreversible,
            args,
        })
    }
}

/// What the next undo takes back, as `kernel.history` answers it, said for
/// the info line in `locale`: the step's label, and the agent whose call kept
/// it where one did; that there is nothing to undo where it answers none;
/// and nothing for an answer of another shape.
#[must_use]
pub fn step_said(answered: &Value, locale: Locale) -> Option<String> {
    let Value::Object(fields) = answered else {
        return None;
    };
    match fields.get("undo")? {
        Value::Null => Some(Text::NothingToUndo.said(locale)),
        Value::Object(step) => {
            let Value::Text(label) = step.get("label")? else {
                return None;
            };
            let takes = format!("{}: {label}", Text::UndoTakesBack.said(locale));
            match step.get("agent")? {
                Value::Null => Some(takes),
                Value::Text(agent) => Some(format!(
                    "{takes} ({} {agent})",
                    Text::KeptByAgent.said(locale)
                )),
                _ => None,
            }
        }
        _ => None,
    }
}

/// The question a held call is drawn as.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Question {
    /// The dialog's name: [`ASKS`] and the call's serial.
    pub name: String,
    /// What is asked: the command's display name.
    pub heading: String,
    /// The command's name and its arguments, as the kernel holds them.
    pub description: String,
    /// Who asks.
    pub requester: String,
    /// The mark of a call that cannot be taken back, where it is one.
    pub irreversible: Option<String>,
    /// The words on the control that confirms.
    pub confirm: String,
    /// The words on the control that declines.
    pub decline: String,
}

/// The alert line, as it is drawn.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Alert {
    /// What it says.
    pub said: String,
    /// The words on its control.
    pub offer: String,
    /// The word its control is found by: [`Offer::word`].
    pub action: String,
    /// The moment its countdown ends, in milliseconds since the Unix epoch,
    /// where it counts down.
    pub deadline: Option<String>,
    /// What it says of the time left, where it counts down.
    pub countdown: Option<String>,
}

/// What stands over the interface.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct View {
    /// The question asked, while one is.
    pub question: Option<Question>,
    /// The alert line, while the daemon is lost.
    pub alert: Option<Alert>,
}

/// The question `pending` is drawn as in `locale`, its command called
/// `title` where the registry names it.
#[must_use]
pub fn question(pending: &Pending, title: Option<&str>, locale: Locale) -> Question {
    Question {
        name: format!("{ASKS}{}", pending.serial),
        heading: title.unwrap_or(pending.command.as_str()).to_owned(),
        description: format!("{} {}", pending.command, pending.args),
        requester: pending.agent.as_ref().map_or_else(
            || Text::AskedByPerson.said(locale),
            |agent| format!("{} {agent}", Text::AskedByAgent.said(locale)),
        ),
        irreversible: pending
            .irreversible
            .then(|| Text::Irreversible.said(locale)),
        confirm: Text::Confirm.said(locale),
        decline: Text::Decline.said(locale),
    }
}

/// The alert line `line` is drawn as in `locale`.
#[must_use]
pub fn line(line: Line, locale: Locale) -> Alert {
    Alert {
        said: match line.said {
            Said::NotRunning => Text::NotRunning,
            Said::Stopped => Text::Stopped,
        }
        .said(locale),
        offer: match line.offer {
            Offer::RestoreNow => Text::RestoreNow,
            Offer::Start => Text::Start,
        }
        .said(locale),
        action: line.offer.word().to_owned(),
        deadline: line.deadline_ms.map(|deadline| deadline.to_string()),
        countdown: line.deadline_ms.map(|_| Text::Countdown.said(locale)),
    }
}

/// What stands over the interface: the question for `pending`, where this
/// window is `attached` as the desktop its daemon started and the call was
/// not `answered` here already, and the alert line `alert`, where the daemon
/// is lost. **A daemon that is lost holds no call**, so no question is drawn
/// beside the line.
#[must_use]
pub fn view(
    pending: Option<(&Pending, Option<&str>)>,
    attached: bool,
    answered: Option<u64>,
    alert: Option<Line>,
    locale: Locale,
) -> View {
    View {
        question: pending
            .filter(|(pending, _)| attached && alert.is_none() && answered != Some(pending.serial))
            .map(|(pending, title)| question(pending, title, locale)),
        alert: alert.map(|alert| line(alert, locale)),
    }
}

/// The offer a control of the alert line names by `word`, where it is one.
#[must_use]
pub fn offer_of(word: &str) -> Option<Offer> {
    [Offer::RestoreNow, Offer::Start]
        .into_iter()
        .find(|offer| offer.word() == word)
}

/// Whether the page's answer for the call `serial` is taken: only for the
/// call the window is asking about, `asking`, and only where this window is
/// `attached`.
#[must_use]
pub fn answered(serial: u64, asking: Option<u64>, attached: bool) -> bool {
    attached && asking == Some(serial)
}

/// The region's markup, as a draw is handed it.
#[must_use]
pub fn markup(view: &View) -> String {
    dioxus_ssr::render_element(rsx! {
        TheOver { view: view.clone() }
    })
}

/// What stands over the interface, last in the window's column: the alert
/// line, at the very bottom, below the footer and the drawer, and the
/// question, a modal dialog the engine draws over everything.
///
/// **Its region is no box of its own** (`contents`), so the line stands in
/// the window's own column.
#[component]
pub fn TheOver(view: View) -> Element {
    let View { question, alert } = view;
    rsx! {
        div { id: ID, class: "contents",
            if let Some(alert) = alert {
                MessageBar {
                    tone: "danger",
                    alert: true,
                    presentation: MessageBarPresentation::Line,
                    deadline: alert.deadline,
                    countdown_label: alert.countdown,
                    action_label: alert.offer,
                    action: alert.action,
                    "{alert.said}"
                }
            }
            if let Some(question) = question {
                Dialog {
                    name: question.name,
                    heading: question.heading,
                    description: question.description,
                    size: DialogSize::Small,
                    dismissible: false,
                    shown: true,
                    alert: true,
                    requester: question.requester,
                    irreversible_label: question.irreversible,
                    confirm_label: question.confirm,
                    decline_label: question.decline,
                }
            }
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use nc_canon::Value;
    use nc_catalog::Locale;
    use nc_ipc::alert::{Line, Offer, Said};

    use super::{
        ASKS, Pending, Text, View, answered, line, markup, offer_of, question, step_said, view,
    };

    /// What `confirmations.read` answers for a held call.
    fn held(agent: Option<&str>, reversibility: &str) -> Value {
        Value::object([
            ("serial", Value::Integer(7)),
            ("command", Value::text("reference.wipe")),
            ("person", Value::text("ana")),
            ("agent", agent.map_or(Value::Null, Value::text)),
            ("reversibility", Value::text(reversibility)),
            ("deadline_ms", Value::Integer(60_000)),
            ("args", Value::object([("what", Value::text("<b>all</b>"))])),
        ])
    }

    /// `value` with its field `key` set to `set`, or taken away.
    fn with(value: &Value, key: &str, set: Option<Value>) -> Value {
        let Value::Object(fields) = value else {
            panic!("an object");
        };
        let mut fields = fields.clone();
        match set {
            Some(set) => fields.insert(key.to_owned(), set),
            None => fields.remove(key),
        };
        Value::Object(fields)
    }

    /// A held call is read as itself, its reversibility one of the kernel's
    /// three words and only `irreversible` marked, and an answer of any
    /// other shape — a field missing, one more, one of another kind — is no
    /// call.
    #[test]
    fn a_held_call_is_read_strictly() {
        let read = Pending::read(&held(Some("agent-1"), "irreversible")).expect("read");
        assert_eq!(
            read,
            Pending {
                serial: 7,
                command: "reference.wipe".to_owned(),
                agent: Some("agent-1".to_owned()),
                irreversible: true,
                args: r#"{"what":"<b>all</b>"}"#.to_owned(),
            }
        );
        for (word, marked) in [
            ("write", Some(false)),
            ("read", Some(false)),
            ("gone", None),
        ] {
            assert_eq!(
                Pending::read(&held(None, word)).map(|read| (read.irreversible, read.agent)),
                marked.map(|marked| (marked, None)),
                "{word}"
            );
        }
        let whole = held(None, "write");
        for key in [
            "serial",
            "command",
            "person",
            "agent",
            "reversibility",
            "deadline_ms",
            "args",
        ] {
            assert_eq!(Pending::read(&with(&whole, key, None)), None, "no {key}");
            if key != "args" {
                assert_eq!(
                    Pending::read(&with(&whole, key, Some(Value::Bool(true)))),
                    None,
                    "{key} of another kind"
                );
            }
        }
        assert_eq!(
            Pending::read(&with(&whole, "more", Some(Value::Null))),
            None
        );
        assert_eq!(
            Pending::read(&with(&whole, "serial", Some(Value::Integer(-1)))),
            None
        );
        assert_eq!(Pending::read(&Value::Null), None);
    }

    /// The question names its call by its serial, says who asks — the agent
    /// by its identifier, or the person — and carries the mark only for a
    /// call that cannot be taken back, in each locale.
    #[test]
    fn a_question_says_who_asks_what_and_whether_it_can_be_taken_back() {
        for locale in Locale::ALL.iter().copied() {
            let agents = Pending::read(&held(Some("agent-1"), "irreversible")).expect("read");
            let asked = question(&agents, Some("Wipe"), locale);
            assert_eq!(asked.name, format!("{ASKS}7"));
            assert_eq!(asked.heading, "Wipe");
            assert_eq!(asked.description, r#"reference.wipe {"what":"<b>all</b>"}"#);
            assert_eq!(
                asked.requester,
                format!("{} agent-1", Text::AskedByAgent.said(locale))
            );
            assert_eq!(asked.irreversible, Some(Text::Irreversible.said(locale)));
            assert_eq!(
                (asked.confirm, asked.decline),
                (Text::Confirm.said(locale), Text::Decline.said(locale))
            );
            let own = Pending::read(&held(None, "write")).expect("read");
            let asked = question(&own, None, locale);
            assert_eq!(asked.heading, "reference.wipe");
            assert_eq!(asked.requester, Text::AskedByPerson.said(locale));
            assert_eq!(asked.irreversible, None);
        }
    }

    /// Every text is written in both locales, differently, and none is
    /// empty.
    #[test]
    fn every_text_exists_in_both_locales() {
        for text in Text::ALL {
            let (english, portuguese) = (text.said(Locale::En), text.said(Locale::PtBR));
            assert!(!english.is_empty() && !portuguese.is_empty(), "{text:?}");
            assert_ne!(english, portuguese, "{text:?}");
        }
        for form in Locale::ALL
            .iter()
            .map(|locale| Text::Countdown.said(*locale))
        {
            assert!(
                form.starts_with("one:") && form.contains("|other:"),
                "{form}"
            );
            assert_eq!(form.matches("{count}").count(), 2, "{form}");
        }
    }

    /// A question is drawn only by a window attached, for a call not
    /// answered here, and never beside the alert line; the line is drawn
    /// whenever the daemon is lost.
    #[test]
    fn a_question_is_drawn_only_where_its_answer_can_be_taken() {
        let pending = Pending::read(&held(None, "irreversible")).expect("read");
        let asked = Some((&pending, None));
        let lost = Line {
            said: Said::NotRunning,
            offer: Offer::RestoreNow,
            deadline_ms: Some(1_000),
        };
        let drawn = |attached, answered, alert| {
            let view = view(asked, attached, answered, alert, Locale::En);
            (view.question.is_some(), view.alert.is_some())
        };
        assert_eq!(drawn(true, None, None), (true, false));
        assert_eq!(drawn(false, None, None), (false, false));
        assert_eq!(drawn(true, Some(7), None), (false, false));
        assert_eq!(drawn(true, Some(8), None), (true, false));
        assert_eq!(drawn(true, None, Some(lost)), (false, true));
        assert_eq!(view(None, true, None, None, Locale::En), View::default());
    }

    /// An answer is taken only for the call asked about, by a window
    /// attached.
    #[test]
    fn an_answer_is_taken_only_for_the_call_asked_about() {
        assert!(answered(7, Some(7), true));
        assert!(!answered(7, Some(7), false));
        assert!(!answered(8, Some(7), true));
        assert!(!answered(7, None, true));
    }

    /// The line says what the client decided: its sentence and its offer in
    /// the locale, its control found by the offer's word, and its deadline
    /// and countdown only where it counts down.
    #[test]
    pub(crate) fn the_line_is_what_the_client_decided() {
        for locale in Locale::ALL.iter().copied() {
            let counting = line(
                Line {
                    said: Said::NotRunning,
                    offer: Offer::RestoreNow,
                    deadline_ms: Some(1_234),
                },
                locale,
            );
            assert_eq!(counting.said, Text::NotRunning.said(locale));
            assert_eq!(counting.offer, Text::RestoreNow.said(locale));
            assert_eq!(counting.action, "restore");
            assert_eq!(counting.deadline.as_deref(), Some("1234"));
            assert_eq!(counting.countdown, Some(Text::Countdown.said(locale)));
            let stopped = line(
                Line {
                    said: Said::Stopped,
                    offer: Offer::Start,
                    deadline_ms: None,
                },
                locale,
            );
            assert_eq!(stopped.said, Text::Stopped.said(locale));
            assert_eq!(stopped.offer, Text::Start.said(locale));
            assert_eq!(stopped.action, "start");
            assert_eq!((stopped.deadline, stopped.countdown), (None, None));
        }
        assert_eq!(offer_of("restore"), Some(Offer::RestoreNow));
        assert_eq!(offer_of("start"), Some(Offer::Start));
        assert_eq!(offer_of("window.close"), None);
    }

    /// The region is drawn by the design system's components: nothing while
    /// nothing stands over the interface; the line in the danger tone, as a
    /// line, with its deadline and its control; and the question as an alert
    /// dialog shown, with no control that closes it but its two answers,
    /// every text escaped.
    #[test]
    fn the_region_is_drawn_by_the_design_systems_components() {
        assert_eq!(
            markup(&View::default()),
            r#"<div id="noctua-over" class="contents"></div>"#
        );
        let lost = view(
            None,
            true,
            None,
            Some(Line {
                said: Said::NotRunning,
                offer: Offer::RestoreNow,
                deadline_ms: Some(1_234),
            }),
            Locale::En,
        );
        let drawn = markup(&lost);
        for part in [
            r#"class="nd-message-bar""#,
            r#"role="alert""#,
            r#"data-nd-tone="danger""#,
            r#"data-nd-presentation="line""#,
            r#"data-nd-deadline="1234""#,
            r#"data-nd-action="restore""#,
            "The local server is not running",
            "Restore now",
        ] {
            assert!(drawn.contains(part), "{part} in {drawn}");
        }
        assert!(!drawn.contains("nd-dialog"), "{drawn}");
        let pending = Pending::read(&held(Some("agent-1"), "irreversible")).expect("read");
        let drawn = markup(&view(Some((&pending, None)), true, None, None, Locale::En));
        for part in [
            r#"data-nd-dialog="confirm-7""#,
            r#"data-nd-shown="true""#,
            r#"data-nd-dismissible="false""#,
            r#"role="alertdialog""#,
            "nd-dialog-decline",
            "nd-dialog-confirm",
            "nd-dialog-mark",
            "Asked by the agent agent-1",
            "&#60;b&#62;all&#60;/b&#62;",
        ] {
            assert!(drawn.contains(part), "{part} in {drawn}");
        }
        assert!(!drawn.contains("<b>all"), "{drawn}");
        assert!(!drawn.contains("nd-dialog-close"), "{drawn}");
        assert!(!drawn.contains("nd-message-bar"), "{drawn}");
        let own = Pending::read(&held(None, "write")).expect("read");
        let drawn = markup(&view(Some((&own, None)), true, None, None, Locale::En));
        assert!(!drawn.contains("nd-dialog-mark"), "{drawn}");
    }

    /// What the next undo takes back is said by its label, with the agent
    /// whose call kept it; no step is said as none; and an answer of another
    /// shape says nothing.
    #[test]
    fn the_next_undo_is_said_by_its_label_and_its_agent() {
        let step = |agent: Value| {
            Value::object([(
                "undo",
                Value::object([
                    ("agent", agent),
                    ("barrier", Value::Bool(false)),
                    ("committed_at_ms", Value::Integer(1)),
                    ("label", Value::text("Rename a file")),
                    ("unit", Value::text("01")),
                ]),
            )])
        };
        assert_eq!(
            step_said(&step(Value::Null), Locale::En).as_deref(),
            Some("Undo takes back: Rename a file")
        );
        assert_eq!(
            step_said(&step(Value::text("agent-1")), Locale::En).as_deref(),
            Some("Undo takes back: Rename a file (made by the agent agent-1)")
        );
        assert_eq!(
            step_said(&Value::object([("undo", Value::Null)]), Locale::PtBR),
            Some(Text::NothingToUndo.said(Locale::PtBR))
        );
        assert_eq!(step_said(&step(Value::Bool(true)), Locale::En), None);
        assert_eq!(
            step_said(&Value::object([("undo", Value::Bool(true))]), Locale::En),
            None
        );
        assert_eq!(step_said(&Value::Null, Locale::En), None);
    }
}
