//! Чтение docx. Префиксы имён при разборе отброшены: `w:p` это `p`, атрибут `w:val` это `l:val`.

use crate::docs::{Fmt, Para, Source};
use crate::xml::{parse, Elem, Node};
use std::collections::HashMap;
use std::io::Read;

type Zip<'a> = zip::ZipArchive<std::io::Cursor<&'a [u8]>>;
const LIMIT: u64 = 400 << 20;

fn file(z: &mut Zip, name: &str) -> Option<Vec<u8>> {
    let mut v = vec![];
    z.by_name(name).ok()?.take(LIMIT).read_to_end(&mut v).ok()?;
    Some(v)
}

fn xml(z: &mut Zip, name: &str) -> Option<Elem> {
    let (s, _, _) = crate::import::decode(&file(z, name)?);
    parse(&s).root.kids.into_iter().find_map(|n| match n {
        Node::El(e) => Some(e),
        _ => None,
    })
}

fn val(e: &Elem) -> &str {
    e.get("l:val").unwrap_or("")
}

/// Переключатель вида `<w:b/>` или `<w:b w:val="0"/>`.
fn flag(p: Option<&Elem>, name: &str) -> Option<bool> {
    p?.child(name).map(|e| !matches!(val(e), "0" | "false" | "off" | "none"))
}

#[derive(Default, Clone)]
struct Style {
    name: String,
    base: String,
    level: Option<u8>,
    b: Option<bool>,
    i: Option<bool>,
    num: Option<(String, usize)>,
}

struct Level {
    fmt: String,
    text: String,
    start: usize,
}

struct Reader {
    styles: HashMap<String, Style>,
    levels: HashMap<String, (String, Vec<Level>)>,
    counts: HashMap<String, Vec<usize>>,
    rels: HashMap<String, String>,
    media: HashMap<String, Vec<u8>>,
    out: Source,
}

fn level_of(ppr: Option<&Elem>) -> Option<u8> {
    ppr?.child("outlineLvl").and_then(|e| val(e).parse::<u8>().ok()).filter(|l| *l < 9).map(|l| l + 1)
}

fn num_of(ppr: Option<&Elem>) -> Option<(String, usize)> {
    let n = ppr?.child("numPr")?;
    let lvl = n.child("ilvl").and_then(|e| val(e).parse().ok()).unwrap_or(0);
    Some((n.child("numId").map(|e| val(e).to_string()).unwrap_or_default(), lvl))
}

fn number(fmt: &str, n: usize) -> String {
    let letter = |a: &str| {
        let c: Vec<char> = a.chars().collect();
        let n = n.max(1) - 1;
        c[n % c.len()].to_string().repeat(n / c.len() + 1)
    };
    match fmt {
        "upperRoman" | "lowerRoman" => {
            let mut n = n;
            let mut s = String::new();
            for (v, r) in [(1000, "M"), (900, "CM"), (500, "D"), (400, "CD"), (100, "C"), (90, "XC"), (50, "L"), (40, "XL"), (10, "X"), (9, "IX"), (5, "V"), (4, "IV"), (1, "I")] {
                while n >= v {
                    s += r;
                    n -= v;
                }
            }
            if fmt == "lowerRoman" { s.to_lowercase() } else { s }
        }
        "lowerLetter" => letter("abcdefghijklmnopqrstuvwxyz"),
        "upperLetter" => letter("ABCDEFGHIJKLMNOPQRSTUVWXYZ"),
        "russianLower" => letter("абвгдежзиклмнопрстуфхцчшщэюя"),
        "russianUpper" => letter("АБВГДЕЖЗИКЛМНОПРСТУФХЦЧШЩЭЮЯ"),
        _ => n.to_string(),
    }
}

impl Reader {
    fn style<T>(&self, id: &str, f: impl Fn(&Style) -> Option<T>) -> Option<T> {
        let mut id = id.to_string();
        for _ in 0..12 {
            let s = self.styles.get(&id)?;
            if let Some(v) = f(s) {
                return Some(v);
            }
            id = s.base.clone();
        }
        None
    }

