//! Общее для docx и rtf: абзацы с оформлением превращаются в книгу fb2.

use crate::model::Opened;
use crate::split::{self, Cand};
use crate::xml::{squash, Elem, Node};
use serde::Serialize;
use std::collections::{BTreeMap, HashMap};

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Fmt {
    pub b: bool,
    pub i: bool,
    pub strike: bool,
    pub sup: bool,
    pub sub: bool,
}

#[derive(Clone, Debug)]
enum Piece {
    Text(String),
    El(Elem),
}

/// Абзац, который собирается из кусков с разным оформлением.
#[derive(Default, Clone, Debug)]
pub struct Para(Vec<(Fmt, Piece)>);

impl Para {
    pub fn text(&mut self, f: Fmt, s: &str) {
        if s.is_empty() {
            return;
        }
        if let Some((g, Piece::Text(t))) = self.0.last_mut() {
            // Оформление пробелов не видно, лишний раз рвать из-за него строку незачем.
            if *g == f || s.trim().is_empty() {
                t.push_str(s);
                return;
            }
        }
        self.0.push((if s.trim().is_empty() { Fmt::default() } else { f }, Piece::Text(s.into())));
    }
    pub fn note(&mut self, id: &str) {
        let a = Elem::with_text("a", "1").attr("l:href", &format!("#{id}")).attr("type", "note");
        self.0.push((Fmt::default(), Piece::El(a)));
    }
    pub fn image(&mut self, id: &str) {
        self.0.push((Fmt::default(), Piece::El(Elem::new("image").attr("l:href", &format!("#{id}")))));
    }
    pub fn append(&mut self, p: Para) {
        self.0.extend(p.0);
    }
    /// Бывает, что вся сноска набрана верхним индексом ради мелкого шрифта. Это не индекс.
    pub fn note_elem(mut self) -> Elem {
        let text = |x: &&mut (Fmt, Piece)| matches!(&x.1, Piece::Text(t) if !t.trim().is_empty());
        if self.0.iter_mut().filter(text).all(|x| x.0.sup) {
            self.0.iter_mut().for_each(|x| x.0.sup = false);
        }
        self.elem("p", false)
    }
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
    /// `plain`: заголовок, его жирность задаёт читалка.
    pub fn elem(&self, name: &str, plain: bool) -> Elem {
        let mut e = Elem::new(name);
        let last = self.0.len().saturating_sub(1);
        for (n, (f, p)) in self.0.iter().enumerate() {
            let t = match p {
                Piece::El(x) => {
                    e.kids.push(Node::El(x.clone()));
                    continue;
                }
                Piece::Text(t) => squash(t),
            };
            let t = if n == 0 { t.trim_start_matches(' ') } else { &t };
            let t = if n == last { t.trim_end_matches(' ') } else { t };
            if t.is_empty() {
                continue;
            }
            let mut k = Node::Text(t.into());
            for (on, tag) in [
                (f.sup, "sup"),
                (f.sub, "sub"),
                (f.strike, "strikethrough"),
                (f.i && !plain, "emphasis"),
                (f.b && !plain, "strong"),
            ] {
                if on {
                    k = Node::El(Elem { name: tag.into(), attrs: vec![], kids: vec![k] });
                }
            }
            e.kids.push(k);
        }
        e
    }
}

#[derive(Clone, Debug)]
pub struct Block {
    /// p, table или image. Пустой p означает пустую строку.
    pub e: Elem,
    pub head: Option<u8>,
}

#[derive(Default)]
pub struct Source {
    pub blocks: Vec<Block>,
    pub notes: Vec<(String, Vec<Elem>)>,
    pub imgs: BTreeMap<String, (String, String)>,
    pub title: String,
    /// Автор из свойств документа. Им бывает и владелец компьютера.
    pub author: String,
    pub lost_imgs: usize,
    /// Ширина и высота картинок.
    pub sizes: BTreeMap<String, (u32, u32)>,
}

