//! Чтение fb2.

use crate::info;
use crate::model::*;
use crate::xml::{esc, fragment, parse, squash, Elem, Node};
use std::collections::{BTreeMap, HashSet};
use std::io::Read;

const LIMIT: u64 = 400 << 20;

/// Кодировка: метка в начале файла, затем объявленная, затем догадка.
pub fn decode(bytes: &[u8]) -> (String, String, bool) {
    use encoding_rs::{Encoding, UTF_8, WINDOWS_1251};
    if let Some((e, n)) = Encoding::for_bom(bytes) {
        let (s, bad) = e.decode_without_bom_handling(&bytes[n..]);
        return (s.into_owned(), e.name().into(), bad);
    }
    let head = String::from_utf8_lossy(&bytes[..bytes.len().min(200)]).to_lowercase();
    let label = head.split_once("encoding=").and_then(|(_, r)| {
        let q = r.chars().next()?;
        r.get(1..)?.split(q).next().map(str::to_string)
    });
    let e = label
        .and_then(|l| Encoding::for_label(l.trim().as_bytes()))
        // UTF-16 без метки объявить внутри однобайтного текста нельзя, это ошибка файла.
        .filter(|e| !e.name().starts_with("UTF-16"))
        .unwrap_or(UTF_8);
    let (s, bad) = e.decode_without_bom_handling(bytes);
    if !bad {
        return (s.into_owned(), e.name().into(), false);
    }
    let guess = if e == UTF_8 { WINDOWS_1251 } else { UTF_8 };
    let (s2, bad2) = guess.decode_without_bom_handling(bytes);
    // Пара битых байтов в UTF-8 не повод читать всю книгу как windows-1251.
    if !bad2 && s.matches('\u{fffd}').count() * 20 > s.chars().count() {
        return (s2.into_owned(), guess.name().into(), false);
    }
    (s.into_owned(), e.name().into(), true)
}

/// Что лежит в архиве: книга fb2, а если её нет, документ. Второе значение: сколько там таких файлов.
fn member(z: &mut zip::ZipArchive<std::io::Cursor<&[u8]>>) -> Option<(String, bool, usize)> {
    let names: Vec<String> = z.file_names().flatten().map(|n| n.to_string()).filter(|n| !n.starts_with("__MACOSX")).collect();
    let pick = |ext: &[&str]| -> Vec<&String> {
        names.iter().filter(|n| ext.iter().any(|e| n.to_lowercase().ends_with(e))).collect()
    };
    let books = pick(&[".fb2"]);
    let docs = pick(&[".docx", ".docm", ".rtf", ".doc"]);
    let l = if books.is_empty() { &docs } else { &books };
    l.first().map(|n| (n.to_string(), books.is_empty(), l.len()))
}

/// Архив, внутри которого нет книги fb2, но есть документ docx или rtf.
pub fn has_document(bytes: &[u8]) -> bool {
    bytes.starts_with(b"PK")
        && zip::ZipArchive::new(std::io::Cursor::new(bytes)).ok().and_then(|mut z| member(&mut z)).is_some_and(|m| m.1)
}

/// Файл из архива и замечание, если книг там несколько.
pub(crate) fn unzip(bytes: &[u8]) -> Result<(Vec<u8>, Option<String>), String> {
    let mut z = zip::ZipArchive::new(std::io::Cursor::new(bytes)).map_err(|_| "Архив повреждён")?;
    let (name, _, all) = member(&mut z).ok_or("В архиве нет ни книги fb2, ни документа docx или rtf")?;
    let f = z.by_name(&name).map_err(|_| "Архив не удалось распаковать")?;
    let mut out = vec![];
    f.take(LIMIT).read_to_end(&mut out).map_err(|_| "Архив не удалось распаковать")?;
    if out.len() as u64 == LIMIT {
        return Err("Книга в архиве слишком большая".into());
    }
    Ok((out, (all > 1).then(|| format!("в архиве несколько книг: {all}. Открыта «{name}»"))))
}

/// Номер сноски, а не слово: «12», «[3]», «*».
pub fn number_like(s: &str) -> bool {
    s.chars().all(|c| c.is_ascii_digit() || c.is_whitespace() || "[](){}*.,†‡\u{a0}¹²³⁰⁴⁵⁶⁷⁸⁹".contains(c))
}

