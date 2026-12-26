//! What a notice brings along: what it's called, and where it leads.

use std::sync::Arc;

use phone_views::{ComputerKey, FonsoId};

use crate::json::Members;
use crate::limits;
use crate::rows::{Attachment, LeadsTo};
use crate::words::line;

/// `None` for one that names nothing, or more than one thing.
pub(crate) fn read(
    from: &Members<'_>,
    computer: &ComputerKey,
    fonso: Option<&FonsoId>,
) -> Option<Attachment> {
    let places = ["url", "path", "artifact_id"].map(|name| from.id(name));
    let title = from.text("title");
    let title = title.and_then(|title| line(&title, limits::TITLE));
    let (value, fallback, leads) = match places {
        [Some(address), None, None] => {
            let host = host(&address).map(str::to_owned);
            let leads = match host {
                Some(_) => LeadsTo::Web(address.clone()),
                None => LeadsTo::Nowhere,
            };
            (address, host, leads)
        }
        [None, Some(path), None] => {
            let name = file_name(&path).map(str::to_owned);
            let leads = LeadsTo::File {
                computer: computer.clone(),
                fonso: fonso.cloned(),
                path: path.clone(),
            };
            (path, name, leads)
        }
        [None, None, Some(id)] => {
            let leads = LeadsTo::Artifact {
                computer: computer.clone(),
                id: id.clone(),
            };
            (id, None, leads)
        }
        _ => return None,
    };
    let title = title.filter(|title| is_readable(title, &value));
    let title = title.or_else(|| line(&fallback?, limits::TITLE));
    Some(Attachment {
        title: title.map(Arc::from),
        leads,
        mime: from
            .text("mime")
            .and_then(|mime| line(&mime, limits::NAME))
            .map(Arc::from),
    })
}

/// Senders often repeat the thing itself in the place of its title. That says nothing to a person.
fn is_readable(title: &str, value: &str) -> bool {
    title != value.trim() && !is_id(title) && !is_path(title)
}

fn is_id(text: &str) -> bool {
    text.strip_prefix("art_").is_some_and(|rest| {
        let is_of_an_id = |byte: u8| byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'-';
        !rest.is_empty() && rest.bytes().all(is_of_an_id)
    })
}

/// A path of a computer with Windows, such as `C:\garden` or `\\server\garden`.
fn is_of_windows(text: &str) -> bool {
    match text.as_bytes() {
        [b'\\', b'\\', ..] => true,
        [drive, b':', b'\\' | b'/', ..] => drive.is_ascii_alphabetic(),
        _ => false,
    }
}

fn is_path(text: &str) -> bool {
    ["/", "./", "../", "~/"]
        .iter()
        .any(|start| text.starts_with(start))
        || is_of_windows(text)
}

/// The last part of a path, if it's the name of something.
fn file_name(path: &str) -> Option<&str> {
    let is_of_windows = is_of_windows(path);
    let ends = |one: char| one == '/' || (is_of_windows && one == '\\');
    let name = path.trim_end_matches(ends).rsplit(ends).next()?.trim();
    let is_a_drive = is_of_windows && name.ends_with(':');
    (!matches!(name, "" | "." | ".." | "~") && !is_a_drive).then_some(name)
}

/// The host of an address of the web. `None` for every other address: nothing but `http` and `https` is opened.
fn host(address: &str) -> Option<&str> {
    let (scheme, rest) = address.trim().split_once("://")?;
    if !["http", "https"]
        .iter()
        .any(|its| scheme.eq_ignore_ascii_case(its))
    {
        return None;
    }
    let is_end = |one: char| matches!(one, '/' | '?' | '#' | '\\');
    let place = rest.split(is_end).next()?;
    // A name before the host is there to mislead.
    let place = place.rsplit('@').next()?;
    let host = match place.strip_prefix('[') {
        Some(rest) => rest.split(']').next()?,
        None => place.split(':').next()?,
    };
    let is_plain =
        !host.is_empty() && !host.contains(|one: char| one.is_whitespace() || one.is_control());
    is_plain.then_some(host)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_an_address_of_the_web_has_a_host() {
        for (address, its) in [
            ("https://example.com/a?b", Some("example.com")),
            ("HTTP://example.com:8080", Some("example.com")),
            ("https://bank.example@evil.example/", Some("evil.example")),
            ("http://[::1]:80/", Some("::1")),
            ("https://", None),
            ("javascript://example.com", None),
            ("file:///etc/hosts", None),
            ("example.com", None),
        ] {
            assert_eq!(host(address), its, "{address}");
        }
    }

    #[test]
    fn a_file_has_the_last_part_of_its_path_as_its_name() {
        for (path, its) in [
            ("/home/ada/plan.md", Some("plan.md")),
            ("plan.md", Some("plan.md")),
            ("/home/ada/garden/", Some("garden")),
            (r"C:\garden\plan.md", Some("plan.md")),
            (r"/home/ada/a\b.md", Some(r"a\b.md")),
            (r"C:\", None),
            ("/", None),
            ("..", None),
        ] {
            assert_eq!(file_name(path), its, "{path}");
        }
    }
}
