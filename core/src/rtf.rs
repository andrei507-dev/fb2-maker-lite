//! Чтение rtf.

use crate::docs::{Block, Fmt, Para, Source};
use crate::xml::{Elem, Node};
use encoding_rs::Encoding;
use std::collections::HashMap;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Dest {
    Text,
    Skip,
    Info,
    Fonts,
    Styles,
    Title,
    Author,
    Pict,
}

#[derive(Clone)]
struct State {
    f: Fmt,
    hidden: bool,
    uc: usize,
    font: i32,
    dest: Dest,
    style: i32,
    level: Option<u8>,
    table: bool,
    /// Группа открыла сноску: при выходе её надо закрыть.
    note: bool,
    pict: bool,
}

fn charset(n: i32) -> Option<&'static Encoding> {
    codepage(match n {
        0 => 1252,
        128 => 932,
        129 => 949,
        134 => 936,
        136 => 950,
        161 => 1253,
        162 => 1254,
        163 => 1258,
        177 => 1255,
        178 => 1256,
        186 => 1257,
        204 => 1251,
        222 => 874,
        238 => 1250,
        _ => return None,
    })
}

fn codepage(n: i32) -> Option<&'static Encoding> {
    let l = match n {
        932 => "shift_jis".to_string(),
        936 => "gbk".into(),
        949 => "euc-kr".into(),
        950 => "big5".into(),
        866 => "ibm866".into(),
        10007 => "x-mac-cyrillic".into(),
        65001 => "utf-8".into(),
        n => format!("windows-{n}"),
    };
    Encoding::for_label(l.as_bytes())
}

struct Reader {
    st: State,
    stack: Vec<State>,
    bytes: Vec<u8>,
    hi: Option<u16>,
    page: &'static Encoding,
    fonts: HashMap<i32, &'static Encoding>,
    styles: HashMap<i32, (String, Option<u8>)>,
    name: String,
    pict: Vec<u8>,
    nibble: Option<u8>,
    pics: usize,
    para: Para,
    /// Недописанный абзац основного текста, пока читается сноска.
    main: Option<(Para, Vec<Elem>)>,
    row: Vec<Elem>,
    table: Vec<Elem>,
    cell: Vec<Node>,
    out: Source,
}

impl Reader {
    fn flush(&mut self) {
        if self.bytes.is_empty() {
            return;
        }
        let e = self.fonts.get(&self.st.font).copied().unwrap_or(self.page);
        let b = std::mem::take(&mut self.bytes);
        let s = e.decode_without_bom_handling(&b).0.into_owned();
        self.put(&s);
    }

    fn put(&mut self, s: &str) {
        match self.st.dest {
            Dest::Text if !self.st.hidden => self.para.text(self.st.f, s),
            Dest::Title => self.out.title.push_str(s),
            Dest::Author => self.out.author.push_str(s),
            Dest::Styles => self.name.push_str(s),
            _ => {}
        }
    }

    fn unicode(&mut self, n: i32) {
        self.flush();
        let u = n as u16;
        let s = match (self.hi.take(), u) {
            (_, 0xd800..=0xdbff) => {
                self.hi = Some(u);
                return;
            }
            (Some(h), 0xdc00..=0xdfff) => String::from_utf16_lossy(&[h, u]),
            // Символьные шрифты Windows: маркеры списков и подобное.
            (_, 0xf000..=0xf0ff) => "•".into(),
            _ => String::from_utf16_lossy(&[u]),
        };
        self.put(&s);
    }

    fn end_table(&mut self) {
        if !self.table.is_empty() {
            let mut t = Elem::new("table");
            t.kids = std::mem::take(&mut self.table).into_iter().map(Node::El).collect();
            self.out.blocks.push(Block { e: t, head: None });
        }
    }

    fn cell_text(&mut self) {
        let k = std::mem::take(&mut self.para).elem("p", false).kids;
        if !k.is_empty() && !self.cell.is_empty() {
            self.cell.push(Node::Text(" ".into()));
        }
        self.cell.extend(k);
    }

    fn end_para(&mut self) {
        self.flush();
        if let Some((_, ps)) = &mut self.main {
            ps.push(std::mem::take(&mut self.para).note_elem());
            return;
        }
        if self.st.table {
            return self.cell_text();
        }
        self.end_table();
        let p = std::mem::take(&mut self.para);
        let style = self.styles.get(&self.st.style);
        let name = style.map_or("", |s| s.0.as_str());
        if name.starts_with("toc ") {
            return;
        }
        if name == "title" && self.out.title.trim().is_empty() {
            let t = p.elem("p", true).text();
            if !t.is_empty() {
                self.out.title = t;
                return;
            }
        }
        let level = self.st.level.or(style.and_then(|s| s.1));
        self.out.para(&p, level);
    }

