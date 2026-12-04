//! What the webview loads, and the one way it reaches it: the `noctua`
//! custom protocol (`NOCTUA.md §12.10`, §4), answered from bytes this
//! build embeds.
//!
//! **A closed list of paths, each answered with bytes the binary holds**
//! ([`answer`]):
//!
//! | Path | What it is |
//! |---|---|
//! | `/` | the document ([`crate::page`]), built before the webview exists |
//! | `/sheet.css` | the interface's sheet of layout utilities ([`crate::sheet`]) |
//! | `/noctua.js` | the document's own script ([`crate::page::SCRIPT`]) |
//! | `/enhances.js` | the module that hands the page to the design system's scripts ([`crate::page::ENHANCES`]) |
//! | `/dist/<file>` | each file the design system ships, by the name `noctua-design-dist` gives it — its stylesheets, its behaviour modules, its palettes |
//! | `/dioxus/interpreter.js` | Dioxus's interpreter, the module that applies a virtual DOM's edits |
//! | `/blob/<hash>` | a picture a surface shows, by its blob's BLAKE3 hash ([`blob_of`]): answered by `surfaces.image.read` asked of the daemon as the person, never from a disk ([`Imaging`]) |
//!
//! A path is the address's path exactly as the webview sends it — nothing
//! decoded, nothing joined, nothing normalized — matched whole against the
//! list, and any other is answered **404**; a method other than `GET` is
//! answered **405**. Every type a file is served as is one of a closed set,
//! read from its name's extension.
//!
//! # What this answers (`NOCTUA.md §2.4`)
//!
//! **A picture is the daemon's to answer, and only one a surface shows**: the
//! path names a hash and nothing else, the window asks the daemon for it as
//! the person — which reads the blob only where a plugin's tree it keeps
//! shows it, of a closed set of kinds and no larger than `ui_image_bytes` —
//! and serves it only as one of those kinds ([`PICTURES`]), so a page that
//! asks for any other blob of the machine is answered **404**.
//!
//! A page, a link or a script asking for a file of the person's, or of this
//! build's install, through the protocol: **no path reaches the file system**,
//! since nothing here opens a file — every answer is a constant compiled in,
//! or the document this process built — so `..`, an escaped `%2e`, a doubled
//! `/` or a drive letter is a path no row holds, answered 404 like any other.
//! **What the page may load from anywhere else is nothing**: the document's
//! policy ([`crate::page::POLICY`]) lets it load a script, a sheet, an image
//! or a font from this protocol alone and connect, frame or submit nowhere, so
//! a script running in it can fetch no address and send nothing off the
//! machine; and where it may navigate is [`crate::host`]'s, which refuses every
//! address outside this protocol's, a new window and a download.

use std::borrow::Cow;

/// The custom protocol's scheme: every address the webview loads begins
/// with it, or, on Windows, names it as its host (`nc_platform::webview`).
pub const SCHEME: &str = "noctua";

/// Where the design system's files are, under the root.
pub const DIST: &str = "dist/";

/// Where the interface's sheet of layout utilities is, under the root.
pub const SHEET: &str = "sheet.css";

/// Where Dioxus's interpreter is, under the root.
pub const INTERPRETER: &str = "dioxus/interpreter.js";

/// Where the document's own script is, under the root.
pub const SCRIPT: &str = "noctua.js";

/// Where the module that enhances the page is, under the root.
pub const ENHANCES: &str = "enhances.js";

/// Where a picture a surface shows is asked for, under the root, by its
/// blob's hash.
pub const BLOB: &str = "blob/";

/// The command a picture is asked of the daemon by.
pub const IMAGE_READ: &str = "surfaces.image.read";

/// Every type a picture is served as: the kinds the kernel reads a picture
/// as, and no other — none that runs a script.
pub const PICTURES: [&str; 4] = ["image/png", "image/jpeg", "image/gif", "image/webp"];

/// The blob's hash `path` asks a picture of: `/blob/` and sixty-four
/// lower-case hexadecimal digits, exactly as the webview sent it, and nothing
/// else.
#[must_use]
pub fn blob_of(path: &str) -> Option<&str> {
    let hash = path.strip_prefix('/')?.strip_prefix(BLOB)?;
    let shaped = hash.len() == 64
        && hash
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte));
    shaped.then_some(hash)
}

/// A picture the daemon answered, as it is served.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Picture {
    /// Its type: one of [`PICTURES`].
    pub kind: &'static str,
    /// Its bytes.
    pub bytes: Vec<u8>,
}

