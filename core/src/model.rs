//! Книга в том виде, в каком с ней работает окно программы.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Serialize, Deserialize, Default, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Author {
    pub first: String,
    pub middle: String,
    pub last: String,
    pub nick: String,
    /// Номер автора в исходном файле: по нему сохраняются сайт, почта и прочее.
    pub src: Option<usize>,
}

#[derive(Serialize, Deserialize, Default, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Info {
    pub title: String,
    pub authors: Vec<Author>,
    pub year: String,
    pub lang: String,
    pub genre: String,
    pub series: String,
    pub num: String,
    pub ann: String,
}

/// Исходный заголовок и атрибуты раздела. Пока заголовок не меняли, он пишется как был.
#[derive(Serialize, Deserialize, Default, Clone, Debug)]
#[serde(default)]
pub struct Src {
    pub at: String,
    pub xml: String,
    pub orig: String,
    pub notes: Vec<String>,
}

#[derive(Serialize, Deserialize, Default, Clone, Debug)]
#[serde(default)]
pub struct Chapter {
    pub id: String,
    pub title: String,
    /// Абзацы: `<p>`, подзаголовки `<h3>`, неизвестные блоки `<div data-raw="…">`.
    pub html: String,
    pub kids: Vec<Chapter>,
    pub src: Option<Src>,
}

/// Кусок fb2, который редактор показывает, но не правит.
#[derive(Serialize, Deserialize, Default, Clone, Debug)]
#[serde(default)]
pub struct Raw {
    pub kind: String,
    pub xml: String,
    pub html: String,
    pub notes: Vec<String>,
}

#[derive(Serialize, Deserialize, Default, Clone, Debug)]
#[serde(default)]
pub struct NoteSrc {
    /// id сноски в самом файле.
    pub xid: String,
    pub title: String,
    pub xml: String,
    pub orig: String,
    /// В тексте сноски есть оформление, которое пропадёт при правке.
    pub rich: bool,
    /// На сноску никто не ссылался, но выбрасывать её нельзя.
    pub keep: bool,
}

/// Всё из исходного файла, чего нет в окне программы.
#[derive(Serialize, Deserialize, Default, Clone, Debug)]
#[serde(default)]
pub struct Extra {
    pub desc: String,
    pub styles: Vec<String>,
    pub body_at: String,
    pub head: Vec<String>,
    pub head_title: String,
    pub pre: Vec<String>,
    pub notes_at: String,
    pub notes_head: Vec<String>,
    pub other: Vec<String>,
    pub raws: BTreeMap<String, Raw>,
    pub notes: BTreeMap<String, NoteSrc>,
    pub bins: Vec<String>,
}

#[derive(Serialize, Deserialize, Default, Clone, Debug)]
pub struct Bin {
    pub t: String,
    pub d: String,
}

#[derive(Serialize, Deserialize, Default, Clone, Debug)]
#[serde(default)]
pub struct Doc {
    pub book: Info,
    pub cover: String,
    pub ch: Vec<Chapter>,
    pub notes: BTreeMap<String, String>,
    pub x: Extra,
    pub imgs: BTreeMap<String, Bin>,
}

#[derive(Serialize, Default, Debug)]
pub struct Opened {
    pub doc: Doc,
    pub encoding: String,
    pub warnings: Vec<String>,
}
