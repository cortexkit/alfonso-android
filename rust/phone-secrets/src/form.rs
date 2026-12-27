//! The form for a new secret: what stands in its fields, what is wrong with it, and what it asks the vault for.
//!
//! The vault only says "something is wrong". So every rule of it is here, and applied while somebody types: what the form lets
//! through, the vault takes. Of the fields that are sealed the form has only what [`look`](crate::seal::look) has found.

use crate::{
    address::{AddressTrouble, Cleaned, PathTrouble, Rule, clean, clean_path, clean_site, entry},
    deposit::Scope,
    limits,
    list::is_name,
    place::{Place, PlaceKind},
    rows::{AddressField, Field, NameTrouble, SealedField, SecretKind, TextField, TextTrouble},
    seal::{Looked, ValueTrouble},
};

/// Something that the person has done in a form.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Edit {
    /// They want to save another kind of secret. The sealed fields begin empty.
    Kind(SecretKind),
    /// The name.
    Name(String),
    /// The address with this number.
    Address(usize, String),
    /// Its path.
    Path(usize, String),
    /// They have left the address with this number, or its path. Now it's cleaned.
    LeftAddress(usize),
    /// One more address.
    AddAddress,
    /// This one goes.
    RemoveAddress(usize),
    /// Where the key goes.
    Place(PlaceKind),
    /// The name of that place.
    PlaceName(String),
    /// The website with this number.
    Site(usize, String),
    /// They have left it. Now it's cleaned.
    LeftSite(usize),
    /// One more website.
    AddSite,
    /// This one goes.
    RemoveSite(usize),
    /// Something else stands in this sealed field. The value itself stays with the caller.
    Sealed(Field, Looked),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Form {
    pub kind: SecretKind,
    pub name: String,
    addresses: Vec<(String, String)>,
    pub place: PlaceKind,
    place_name: String,
    sites: Vec<String>,
    looked: Vec<(Field, Looked)>,
}

impl Default for Form {
    fn default() -> Self {
        Self {
            kind: SecretKind::Key,
            name: String::new(),
            addresses: vec![Default::default()],
            place: PlaceKind::default(),
            place_name: String::new(),
            sites: vec![String::new()],
            looked: Vec::new(),
        }
    }
}

/// The parts of the page that come from what stands in the fields.
pub(crate) struct Judged {
    pub name: TextField,
    pub addresses: Vec<AddressField>,
    pub needs_certificate: bool,
    pub place_name: TextField,
    pub sites: Vec<TextField>,
    pub sealed: Vec<SealedField>,
    /// What the vault is asked for. `None` while something is missing or wrong.
    pub scope: Option<Scope>,
}

impl Form {
    pub fn apply(&mut self, edit: Edit, is_new: bool) {
        match edit {
            Edit::Kind(SecretKind::Other) => {}
            Edit::Kind(kind) => {
                if self.kind != kind {
                    self.kind = kind;
                    self.is_wiped();
                }
            }
            Edit::Name(name) => self.name = name,
            Edit::Address(index, text) => {
                if let Some(one) = self.addresses.get_mut(index) {
                    one.0 = text;
                }
            }
            Edit::Path(index, text) => {
                if let Some(one) = self.addresses.get_mut(index) {
                    one.1 = text;
                }
            }
            Edit::LeftAddress(index) => {
                if let Some(one) = self.addresses.get_mut(index) {
                    tidy(one, is_new);
                }
            }
            Edit::AddAddress if self.addresses.len() < secret_rules::scope::MAX_RULES => {
                self.addresses.push(Default::default());
            }
            Edit::RemoveAddress(index) if self.addresses.len() > 1 => {
                if index < self.addresses.len() {
                    self.addresses.remove(index);
                }
            }
            Edit::Place(place) => {
                if self.place != place {
                    self.place = place;
                    self.place_name.clear();
                }
            }
            Edit::PlaceName(name) => self.place_name = name,
            Edit::Site(index, text) => {
                if let Some(one) = self.sites.get_mut(index) {
                    *one = text;
                }
            }
            Edit::LeftSite(index) => {
                if let Some(one) = self.sites.get_mut(index)
                    && let Some(Ok(site)) = clean_site(one)
                {
                    *one = site;
                }
            }
            Edit::AddSite if self.sites.len() < secret_rules::scope::MAX_ORIGINS => {
                self.sites.push(String::new());
            }
            Edit::RemoveSite(index) if self.sites.len() > 1 => {
                if index < self.sites.len() {
                    self.sites.remove(index);
                }
            }
            Edit::AddAddress | Edit::RemoveAddress(_) | Edit::AddSite | Edit::RemoveSite(_) => {}
            Edit::Sealed(field, looked) => {
                self.looked.retain(|(one, _)| *one != field);
                self.looked.push((field, looked));
            }
        }
    }