pub fn attrs_str(e: &Elem) -> String {
    let mut s = String::new();
    for (k, v) in &e.attrs {
        if !s.is_empty() {
            s.push(' ');
        }
        s.push_str(k);
        s.push_str("=\"");
        esc(v, true, &mut s);
        s.push('"');
    }
    s
}

fn at(e: &Elem) -> String {
    if e.attrs.is_empty() {
        return String::new();
    }
    let mut s = " data-at=\"".to_string();
    esc(&attrs_str(e), true, &mut s);
    s + "\""
}

/// Ссылки на сноски превращаются в метки `<fn id="ключ"/>`: номер им даётся только при записи.
fn mark(e: &mut Elem, keys: &BTreeMap<String, String>) {
    let mut out = Vec::with_capacity(e.kids.len());
    for k in std::mem::take(&mut e.kids) {
        match k {
            Node::El(mut x) => {
                mark(&mut x, keys);
                let key = (x.name == "a")
                    .then(|| x.get("l:href").and_then(|h| keys.get(h.trim().trim_start_matches('#'))))
                    .flatten();
                if let Some(key) = key {
                    if !number_like(&x.text()) || x.child("image").is_some() {
                        out.append(&mut x.kids);
                    }
                    out.push(Node::El(Elem::new("fn").attr("id", key)));
                } else {
                    out.push(Node::El(x));
                }
            }
            t => out.push(t),
        }
    }
    e.kids = out;
}

pub fn fns(e: &Elem) -> Vec<String> {
    let mut v = vec![];
    e.walk(&mut |x| {
        if x.name == "fn" {
            v.extend(x.get("id").map(str::to_string));
        }
    });
    v
}

fn title_text(t: &Elem) -> String {
    let mut l = vec![];
    info::lines(t, &mut l);
    let mut s = String::new();
    for x in l.iter().filter(|x| !x.is_empty()) {
        if !s.is_empty() {
            s.push_str(if s.ends_with(['.', '!', '?', ':', '…', ',']) { " " } else { ". " });
        }
        s.push_str(x);
    }
    s
}

#[derive(Default)]
struct Importer {
    raws: BTreeMap<String, Raw>,
    chapters: usize,
}

impl Importer {
    fn raw(&mut self, e: &Elem) -> String {
        let id = format!("r{}", self.raws.len() + 1);
        let mut html = String::new();
        preview(e, &mut html);
        self.raws.insert(id.clone(), Raw { kind: e.name.clone(), xml: e.to_xml(), html, notes: fns(e) });
        id
    }

    fn inline(&mut self, e: &Elem, out: &mut String) {
        for k in &e.kids {
            let x = match k {
                Node::Text(t) => {
                    esc(&squash(t), false, out);
                    continue;
                }
                Node::El(x) => x,
            };
            let (open, close) = match x.name.as_str() {
                "fn" => {
                    out.push_str(&format!("<sup data-id=\"{}\"></sup>", x.get("id").unwrap_or("")));
                    continue;
                }
                "image" => {
                    let id = self.raw(x);
                    out.push_str(&format!("<span data-raw=\"{id}\"></span>"));
                    continue;
                }
                "emphasis" => ("em".to_string(), "em"),
                "strong" => ("strong".into(), "strong"),
                "strikethrough" => ("s".into(), "s"),
                "sub" => ("sub".into(), "sub"),
                "sup" => ("sup".into(), "sup"),
                "code" => ("code".into(), "code"),
                "a" => (format!("a{}", at(x)), "a"),
                n => {
                    let n: String = n.chars().filter(|c| c.is_alphanumeric() || "-_".contains(*c)).collect();
                    (format!("span data-tag=\"{n}\"{}", at(x)), "span")
                }
            };
            out.push('<');
            out.push_str(&open);
            out.push('>');
            self.inline(x, out);
            out.push_str("</");
            out.push_str(close);
            out.push('>');
        }
    }