impl Source {
    pub fn para(&mut self, p: &Para, head: Option<u8>) {
        let mut e = p.elem("p", head.is_some());
        let mut pics = vec![];
        // Картинка отдельным абзацем становится отдельным блоком.
        if !e.kids.is_empty() && e.text().is_empty() && e.child("a").is_none() && e.child("image").is_some() {
            pics = e.els().filter(|x| x.name == "image").cloned().collect();
            e.kids.clear();
        }
        if pics.is_empty() {
            let head = head.filter(|_| !e.text().is_empty());
            self.blocks.push(Block { e, head });
        }
        self.blocks.extend(pics.into_iter().map(|e| Block { e, head: None }));
    }

    /// Сохраняет картинку. Читалки понимают только JPEG и PNG.
    pub fn image(&mut self, key: &str, data: &[u8]) -> Option<String> {
        let (t, x) = if data.starts_with(&[0xff, 0xd8]) {
            ("image/jpeg", "jpg")
        } else if data.starts_with(b"\x89PNG") {
            ("image/png", "png")
        } else {
            self.lost_imgs += 1;
            return None;
        };
        let id = format!("{key}.{x}");
        self.sizes.extend(size(data).map(|z| (id.clone(), z)));
        self.imgs.entry(id.clone()).or_insert_with(|| (t.into(), base64(data)));
        Some(id)
    }

    /// Обложка документа: крупная вытянутая вверх картинка раньше основного текста.
    /// Она уходит из текста, иначе в книге было бы две обложки.
    fn take_cover(&mut self) -> Option<String> {
        let at = self.blocks.iter().position(|b| b.e.name == "image")?;
        let id = self.blocks[at].e.get("l:href")?.trim_start_matches('#').to_string();
        let (w, h) = *self.sizes.get(&id)?;
        let words: usize = self.blocks[..at].iter().map(|b| b.e.text().split_whitespace().count()).sum();
        if words > 60 || w < 150 || h * 10 < w * 12 || h > w * 2 {
            return None;
        }
        self.blocks.remove(at);
        Some(id)
    }
}

/// Размер картинки JPEG или PNG в точках.
fn size(d: &[u8]) -> Option<(u32, u32)> {
    let two = |i: usize| d.get(i..i + 2).map(|b| (b[0] as u32) << 8 | b[1] as u32);
    if d.starts_with(b"\x89PNG") {
        return Some((two(16)? << 16 | two(18)?, two(20)? << 16 | two(22)?));
    }
    let mut i = 2;
    loop {
        if *d.get(i)? != 0xff {
            return None;
        }
        match *d.get(i + 1)? {
            0xff => i += 1,
            0x01 | 0xd0..=0xd8 => i += 2,
            0xc0..=0xc3 | 0xc5..=0xc7 | 0xc9..=0xcb | 0xcd..=0xcf => return Some((two(i + 7)?, two(i + 5)?)),
            _ => i += 2 + two(i + 2)? as usize,
        }
    }
}

fn base64(d: &[u8]) -> String {
    const A: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut s = String::with_capacity(d.len() * 4 / 3 + 4);
    for c in d.chunks(3) {
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        for i in 0..4 {
            s.push(if i <= c.len() { A[(n >> (18 - 6 * i) & 63) as usize] as char } else { '=' });
        }
    }
    s
}

#[derive(Serialize, Debug)]
pub struct Row {
    pub title: String,
    pub d: usize,
    pub w: usize,
}

#[derive(Serialize, Debug)]
pub struct Preview {
    pub cands: Vec<Cand>,
    pub rows: Vec<Row>,
    pub notes: usize,
    pub images: usize,
    pub cover: bool,
    pub ann: bool,
    pub tables: usize,
    pub book: Option<Opened>,
}

struct Head {
    /// Блоки, из которых сложен заголовок: «Глава 1» и под ней «Дорога к морю».
    blocks: Vec<usize>,
    level: usize,
}

