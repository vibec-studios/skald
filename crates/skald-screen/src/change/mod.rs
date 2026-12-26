mod draft;
mod put;

use crate::{Fault, Faults, Kind, read};
use draft::split;
use toml::Value;

#[derive(Clone, Debug, PartialEq)]
pub enum Change {
    Screen { key: String, value: Option<Value> },
    Set { block: String, key: String, value: Option<Value> },
    Add { block: String, kind: Kind, after: Option<String> },
    Remove { block: String },
    Rename { block: String, to: String },
    Copy { block: String, to: String },
    Paste { text: String, block: String, to: String, after: Option<String> },
    Preview { key: String, value: Option<Value> },
    Order { block: String, after: Option<String> },
}

pub fn change(file: &str, text: &str, all: &[Change]) -> Result<String, Faults> {
    let windows = text.contains("\r\n");
    let plain = text.replace("\r\n", "\n");
    let before = read(file, &plain).map_or_else(|f| f.0.len(), |_| 0);
    let fault = |text: String| Faults(vec![Fault { file: file.into(), line: 1, text }]);
    let Some(mut draft) = split(&plain) else { return read(file, &plain).map(|_| plain) };
    for c in all {
        draft.act(c).map_err(fault)?;
    }
    let out: String = draft.pieces.iter().map(|p| p.text.as_str()).collect();
    match read(file, &out) {
        Err(f) if f.0.len() > before => Err(f),
        _ => Ok(if windows { out.replace('\n', "\r\n") } else { out }),
    }
}
pub fn part(text: &str, block: &str) -> Option<String> {
    let draft = split(&text.replace("\r\n", "\n"))?;
    let all: String = draft.own(block).into_iter().map(|i| draft.pieces[i].text.as_str()).collect();
    (!all.is_empty()).then(|| format!("{}\n", all.trim_end()))
}
pub fn heads(text: &str) -> Vec<String> {
    let Some(draft) = split(&text.replace("\r\n", "\n")) else { return vec![] };
    let all: Vec<String> = draft.pieces.into_iter().filter_map(|p| p.block).filter(|b| !b.is_empty()).collect();
    let inside = |b: &str| all.iter().any(|a| b.strip_prefix(a.as_str()).is_some_and(|rest| rest.starts_with('/')));
    all.iter().filter(|b| !inside(b)).cloned().collect()
}