    /// Номер, который Word рисует сам и в тексте не хранит.
    fn label(&mut self, num: &(String, usize)) -> Option<String> {
        let (abs, levels) = self.levels.get(&num.0)?;
        let at = num.1.min(8);
        let l = levels.get(at)?;
        let c = self.counts.entry(abs.clone()).or_insert_with(|| vec![0; 9]);
        c[at] = if c[at] == 0 { l.start } else { c[at] + 1 };
        c[at + 1..].fill(0);
        if l.fmt == "none" {
            return None;
        }
        if l.fmt == "bullet" {
            return Some("• ".into());
        }
        let mut t = l.text.clone();
        for (i, x) in levels.iter().enumerate().take(9) {
            let n = if c[i] == 0 { x.start } else { c[i] };
            t = t.replace(&format!("%{}", i + 1), &number(&x.fmt, n));
        }
        (!t.trim().is_empty()).then(|| t.trim().to_string() + " ")
    }

    fn paragraph(&mut self, e: &Elem) -> (Vec<Para>, Option<u8>, String) {
        let ppr = e.child("pPr");
        let id = ppr.and_then(|p| p.child("pStyle")).map(|s| val(s).to_string()).unwrap_or_default();
        let name = self.styles.get(&id).map(|s| s.name.clone()).unwrap_or_default();
        let level = level_of(ppr).or_else(|| self.style(&id, |s| s.level));
        let base = Fmt {
            b: self.style(&id, |s| s.b).unwrap_or(false),
            i: self.style(&id, |s| s.i).unwrap_or(false),
            ..Default::default()
        };
        let mut ps = vec![Para::default()];
        let mut boxes = vec![];
        self.runs(e, base, &mut ps, &mut boxes);
        if let Some(l) = num_of(ppr).or_else(|| self.style(&id, |s| s.num.clone())) {
            if !ps[0].is_empty() {
                if let Some(t) = self.label(&l) {
                    let mut p = Para::default();
                    p.text(Fmt::default(), &t);
                    p.append(std::mem::take(&mut ps[0]));
                    ps[0] = p;
                }
            }
        }
        for b in boxes {
            for x in b.els().filter(|x| x.name == "p") {
                ps.extend(self.paragraph(x).0);
            }
        }
        (ps, level, name)
    }

