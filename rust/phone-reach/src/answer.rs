//! Reads the answer of a computer once, and makes everything that the pages show of it.

use std::{collections::HashMap, sync::Arc};

use serde_json::{Map, Value};

use crate::page::{Because, GroupRow, Is, ServiceRow, Stands, Thing, Title};

/// A whole answer in bytes. A computer that sends more is broken, and the phone has little memory.
const ANSWER: usize = 4 * 1024 * 1024;

#[derive(Debug, Default)]
pub(crate) struct Answer {
    pub rows: Arc<[ServiceRow]>,
    pub services: HashMap<Arc<str>, Service>,
    pub unreadable: u32,
}

#[derive(Debug)]
pub(crate) struct Service {
    pub title: Title,
    pub rows: Arc<[GroupRow]>,
    pub things: Arc<[Thing]>,
    pub groups: HashMap<Arc<str>, Group>,
}

#[derive(Debug)]
pub(crate) struct Group {
    pub title: Title,
    pub things: Arc<[Thing]>,
}

/// Names one thing of any service. The surface is the way on which it's reached: two things can differ in that alone.
type Name<'a> = (&'a str, &'a str, &'a str);

/// An answer that is read member by member, so that one broken entry doesn't cost its neighbours.
struct Reader<'a> {
    titles: HashMap<&'a str, Title>,
    all: HashMap<Name<'a>, &'a Map<String, Value>>,
    unreadable: u32,
}

/// `None` if it isn't an answer about services at all.
pub(crate) fn read(body: &[u8]) -> Option<Answer> {
    if body.len() > ANSWER {
        return None;
    }
    let answer: Value = serde_json::from_slice(body).ok()?;
    let answer = answer.get("result").unwrap_or(&answer);
    let sent = answer.get("modules")?.as_array()?;
    let mut reader = Reader {
        titles: HashMap::new(),
        all: HashMap::new(),
        unreadable: 0,
    };
    let services = reader.services(sent);
    for (id, service) in &services {
        reader.takes_in(id, service);
    }
    let mut rows = Vec::with_capacity(services.len());
    let mut all = HashMap::with_capacity(services.len());
    for (id, service) in services {
        let title = reader.titles[id].clone();
        let id: Arc<str> = id.into();
        rows.push(ServiceRow {
            id: id.clone(),
            title: title.clone(),
            stands: service_stands(service),
        });
        all.insert(id.clone(), reader.service(&id, title, service));
    }
    Some(Answer {
        rows: rows.into(),
        services: all,
        unreadable: reader.unreadable,
    })
}

impl<'a> Reader<'a> {
    /// The services with their ids. A second one with the same id is as good as unreadable: nobody can say which of them counts.
    fn services(&mut self, sent: &'a [Value]) -> Vec<(&'a str, &'a Map<String, Value>)> {
        let mut services = Vec::new();
        for service in sent {
            let service = service.as_object();
            let id = service.and_then(|it| filled(it, "module"));
            let (Some(service), Some(id)) = (service, id) else {
                self.unreadable += 1;
                continue;
            };
            if self.titles.contains_key(id) {
                self.unreadable += 1;
                continue;
            }
            self.titles.insert(id, title(service, "display_name", id));
            services.push((id, service));
        }
        services
    }

    /// Remembers all things of a service, for those that need one of them.
    fn takes_in(&mut self, service: &'a str, from: &'a Map<String, Value>) {
        let groups = objects(from, "groups").chain([from]);
        for thing in groups.flat_map(|group| objects(group, "operations")) {
            if let Some((surface, name)) = names(thing) {
                self.all.entry((service, surface, name)).or_insert(thing);
            }
        }
    }

    fn service(&mut self, id: &str, title: Title, from: &Map<String, Value>) -> Service {
        let mut rows = Vec::new();
        let mut groups = HashMap::new();
        for group in self.list(from, "groups") {
            let group = group.as_object();
            let its = group.and_then(|it| filled(it, "id"));
            let (Some(group), Some(its)) = (group, its.filter(|its| !groups.contains_key(*its)))
            else {
                self.unreadable += 1;
                continue;
            };
            let group_title = self::title(group, "title", its);
            rows.push(GroupRow {
                id: its.into(),
                title: group_title.clone(),
                detail: detail(group),
                stands: stands(group),
            });
            let things = self.things(id, &title, group);
            groups.insert(
                its.into(),
                Group {
                    title: group_title,
                    things,
                },
            );
        }
        Service {
            rows: rows.into(),
            things: self.things(id, &title, from),
            groups,
            title,
        }
    }