    fn block(&mut self, e: &Elem, out: &mut String) {
        let tag = match e.name.as_str() {
            "p" => "p",
            "subtitle" => "h3",
            "empty-line" => return out.push_str("<p></p>"),
            _ => {
                let id = self.raw(e);
                return out.push_str(&format!("<div data-raw=\"{id}\"></div>"));
            }
        };
        let mut s = String::new();
        self.inline(e, &mut s);
        out.push_str(&format!("<{tag}{}>{}</{tag}>", at(e), s.trim_matches(' ')));
    }

    fn section(&mut self, e: &Elem) -> Chapter {
        self.chapters += 1;
        let mut c = Chapter { id: format!("c{}", self.chapters), ..Default::default() };
        let title = e.child("title");
        if title.is_some() || !e.attrs.is_empty() {
            let orig = title.map(title_text).unwrap_or_default();
            c.title = orig.clone();
            c.src = Some(Src {
                at: attrs_str(e),
                xml: title.map(|t| t.to_xml()).unwrap_or_default(),
                orig,
                notes: title.map(fns).unwrap_or_default(),
            });
        }
        let mut seen_title = false;
        // Текст после вложенных разделов формат не допускает, но в чужих файлах он встречается.
        let mut tail = Elem::new("section");
        for k in &e.kids {
            let x = match k {
                Node::Text(t) if t.trim().is_empty() => continue,
                Node::Text(t) => Elem::with_text("p", t),
                Node::El(x) if x.name == "title" && !seen_title => {
                    seen_title = true;
                    continue;
                }
                Node::El(x) => x.clone(),
            };
            if x.name == "section" {
                if !tail.kids.is_empty() {
                    let t = std::mem::replace(&mut tail, Elem::new("section"));
                    c.kids.push(self.section(&t));
                }
                c.kids.push(self.section(&x));
            } else if c.kids.is_empty() {
                self.block(&x, &mut c.html);
            } else {
                tail = tail.kid(x);
            }
        }
        if !tail.kids.is_empty() {
            c.kids.push(self.section(&tail));
        }
        if c.html == "<p></p>" {
            c.html.clear();
        }
        self.unwrap_intro(&mut c);
        c
    }

    /// Текст перед вложенными главами в fb2 лежит в безымянном разделе. Возвращаем его родителю.
    fn unwrap_intro(&self, c: &mut Chapter) {
        if c.kids.len() < 2 || c.kids[1].title.is_empty() {
            return;
        }
        let f = &c.kids[0];
        if f.src.is_some() || !f.kids.is_empty() || f.html.is_empty() {
            return;
        }
        // При записи эпиграф, аннотация и картинка в самом начале ушли бы из раздела вверх, такие не трогаем.
        let head = |h: &str| {
            fragment(h).iter().enumerate().any(|(i, n)| {
                matches!(n, Node::El(x) if x.get("data-raw").and_then(|r| self.raws.get(r))
                    .is_some_and(|r| matches!(r.kind.as_str(), "epigraph" | "annotation") || i == 0 && r.kind == "image"))
            })
        };
        if !head(&f.html) {
            let f = c.kids.remove(0);
            c.html.push_str(&f.html);
        }
    }
}

/// Показ неизвестного блока, только для чтения.
fn preview(e: &Elem, out: &mut String) {
    let (open, close) = match e.name.as_str() {
        "fn" => {
            out.push_str(&format!("<sup data-id=\"{}\"></sup>", e.get("id").unwrap_or("")));
            return;
        }
        "image" => {
            out.push_str("<img alt=\"\" data-bin=\"");
            esc(e.get("l:href").unwrap_or("").trim_start_matches('#'), true, out);
            out.push_str("\">");
            return;
        }
        "emphasis" => ("em".into(), "em"),
        "strong" => ("strong".into(), "strong"),
        "strikethrough" => ("s".into(), "s"),
        n @ ("sub" | "sup" | "code" | "table" | "tr") => (n.to_string(), n),
        n @ ("td" | "th") => {
            let mut o = n.to_string();
            for a in ["colspan", "rowspan"] {
                if let Some(v) = e.get(a).and_then(|v| v.parse::<u16>().ok()) {
                    o += &format!(" {a}=\"{v}\"");
                }
            }
            (o, n)
        }
        "a" | "style" => ("span".into(), "span"),
        n => {
            let n: String = n.chars().filter(|c| c.is_alphanumeric() || "-_".contains(*c)).collect();
            (format!("div class=\"x-{n}\""), "div")
        }
    };
    out.push_str(&format!("<{open}>"));
    for k in &e.kids {
        match k {
            Node::Text(t) => esc(&squash(t), false, out),
            Node::El(x) => preview(x, out),
        }
    }
    out.push_str(&format!("</{close}>"));
}