/// The picture `surfaces.image.read` answered, `answered`: its type, where it
/// is one of [`PICTURES`], and its bytes read back from hex, as many as it
/// says and no more than `ui_image_bytes`; none for an answer of any other
/// shape.
#[must_use]
pub fn picture_of(answered: &nc_canon::Value) -> Option<Picture> {
    let nc_canon::Value::Object(fields) = answered else {
        return None;
    };
    let kind = match fields.get("type") {
        Some(nc_canon::Value::Text(kind)) => PICTURES.iter().copied().find(|one| one == kind)?,
        _ => return None,
    };
    let bytes = match fields.get("bytes") {
        Some(nc_canon::Value::Text(hex)) => nc_canon::from_hex(hex).ok()?,
        _ => return None,
    };
    let size = match fields.get("size") {
        Some(nc_canon::Value::Integer(size)) => u64::try_from(*size).ok()?,
        _ => return None,
    };
    let held = u64::try_from(bytes.len()).ok()?;
    (held == size && held <= nc_catalog::KERNEL.ui_image_bytes).then_some(Picture { kind, bytes })
}

/// `picture` as the response the webview is handed: its bytes as its type,
/// which the page may not sniff past, and kept by no cache; **404** where
/// there is none.
#[must_use]
pub fn pictured(picture: Option<&Picture>) -> wry::http::Response<Cow<'static, [u8]>> {
    let Some(picture) = picture else {
        return response(Answered::NotFound);
    };
    let mut sent = response(Answered::Found {
        kind: picture.kind,
        body: Cow::Owned(picture.bytes.clone()),
    });
    for (name, value) in [
        (wry::http::header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
        (wry::http::header::CACHE_CONTROL, "no-store"),
    ] {
        sent.headers_mut()
            .insert(name, wry::http::HeaderValue::from_static(value));
    }
    sent
}

/// What answers the webview's request for a picture: called once, with what
/// the daemon came to.
type Respond = Box<dyn FnOnce(wry::http::Response<Cow<'static, [u8]>>) + Send>;

/// The webview's request for the picture of one blob, waiting for the
/// daemon's answer.
///
/// **Answered once, whatever comes of it**: by [`Imaging::served`], or, where
/// nothing answers it — the loop ended, the request dropped on its way — by
/// **404** as it is dropped, so no request the page made is left hanging.
pub struct Imaging {
    /// The blob's hash.
    pub hash: String,
    /// What answers the request, until it is answered.
    respond: Option<Respond>,
}

impl Imaging {
    /// The request for `hash`'s picture, answered through `respond`.
    pub fn new(
        hash: &str,
        respond: impl FnOnce(wry::http::Response<Cow<'static, [u8]>>) + Send + 'static,
    ) -> Self {
        Self {
            hash: hash.to_owned(),
            respond: Some(Box::new(respond)),
        }
    }

    /// Answers the request with `picture`, or **404** where there is none.
    pub fn served(mut self, picture: Option<&Picture>) {
        if let Some(respond) = self.respond.take() {
            respond(pictured(picture));
        }
    }
}

impl Drop for Imaging {
    fn drop(&mut self) {
        if let Some(respond) = self.respond.take() {
            respond(pictured(None));
        }
    }
}

impl core::fmt::Debug for Imaging {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        formatter
            .debug_struct("Imaging")
            .field("hash", &self.hash)
            .field("answered", &self.respond.is_none())
            .finish()
    }
}

/// The address of the root the protocol serves, as this system's webview
/// loads it, ending in `/`.
#[must_use]
pub fn origin() -> String {
    nc_platform::webview::origin(SCHEME)
}

/// Each extension a file is served with, and the type it is served as.
const TYPES: [(&str, &str); 6] = [
    ("css", "text/css; charset=utf-8"),
    ("js", "text/javascript; charset=utf-8"),
    ("json", "application/json"),
    ("html", "text/html; charset=utf-8"),
    ("svg", "image/svg+xml"),
    ("txt", "text/plain; charset=utf-8"),
];

/// The type a file named `name` is served as, read from its extension; none
/// for an extension outside the list this module serves.
#[must_use]
// allow-logging: `type_of` hands back a type written as a literal in `TYPES`, never text a caller gave
pub fn type_of(name: &str) -> Option<&'static str> {
    let (_, extension) = name.rsplit_once('.')?;
    TYPES
        .iter()
        .find(|(served, _)| *served == extension)
        .map(|(_, kind)| *kind)
}

/// What the protocol answers one request with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Answered {
    /// The bytes at a path the list holds, and the type they are served as.
    Found {
        /// The type, for `Content-Type`.
        kind: &'static str,
        /// The bytes.
        body: Cow<'static, [u8]>,
    },
    /// A path the list does not hold.
    NotFound,
    /// A method other than `GET`.
    NotAllowed,
}