pub fn read(bytes: &[u8]) -> Result<Source, String> {
    if bytes.starts_with(b"{\\rtf") {
        return Ok(crate::rtf::read(bytes));
    }
    if bytes.starts_with(b"PK") {
        return crate::docx::read(bytes);
    }
    if bytes.starts_with(&[0xd0, 0xcf, 0x11, 0xe0]) {
        return Err("Это старый формат doc или файл под паролем. Откройте его в Word и сохраните как docx".into());
    }
    Err("Это не документ docx или rtf".into())
}

pub fn open(bytes: &[u8], on: &HashMap<usize, bool>, full: bool, program: &str) -> Result<Preview, String> {
    // Документ в архиве. Сам docx тоже архив, но книг и документов внутри него нет.
    if crate::import::has_document(bytes) {
        let (inner, many) = crate::import::unzip(bytes)?;
        if crate::import::has_document(&inner) {
            return Err("В архиве лежит ещё один архив. Распакуйте его вручную".into());
        }
        let mut p = open(&inner, on, full, program)?;
        if let Some(b) = &mut p.book {
            b.warnings.extend(many);
        }
        return Ok(p);
    }
    let mut s = read(bytes)?;
    let cover = s.take_cover();
    let about = crate::about::About::take(&mut s);
    let ann = !about.ann.is_empty();
    let text: Vec<String> = s.blocks.iter().map(|b| if b.e.name == "p" { b.e.text() } else { String::new() }).collect();
    if text.iter().all(|t| t.is_empty()) && s.blocks.iter().all(|b| b.e.name == "p") {
        return Err("В документе нет текста".into());
    }

    // Заголовки по стилям документа и, если их нет, по словам «Глава», «Часть».
    let guess = split::heads(&text);
    let styled = s.blocks.iter().filter(|b| b.head.is_some()).count();
    let trust = guess.iter().filter(|c| c.sure).count() > styled;
    let deep = s.blocks.iter().filter_map(|b| b.head).max().unwrap_or(1) as usize;
    let next = |i: usize| (i + 1..text.len()).find(|j| !text[*j].is_empty() || s.blocks[*j].e.name != "p");
    // «* * *» между сценами бывает набрано стилем заголовка, но главой от этого не становится.
    let head = |k: usize| s.blocks.get(k).and_then(|b| b.head).filter(|_| text[k].chars().any(char::is_alphanumeric));
    let blank = |k: usize| s.blocks.get(k).is_none_or(|b| b.e.name == "p" && text[k].is_empty() && b.e.els().next().is_none());
    let glue = |a: &str, b: &str| format!("{a}{}{b}", if a.ends_with(['.', '!', '?', '…', ':']) { " " } else { ". " });
    // Заголовок в несколько строк: строки идут вплотную, а пустые абзацы стоят только вокруг.
    let run = |i: usize| -> usize {
        let l = head(i);
        let n = (i..text.len()).take_while(|k| head(*k) == l).count();
        let long: usize = text[i..i + n].iter().map(|t| t.chars().count()).sum();
        let numbered = |k: usize| guess.iter().any(|c| c.sure && c.line == k) && text[k].chars().any(|c| c.is_ascii_digit());
        let whole = (i == 0 || blank(i - 1)) && blank(i + n) && (2..=6).contains(&n) && long < 300;
        if whole && !(i + 1..i + n).any(numbered) { n } else { 1 }
    };
    let mut cands: Vec<Cand> = vec![];
    let mut heads: Vec<Head> = vec![];
    let mut taken = vec![false; text.len()];
    for i in 0..text.len() {
        if taken[i] {
            continue;
        }
        let g = guess.iter().find(|c| c.line == i);
        let lines = if head(i).is_some() { run(i) } else { 1 };
        if lines > 1 {
            let title = text[i + 1..i + lines].iter().fold(text[i].clone(), |a, b| glue(&a, b));
            heads.push(Head { blocks: (i..i + lines).collect(), level: head(i).unwrap() as usize });
            (i..i + lines).for_each(|j| taken[j] = true);
            cands.push(Cand { line: i, sub: None, title, sure: true, part: false });
        } else if let Some(l) = head(i) {
            let mut c = Cand { line: i, sub: None, title: text[i].clone(), sure: true, part: false };
            if let (Some(g), Some(j)) = (g, next(i)) {
                let own = guess.iter().any(|c| c.line == j);
                if g.sure && text[i].split(' ').count() < 3 && s.blocks[j].head == Some(l) && !own {
                    c.sub = Some(j);
                    c.title = format!("{}. {}", text[i].trim_end_matches(['.', ':']), text[j]);
                }
            }
            // Два заголовка подряд на одном уровне, без текста между ними: «Охай» и «Калифорния, 1945».
            // Это один заголовок в две строки. Три подряд уже похожи на список, их не трогаем.
            if let (None, Some(j)) = (g, next(i)) {
                let pair = s.blocks[j].head == Some(l) && next(j).is_some_and(|k| s.blocks[k].head.is_none_or(|x| x > l));
                let before = (0..i).rev().find(|k| !text[*k].is_empty() || s.blocks[*k].e.name != "p");
                let list = before.is_some_and(|k| s.blocks[k].head == Some(l) && !taken[k]);
                if pair && !list && !guess.iter().any(|c| c.line == j) && text[i].chars().count() + text[j].chars().count() < 200 {
                    c.sub = Some(j);
                    c.title = glue(&text[i], &text[j]);
                }
            }
            heads.push(Head { blocks: [Some(i), c.sub].into_iter().flatten().collect(), level: l as usize });
            c.sub.into_iter().for_each(|j| taken[j] = true);
            cands.push(c);
        } else if let Some(g) = g {
            let mut g = g.clone();
            g.sure &= trust;
            if g.sub.is_some_and(|j| s.blocks[j].head.is_some()) {
                g.sub = None;
                g.title = text[i].clone();
            }
            let level = if styled > 0 && !trust { deep } else if g.part { 1 } else { 2 };
            heads.push(Head { blocks: [Some(i), g.sub].into_iter().flatten().collect(), level });
            g.sub.into_iter().for_each(|j| taken[j] = true);
            cands.push(g);
        }
    }

    // Пустые абзацы: если ими разделён почти весь текст, это просто отступы.
    let empty = |b: &Block| b.e.name == "p" && b.e.kids.is_empty();
    let spacing = s.blocks.iter().filter(|b| empty(b)).count() * 4 > s.blocks.len();

    struct Sec {
        level: usize,
        title: String,
        ps: Vec<Elem>,
        body: Vec<Elem>,
    }
    let mut secs: Vec<Sec> = vec![];
    let mut starts: HashMap<usize, usize> = HashMap::new();
    let mut skip = vec![false; text.len()];
    for (n, h) in heads.iter().enumerate() {
        if *on.get(&n).unwrap_or(&cands[n].sure) {
            starts.insert(h.blocks[0], n);
            h.blocks.iter().for_each(|b| skip[*b] = true);
        }
    }
    let ru = crate::russian(text.iter().map(String::as_str));
    for (i, b) in s.blocks.iter().enumerate() {
        if let Some(n) = starts.get(&i) {
            let ps = heads[*n].blocks.iter().map(|j| s.blocks[*j].e.clone()).collect();
            secs.push(Sec { level: heads[*n].level, title: cands[*n].title.clone(), ps, body: vec![] });
        }
        if skip[i] {
            continue;
        }
        if empty(b) {
            if let Some(x) = secs.last_mut().filter(|x| !spacing && x.body.last().is_some_and(|e| e.name != "empty-line")) {
                x.body.push(Elem::new("empty-line"));
            }
            continue;
        }
        let mut e = b.e.clone();
        let t = &text[i];
        // «* * *» между сценами.
        if e.name == "p" && !t.is_empty() && t.chars().count() < 12 && t.chars().all(|c| "*⁂~#• ".contains(c)) {
            e.name = "subtitle".into();
        }
        if secs.is_empty() {
            let t = if ru { "Начало" } else { "Beginning" }.to_string();
            secs.push(Sec { level: 1, ps: vec![Elem::with_text("p", &t)], title: t, body: vec![] });
        }
        secs.last_mut().unwrap().body.push(e);
    }

    let mut rows = vec![];
    let mut stack: Vec<(usize, Elem)> = vec![(0, Elem::new("body"))];
    fn close(stack: &mut Vec<(usize, Elem)>) {
        let (_, e) = stack.pop().unwrap();
        stack.last_mut().unwrap().1.kids.push(Node::El(e));
    }
    for mut s in secs {
        while s.body.last().is_some_and(|e| e.name == "empty-line") {
            s.body.pop();
        }
        while stack.last().unwrap().0 >= s.level {
            close(&mut stack);
        }
        let w = s.body.iter().map(|e| {
            let mut l = vec![];
            crate::info::lines(e, &mut l);
            l.iter().map(|t| t.split(' ').filter(|w| w.chars().any(char::is_alphanumeric)).count()).sum::<usize>()
        }).sum();
        rows.push(Row { title: s.title, d: stack.len() - 1, w });
        let mut t = Elem::new("title");
        t.kids = s.ps.into_iter().map(Node::El).collect();
        let mut e = Elem::new("section").kid(t);
        e.kids.extend(s.body.into_iter().map(Node::El));
        stack.push((s.level, e));
    }
    while stack.len() > 1 {
        close(&mut stack);
    }
    let body = stack.pop().unwrap().1;

    let tables = s.blocks.iter().filter(|b| b.e.name == "table").count();
    let (notes, images) = (s.notes.len(), s.imgs.len() - cover.is_some() as usize);
    let has_cover = cover.is_some();
    let book = if full { Some(book(s, body, cover, about, program, ru)?) } else { None };
    Ok(Preview { cands, rows, notes, images, cover: has_cover, ann, tables, book })
}