pub fn letters(root: &Elem) -> usize {
    let mut n = 0;
    fn go(e: &Elem, n: &mut usize) {
        for k in &e.kids {
            match k {
                Node::Text(t) => *n += t.chars().filter(|c| c.is_alphabetic()).count(),
                Node::El(x) => go(x, n),
            }
        }
    }
    for b in root.els().filter(|e| e.name == "body") {
        go(b, &mut n);
    }
    n
}

pub fn open(bytes: &[u8], program: &str) -> Result<Opened, String> {
    let zipped;
    let mut many = None;
    let bytes = if bytes.starts_with(b"PK") {
        (zipped, many) = unzip(bytes)?;
        &zipped
    } else {
        bytes
    };
    let (text, encoding, bad) = decode(bytes);
    let parsed = parse(&text);
    drop(text);
    let mut warnings = parsed.warnings;
    warnings.extend(many);
    if bad {
        warnings.push("часть символов не соответствует кодировке файла и показана знаком \u{fffd}".into());
    }
    let root = parsed
        .root
        .kids
        .into_iter()
        .find_map(|n| match n {
            Node::El(e) if e.name == "FictionBook" => Some(e),
            _ => None,
        })
        .ok_or("Это не книга fb2: внутри нет раздела FictionBook")?;
    from_root(root, encoding, warnings, program)
}