impl Answered {
    /// The status the answer is sent with.
    #[must_use]
    pub const fn status(&self) -> u16 {
        match self {
            Self::Found { .. } => 200,
            Self::NotFound => 404,
            Self::NotAllowed => 405,
        }
    }
}

/// The bytes `path` names under the root, from what this build embeds, and
/// the type they are served as; none for a path the list does not hold.
// allow-logging: `embedded` hands back bytes and a type compiled into this binary — the sheet, the interpreter, the design system's files and `TYPES` — never text a caller gave
fn embedded(path: &str) -> Option<(&'static str, &'static str)> {
    let under = path.strip_prefix('/')?;
    if under == SHEET {
        return Some((crate::sheet::SHEET, "text/css; charset=utf-8"));
    }
    if under == INTERPRETER {
        return Some((
            dioxus_interpreter_js::INTERPRETER_JS,
            "text/javascript; charset=utf-8",
        ));
    }
    if under == SCRIPT {
        return Some((crate::page::SCRIPT, "text/javascript; charset=utf-8"));
    }
    if under == ENHANCES {
        return Some((crate::page::ENHANCES, "text/javascript; charset=utf-8"));
    }
    let name = under.strip_prefix(DIST)?;
    let (_, contents) = noctua_design_dist::FILES
        .iter()
        .find(|(shipped, _)| *shipped == name)?;
    Some((contents, type_of(name)?))
}

/// What the protocol answers a request of `method` for `path`, the
/// address's path as the webview sent it; `document` is what `/` is.
#[must_use]
pub fn answer(method: &str, path: &str, document: &str) -> Answered {
    if method != "GET" {
        return Answered::NotAllowed;
    }
    if path == "/" {
        return Answered::Found {
            kind: "text/html; charset=utf-8",
            body: Cow::Owned(document.as_bytes().to_vec()),
        };
    }
    match embedded(path) {
        Some((contents, kind)) => Answered::Found {
            kind,
            body: Cow::Borrowed(contents.as_bytes()),
        },
        None => Answered::NotFound,
    }
}

/// `answered` as the response the webview is handed.
#[must_use]
pub fn response(answered: Answered) -> wry::http::Response<Cow<'static, [u8]>> {
    let status = answered.status();
    let (kind, body) = match answered {
        Answered::Found { kind, body } => (kind, body),
        Answered::NotFound | Answered::NotAllowed => {
            ("text/plain; charset=utf-8", Cow::Borrowed(&b""[..]))
        }
    };
    let mut response = wry::http::Response::new(body);
    *response.status_mut() =
        wry::http::StatusCode::from_u16(status).unwrap_or(wry::http::StatusCode::NOT_FOUND);
    if let Ok(kind) = wry::http::HeaderValue::from_str(kind) {
        response
            .headers_mut()
            .insert(wry::http::header::CONTENT_TYPE, kind);
    }
    response
}

#[cfg(test)]
mod tests {
    use std::borrow::Cow;

    use super::{
        Answered, DIST, ENHANCES, INTERPRETER, Imaging, PICTURES, Picture, SCRIPT, SHEET, answer,
        blob_of, picture_of, pictured, response, type_of,
    };

    const DOCUMENT: &str = "<!doctype html><html></html>";

    /// The bytes `path` is answered with, which must be found.
    // allow-logging: `found` hands back the type `answer` served, a literal of `TYPES`
    fn found(path: &str) -> (&'static str, Vec<u8>) {
        match answer("GET", path, DOCUMENT) {
            Answered::Found { kind, body } => (kind, body.into_owned()),
            other => panic!("{path} was answered {other:?}"),
        }
    }

    /// The root is the document, the sheet is the interface's, the
    /// interpreter is Dioxus's, and the two scripts are the document's own,
    /// each as the type it is.
    #[test]
    fn the_root_the_sheet_and_the_interpreter_are_served() {
        assert_eq!(
            found("/"),
            ("text/html; charset=utf-8", DOCUMENT.as_bytes().to_vec())
        );
        assert_eq!(
            found(&format!("/{SHEET}")),
            (
                "text/css; charset=utf-8",
                crate::sheet::SHEET.as_bytes().to_vec()
            )
        );
        assert_eq!(
            found(&format!("/{INTERPRETER}")),
            (
                "text/javascript; charset=utf-8",
                dioxus_interpreter_js::INTERPRETER_JS.as_bytes().to_vec()
            )
        );
        for (path, script) in [
            (SCRIPT, crate::page::SCRIPT),
            (ENHANCES, crate::page::ENHANCES),
        ] {
            assert_eq!(
                found(&format!("/{path}")),
                ("text/javascript; charset=utf-8", script.as_bytes().to_vec()),
                "{path}"
            );
        }
    }

