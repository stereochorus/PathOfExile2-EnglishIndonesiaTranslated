//! translations.json: the mod content.
use serde::Deserialize;
use std::collections::HashMap;

#[derive(Deserialize)]
pub struct Table {
    /// fixed row width in bytes (used to detect game updates that change the table layout)
    pub width: usize,
    /// byte offsets of the string columns to translate
    pub columns: Vec<usize>,
    /// byte offset of the Id string column, used with `keep_id`
    pub id_column: Option<usize>,
    /// rows whose Id matches this regex are left in English
    pub keep_id: Option<String>,
}

#[derive(Deserialize)]
pub struct Package {
    pub name: String,
    pub version: String,
    /// language folder that is replaced, e.g. "thai"
    pub slot: String,
    /// lang "<x>" blocks removed from stat descriptions so they fall back to English
    pub stat_lang: String,
    pub tables: HashMap<String, Table>,
    /// English text -> Indonesian text
    pub strings: HashMap<String, String>,
}