    fn end_group(&mut self) {
        self.flush();
        let Some(old) = self.stack.pop() else { return };
        let was = std::mem::replace(&mut self.st, old);
        if was.dest == Dest::Styles && self.st.dest == Dest::Styles {
            let n = std::mem::take(&mut self.name).trim_end_matches(';').trim().to_lowercase();
            let l = n.strip_prefix("heading ").or(n.strip_prefix("заголовок ")).and_then(|x| x.parse().ok()).or(was.level);
            let n = if n == "название" { "title".into() } else { n };
            self.styles.insert(was.style, (n, l));
        }
        if was.note {
            let last = std::mem::take(&mut self.para).note_elem();
            if let Some((p, mut ps)) = self.main.take() {
                if !last.kids.is_empty() {
                    ps.push(last);
                }
                let id = format!("fn{}", self.out.notes.len() + 1);
                self.out.notes.push((id.clone(), ps));
                self.para = p;
                self.para.note(&id);
            }
        }
        if was.pict {
            let d = std::mem::take(&mut self.pict);
            self.nibble = None;
            self.pics += 1;
            if !d.is_empty() {
                if let Some(id) = self.out.image(&format!("image{}", self.pics), &d) {
                    self.para.image(&id);
                }
            }
        }
    }

    fn word(&mut self, w: &str, n: Option<i32>) {
        let on = n != Some(0);
        self.flush();
        // Внутри пропущенной группы важен только её конец.
        if self.st.dest == Dest::Skip {
            return;
        }
        match w {
            "ansicpg" => self.page = n.and_then(codepage).unwrap_or(self.page),
            "mac" => self.page = encoding_rs::MACINTOSH,
            "uc" => self.st.uc = n.unwrap_or(1).max(0) as usize,
            "u" => self.unicode(n.unwrap_or(0)),
            "f" => self.st.font = n.unwrap_or(0),
            "fcharset" if self.st.dest == Dest::Fonts => {
                if let Some(e) = n.and_then(charset) {
                    self.fonts.insert(self.st.font, e);
                }
            }
            "fonttbl" => self.st.dest = Dest::Fonts,
            "stylesheet" => {
                self.st.dest = Dest::Styles;
                self.st.style = 0;
            }
            "s" => self.st.style = n.unwrap_or(0),
            "cs" | "ds" | "ts" if self.st.dest == Dest::Styles => self.st.style = -1 - n.unwrap_or(0),
            "outlinelevel" => self.st.level = n.filter(|l| (0..9).contains(l)).map(|l| l as u8 + 1),
            "info" => self.st.dest = Dest::Info,
            "title" if self.st.dest == Dest::Info => self.st.dest = Dest::Title,
            "author" if self.st.dest == Dest::Info => self.st.dest = Dest::Author,
            "colortbl" | "header" | "headerl" | "headerr" | "headerf" | "footer" | "footerl" | "footerr" | "footerf"
            | "fldinst" | "nonshppict" | "objdata" | "listtable" | "listoverridetable" | "revtbl" | "rsidtbl"
            | "generator" | "xmlnstbl" | "themedata" | "colorschememapping" | "latentstyles" | "datastore"
            | "filetbl" | "bkmkstart" | "bkmkend" | "atnid" | "atnauthor" | "annotation" | "ftnsep" | "ftnsepc"
            | "aftnsep" | "aftnsepc" | "ftncn" | "aftncn" | "sp" | "tc" | "xe" | "pgdsctbl" => self.st.dest = Dest::Skip,
            "pict" => {
                self.st.dest = Dest::Pict;
                self.st.pict = true;
            }
            _ if self.st.dest != Dest::Text => {}
            "footnote" if self.main.is_none() => {
                self.main = Some((std::mem::take(&mut self.para), vec![]));
                self.st.note = true;
                self.st.f = Fmt::default();
                self.st.table = false;
            }
            "b" => self.st.f.b = on,
            "i" => self.st.f.i = on,
            "strike" | "striked" => self.st.f.strike = on,
            "super" => (self.st.f.sup, self.st.f.sub) = (on, false),
            "sub" => (self.st.f.sup, self.st.f.sub) = (false, on),
            "nosupersub" => (self.st.f.sup, self.st.f.sub) = (false, false),
            "v" | "deleted" => self.st.hidden = on,
            "plain" => {
                self.st.f = Fmt::default();
                self.st.hidden = false;
            }
            "pard" => {
                self.st.style = 0;
                self.st.level = None;
                self.st.table = false;
            }
            "intbl" => self.st.table = self.main.is_none(),
            "par" | "line" | "sect" => self.end_para(),
            "cell" => {
                self.cell_text();
                self.row.push(Elem { name: "td".into(), attrs: vec![], kids: std::mem::take(&mut self.cell) });
            }
            "row" => {
                let r = std::mem::take(&mut self.row);
                if !r.is_empty() {
                    self.table.push(Elem { name: "tr".into(), attrs: vec![], kids: r.into_iter().map(Node::El).collect() });
                }
                self.para = Para::default();
            }
            "tab" => self.put(" "),
            "emdash" => self.put("—"),
            "endash" => self.put("–"),
            "lquote" => self.put("‘"),
            "rquote" => self.put("’"),
            "ldblquote" => self.put("“"),
            "rdblquote" => self.put("”"),
            "bullet" => self.put("•"),
            "emspace" | "enspace" | "qmspace" => self.put(" "),
            _ => {}
        }
    }
}

