//! Запись fb2 и проверка готового файла.

use crate::import::{fns, number_like};
use crate::info;
use crate::model::*;
use crate::xml::{fragment, parse, Elem, Node};
use std::collections::{HashMap, HashSet};

fn one(xml: &str) -> Option<Elem> {
    fragment(xml).into_iter().find_map(|n| match n {
        Node::El(e) => Some(e),
        _ => None,
    })
}

fn attrs(at: &str) -> Vec<(String, String)> {
    if at.is_empty() {
        return vec![];
    }
    one(&format!("<x {at}/>")).map(|e| e.attrs).unwrap_or_default()
}

/// Сноски главы по порядку, вместе с теми, что внутри стихов и таблиц.
fn html_notes(d: &Doc, html: &str, out: &mut Vec<String>) {
    for n in fragment(html) {
        if let Node::El(e) = n {
            e.walk(&mut |x| {
                if let Some(i) = x.get("data-id") {
                    out.push(i.into());
                } else if let Some(r) = x.get("data-raw").and_then(|r| d.x.raws.get(r)) {
                    out.extend(r.notes.iter().cloned());
                }
            });
        }
    }
}

/// Сквозной порядок сносок: по месту в тексте.
pub fn order(d: &Doc) -> Vec<String> {
    let mut all = d.x.pre.clone();
    fn go(d: &Doc, l: &[Chapter], all: &mut Vec<String>) {
        for c in l {
            if let Some(s) = &c.src {
                all.extend(s.notes.iter().cloned());
            }
            html_notes(d, &c.html, all);
            go(d, &c.kids, all);
        }
    }
    go(d, &d.ch, &mut all);
    for o in &d.x.other {
        all.extend(one(o).iter().flat_map(fns));
    }
    let mut seen = HashSet::new();
    all.retain(|i| seen.insert(i.clone()));
    // Сноски, на которые ссылаются другие сноски.
    let mut i = 0;
    let mut kept = d.x.notes.iter().filter(|n| n.1.keep);
    loop {
        while i < all.len() {
            for f in inner_notes(d, &all[i]) {
                if seen.insert(f.clone()) {
                    all.push(f);
                }
            }
            i += 1;
        }
        let Some((k, _)) = kept.next() else { break };
        if !seen.contains(k) {
            for f in inner_notes(d, k) {
                if seen.insert(f.clone()) {
                    all.push(f);
                }
            }
        }
    }
    all
}

/// Текст сноски не меняли, можно писать исходную разметку.
fn intact<'a>(d: &'a Doc, k: &str) -> Option<&'a NoteSrc> {
    let s = d.x.notes.get(k)?;
    (d.notes.get(k).is_none_or(|t| *t == s.orig)).then_some(s)
}

fn inner_notes(d: &Doc, k: &str) -> Vec<String> {
    intact(d, k)
        .map(|s| fragment(&s.xml).iter().flat_map(|n| if let Node::El(e) = n { fns(e) } else { vec![] }).collect())
        .unwrap_or_default()
}

struct Out<'a> {
    d: &'a Doc,
}