/// Книга из готового дерева fb2: прочитанного из файла или собранного из документа.
pub(crate) fn from_root(mut root: Elem, encoding: String, mut warnings: Vec<String>, program: &str) -> Result<Opened, String> {
    let before = letters(&root);
    let mut linked = std::collections::HashSet::new();
    root.walk(&mut |e| {
        if let Some(h) = e.get("l:href") {
            linked.insert(h.trim_start_matches('#').to_string());
        }
    });

    let mut doc = Doc::default();
    let mut desc = Elem::new("description");
    let mut bodies = vec![];
    for k in std::mem::take(&mut root.kids) {
        let Node::El(e) = k else { continue };
        match e.name.as_str() {
            "description" if desc.kids.is_empty() => desc = e,
            "stylesheet" => doc.x.styles.push(e.to_xml()),
            "body" => bodies.push(e),
            "binary" => {
                let d: String = e.kids.iter().filter_map(|k| match k {
                    Node::Text(t) => Some(t.split_whitespace().collect::<String>()),
                    _ => None,
                }).collect();
                let id = e.get("id").unwrap_or("").to_string();
                let t = e.get("content-type").unwrap_or("image/jpeg").to_string();
                doc.imgs.entry(id).or_insert(Bin { t, d });
            }
            _ => doc.x.other.push(e.to_xml()),
        }
    }
    if bodies.is_empty() {
        return Err("В файле нет текста книги".into());
    }
    if desc.child("document-info").is_none() {
        let i = desc.kids.iter().position(|k| matches!(k, Node::El(e) if e.name == "title-info")).map_or(0, |i| i + 1);
        desc.kids.insert(i, Node::El(info::document_info(program)));
    }
    let (book, cover) = info::extract(&desc);
    doc.book = book;
    if doc.book.authors.is_empty() {
        doc.book.authors.push(Author::default());
    }
    // Ничейные картинки чужого файла сохраняем. Остальные пишутся, только пока на них есть ссылка.
    doc.x.bins = doc.imgs.keys().filter(|k| **k != cover && !linked.contains(*k)).cloned().collect();
    doc.cover = cover;
    doc.x.desc = desc.to_xml();

    let main = bodies.iter().position(|b| b.get("name").is_none()).unwrap_or(0);
    let mut body = bodies.remove(main);
    let flat = |b: &Elem| b.els().filter(|e| e.name == "section").all(|s| s.child("section").is_none());
    let mut notes = bodies
        .iter()
        .position(|b| b.get("name") == Some("notes") && flat(b))
        .map(|i| bodies.remove(i));

    let mut keys = BTreeMap::new();
    let mut list = vec![];
    for s in notes.iter().flat_map(|n| n.els()).filter(|e| e.name == "section") {
        let key = format!("f{}", list.len() + 1);
        let xid = s.get("id").unwrap_or("").to_string();
        if !xid.is_empty() {
            keys.entry(xid.clone()).or_insert(key.clone());
        }
        list.push((key, xid));
    }
    mark(&mut body, &keys);
    for b in bodies.iter_mut().chain(notes.iter_mut()) {
        mark(b, &keys);
    }

    let mut im = Importer::default();
    doc.x.body_at = attrs_str(&body);
    let mut loose = Elem::new("section");
    for k in &body.kids {
        match k {
            Node::Text(t) if t.trim().is_empty() => {}
            Node::Text(t) => loose = loose.kid(Elem::with_text("p", t)),
            Node::El(e) if e.name == "section" => {
                if !loose.kids.is_empty() {
                    doc.ch.push(im.section(&loose));
                    loose.kids.clear();
                }
                doc.ch.push(im.section(e));
            }
            Node::El(e) if doc.ch.is_empty() && loose.kids.is_empty()
                && matches!(e.name.as_str(), "title" | "epigraph" | "image") =>
            {
                if e.name == "title" && doc.x.head_title.is_empty() {
                    doc.x.head_title = title_text(e);
                }
                doc.x.pre.extend(fns(e));
                doc.x.head.push(e.to_xml());
            }
            Node::El(e) => loose = loose.kid(e.clone()),
        }
    }
    if !loose.kids.is_empty() {
        doc.ch.push(im.section(&loose));
    }
    doc.x.raws = im.raws;
    for b in &bodies {
        doc.x.other.push(b.to_xml());
        let name = b.get("name").unwrap_or("без имени");
        warnings.push(format!("дополнительный раздел «{name}» сохранится как есть, но в редакторе не показан"));
    }

    if let Some(n) = notes {
        doc.x.notes_at = attrs_str(&n);
        let mut it = list.into_iter();
        for k in &n.kids {
            let e = match k {
                Node::Text(t) if t.trim().is_empty() => continue,
                Node::Text(t) => {
                    doc.x.notes_head.push(Elem::with_text("p", t).to_xml());
                    continue;
                }
                Node::El(e) => e,
            };
            if e.name != "section" {
                doc.x.notes_head.push(e.to_xml());
                continue;
            }
            let (key, xid) = it.next().unwrap();
            let mut inner = Elem::new("section");
            let mut title = String::new();
            for k in &e.kids {
                match k {
                    Node::El(t) if t.name == "title" && title.is_empty() => title = t.to_xml(),
                    k => inner.kids.push(k.clone()),
                }
            }
            let mut l = vec![];
            info::lines(&inner, &mut l);
            l.retain(|x| !x.is_empty());
            let orig = l.join("\n");
            let mut rich = false;
            inner.walk(&mut |x| rich |= !matches!(x.name.as_str(), "section" | "p" | "empty-line"));
            let mut xml = String::new();
            for k in &inner.kids {
                match k {
                    Node::Text(t) if t.trim().is_empty() => {}
                    Node::Text(t) => Elem::with_text("p", t.trim()).write(&mut xml),
                    Node::El(e) => e.write(&mut xml),
                }
            }
            doc.notes.insert(key.clone(), orig.clone());
            doc.x.notes.insert(key, NoteSrc { xid, title, xml, orig, rich, keep: false });
        }
    }
    let used: HashSet<String> = crate::export::order(&doc).into_iter().collect();
    for (k, n) in &mut doc.x.notes {
        n.keep = !used.contains(k);
    }

    // Самопроверка: всё ли из книги доживёт до сохранения.
    let after = parse(&crate::export::fb2(&doc, program)).root;
    let after = after.child("FictionBook").map_or(0, letters);
    if after < before {
        warnings.push(format!(
            "редактор не смог удержать часть текста ({} букв из {before}). Сохраняйте книгу под другим именем",
            before - after
        ));
    }
    Ok(Opened { doc, encoding, warnings })
}