pub fn read(src: &[u8]) -> Source {
    let mut r = Reader {
        st: State {
            f: Fmt::default(), hidden: false, uc: 1, font: -1, dest: Dest::Text, style: 0,
            level: None, table: false, note: false, pict: false,
        },
        stack: vec![],
        bytes: vec![],
        hi: None,
        page: encoding_rs::WINDOWS_1251,
        fonts: HashMap::new(),
        styles: HashMap::new(),
        name: String::new(),
        pict: vec![],
        nibble: None,
        pics: 0,
        para: Para::default(),
        main: None,
        row: vec![],
        table: vec![],
        cell: vec![],
        out: Source::default(),
    };
    let mut i = 0;
    // Сколько запасных символов пропустить после \u.
    let mut skip = 0usize;
    while i < src.len() {
        let c = src[i];
        i += 1;
        match c {
            b'{' => {
                r.flush();
                skip = 0;
                r.stack.push(r.st.clone());
                (r.st.note, r.st.pict) = (false, false);
            }
            b'}' => {
                skip = 0;
                r.end_group();
            }
            b'\\' => {
                let Some(&n) = src.get(i) else { break };
                if n.is_ascii_alphabetic() {
                    let s = i;
                    while src.get(i).is_some_and(u8::is_ascii_alphabetic) {
                        i += 1;
                    }
                    let w = std::str::from_utf8(&src[s..i]).unwrap_or("");
                    let ns = i;
                    if src.get(i) == Some(&b'-') && src.get(i + 1).is_some_and(u8::is_ascii_digit) {
                        i += 1;
                    }
                    while src.get(i).is_some_and(u8::is_ascii_digit) {
                        i += 1;
                    }
                    let num = std::str::from_utf8(&src[ns..i]).ok().and_then(|x| x.parse::<i32>().ok());
                    if src.get(i) == Some(&b' ') {
                        i += 1;
                    }
                    if w == "bin" {
                        let e = i.saturating_add(num.unwrap_or(0).max(0) as usize).min(src.len());
                        if r.st.dest == Dest::Pict {
                            r.pict.extend_from_slice(&src[i..e]);
                        }
                        i = e;
                        continue;
                    }
                    if skip > 0 && w != "u" {
                        skip -= 1;
                        continue;
                    }
                    r.word(w, num);
                    skip = if w == "u" { r.st.uc } else { 0 };
                    continue;
                }
                i += 1;
                if n == b'\'' {
                    let h = src.get(i..i + 2).and_then(|h| std::str::from_utf8(h).ok()).and_then(|h| u8::from_str_radix(h, 16).ok());
                    i = (i + 2).min(src.len());
                    if skip > 0 {
                        skip -= 1;
                    } else if let Some(b) = h {
                        r.bytes.push(b);
                    }
                    continue;
                }
                if n == b'*' {
                    // Неизвестное расширение. Исключения: картинки и номера списков.
                    let rest = &src[i..(i + 14).min(src.len())];
                    if !rest.starts_with(b"\\shppict") {
                        r.st.dest = Dest::Skip;
                    }
                    continue;
                }
                if skip > 0 {
                    skip -= 1;
                    continue;
                }
                match n {
                    b'~' => {
                        r.flush();
                        r.put("\u{a0}");
                    }
                    b'_' => r.bytes.push(b'-'),
                    b'\\' | b'{' | b'}' => r.bytes.push(n),
                    b'\n' | b'\r' => r.word("par", None),
                    _ => {}
                }
            }
            b'\r' | b'\n' => {}
            _ if r.st.dest == Dest::Pict => {
                if let Some(h) = (c as char).to_digit(16) {
                    match r.nibble.take() {
                        Some(a) => r.pict.push(a << 4 | h as u8),
                        None => r.nibble = Some(h as u8),
                    }
                }
            }
            _ if skip > 0 => skip -= 1,
            _ => r.bytes.push(c),
        }
    }
    while !r.stack.is_empty() {
        r.end_group();
    }
    r.flush();
    if !r.para.is_empty() {
        r.st.table = false;
        r.end_para();
    }
    r.end_table();
    r.out
}