    fn things(&mut self, service: &str, title: &Title, from: &Map<String, Value>) -> Arc<[Thing]> {
        let mut things: Vec<Thing> = Vec::new();
        for thing in self.list(from, "operations") {
            let thing = thing.as_object();
            let Some((thing, (surface, name))) = thing.and_then(|it| Some((it, names(it)?))) else {
                self.unreadable += 1;
                continue;
            };
            let id = format!("{surface} {name}");
            if things.iter().any(|known| *known.id == *id) {
                self.unreadable += 1;
                continue;
            }
            things.push(Thing {
                id: id.into(),
                title: self::title(thing, "title", name),
                detail: detail(thing),
                is: match text(thing, "state") {
                    Some("on") => Is::On,
                    Some("off") => Is::Off,
                    Some("unavailable") => Is::NotThere(self.because(service, title, thing)),
                    _ => Is::NotKnown,
                },
            });
        }
        things.into()
    }

    fn because(&self, service: &str, title: &Title, thing: &Map<String, Value>) -> Because {
        match text(thing, "reason") {
            Some("module_not_running") => Because::NotRunning(title.clone()),
            Some("release_build_required") => Because::OnlyInRelease,
            Some("requires_unavailable") => self.needs(service, thing),
            _ => Because::NotSaid,
        }
    }

    /// What is missing: the things of the same service by their own names, and those of another one by the name of that service. Each
    /// name counts once.
    fn needs(&self, service: &str, thing: &Map<String, Value>) -> Because {
        let mut missing: Vec<Title> = Vec::new();
        for needed in objects(thing, "requires") {
            let (Some(of), Some(name)) = (filled(needed, "module"), filled(needed, "name")) else {
                continue;
            };
            // Without a surface the computer couldn't find it, or found several.
            let found =
                text(needed, "surface").and_then(|surface| self.all.get(&(of, surface, name)));
            if found.is_some_and(|found| text(found, "state") == Some("on")) {
                continue;
            }
            let title = if of == service {
                found.map_or_else(
                    || Title::Code(name.into()),
                    |found| title(found, "title", name),
                )
            } else {
                let known = self.titles.get(of).cloned();
                known.unwrap_or_else(|| Title::Code(of.into()))
            };
            if !missing.contains(&title) {
                missing.push(title);
            }
        }
        let more = missing.len().saturating_sub(1);
        match missing.into_iter().next() {
            Some(first) => Because::Needs { first, more },
            None => Because::NotSaid,
        }
    }

    /// The entries under this name. None at all is fine, and something else than a list isn't.
    fn list<'v>(&mut self, from: &'v Map<String, Value>, name: &str) -> &'v [Value] {
        match from.get(name) {
            None | Some(Value::Null) => &[],
            Some(Value::Array(list)) => list,
            Some(_) => {
                self.unreadable += 1;
                &[]
            }
        }
    }
}

fn service_stands(service: &Map<String, Value>) -> Option<Stands> {
    let stands = stands(service);
    let is_view_only = service.get("view_only") == Some(&Value::Bool(true));
    match stands {
        Some(Stands::AllOn | Stands::SomeOn) if is_view_only => Some(Stands::ViewOnly),
        _ => stands,
    }
}

fn stands(from: &Map<String, Value>) -> Option<Stands> {
    match text(from, "state")? {
        "on" => Some(Stands::AllOn),
        "mixed" => Some(Stands::SomeOn),
        "off" => Some(Stands::Off),
        _ => None,
    }
}

/// The surface and the name of a thing.
fn names(thing: &Map<String, Value>) -> Option<(&str, &str)> {
    Some((text(thing, "surface")?, filled(thing, "name")?))
}

fn title(from: &Map<String, Value>, member: &str, name: &str) -> Title {
    match filled(from, member) {
        Some(words) => Title::Words(words.into()),
        None => Title::Code(name.into()),
    }
}

fn detail(from: &Map<String, Value>) -> Option<Arc<str>> {
    filled(from, "description").map(Into::into)
}

fn objects<'a>(
    from: &'a Map<String, Value>,
    name: &str,
) -> impl Iterator<Item = &'a Map<String, Value>> + use<'a> {
    let list = from.get(name).and_then(Value::as_array);
    list.into_iter().flatten().filter_map(Value::as_object)
}

fn text<'a>(from: &'a Map<String, Value>, name: &str) -> Option<&'a str> {
    from.get(name)?.as_str()
}

fn filled<'a>(from: &'a Map<String, Value>, name: &str) -> Option<&'a str> {
    text(from, name).filter(|text| !text.trim().is_empty())
}
