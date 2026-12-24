//! Данные о книге. Меняются только те поля, которые человек правил,
//! остальное описание (переводчик, издательство, история) остаётся нетронутым.

use crate::model::{Author, Info};
use crate::xml::{Elem, Node};

const ORDER: &[&str] = &[
    "genre", "author", "book-title", "annotation", "keywords", "date", "coverpage", "lang",
    "src-lang", "translator", "sequence",
];
const AUTHOR: &[&str] = &["first-name", "middle-name", "last-name", "nickname", "home-page", "email", "id"];

fn insert(parent: &mut Elem, order: &[&str], e: Elem) {
    let rank = |n: &str| order.iter().position(|o| *o == n).unwrap_or(order.len());
    let r = rank(&e.name);
    let at = parent
        .kids
        .iter()
        .position(|k| matches!(k, Node::El(x) if rank(&x.name) > r))
        .unwrap_or(parent.kids.len());
    parent.kids.insert(at, Node::El(e));
}

/// Заменяет первый элемент с таким именем, вставляет на положенное место или убирает.
fn put(parent: &mut Elem, order: &[&str], name: &str, e: Option<Elem>) {
    let at = parent.kids.iter().position(|k| matches!(k, Node::El(x) if x.name == name));
    match (at, e) {
        (Some(i), Some(e)) => parent.kids[i] = Node::El(e),
        (Some(i), None) => {
            parent.kids.remove(i);
        }
        (None, Some(e)) => insert(parent, order, e),
        (None, None) => {}
    }
}

fn author(e: &Elem, src: usize) -> Author {
    let t = |n: &str| e.child(n).map(|x| x.text()).unwrap_or_default();
    Author { first: t("first-name"), middle: t("middle-name"), last: t("last-name"), nick: t("nickname"), src: Some(src) }
}

pub fn lines(e: &Elem, out: &mut Vec<String>) {
    let mut loose = String::new();
    for k in &e.kids {
        match k {
            Node::Text(t) => loose.push_str(t),
            Node::El(x) if matches!(x.name.as_str(), "p" | "v" | "subtitle" | "text-author" | "td" | "th" | "date") => {
                out.push(x.text())
            }
            Node::El(x) if matches!(x.name.as_str(), "strong" | "emphasis" | "a" | "style" | "sub" | "sup" | "code" | "strikethrough") => {
                loose.push_str(&x.text())
            }
            Node::El(x) => lines(x, out),
        }
    }
    let loose = crate::xml::squash(&loose);
    if !loose.trim().is_empty() {
        out.push(loose.trim().to_string());
    }
}

pub fn extract(desc: &Elem) -> (Info, String) {
    let empty = Elem::new("title-info");
    let ti = desc.child("title-info").unwrap_or(&empty);
    let t = |n: &str| ti.child(n).map(|x| x.text()).unwrap_or_default();
    let mut ann = vec![];
    if let Some(a) = ti.child("annotation") {
        lines(a, &mut ann);
    }
    ann.retain(|l| !l.is_empty());
    let seq = |k: &str| ti.child("sequence").and_then(|s| s.get(k)).unwrap_or("").to_string();
    let mut year = t("date");
    if year.is_empty() {
        year = ti.child("date").and_then(|d| d.get("value")).unwrap_or("").to_string();
    }
    let cover = ti
        .child("coverpage")
        .and_then(|c| c.child("image"))
        .and_then(|i| i.get("l:href"))
        .map(|h| h.trim_start_matches('#').to_string())
        .unwrap_or_default();
    let info = Info {
        title: t("book-title"),
        authors: ti.els().filter(|e| e.name == "author").enumerate().map(|(i, e)| author(e, i)).collect(),
        year,
        lang: t("lang"),
        genre: t("genre"),
        series: seq("name"),
        num: seq("number"),
        ann: ann.join("\n"),
    };
    (info, cover)
}