impl Out<'_> {
    fn inline(&self, e: Elem, out: &mut Vec<Node>) {
        for k in e.kids {
            let x = match k {
                Node::Text(_) => {
                    out.push(k);
                    continue;
                }
                Node::El(x) => x,
            };
            if let Some(i) = x.get("data-id") {
                out.push(Node::El(Elem::new("fn").attr("id", i)));
                continue;
            }
            if let Some(r) = x.get("data-raw") {
                out.extend(self.d.x.raws.get(r).and_then(|r| one(&r.xml)).map(Node::El));
                continue;
            }
            let name = match x.name.as_str() {
                "em" => "emphasis",
                "s" => "strikethrough",
                "span" => x.get("data-tag").unwrap_or(""),
                n @ ("strong" | "sub" | "sup" | "code" | "a") => n,
                _ => "",
            };
            let mut y = Elem::new(name);
            y.attrs = attrs(x.get("data-at").unwrap_or(""));
            if name.is_empty() || (name == "a" && y.attrs.is_empty()) {
                self.inline(x, out);
            } else {
                self.inline(x, &mut y.kids);
                out.push(Node::El(y));
            }
        }
    }

    fn blocks(&self, html: &str) -> Vec<Elem> {
        let mut out = vec![];
        for n in fragment(html) {
            let Node::El(x) = n else { continue };
            if let Some(r) = x.get("data-raw") {
                out.extend(self.d.x.raws.get(r).and_then(|r| one(&r.xml)));
                continue;
            }
            let mut e = Elem::new(if x.name == "h3" { "subtitle" } else { "p" });
            e.attrs = attrs(x.get("data-at").unwrap_or(""));
            self.inline(x, &mut e.kids);
            out.push(if e.kids.is_empty() { Elem::new("empty-line") } else { e });
        }
        out
    }

    fn title(&self, c: &Chapter) -> Option<Elem> {
        let t = c.title.trim();
        let src = c.src.as_ref();
        if let Some(s) = src.filter(|s| s.orig == t) {
            return one(&s.xml);
        }
        let mut p = Elem::new("p").text_kid(t);
        // Заголовок переписали, но сноски и картинки из него остаются.
        if let Some(old) = src.and_then(|s| one(&s.xml)) {
            old.walk(&mut |x| {
                if matches!(x.name.as_str(), "fn" | "image") {
                    p.kids.push(Node::El(x.clone()));
                }
            });
        }
        (!p.kids.is_empty()).then(|| Elem::new("title").kid(p))
    }

    fn section(&self, c: &Chapter) -> Elem {
        let mut s = Elem::new("section");
        if let Some(x) = &c.src {
            s.attrs = attrs(&x.at);
        }
        let mut add = |e: Elem| {
            s.kids.push(Node::Text("\n".into()));
            s.kids.push(Node::El(e));
        };
        if let Some(t) = self.title(c) {
            add(t);
        }
        // Порядок задан схемой: эпиграфы, картинка, аннотация, потом текст или разделы.
        let (epi, mut rest): (Vec<_>, Vec<_>) = self.blocks(&c.html).into_iter().partition(|b| b.name == "epigraph");
        epi.into_iter().for_each(&mut add);
        if rest.first().is_some_and(|b| b.name == "image") {
            add(rest.remove(0));
        }
        if let Some(i) = rest.iter().position(|b| b.name == "annotation") {
            add(rest.remove(i));
        }
        for b in rest.iter_mut().filter(|b| b.name == "annotation") {
            b.name = "cite".into();
        }
        if c.kids.is_empty() {
            if rest.is_empty() {
                rest.push(Elem::new("empty-line"));
            }
            rest.into_iter().for_each(&mut add);
        } else {
            if rest.iter().any(|b| b.name != "empty-line") {
                let mut w = Elem::new("section");
                for b in rest {
                    w.kids.push(Node::Text("\n".into()));
                    w.kids.push(Node::El(b));
                }
                w.kids.push(Node::Text("\n".into()));
                add(w);
            }
            c.kids.iter().map(|k| self.section(k)).for_each(&mut add);
        }
        s.kids.push(Node::Text("\n".into()));
        s
    }

    fn note(&self, k: &str, num: Option<usize>) -> Elem {
        let src = self.d.x.notes.get(k);
        let xid = src.map_or(k, |s| s.xid.as_str());
        let mut e = Elem::new("section");
        if !xid.is_empty() {
            e.set("id", xid);
        }
        let old = src.and_then(|s| one(&s.title));
        match num {
            Some(n) => {
                let mut t = Elem::new("title").kid(Elem::with_text("p", &n.to_string()));
                // Кроме номера в заголовке сноски бывает и текст.
                for p in old.iter().flat_map(|o| o.els()).filter(|p| !number_like(&p.text())) {
                    t = t.kid(p.clone());
                }
                e = e.kid(t);
            }
            None => e.kids.extend(old.map(Node::El)),
        }
        match intact(self.d, k) {
            Some(s) => e.kids.extend(fragment(&s.xml)),
            None => {
                for l in self.d.notes.get(k).map_or("", |s| s).lines().filter(|l| !l.trim().is_empty()) {
                    e = e.kid(Elem::with_text("p", l.trim()));
                }
            }
        }
        if e.els().all(|x| x.name == "title") {
            e = e.kid(Elem::new("empty-line"));
        }
        e
    }
}