    /// The caller has overwritten the values.
    pub fn is_wiped(&mut self) {
        self.looked.clear();
    }

    /// The person taps "Save" while they are still in an address.
    pub fn leaves_all(&mut self, is_new: bool) {
        self.addresses.iter_mut().for_each(|one| tidy(one, is_new));
        for index in 0..self.sites.len() {
            self.apply(Edit::LeftSite(index), is_new);
        }
        self.name = self.name.trim().to_owned();
    }

    fn fields(&self) -> &'static [Field] {
        match self.kind {
            SecretKind::Key => &[Field::Key],
            SecretKind::Login => &[Field::User, Field::Password, Field::Link],
            SecretKind::Sudo => &[Field::Sudo],
            SecretKind::Other => &[],
        }
    }

    /// `is_taken` says whether the vault has a secret with this name.
    pub fn judge(&self, is_taken: impl Fn(&str) -> bool, is_new: bool) -> Judged {
        let name = self.name.trim();
        let name = TextField {
            text: self.name.as_str().into(),
            trouble: match name {
                "" => None,
                name if name.len() > limits::NAME => {
                    Some(NameTrouble::TooLong { most: limits::NAME })
                }
                name if !is_name(name) => Some(NameTrouble::Form),
                name if is_taken(name) => Some(NameTrouble::Taken),
                _ => None,
            }
            .map(TextTrouble::Name),
        };
        let (addresses, rules) = self.rules(is_new);
        let (sites, origins) = self.origins();
        let place = Place::of(self.place, &self.place_name);
        let place_name = TextField {
            text: self.place_name.as_str().into(),
            trouble: place
                .as_ref()
                .and_then(|place| place.as_ref().err().copied())
                .map(TextTrouble::Place),
        };
        let is_a_header = match (&place, self.place) {
            (Some(Ok(place)), _) => place.is_a_header(),
            (_, kind) => matches!(kind, PlaceKind::Bearer | PlaceKind::Header),
        };
        let sealed: Vec<SealedField> = (self.fields().iter())
            .map(|field| {
                let looked = self.looked(field);
                let never = is_a_header && looked.never_in_a_header && looked.length > 0;
                SealedField {
                    field: field.clone(),
                    is_filled: looked.length > 0,
                    trouble: (looked.trouble).or(never.then_some(ValueTrouble::CantBeSent)),
                    label: None,
                    is_a_file: false,
                    is_plain: false,
                }
            })
            .collect();
        let is_filled = |field: &Field| self.looked(field).length > 0;
        let is_whole = !self.name.trim().is_empty()
            && name.trouble.is_none()
            && sealed.iter().all(|field| field.trouble.is_none())
            && match self.kind {
                SecretKind::Login => is_filled(&Field::User) || is_filled(&Field::Password),
                _ => self.fields().iter().all(is_filled),
            };
        let scope = match self.kind {
            SecretKind::Key => (rules.zip(place.and_then(Result::ok)))
                .map(|(rules, place)| Scope::Key { rules, place }),
            SecretKind::Login => origins.map(|sites| Scope::Login { sites }),
            SecretKind::Sudo => Some(Scope::Sudo),
            SecretKind::Other => None,
        };
        let numbers = (self.addresses.iter())
            .filter_map(|(address, _)| clean(address, is_new)?.ok())
            .any(|cleaned| cleaned.rule.is_number());
        Judged {
            name,
            addresses,
            needs_certificate: self.kind == SecretKind::Key && numbers,
            place_name,
            sites,
            sealed,
            scope: scope.filter(|_| is_whole),
        }
    }

    fn looked(&self, field: &Field) -> Looked {
        let found = self.looked.iter().find(|(one, _)| one == field);
        found.map(|(_, looked)| *looked).unwrap_or_default()
    }

    /// The addresses for the page, and as the vault's rules if all of them are good.
    fn rules(&self, is_new: bool) -> (Vec<AddressField>, Option<Vec<Rule>>) {
        let mut fields = Vec::new();
        let mut rules: Vec<Rule> = Vec::new();
        let mut is_good = true;
        for one in &self.addresses {
            let (address, path) = one;
            let (rule, mut trouble, path_trouble) = match read(one, is_new) {
                None => (None, None, clean_path(path).and_then(Result::err)),
                Some(Ok(rule)) => (Some(rule), None, None),
                Some(Err((trouble, path_trouble))) => (None, trouble, path_trouble),
            };
            let any_below = (rule.as_ref())
                .and_then(|rule| rule.host.strip_prefix("*."))
                .map(Into::into);
            match rule {
                Some(rule) if rules.contains(&rule) => trouble = Some(AddressTrouble::Twice),
                Some(rule) => rules.push(rule),
                None => is_good = false,
            }
            is_good &= trouble.is_none() && path_trouble.is_none();
            fields.push(AddressField {
                address: TextField {
                    text: address.as_str().into(),
                    trouble: trouble.map(TextTrouble::Address),
                },
                path: TextField {
                    text: path.as_str().into(),
                    trouble: path_trouble.map(TextTrouble::Path),
                },
                any_below,
            });
        }
        // In the order of the page. The vault puts them into its own order when it has opened the seal.
        (fields, is_good.then_some(rules))
    }

    fn origins(&self) -> (Vec<TextField>, Option<Vec<String>>) {
        let mut fields = Vec::new();
        let mut sites: Vec<String> = Vec::new();
        let mut is_good = true;
        for text in &self.sites {
            let trouble = match clean_site(text) {
                None => {
                    is_good = false;
                    None
                }
                Some(Ok(site)) if sites.contains(&site) => Some(AddressTrouble::Twice),
                Some(Ok(site)) => {
                    sites.push(site);
                    None
                }
                Some(Err(trouble)) => Some(trouble),
            };
            is_good &= trouble.is_none();
            fields.push(TextField {
                text: text.as_str().into(),
                trouble: trouble.map(TextTrouble::Address),
            });
        }
        (fields, is_good.then_some(sites))
    }
}

