//! Where in a request a key goes.

use crate::limits;

/// Where in a request a key goes. The vault has a word for each.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Place {
    /// The header `Authorization`, as a bearer token.
    Bearer,
    /// It's the password of an ordinary sign-in with this user.
    SignIn(String),
    /// The header with this name.
    Header(String),
    /// The query parameter with this name.
    Query(String),
    /// The field of a JSON body at this place, for example `/auth/token`.
    Json(String),
}

/// The five places without their names.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PlaceKind {
    /// [`Place::Bearer`], the usual one. It has no name.
    #[default]
    Bearer,
    /// [`Place::SignIn`].
    SignIn,
    /// [`Place::Header`].
    Header,
    /// [`Place::Query`].
    Query,
    /// [`Place::Json`].
    Json,
}

/// What is wrong with the name of a place.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlaceTrouble {
    /// It holds a character that such a name can't have, or doesn't begin as it has to.
    Form,
    /// It's too long.
    TooLong {
        /// So many bytes are taken.
        most: usize,
    },
    /// The vault puts no key into this header.
    Forbidden,
}

const FORBIDDEN: [&str; 4] = ["host", "cookie", "content-length", "authorization"];

impl Place {
    /// `None` if a name is needed and missing.
    pub(crate) fn of(kind: PlaceKind, name: &str) -> Option<Result<Self, PlaceTrouble>> {
        if kind == PlaceKind::Bearer {
            return Some(Ok(Self::Bearer));
        }
        let name = name.trim();
        if name.is_empty() {
            return None;
        }
        let place = match kind {
            PlaceKind::Bearer => Self::Bearer,
            PlaceKind::SignIn => Self::SignIn(name.to_owned()),
            PlaceKind::Header => Self::Header(name.to_owned()),
            PlaceKind::Query => Self::Query(name.to_owned()),
            PlaceKind::Json => Self::Json(name.to_owned()),
        };
        Some(place.trouble().map_or(Ok(place), Err))
    }

    fn trouble(&self) -> Option<PlaceTrouble> {
        let (name, most, is_fine) = match self {
            Self::Bearer => return None,
            Self::SignIn(name) => {
                let fine = |b: u8| b.is_ascii_alphanumeric() || b"._@+-".contains(&b);
                (name, limits::SIGN_IN_USER, name.bytes().all(fine))
            }
            Self::Header(name) => {
                let fine = |b: u8| b.is_ascii_alphanumeric() || b"!#$%&'*+-.^_`|~".contains(&b);
                (name, limits::PLACE_NAME, name.bytes().all(fine))
            }
            Self::Query(name) => {
                let fine = |b: u8| b.is_ascii_alphanumeric() || b"._-".contains(&b);
                (name, limits::PLACE_NAME, name.bytes().all(fine))
            }
            Self::Json(name) => {
                let escapes = (name.split('~').skip(1))
                    .all(|after| after.starts_with('0') || after.starts_with('1'));
                let is_fine =
                    name.starts_with('/') && escapes && name.bytes().all(|b| b.is_ascii_graphic());
                (name, limits::POINTER, is_fine)
            }
        };
        if name.is_empty() || !is_fine {
            return Some(PlaceTrouble::Form);
        }
        if name.len() > most {
            return Some(PlaceTrouble::TooLong { most });
        }
        let is_header = matches!(self, Self::Header(_));
        (is_header && FORBIDDEN.iter().any(|one| one.eq_ignore_ascii_case(name)))
            .then_some(PlaceTrouble::Forbidden)
    }

    /// Whether the key stands in a header as it is.
    pub(crate) fn is_a_header(&self) -> bool {
        matches!(self, Self::Bearer | Self::Header(_))
    }

    /// The vault's word for it.
    pub(crate) fn wire(&self) -> String {
        match self {
            Self::Bearer => "authorization_bearer".to_owned(),
            Self::SignIn(name) => format!("authorization_basic:{name}"),
            Self::Header(name) => format!("header:{name}"),
            Self::Query(name) => format!("query:{name}"),
            Self::Json(name) => format!("json_pointer:{name}"),
        }
    }

    /// `None` for a word that this version doesn't know.
    pub(crate) fn read(wire: &str) -> Option<Self> {
        if wire == "authorization_bearer" {
            return Some(Self::Bearer);
        }
        let (kind, name) = wire.split_once(':')?;
        let name = name.to_owned();
        let place = match kind {
            "authorization_basic" => Self::SignIn(name),
            "header" => Self::Header(name),
            "query" => Self::Query(name),
            "json_pointer" => Self::Json(name),
            _ => return None,
        };
        place.trouble().is_none().then_some(place)
    }
}