    fn runs<'a>(&mut self, e: &'a Elem, base: Fmt, ps: &mut Vec<Para>, boxes: &mut Vec<&'a Elem>) {
        for x in e.els() {
            match x.name.as_str() {
                "r" => self.run(x, base, ps, boxes),
                // Удалённое при рецензировании остаётся в файле, но не в книге.
                "pPr" | "del" | "moveFrom" | "Fallback" => {}
                "oMath" | "oMathPara" => ps.last_mut().unwrap().text(base, &x.text()),
                _ => self.runs(x, base, ps, boxes),
            }
        }
    }

    fn run<'a>(&mut self, r: &'a Elem, base: Fmt, ps: &mut Vec<Para>, boxes: &mut Vec<&'a Elem>) {
        let pr = r.child("rPr");
        if flag(pr, "vanish") == Some(true) {
            return;
        }
        let rs = pr.and_then(|p| p.child("rStyle")).map(|s| val(s).to_string()).unwrap_or_default();
        let va = pr.and_then(|p| p.child("vertAlign")).map_or("", val);
        let f = Fmt {
            b: flag(pr, "b").or_else(|| self.style(&rs, |s| s.b)).unwrap_or(base.b),
            i: flag(pr, "i").or_else(|| self.style(&rs, |s| s.i)).unwrap_or(base.i),
            strike: flag(pr, "strike").unwrap_or(false),
            sup: va == "superscript",
            sub: va == "subscript",
        };
        for x in r.els() {
            let p = ps.last_mut().unwrap();
            match x.name.as_str() {
                "t" => p.text(f, &x.kids.iter().map(|k| if let Node::Text(t) = k { t.as_str() } else { "" }).collect::<String>()),
                "tab" | "ptab" => p.text(f, " "),
                "noBreakHyphen" => p.text(f, "-"),
                "br" if x.get("l:type").is_none() => ps.push(Para::default()),
                "cr" => ps.push(Para::default()),
                "footnoteReference" => p.note(&format!("fn{}", x.get("l:id").unwrap_or(""))),
                "endnoteReference" => p.note(&format!("en{}", x.get("l:id").unwrap_or(""))),
                "drawing" | "pict" | "object" | "AlternateContent" => self.graphics(x, ps, boxes),
                _ => {}
            }
        }
    }

    fn graphics<'a>(&mut self, e: &'a Elem, ps: &mut [Para], boxes: &mut Vec<&'a Elem>) {
        for x in e.els() {
            match x.name.as_str() {
                "Fallback" => {}
                "txbxContent" => boxes.push(x),
                "blip" | "imagedata" => {
                    let rid = x.get("l:embed").or(x.get("l:id")).unwrap_or("");
                    let Some(target) = self.rels.get(rid).cloned() else { continue };
                    let Some(data) = self.media.get(&target) else { continue };
                    let key = target.rsplit('/').next().unwrap_or("").split('.').next().unwrap_or("img").to_string();
                    if let Some(id) = self.out.image(&key, data) {
                        ps.last_mut().unwrap().image(&id);
                    }
                }
                _ => self.graphics(x, ps, boxes),
            }
        }
    }

    fn cell(&mut self, e: &Elem, out: &mut Vec<Para>) {
        for x in e.els() {
            match x.name.as_str() {
                "p" => out.extend(self.paragraph(x).0),
                "tcPr" | "tblPr" | "trPr" | "del" => {}
                _ => self.cell(x, out),
            }
        }
    }

    fn rows(&mut self, e: &Elem, table: &mut Elem) {
        for x in e.els() {
            if x.name != "tr" {
                if matches!(x.name.as_str(), "sdt" | "sdtContent" | "ins") {
                    self.rows(x, table);
                }
                continue;
            }
            let mut tr = Elem::new("tr");
            for c in x.els().filter(|c| c.name == "tc") {
                let mut ps = vec![];
                self.cell(c, &mut ps);
                let mut td = Elem::new("td");
                for p in ps.iter().filter(|p| !p.is_empty()) {
                    if !td.kids.is_empty() {
                        td.kids.push(Node::Text(" ".into()));
                    }
                    td.kids.extend(p.elem("p", false).kids);
                }
                if let Some(s) = c.child("tcPr").and_then(|p| p.child("gridSpan")) {
                    td.set("colspan", val(s));
                }
                tr = tr.kid(td);
            }
            if !tr.kids.is_empty() {
                table.kids.push(Node::El(tr));
            }
        }
    }

    fn blocks(&mut self, e: &Elem) {
        for x in e.els() {
            match x.name.as_str() {
                "p" => {
                    let (ps, level, name) = self.paragraph(x);
                    let name = name.to_lowercase();
                    // Оглавление читалка строит сама.
                    if name.starts_with("toc ") || name == "toc heading" {
                        continue;
                    }
                    if name == "title" && self.out.title.is_empty() {
                        let t = ps.iter().map(|p| p.elem("p", true).text()).collect::<Vec<_>>().join(" ");
                        if !t.trim().is_empty() {
                            self.out.title = t.trim().into();
                            continue;
                        }
                    }
                    match level {
                        Some(_) => {
                            let mut one = Para::default();
                            for p in ps {
                                if !one.is_empty() {
                                    one.text(Fmt::default(), " ");
                                }
                                one.append(p);
                            }
                            self.out.para(&one, level);
                        }
                        None => ps.iter().for_each(|p| self.out.para(p, None)),
                    }
                }
                "tbl" => {
                    let mut t = Elem::new("table");
                    self.rows(x, &mut t);
                    if !t.kids.is_empty() {
                        self.out.blocks.push(crate::docs::Block { e: t, head: None });
                    }
                }
                "sdt" => {
                    let toc = x.child("sdtPr").and_then(|p| p.child("docPartObj")).and_then(|d| d.child("docPartGallery"));
                    if !toc.is_some_and(|g| val(g) == "Table of Contents") {
                        self.blocks(x);
                    }
                }
                "sdtContent" | "ins" | "customXml" | "smartTag" => self.blocks(x),
                _ => {}
            }
        }
    }
}