type Troubles = (Option<AddressTrouble>, Option<PathTrouble>);

/// An address with its path as one rule. A path that was pasted with the address counts more than the one in the field below:
/// it's the newer one. `None` if there's no address.
fn read((address, path): &(String, String), is_new: bool) -> Option<Result<Rule, Troubles>> {
    let cleaned = match clean(address, is_new)? {
        Ok(cleaned) => cleaned,
        Err(trouble) => {
            return Some(Err((Some(trouble), clean_path(path).and_then(Result::err))));
        }
    };
    let Cleaned { mut rule, has_path } = cleaned;
    if !has_path {
        match clean_path(path) {
            None => {}
            Some(Ok(path)) => rule.path = path,
            Some(Err(trouble)) => return Some(Err((None, Some(trouble)))),
        }
    }
    let checked = entry(&rule, is_new).map_err(|trouble| (Some(trouble), None));
    Some(checked.map(|()| rule))
}

/// Puts the cleaned address and its path into their fields. One that can't be used stays as it was typed.
fn tidy(one: &mut (String, String), is_new: bool) {
    if let Some(Ok(rule)) = read(one, is_new) {
        *one = (rule.address(), rule.path);
    } else if let Some(Ok(path)) = clean_path(&one.1) {
        one.1 = path;
    }
}