    /// Every file the design system ships is served under its own name,
    /// byte for byte, as the type its extension says — and every one has a
    /// type, so a release that ships a kind this list does not know is
    /// named here rather than answered 404 in a window.
    #[test]
    fn every_file_the_design_system_ships_is_served_as_itself() {
        assert!(
            noctua_design_dist::FILES.len() > 1,
            "the design system ships its files"
        );
        for (name, contents) in noctua_design_dist::FILES {
            let kind = type_of(name)
                .unwrap_or_else(|| panic!("the design system ships {name}, of no known type"));
            assert_eq!(
                found(&format!("/{DIST}{name}")),
                (kind, contents.as_bytes().to_vec()),
                "{name}"
            );
        }
    }

    /// A type is read from the last extension alone, and an extension
    /// outside the list has none.
    #[test]
    fn a_type_is_its_extensions() {
        assert_eq!(type_of("scope.css"), Some("text/css; charset=utf-8"));
        assert_eq!(
            type_of("tokens/css/ramp.css"),
            Some("text/css; charset=utf-8")
        );
        assert_eq!(
            type_of("vendor/three-css3d.js"),
            Some("text/javascript; charset=utf-8")
        );
        assert_eq!(
            type_of("palettes/blue-balanced.json"),
            Some("application/json")
        );
        assert_eq!(type_of("favicon.svg"), Some("image/svg+xml"));
        for none in [
            "css",
            "scope",
            "scope.css.exe",
            "fonts/x.woff2",
            "x.CSS",
            "theme.scss",
            "module.mjs",
            "",
        ] {
            assert_eq!(type_of(none), None, "{none}");
        }
    }

    /// A path the list does not hold is not found, however it is written:
    /// nothing is decoded, joined or normalized, so no path escapes into a
    /// file — and a file the design system does not ship, the typefaces its
    /// sheet asks for among them, is not found either.
    #[test]
    fn no_path_outside_the_list_is_found() {
        for path in [
            "",
            "//",
            "/index.html",
            "/dist",
            "/dist/",
            "/dist/scope.css/",
            "/dist//scope.css",
            "/dist/./scope.css",
            "/dist/../sheet.css",
            "/dist/tokens/css/../../scope.css",
            "/dist/%2e%2e/sheet.css",
            "/dist/scope%2ecss",
            "/DIST/scope.css",
            "/dist/SCOPE.CSS",
            "/dist/\\scope.css",
            "dist/scope.css",
            "/../Cargo.toml",
            "/etc/passwd",
            "//etc/passwd",
            "/C:/Windows/win.ini",
            "/sheet.css/",
            "/sheet.css%00",
            "/dioxus/",
            "/dioxus/native.js",
            "/assets/fonts/NotoSans.woff2",
            "/dist/fonts.css?x",
            "/ ",
        ] {
            assert_eq!(
                answer("GET", path, DOCUMENT),
                Answered::NotFound,
                "{path:?}"
            );
        }
    }

    /// A picture is asked for by `/blob/` and a blob's hash exactly — sixty-four
    /// lower-case hexadecimal digits, nothing decoded or joined — and its path
    /// is never one the embedded files answer, so only the daemon answers it.
    #[test]
    fn a_picture_is_asked_for_by_its_blobs_hash_and_nothing_else() {
        let hash = "0123456789abcdef".repeat(4);
        assert_eq!(blob_of(&format!("/blob/{hash}")), Some(hash.as_str()));
        for path in [
            format!("/blob/{}", hash.to_uppercase()),
            format!("/blob/{}", &hash[1..]),
            format!("/blob/{hash}0"),
            format!("/blob/{hash}/"),
            format!("/blob//{hash}"),
            format!("/blob/../{hash}"),
            format!("blob/{hash}"),
            format!("/BLOB/{hash}"),
            format!("/dist/blob/{hash}"),
            format!("/blob/{}g", &hash[1..]),
            "/blob/".to_owned(),
        ] {
            assert_eq!(blob_of(&path), None, "{path}");
        }
        assert_eq!(
            answer("GET", &format!("/blob/{hash}"), DOCUMENT),
            Answered::NotFound,
            "no embedded file answers a picture"
        );
    }

