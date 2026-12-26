//! The cards that the makers of the tools have drawn for their calls. What is kept, and for how long, is decided in `phone-display`.

use rusqlite::{Connection, OptionalExtension as _, params};

use super::Cache;
use crate::error::Error;
use crate::sent::lock;

/// What a maker has for a version of a tool, without its body.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeptCardView {
    /// The version of the tool.
    pub pin: String,
    /// How often its maker has made it better.
    pub revision: u64,
    /// The template of its row, by its digest.
    pub row: Option<String>,
    /// The template of its page.
    pub page: Option<String>,
}

/// Everything that is kept of cards, without the bytes.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct KeptCards {
    /// The views, the longest unused first.
    pub views: Vec<KeptCardView>,
    /// The digests of the templates.
    pub templates: Vec<String>,
}

/// The bytes of some of them, each with its name. What isn't there is left out.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CardBytes {
    /// The bodies of views, by their pins.
    pub views: Vec<(String, Vec<u8>)>,
    /// Templates, by their digests.
    pub templates: Vec<(String, Vec<u8>)>,
}

/// A number that is higher than all before. The time of day can be set back.
const NEXT_USE: &str = "(SELECT coalesce(max(used), 0) + 1 FROM card_views)";

impl Cache {
    /// Keeps a view in the place of the one that its pin has. It counts as the one used last.
    pub fn keep_card_view(&self, view: &KeptCardView, body: &[u8]) -> Result<(), Error> {
        let query = format!(
            "REPLACE INTO card_views (pin, revision, row_template, page_template, used, body)
             VALUES (?1, ?2, ?3, ?4, {NEXT_USE}, ?5)"
        );
        // SQLite has no larger number. A maker never gets there.
        let revision = i64::try_from(view.revision).unwrap_or(i64::MAX);
        self.change(|transaction| {
            transaction.execute(
                &query,
                params![view.pin, revision, view.row, view.page, body],
            )?;
            Ok(())
        })
    }

    /// Keeps a template.
    pub fn keep_card_template(&self, digest: &str, template: &[u8]) -> Result<(), Error> {
        self.change(|transaction| {
            let query = "REPLACE INTO card_templates (digest, template) VALUES (?1, ?2)";
            transaction.execute(query, params![digest, template])?;
            Ok(())
        })
    }

    /// Deletes these views and templates. One that isn't there is no failure.
    pub fn drop_cards(&self, views: &[&str], templates: &[&str]) -> Result<(), Error> {
        self.change(|transaction| {
            for pin in views {
                transaction.execute("DELETE FROM card_views WHERE pin = ?1", [pin])?;
            }
            for digest in templates {
                transaction.execute("DELETE FROM card_templates WHERE digest = ?1", [digest])?;
            }
            Ok(())
        })
    }

    /// Reads the bytes of these, and notes that the views were used.
    pub fn card_bytes(&self, views: &[&str], templates: &[&str]) -> Result<CardBytes, Error> {
        let read = |connection: &Connection, query: &str, names: &[&str]| {
            let mut query = connection.prepare(query)?;
            let mut found = Vec::new();
            for name in names {
                let bytes = query.query_row([name], |row| row.get(0)).optional()?;
                found.extend(bytes.map(|bytes| ((*name).to_owned(), bytes)));
            }
            Ok::<_, Error>(found)
        };
        let found = match &*lock(&self.file) {
            Some(file) => file.read(|connection| {
                Ok(CardBytes {
                    views: read(
                        connection,
                        "SELECT body FROM card_views WHERE pin = ?1",
                        views,
                    )?,
                    templates: read(
                        connection,
                        "SELECT template FROM card_templates WHERE digest = ?1",
                        templates,
                    )?,
                })
            })?,
            None => CardBytes::default(),
        };
        if !found.views.is_empty() {
            let query = format!("UPDATE card_views SET used = {NEXT_USE} WHERE pin = ?1");
            // Without it a view only goes a little earlier than it had to.
            let _ = self.change(|transaction| {
                for (pin, _) in &found.views {
                    transaction.execute(&query, [pin])?;
                }
                Ok(())
            });
        }
        Ok(found)
    }
}

pub(super) fn read(connection: &Connection) -> Result<KeptCards, Error> {
    let mut query = connection.prepare(
        "SELECT pin, revision, row_template, page_template FROM card_views ORDER BY used",
    )?;
    let views = query.query_map([], |row| {
        let revision: i64 = row.get(1)?;
        Ok(KeptCardView {
            pin: row.get(0)?,
            revision: u64::try_from(revision).unwrap_or_default(),
            row: row.get(2)?,
            page: row.get(3)?,
        })
    })?;
    let views = views.collect::<Result<_, _>>()?;
    let mut query = connection.prepare("SELECT digest FROM card_templates ORDER BY digest")?;
    let templates = query.query_map([], |row| row.get(0))?;
    Ok(KeptCards {
        views,
        templates: templates.collect::<Result<_, _>>()?,
    })
}
