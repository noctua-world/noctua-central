//! The sidebar (`NOCTUA.md §12.14`): the design system's `Drawer` at the
//! window's start side, beside the workspace area, holding the list of the
//! workspaces, the groups with their pages and the pages on their own — an
//! `OptionList`, each workspace an `OptionGroup` and each page an
//! `OptionItem`.
//!
//! **What it shows is a function of the state** ([`view`]), as the footer's
//! and the drawer's are: whether the sidebar is shown, the window's pages and
//! the one in front, and a seat's keyboard selection — so one state draws one
//! sidebar in every window. Shown, it slides open; hidden, it is collapsed,
//! keeping its place and nothing a reader or a keyboard can reach.
//!
//! **It opens and closes by the kernel's commands**: the modeline's first
//! glyph runs `sidebar.show` (§12.5), and Leader Space runs `sidebar.cycle`,
//! which shows it, puts the keyboard on it where it is shown and hides it
//! where the keyboard is already there — the window then puts the keyboard
//! where the state says. **Choosing an entry focuses it** ([`chosen`]):
//! `page.focus` on that page in the window's workspace area, dispatched as
//! the person, for a page the window's workspace area holds and no other.
//!
//! **Decided here, where `NOCTUA.md` is silent**: until Stage 17 there is one
//! workspace and no group, so the list is one group, named by the
//! workspace's number, holding the pages of the window's workspace area in
//! the order they were opened, the one in front marked as the list's answer;
//! a page is named and drawn as a tab of the drawer names and draws it
//! ([`crate::drawer::page_title`]); the drawer's pages are its tabs rail's
//! and not the sidebar's; the sidebar is named by the interface's own text
//! for it, in the window's locale (`part.sidebar`, `crate::text`), and its
//! list by `sidebar.show`'s display name, the command that opens it; and the
//! keyboard walking the list is said as the seat's selection on the page's
//! number, which the info line shows as it was said until pages declare their
//! titles.
//!
//! **The prompt line filters the list while the sidebar is shown** (§12.4,
//! §12.14), as it filters every list a page shows: by the one fuzzy core over
//! each page's name in every language, each word marking the characters it
//! matched on the name drawn, and the other language's name drawn after it,
//! marked, where a word matched there (`crate::commands::marked`); the list
//! then says that nothing matches where nothing does, and a send of the prompt
//! focuses the row it walks (`crate::host::walked`). Shown, since a hidden
//! sidebar is inert and filtering it would draw it again at every key for no
//! one to see.
//!
//! **Not drawn yet**, and why: more than one workspace, and groups (Stage
//! 17).

use dioxus::prelude::*;
use nc_canon::Value;
use nc_catalog::Locale;
use nc_catalog::interface::Text;
use noctua_design::{Drawer, DrawerSide, IconDrawing, OptionGroup, OptionItem, OptionList};

use crate::drawer::{List, focused, glyph_of, identifier, page_title};
use crate::footer::title_of;
use crate::mirror::{Place, Shell};

/// The sidebar's id in the document, which a draw brings it by.
pub const ID: &str = "noctua-sidebar";

/// One entry of the sidebar: a page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    /// The page's identifier, the entry's value.
    pub page: u64,
    /// What the page is called.
    pub label: String,
    /// Its kind's glyph.
    pub glyph: IconDrawing,
    /// Whether it is the page in front of its workspace area.
    pub front: bool,
    /// Whether the keyboard is on it.
    pub active: bool,
    /// The characters of its name each word of the prompt's text matched,
    /// in `MatchText`'s grammar; nothing while the text filters nothing.
    pub hits: Option<String>,
    /// Its other language's name, where a word matched there.
    pub detail: Option<String>,
    /// The characters of that name each word matched.
    pub detail_hits: Option<String>,
}