pub fn patch(desc: &mut Elem, new: &Info, cover: &str) {
    if desc.child("title-info").is_none() {
        desc.kids.insert(0, Node::El(Elem::new("title-info")));
    }
    let (old, old_cover) = extract(desc);
    let ti = desc.child_mut("title-info").unwrap();
    let mut simple = |name: &str, a: &str, b: &str, must: bool| {
        let b = b.trim();
        if a != b || (must && ti.child(name).is_none()) {
            put(ti, ORDER, name, (must || !b.is_empty()).then(|| Elem::with_text(name, b)));
        }
    };
    simple("genre", &old.genre, if new.genre.is_empty() { "prose_contemporary" } else { &new.genre }, true);
    simple("book-title", &old.title, &new.title, true);
    simple("date", &old.year, &new.year, false);
    simple("lang", &old.lang, if new.lang.is_empty() { "ru" } else { &new.lang }, true);

    if old.ann != new.ann.trim() {
        let mut a = Elem::new("annotation");
        for l in new.ann.lines().filter(|l| !l.trim().is_empty()) {
            a = a.kid(Elem::with_text("p", l.trim()));
        }
        put(ti, ORDER, "annotation", (!a.kids.is_empty()).then_some(a));
    }
    if old_cover != cover {
        let c = Elem::new("coverpage").kid(Elem::new("image").attr("l:href", &format!("#{cover}")));
        put(ti, ORDER, "coverpage", (!cover.is_empty()).then_some(c));
    }
    if old.series != new.series.trim() || old.num != new.num.trim() {
        let mut s = ti.child("sequence").cloned().unwrap_or_else(|| Elem::new("sequence"));
        s.set("name", new.series.trim());
        s.attrs.retain(|a| a.0 != "number");
        if !new.num.trim().is_empty() && new.num.trim().chars().all(|c| c.is_ascii_digit()) {
            s.set("number", new.num.trim());
        }
        put(ti, ORDER, "sequence", (!new.series.trim().is_empty()).then_some(s));
    }

    let blank = |a: &Author| [&a.first, &a.middle, &a.last, &a.nick].iter().all(|s| s.trim().is_empty());
    let authors: Vec<Author> = new.authors.iter().filter(|a| !blank(a)).cloned().collect();
    if old.authors != authors || authors.is_empty() {
        let src: Vec<Elem> = ti.els().filter(|e| e.name == "author").cloned().collect();
        ti.kids.retain(|k| !matches!(k, Node::El(e) if e.name == "author"));
        for a in &authors {
            let from = a.src.and_then(|i| src.get(i).cloned());
            let was = from.as_ref().map(|e| author(e, 0)).unwrap_or_default();
            let mut e = from.unwrap_or_else(|| Elem::new("author"));
            for (n, x, y) in [
                ("first-name", &was.first, &a.first),
                ("middle-name", &was.middle, &a.middle),
                ("last-name", &was.last, &a.last),
                ("nickname", &was.nick, &a.nick),
            ] {
                if x != y.trim() {
                    put(&mut e, AUTHOR, n, (!y.trim().is_empty()).then(|| Elem::with_text(n, y.trim())));
                }
            }
            // По схеме имя и фамилия идут парой, если нет псевдонима.
            if e.child("nickname").is_none() || e.child("first-name").is_some() || e.child("last-name").is_some() {
                for n in ["first-name", "last-name"] {
                    if e.child(n).is_none() {
                        insert(&mut e, AUTHOR, Elem::new(n));
                    }
                }
            }
            insert(ti, ORDER, e);
        }
        if authors.is_empty() {
            insert(ti, ORDER, Elem::new("author").kid(Elem::with_text("nickname", if crate::russian_lang(&new.lang) { "Неизвестный автор" } else { "Unknown author" })));
        }
    }
}

fn today() -> String {
    let days = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs() / 86400) as i64;
    // Перевод числа дней в дату по алгоритму Хиннанта.
    let z = days + 719_468;
    let era = z / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!("{y:04}-{m:02}-{:02}", doy - (153 * mp + 2) / 5 + 1)
}

fn uuid() -> String {
    use std::hash::{BuildHasher, RandomState};
    let a = RandomState::new().hash_one(std::time::SystemTime::now());
    let b = RandomState::new().hash_one(std::process::id());
    let h = format!("{a:016x}{b:016x}");
    format!("{}-{}-4{}-a{}-{}", &h[..8], &h[8..12], &h[13..16], &h[17..20], &h[20..32])
}

pub fn document_info(program: &str) -> Elem {
    let d = today();
    Elem::new("document-info")
        .kid(Elem::new("author").kid(Elem::with_text("nickname", program)))
        .kid(Elem::with_text("program-used", program))
        .kid(Elem::with_text("date", &d).attr("value", &d))
        .kid(Elem::with_text("id", &uuid()))
        .kid(Elem::with_text("version", "1.0"))
}