fn book(s: Source, body: Elem, cover: Option<String>, about: crate::about::About, program: &str, ru: bool) -> Result<Opened, String> {
    let mut ti = Elem::new("title-info").kid(Elem::with_text("genre", "prose_contemporary"));
    ti.kids.extend(about.authors.into_iter().map(Node::El));
    ti = ti.kid(Elem::with_text("book-title", s.title.trim()));
    if !about.ann.is_empty() {
        let mut a = Elem::new("annotation");
        a.kids = about.ann.iter().map(|t| Node::El(Elem::with_text("p", t))).collect();
        ti = ti.kid(a);
    }
    if !about.year.is_empty() {
        ti = ti.kid(Elem::with_text("date", &about.year));
    }
    if let Some(c) = cover {
        ti = ti.kid(Elem::new("coverpage").kid(Elem::new("image").attr("l:href", &format!("#{c}"))));
    }
    ti = ti.kid(Elem::with_text("lang", if ru { "ru" } else { "en" }));
    let mut root = Elem::new("FictionBook").kid(Elem::new("description").kid(ti)).kid(body);
    if !s.notes.is_empty() {
        let mut n = Elem::new("body").attr("name", "notes").kid(Elem::new("title").kid(Elem::with_text("p", if ru { "Примечания" } else { "Notes" })));
        for (id, ps) in s.notes {
            let mut x = Elem::new("section").attr("id", &id);
            x.kids = ps.into_iter().filter(|p| !p.kids.is_empty()).map(Node::El).collect();
            n = n.kid(x);
        }
        root = root.kid(n);
    }
    for (id, (t, d)) in s.imgs {
        root = root.kid(Elem::with_text("binary", &d).attr("id", &id).attr("content-type", &t));
    }
    let mut warnings = vec![];
    if s.lost_imgs > 0 {
        warnings.push(format!("не перенесены картинки, которых не понимает fb2 (не JPEG и не PNG): {}", s.lost_imgs));
    }
    crate::import::from_root(root, String::new(), warnings, program)
}