    /// The daemon's answer is a picture only of a type the window serves, its
    /// bytes read back from hex, as many as it says and within the bound —
    /// any other answer none.
    #[test]
    fn a_picture_is_read_from_the_daemons_answer_and_nothing_else_is() {
        let answered = |kind: &str, hex: &str, size: i64| {
            nc_canon::Value::object([
                ("bytes", nc_canon::Value::text(hex)),
                ("size", nc_canon::Value::Integer(size)),
                ("type", nc_canon::Value::text(kind)),
            ])
        };
        for kind in PICTURES {
            assert_eq!(
                picture_of(&answered(kind, "89ff00", 3)),
                Some(Picture {
                    kind,
                    bytes: vec![0x89, 0xff, 0x00]
                })
            );
        }
        let largest = usize::try_from(nc_catalog::KERNEL.ui_image_bytes).expect("fits");
        for refused in [
            answered("image/svg+xml", "3c73", 2),
            answered("text/html", "3c", 1),
            answered("image/png", "8G", 1),
            answered("image/png", "89ff", 3),
            answered("image/png", "89ff", -2),
            answered(
                "image/png",
                &"00".repeat(largest + 1),
                i64::try_from(largest + 1).expect("fits"),
            ),
            nc_canon::Value::Null,
            nc_canon::Value::object([("type", nc_canon::Value::text("image/png"))]),
        ] {
            assert_eq!(picture_of(&refused), None, "{refused:?}");
        }
    }

    /// A picture is served as its type, sniffed past by nothing and kept by
    /// no cache; none is **404**.
    #[test]
    fn a_picture_is_served_as_its_type_and_none_is_not_found() {
        let header = |sent: &wry::http::Response<Cow<'static, [u8]>>, name| {
            sent.headers()
                .get(name)
                .and_then(|value| value.to_str().ok())
                .map(str::to_owned)
        };
        let picture = Picture {
            kind: "image/gif",
            bytes: b"GIF89a".to_vec(),
        };
        let sent = pictured(Some(&picture));
        assert_eq!(sent.status().as_u16(), 200);
        assert_eq!(sent.body().as_ref(), b"GIF89a");
        assert_eq!(
            (
                header(&sent, wry::http::header::CONTENT_TYPE),
                header(&sent, wry::http::header::X_CONTENT_TYPE_OPTIONS),
                header(&sent, wry::http::header::CACHE_CONTROL),
            ),
            (
                Some("image/gif".to_owned()),
                Some("nosniff".to_owned()),
                Some("no-store".to_owned())
            )
        );
        let none = pictured(None);
        assert_eq!(none.status().as_u16(), 404);
        assert!(none.body().is_empty());
    }

    /// A request for a picture is answered once: by what the daemon came
    /// to, or by **404** where it is dropped unanswered — never twice, and
    /// never left hanging.
    #[test]
    fn a_request_for_a_picture_is_answered_once_whatever_comes_of_it() {
        let answered = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
        let waiting = |hash: &str| {
            let answered = std::sync::Arc::clone(&answered);
            Imaging::new(hash, move |sent| {
                answered
                    .lock()
                    .expect("not poisoned")
                    .push(sent.status().as_u16());
            })
        };
        let picture = Picture {
            kind: "image/png",
            bytes: vec![0x89],
        };
        waiting("a").served(Some(&picture));
        waiting("b").served(None);
        drop(waiting("c"));
        assert_eq!(*answered.lock().expect("not poisoned"), [200, 404, 404]);
    }

    /// Only `GET` is answered with bytes; any other method is not allowed,
    /// whatever its path.
    #[test]
    fn only_get_is_answered() {
        for method in ["POST", "PUT", "DELETE", "HEAD", "OPTIONS", "get", ""] {
            for path in ["/", "/sheet.css", "/nothing"] {
                assert_eq!(
                    answer(method, path, DOCUMENT),
                    Answered::NotAllowed,
                    "{method} {path}"
                );
            }
        }
    }

    /// The response carries the answer's status, and the type of what was
    /// found; what was not found is sent with no body.
    #[test]
    fn a_response_carries_the_status_and_the_type() {
        let sent = response(answer("GET", "/sheet.css", DOCUMENT));
        assert_eq!(sent.status().as_u16(), 200);
        assert_eq!(
            sent.headers()
                .get(wry::http::header::CONTENT_TYPE)
                .and_then(|kind| kind.to_str().ok()),
            Some("text/css; charset=utf-8")
        );
        assert_eq!(sent.body(), &Cow::Borrowed(crate::sheet::SHEET.as_bytes()));
        for (answered, status) in [(Answered::NotFound, 404), (Answered::NotAllowed, 405)] {
            let sent = response(answered);
            assert_eq!(sent.status().as_u16(), status);
            assert!(sent.body().is_empty());
        }
    }
}