/// What the sidebar shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct View {
    /// Whether there is a state to draw it from: none before the daemon has
    /// answered, and no sidebar then.
    pub drawn: bool,
    /// Whether it is shown.
    pub shown: bool,
    /// Its name.
    pub label: String,
    /// Its list's name.
    pub list: String,
    /// The workspaces, each its number and its pages.
    pub workspaces: Vec<(u32, Vec<Entry>)>,
    /// What the list says where the prompt's text finds nothing in it: that
    /// nothing matches, while the text filters it.
    pub empty: Option<String>,
}

impl View {
    /// The sidebar of a document before the daemon has answered: not there.
    #[must_use]
    pub const fn hidden() -> Self {
        Self {
            drawn: false,
            shown: false,
            label: String::new(),
            list: String::new(),
            workspaces: Vec::new(),
            empty: None,
        }
    }

    /// Its list, while it is shown.
    ///
    /// By its name and the values of its rows in their order: what the
    /// prompt's text filters, and a send may open a row of
    /// (`crate::host::walked`).
    #[must_use]
    pub fn listed(&self) -> Option<(String, Vec<String>)> {
        (self.drawn && self.shown).then(|| {
            (
                List::Sidebar.name().to_owned(),
                self.workspaces
                    .iter()
                    .flat_map(|(_, entries)| entries.iter().map(|entry| entry.page.to_string()))
                    .collect(),
            )
        })
    }

    /// The row `value` marked as the one the keyboard is on, and no other.
    pub fn walk(&mut self, value: &str) {
        for (_, entries) in &mut self.workspaces {
            for entry in entries {
                entry.active = entry.page.to_string() == value;
            }
        }
    }
}

/// What the sidebar shows of `shell`, for the window numbered `window`, with
/// seat 1's keyboard on `selected`, in `locale` — its list, while it is
/// shown, what the prompt's text `typed` finds of it (`crate::pages::filter_of`):
/// best first, each page found by its name in every language and marked with
/// why it is listed (`crate::commands::marked`).
#[must_use]
pub fn view(
    shell: Option<&Shell>,
    window: Option<u64>,
    selected: Option<&str>,
    (typed, locale): (&str, Locale),
) -> View {
    let Some(shell) = shell else {
        return View::hidden();
    };
    let typed = if shell.sidebar { typed } else { "" };
    let held = window.and_then(|id| shell.windows.iter().find(|held| held.id == id));
    let pages: Vec<&crate::mirror::Page> = held
        .map(|held| {
            held.pages
                .iter()
                .filter_map(|id| shell.pages.get(id))
                .collect()
        })
        .unwrap_or_default();
    let names: Vec<Vec<String>> = pages
        .iter()
        .map(|page| {
            Locale::ALL
                .iter()
                .map(|one| page_title(page, *one))
                .collect()
        })
        .collect();
    let items: Vec<nc_fuzzy::Item> = names
        .iter()
        .map(|names| {
            nc_fuzzy::Item::new(
                names
                    .iter()
                    .map(|name| (nc_fuzzy::Role::Name, name.as_str())),
            )
        })
        .collect();
    let entries: Vec<Entry> = crate::commands::found_among(typed, &items)
        .into_iter()
        .filter_map(|(at, matched)| {
            let page = pages.get(at)?;
            let label = page_title(page, locale);
            let fields: Vec<&str> = names.get(at)?.iter().map(String::as_str).collect();
            let marked = crate::commands::marked(matched.as_ref(), &fields, (&label, None));
            Some(Entry {
                page: page.id,
                label,
                glyph: glyph_of(page.kind),
                front: held.and_then(|held| held.focused) == Some(page.id),
                active: selected.and_then(identifier) == Some(page.id),
                hits: marked.hits,
                detail: marked.detail,
                detail_hits: marked.detail_hits,
            })
        })
        .collect();
    View {
        drawn: true,
        shown: shell.sidebar,
        label: crate::text::said(Text::PartSidebar, locale),
        list: title_of(List::Sidebar.named_by(), locale),
        workspaces: vec![(1, entries)],
        empty: crate::pages::filters(typed)
            .then(|| crate::text::said(Text::ListNothingMatches, locale)),
    }
}

