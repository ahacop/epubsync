//! The metadata record and the text numbers: the fields the library and
//! the file both hold.

use serde::{Deserialize, Serialize};

use crate::opf::Opf;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Author {
    pub name: String,
    pub sort: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Series {
    pub name: String,
    pub number: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Metadata {
    pub title: String,
    pub authors: Vec<Author>,
    /// The tags, which the file holds as one `dc:subject` each. Each is in
    /// the form `normalize_tag` gives, none is empty, and no two are the
    /// same. `clean_tags` makes a list so.
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub series: Option<Series>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub publisher: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

impl Metadata {
    /// Builds the record from a parsed OPF. `make_sort` gives the sort name
    /// for a creator the file has none for.
    pub(crate) fn from_opf(opf: &Opf, make_sort: impl Fn(&str) -> String) -> Metadata {
        Metadata {
            title: opf
                .title
                .as_ref()
                .map(|t| t.value.clone())
                .unwrap_or_default(),
            authors: opf
                .creators
                .iter()
                .map(|c| Author {
                    name: c.name.clone(),
                    sort: c
                        .sort()
                        .map(str::to_string)
                        .unwrap_or_else(|| make_sort(&c.name)),
                })
                .collect(),
            tags: clean_tags(opf.subjects.iter().map(|s| &s.value)),
            series: opf.series.as_ref().map(|s| Series {
                name: s.name().to_string(),
                number: s.number(),
            }),
            publisher: opf
                .publisher
                .as_ref()
                .map(|p| p.value.clone())
                .filter(|p| !p.is_empty()),
            description: opf
                .description
                .as_ref()
                .map(|d| d.value.clone())
                .filter(|d| !d.is_empty()),
        }
    }
}

/// The tags in the form `normalize_tag` gives, in the order given, without
/// the empty ones and without a tag that an earlier one equals.
pub fn clean_tags<T: AsRef<str>>(tags: impl IntoIterator<Item = T>) -> Vec<String> {
    let mut clean: Vec<String> = Vec::new();
    for tag in tags {
        let tag = normalize_tag(tag.as_ref());
        if !tag.is_empty() && !clean.contains(&tag) {
            clean.push(tag);
        }
    }
    clean
}

/// A tag in the one form the library holds: lower case, with a dash in
/// place of each run of characters that are not letters or digits, and no
/// dash at either end. An apostrophe is dropped and makes no dash.
/// "Optimism -- Fiction" is `optimism-fiction` and "Children's stories"
/// is `childrens-stories`.
pub fn normalize_tag(tag: &str) -> String {
    let mut out = String::new();
    let letters = tag
        .chars()
        .filter(|c| !matches!(c, '\'' | '’'))
        .flat_map(char::to_lowercase);
    for c in letters {
        if c.is_alphanumeric() {
            out.push(c);
        } else if !out.is_empty() && !out.ends_with('-') {
            out.push('-');
        }
    }
    out.truncate(out.trim_end_matches('-').len());
    out
}

/// Numbers about the book's text. A Standard Ebooks file carries them in
/// its OPF as `schema:wordCount` and `schema:educationalLevel`. Every
/// other file gets them measured at import, and the app writes them into
/// the file in that same form.
#[derive(Debug, Clone, PartialEq, Default, Serialize)]
pub struct Stats {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub word_count: Option<u64>,
    /// The Flesch reading ease score: 0 to 100, higher is easier.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reading_ease: Option<f64>,
}

impl Stats {
    /// The numbers the file carries. An element whose text is not a number
    /// counts as absent.
    pub(crate) fn from_opf(opf: &Opf) -> Stats {
        Stats {
            word_count: opf
                .word_count
                .as_ref()
                .and_then(|e| e.value.trim().parse().ok()),
            reading_ease: opf
                .reading_ease
                .as_ref()
                .and_then(|e| e.value.trim().parse().ok()),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.word_count.is_none() && self.reading_ease.is_none()
    }
}

/// Formats a series number the way Calibre does: no decimals for a whole
/// number, else as written.
pub fn format_series_number(n: f64) -> String {
    if n.fract() == 0.0 {
        format!("{n:.0}")
    } else {
        n.to_string()
    }
}