pub fn read(bytes: &[u8]) -> Result<Source, String> {
    let mut z = zip::ZipArchive::new(std::io::Cursor::new(bytes)).map_err(|_| "Документ повреждён")?;
    let doc = xml(&mut z, "word/document.xml").ok_or("Это не документ Word: внутри нет текста")?;
    let mut r = Reader {
        styles: HashMap::new(),
        levels: HashMap::new(),
        counts: HashMap::new(),
        rels: HashMap::new(),
        media: HashMap::new(),
        out: Source::default(),
    };
    for s in xml(&mut z, "word/styles.xml").iter().flat_map(|e| e.els()).filter(|e| e.name == "style") {
        let (ppr, rpr) = (s.child("pPr"), s.child("rPr"));
        let name = s.child("name").map(|n| val(n).to_string()).unwrap_or_default();
        let level = name
            .to_lowercase()
            .strip_prefix("heading ")
            .and_then(|n| n.parse().ok())
            .or_else(|| level_of(ppr));
        let st = Style {
            level,
            base: s.child("basedOn").map(|n| val(n).to_string()).unwrap_or_default(),
            b: flag(rpr, "b"),
            i: flag(rpr, "i"),
            num: num_of(ppr),
            name,
        };
        r.styles.insert(s.get("l:styleId").unwrap_or("").to_string(), st);
    }
    if let Some(n) = xml(&mut z, "word/numbering.xml") {
        for x in n.els().filter(|e| e.name == "num") {
            let abs = x.child("abstractNumId").map_or("", val);
            let Some(a) = n.els().find(|e| e.name == "abstractNum" && e.get("l:abstractNumId") == Some(abs)) else { continue };
            let get = |l: &Elem, k: &str| l.child(k).map(|e| val(e).to_string()).unwrap_or_default();
            let levels = a
                .els()
                .filter(|e| e.name == "lvl")
                .map(|l| Level { fmt: get(l, "numFmt"), text: get(l, "lvlText"), start: get(l, "start").parse().unwrap_or(1) })
                .collect();
            r.levels.insert(x.get("l:numId").unwrap_or("").to_string(), (abs.to_string(), levels));
        }
    }
    let media: Vec<String> = z.file_names().flatten().map(|n| n.to_string()).filter(|n| n.contains("media/")).collect();
    for m in media {
        if let Some(d) = file(&mut z, &m) {
            r.media.insert(m.trim_start_matches("word/").to_string(), d);
        }
    }
    let rels = |z: &mut Zip, part: &str| -> HashMap<String, String> {
        xml(z, &format!("word/_rels/{part}.xml.rels"))
            .iter()
            .flat_map(|e| e.els())
            .map(|e| {
                let t = e.get("Target").unwrap_or("").trim_start_matches("/word/").to_string();
                (e.get("Id").unwrap_or("").to_string(), t)
            })
            .collect()
    };
    r.rels = rels(&mut z, "document");
    if let Some(b) = doc.child("body") {
        r.blocks(b);
    }
    for (part, tag, key) in [("footnotes", "footnote", "fn"), ("endnotes", "endnote", "en")] {
        let Some(n) = xml(&mut z, &format!("word/{part}.xml")) else { continue };
        r.rels = rels(&mut z, part);
        for x in n.els().filter(|e| e.name == tag && e.get("l:type").is_none_or(|t| t == "normal")) {
            let mut ps = vec![];
            r.cell(x, &mut ps);
            let ps = ps.into_iter().map(Para::note_elem).collect();
            r.out.notes.push((format!("{key}{}", x.get("l:id").unwrap_or("")), ps));
        }
    }
    let core = xml(&mut z, "docProps/core.xml");
    let prop = |n: &str| core.as_ref().and_then(|c| c.child(n)).map(|e| e.text()).unwrap_or_default();
    r.out.author = prop("creator");
    if r.out.title.is_empty() {
        r.out.title = prop("title");
    }
    Ok(r.out)
}