/// The page of `window`'s workspace area the entry `value` names, in `shell`:
/// one that area holds, and nothing for any other value, which the window
/// runs nothing for.
#[must_use]
pub fn chosen(shell: &Shell, window: u64, value: &str) -> Option<u64> {
    let page = identifier(value)?;
    shell
        .windows
        .iter()
        .any(|held| held.id == window && held.pages.contains(&page))
        .then_some(page)
}

/// What choosing the entry of `page` in `window` runs: `page.focus` on it in
/// the window's workspace area.
#[must_use]
pub fn chosen_run(page: u64, window: u64) -> (String, Value) {
    focused(page, Place::Workspace, Some(window))
}

/// The sidebar's markup for `view`: its region, whole.
#[must_use]
pub fn markup(view: &View) -> String {
    dioxus_ssr::render_element(rsx! {
        TheSidebar { view: view.clone() }
    })
}

/// The sidebar, at the start of the row the workspace area is in: a region
/// holding the list of what is open, collapsed while it is hidden.
///
/// **Its region is no box of its own** (`contents`), so the design system's
/// `Drawer` stands in the row beside the workspace area, at the side it names.
#[component]
pub fn TheSidebar(view: View) -> Element {
    let View {
        drawn,
        shown,
        label,
        list,
        workspaces,
        empty,
    } = view;
    rsx! {
        div { id: ID, class: "contents",
            if drawn {
                Drawer { name: ID, label, side: DrawerSide::Start, collapsed: !shown,
                    OptionList { name: List::Sidebar.name(), label: list, empty_label: empty,
                        for (number, entries) in workspaces {
                            OptionGroup { label: number.to_string(),
                                for entry in entries {
                                    OptionItem {
                                        value: entry.page.to_string(),
                                        label: entry.label,
                                        hits: entry.hits,
                                        detail: entry.detail,
                                        detail_hits: entry.detail_hits,
                                        icon: entry.glyph,
                                        selected: entry.front,
                                        active: entry.active,
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use std::collections::BTreeMap;

    use nc_catalog::Locale;

    use super::{View, chosen, chosen_run, markup, view};
    use crate::drawer::{List, page_title};
    use crate::footer::title_of;
    use crate::mirror::{Drawer, Kind, Page, Place, Shell, Window};

    /// A page numbered `id` of `kind`.
    fn page(id: u64, kind: Kind, topic: Option<&str>) -> Page {
        Page {
            id,
            kind,
            topic: topic.map(str::to_owned),
            trail: Vec::new(),
            scroll: 0,
            flow: None,
        }
    }

    /// A state whose window 1 holds settings, help on a topic and dev in its
    /// workspace area, help in front, the sidebar shown where `shown`, and
    /// the drawer holding the leader menu.
    pub(crate) fn with_pages(shown: bool) -> Shell {
        let mut pages = BTreeMap::new();
        for held in [
            page(2, Kind::Settings, None),
            page(3, Kind::Help, Some("keys")),
            page(4, Kind::Dev, None),
            page(5, Kind::Leader, None),
        ] {
            pages.insert(held.id, held);
        }
        Shell {
            windows: vec![Window {
                id: 1,
                shown: true,
                pages: vec![2, 3, 4],
                focused: Some(3),
                size: None,
                place: None,
                raised: 0,
                activation: None,
            }],
            pages,
            drawer: Drawer {
                pages: vec![5],
                focused: Some(5),
                collapsed: false,
                toward: Place::Workspace,
                flipped: false,
                share: 33,
            },
            sidebar: shown,
            footer: true,
            expanded: false,
            message: None,
            draft: String::new(),
            asking: None,
            seats: BTreeMap::new(),
            settings: crate::mirror::Settings::default(),
            next: 6,
        }
    }

    /// The sidebar lists the workspaces — the one there is until Stage 17,
    /// by its number — and in it the pages of the window's workspace area,
    /// in the order opened, each named and drawn by its kind, the one in
    /// front the list's answer and the keyboard's where the seat's selection
    /// names it; the drawer's pages are not listed; and the sidebar is named
    /// by the interface's own text for it.
    #[test]
    pub(crate) fn the_sidebar_lists_the_workspace_and_its_pages() {
        for locale in Locale::ALL {
            let shell = with_pages(true);
            let shown = view(Some(&shell), Some(1), Some("4"), ("", *locale));
            assert!(shown.drawn && shown.shown);
            assert_eq!(shown.list, title_of("sidebar.show", *locale));
            assert_eq!(
                shown.label,
                crate::text::said(nc_catalog::interface::Text::PartSidebar, *locale),
                "the sidebar is named by the interface's own text for it"
            );
            let [(number, entries)] = shown.workspaces.as_slice() else {
                panic!("one workspace: {shown:?}");
            };
            assert_eq!(*number, 1);
            assert_eq!(
                entries.iter().map(|entry| entry.page).collect::<Vec<_>>(),
                [2, 3, 4],
                "the window's pages in the order opened, and no page of the drawer"
            );
            let help = entries
                .iter()
                .find(|entry| entry.page == 3)
                .expect("listed");
            assert_eq!(
                help.label,
                page_title(shell.pages.get(&3).expect("held"), *locale)
            );
            assert!(help.label.ends_with(" keys"), "its topic: {}", help.label);
            assert_eq!(help.glyph, crate::drawer::glyph_of(Kind::Help));
            assert_eq!(
                entries
                    .iter()
                    .map(|entry| (entry.front, entry.active))
                    .collect::<Vec<_>>(),
                [(false, false), (true, false), (false, true)]
            );
            let written = markup(&shown);
            assert!(written.contains("data-nd-side=\"start\""), "{written}");
            assert!(written.contains("data-nd-collapsed=\"false\""), "{written}");
            assert!(
                written.contains("data-nd-option-list=\"sidebar\""),
                "{written}"
            );
            assert!(
                written.contains("role=\"group\" aria-label=\"1\""),
                "the workspace is a group named by its number: {written}"
            );
            assert_eq!(written.matches("role=\"option\"").count(), 3, "{written}");
            assert_eq!(
                written.matches("aria-selected=\"true\"").count(),
                1,
                "{written}"
            );
            assert!(
                written.contains("tabindex=\"0\""),
                "the list takes the keyboard: {written}"
            );
        }
    }

    /// Hidden, the sidebar is the design system's drawer collapsed, which
    /// keeps its place and lets nothing reach it; before the daemon has
    /// answered there is no sidebar; and its region is never a box of its
    /// own.
    #[test]
    pub(crate) fn a_hidden_sidebar_is_collapsed_and_none_is_drawn_before_the_state() {
        let hidden = view(Some(&with_pages(false)), Some(1), None, ("", Locale::En));
        assert!(hidden.drawn && !hidden.shown);
        let written = markup(&hidden);
        assert!(written.contains("data-nd-collapsed=\"true\""), "{written}");
        let none = view(None, Some(1), None, ("", Locale::En));
        assert_eq!(none, View::hidden());
        assert_eq!(
            markup(&none),
            "<div id=\"noctua-sidebar\" class=\"contents\"></div>"
        );
        let elsewhere = view(Some(&with_pages(true)), Some(9), None, ("", Locale::En));
        assert_eq!(
            elsewhere.workspaces,
            [(1, Vec::new())],
            "a window the state does not hold lists nothing"
        );
    }

    /// The prompt line filters the list while the sidebar is shown
    /// (§12.14, §12.4), and choosing an entry focuses it: each page found by
    /// its name in every language, best first, each word marking the
    /// characters it matched on the name drawn and the other language's name
    /// drawn after it, marked, where a word matched there; nothing matching
    /// said as such; a hidden sidebar filtered by nothing; the list's rows
    /// what a send may open, and the row walked the one marked.
    #[test]
    pub(crate) fn the_prompt_filters_the_list_while_the_sidebar_is_shown() {
        let shell = with_pages(true);
        let entries = |typed: &str, shell: &Shell| {
            let shown = view(Some(shell), Some(1), None, (typed, Locale::En));
            shown.workspaces[0].1.clone()
        };
        let other = entries("ajuda", &shell);
        assert_eq!(
            other
                .iter()
                .map(|entry| (
                    entry.page,
                    entry.hits.as_deref(),
                    entry.detail.as_deref(),
                    entry.detail_hits.as_deref()
                ))
                .collect::<Vec<_>>(),
            [(3, Some(""), Some("Abrir a ajuda keys"), Some("8-12"))],
            "a word of the other language's name lists the page and shows that name, marked"
        );
        let written = markup(&view(Some(&shell), Some(1), None, ("ajuda", Locale::En)));
        assert!(
            written.contains(">Open help keys</span>")
                && written.contains("data-nd-word=\"1\">ajuda</mark>"),
            "{written}"
        );
        assert_eq!(
            entries("dev", &shell)
                .iter()
                .map(|entry| (entry.page, entry.hits.as_deref(), entry.detail.as_deref()))
                .collect::<Vec<_>>(),
            [(4, Some("9-11"), None)],
            "a word of the name drawn marks it"
        );
        let nothing = view(Some(&shell), Some(1), None, ("qqqq", Locale::PtBR));
        assert_eq!(nothing.workspaces[0].1, Vec::new());
        assert!(
            markup(&nothing)
                .contains("<span class=\"nd-option-list-empty\">Nada corresponde</span>"),
            "{}",
            markup(&nothing)
        );
        assert_eq!(
            entries("", &shell)
                .iter()
                .map(|entry| entry.page)
                .collect::<Vec<_>>(),
            [2, 3, 4],
            "an empty text lists every page, in its order"
        );
        let hidden = view(
            Some(&with_pages(false)),
            Some(1),
            None,
            ("ajuda", Locale::En),
        );
        assert_eq!(
            (hidden.workspaces[0].1.len(), hidden.empty.clone()),
            (3, None),
            "a hidden sidebar is filtered by nothing"
        );
        assert_eq!(hidden.listed(), None, "nor offers a row to a send");
        let mut shown = view(Some(&shell), Some(1), Some("2"), ("", Locale::En));
        assert_eq!(
            shown.listed(),
            Some((
                "sidebar".to_owned(),
                vec!["2".to_owned(), "3".to_owned(), "4".to_owned()]
            ))
        );
        shown.walk("4");
        assert_eq!(
            shown.workspaces[0]
                .1
                .iter()
                .map(|entry| entry.active)
                .collect::<Vec<_>>(),
            [false, false, true],
            "the row walked, and no other"
        );
        assert_eq!(
            chosen(&shell, 1, "3").map(|page| chosen_run(page, 1).0),
            Some("page.focus".to_owned()),
            "choosing an entry focuses it"
        );
    }

    /// Choosing an entry focuses its page in the window's workspace area, a
    /// page that area holds and no other; anything else the page might say
    /// is run as nothing.
    #[test]
    pub(crate) fn choosing_an_entry_focuses_its_page() {
        let shell = with_pages(true);
        assert_eq!(chosen(&shell, 1, "4"), Some(4));
        for other in ["5", "9", "0", "", "4 ", "+4", "page.focus", &"4".repeat(21)] {
            assert_eq!(chosen(&shell, 1, other), None, "{other:?}");
        }
        assert_eq!(chosen(&shell, 2, "4"), None, "another window's");
        let (command, arguments) = chosen_run(4, 1);
        assert_eq!(command, "page.focus");
        assert_eq!(
            arguments,
            nc_canon::Value::object([
                ("page", nc_canon::Value::Integer(4)),
                ("in", nc_canon::Value::text("workspace")),
                ("window", nc_canon::Value::Integer(1)),
            ])
        );
        assert_eq!(List::of("sidebar"), Some(List::Sidebar));
    }
}