pub fn fb2(d: &Doc, program: &str) -> String {
    let order = order(d);
    let nums: HashMap<&str, usize> = order.iter().enumerate().map(|(i, k)| (k.as_str(), i + 1)).collect();
    let o = Out { d };
    let mut top: Vec<Elem> = d.x.styles.iter().filter_map(|s| one(s)).collect();

    let mut desc = one(&d.x.desc).unwrap_or_else(|| Elem::new("description"));
    info::patch(&mut desc, &d.book, &d.cover);
    if desc.child("document-info").is_none() {
        desc = desc.kid(info::document_info(program));
    }
    top.push(desc);

    let mut body = Elem::new("body");
    body.attrs = attrs(&d.x.body_at);
    body.kids.extend(d.x.head.iter().filter_map(|h| one(h)).map(Node::El));
    for c in &d.ch {
        body.kids.push(Node::Text("\n".into()));
        body = body.kid(o.section(c));
    }
    if d.ch.is_empty() {
        body = body.kid(Elem::new("section").kid(Elem::new("empty-line")));
    }
    top.push(body);

    let kept: Vec<&String> =
        d.x.notes.iter().filter(|n| n.1.keep && !nums.contains_key(n.0.as_str())).map(|n| n.0).collect();
    if !order.is_empty() || !kept.is_empty() || !d.x.notes_head.is_empty() {
        let mut b = Elem::new("body");
        b.attrs = attrs(&d.x.notes_at);
        b.set("name", "notes");
        b.kids.extend(d.x.notes_head.iter().filter_map(|h| one(h)).map(Node::El));
        if d.x.notes_at.is_empty() {
            b = b.kid(Elem::new("title").kid(Elem::with_text("p", if crate::russian_lang(&d.book.lang) { "Примечания" } else { "Notes" })));
        }
        for k in &order {
            b.kids.push(Node::Text("\n".into()));
            b = b.kid(o.note(k, nums.get(k.as_str()).copied()));
        }
        for k in &kept {
            b.kids.push(Node::Text("\n".into()));
            b = b.kid(o.note(k, None));
        }
        if b.child("section").is_none() {
            b = b.kid(Elem::new("section").kid(Elem::new("empty-line")));
        }
        top.push(b);
    }
    top.extend(d.x.other.iter().filter_map(|s| one(s)));

    let mut ids = HashSet::new();
    let mut links = HashSet::new();
    for e in &mut top {
        e.walk_mut(&mut |x| {
            if x.name == "fn" {
                let k = x.get("id").unwrap_or("").to_string();
                let xid = d.x.notes.get(&k).map_or(k.as_str(), |s| s.xid.as_str());
                let num = nums.get(k.as_str()).map_or("*".to_string(), |n| n.to_string());
                *x = Elem::with_text("a", &format!("[{num}]")).attr("l:href", &format!("#{xid}")).attr("type", "note");
            } else if x.name != "id" && x.get("id").is_some_and(|i| !ids.insert(i.to_string())) {
                x.attrs.retain(|a| a.0 != "id");
            }
            if let Some(h) = x.get("l:href") {
                links.insert(h.trim_start_matches('#').to_string());
            }
        });
    }

    let mut s = String::from(
        "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<FictionBook xmlns=\"http://www.gribuser.ru/xml/fictionbook/2.0\" xmlns:l=\"http://www.w3.org/1999/xlink\">\n",
    );
    for e in &top {
        e.write(&mut s);
        s.push('\n');
    }
    for (id, b) in &d.imgs {
        if d.x.bins.contains(id) || links.contains(id) {
            Elem::with_text("binary", &b.d).attr("id", id).attr("content-type", &b.t).write(&mut s);
            s.push('\n');
        }
    }
    s.push_str("</FictionBook>\n");
    s
}

/// Проверка готового файла: разметка, ссылки, обязательные части и порядок элементов.
pub fn check(xml: &str) -> Vec<String> {
    let p = parse(xml);
    let mut out = p.warnings;
    let Some(root) = p.root.child("FictionBook") else {
        return vec!["нет корневого раздела FictionBook".into()];
    };
    let mut ids = HashSet::new();
    let mut links = vec![];
    let mut bad = vec![];
    root.walk(&mut |e| {
        if let Some(i) = e.get("id") {
            if !ids.insert(i.to_string()) {
                bad.push(format!("повторяется id «{i}»"));
            }
        }
        if let Some(h) = e.get("l:href").and_then(|h| h.strip_prefix('#')) {
            links.push(h.to_string());
        }
        if e.name == "section" {
            let n: Vec<&str> = e.els().map(|x| x.name.as_str()).filter(|n| *n != "title").collect();
            let sub = n.iter().filter(|n| **n == "section").count();
            let head = n.iter().filter(|n| matches!(**n, "epigraph" | "image" | "annotation")).count();
            if n.is_empty() || (sub > 0 && sub + head != n.len()) {
                bad.push("раздел устроен не по схеме fb2".into());
            }
        }
    });
    links.retain(|l| !ids.contains(l));
    links.sort();
    links.dedup();
    bad.extend(links.iter().map(|l| format!("ссылка «{l}» никуда не ведёт")));
    let ti = root.child("description").and_then(|d| d.child("title-info"));
    for n in ["genre", "author", "book-title", "lang"] {
        if ti.and_then(|t| t.child(n)).is_none() {
            bad.push(format!("нет обязательного поля {n}"));
        }
    }
    out.extend(bad);
    out.dedup();
    out
}
