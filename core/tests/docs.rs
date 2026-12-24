use fb2core::{docs, export};
use std::collections::HashMap;
use std::io::Write;

fn fb2(bytes: &[u8]) -> (docs::Preview, String) {
    let p = docs::open(bytes, &HashMap::new(), true, "Т").unwrap();
    let b = p.book.as_ref().unwrap();
    let x = export::fb2(&b.doc, "Т");
    assert!(export::check(&x).is_empty(), "{:?}\n{x}", export::check(&x));
    (p, x)
}

fn has(s: &str, parts: &[&str]) {
    for p in parts {
        assert!(s.contains(p), "нет «{p}» в:\n{s}");
    }
}

const RTF: &str = r"{\rtf1\ansi\ansicpg1251\deff0{\fonttbl{\f0\fcharset204 Times;}{\f1\fcharset0 Arial;}}{\colortbl;\red0\green0\blue0;}
{\stylesheet{\s0 Normal;}{\s1\outlinelevel0\b heading 1;}{\*\cs10 Default;}}{\info{\title \'ca\'ed\'e8\'e3\'e0}{\author Ivan Petrov}}
{\header \pard Колонтитул\par}
\pard\plain\s1\b \'c3\'eb\'e0\'e2\'e0 1\par
\pard\plain \f0 \'cf\'f0{\i \'e8\'e2}\'e5\'f2, \u1084?\u1080\'3f\u1088? {\uc0\u8212 }{\f1 caf\'e9} {\v hidden}a\~b\-c\_d \{x\}{\super \chftn}{\footnote\pard\plain {\super\chftn} \'d1\'ed\'ee\'f1\'ea\'e0 {\b x}\par \super second}.\line next{\field{\*\fldinst HYPERLINK x}{\fldrslt link}}\par
{\*\unknown \par secret}{\listtext 1.\tab}item\par
\trowd\cellx100\cellx200\pard\intbl a\cell b\par c\cell\row\pard
{\pict\wmetafile8 0100}{\*\shppict{\pict\pngblip 89504e470d0a}}\par
\pard\plain\s1 \'c3\'eb\'e0\'e2\'e0 2\par\pard end}";

#[test]
fn rtf() {
    let src: Vec<u8> = encoding_rs::WINDOWS_1251.encode(RTF).0.into_owned();
    let (p, x) = fb2(&src);
    assert_eq!(p.rows.iter().map(|r| r.title.as_str()).collect::<Vec<_>>(), ["Глава 1", "Глава 2"]);
    has(&x, &[
        "<book-title>Книга</book-title>", "<p>Пр<emphasis>ив</emphasis>ет, мир —café a\u{a0}bc-d {x}<a l:href=\"#fn1\" type=\"note\">[1]</a>.</p>",
        "<p>nextlink</p>", "<p>1. item</p>", "<table><tr><td>a</td><td>b c</td></tr></table>", "<image l:href=\"#image2.png\"/>",
        "<p>Сноска <strong>x</strong></p><p>second</p>", "<p>end</p>",
    ]);
    for no in ["secret", "hidden", "Колонтитул", "Petrov", "HYPERLINK"] {
        assert!(!x.contains(no), "{no}\n{x}");
    }
    assert!(p.book.unwrap().warnings[0].contains(": 1"));
    // Обрезанный файл не должен ронять программу.
    for n in 5..src.len() {
        let _ = docs::open(&src[..n], &HashMap::new(), true, "Т");
    }
}

fn docx(parts: &[(&str, &str)]) -> Vec<u8> {
    let mut z = zip::ZipWriter::new(std::io::Cursor::new(vec![]));
    for (n, s) in parts {
        z.start_file(*n, zip::write::SimpleFileOptions::default()).unwrap();
        z.write_all(s.as_bytes()).unwrap();
    }
    z.finish().unwrap().into_inner()
}

#[test]
fn word() {
    let styles = r#"<w:styles><w:style w:styleId="a1"><w:name w:val="heading 1"/><w:rPr><w:b/></w:rPr></w:style><w:style w:styleId="a2"><w:basedOn w:val="a1"/><w:name w:val="Мой"/></w:style><w:style w:styleId="q"><w:name w:val="Quote"/><w:rPr><w:i/></w:rPr></w:style><w:style w:styleId="t"><w:name w:val="toc 1"/></w:style></w:styles>"#;
    let num = r#"<w:numbering><w:abstractNum w:abstractNumId="7"><w:lvl w:ilvl="0"><w:start w:val="1"/><w:numFmt w:val="upperRoman"/><w:lvlText w:val="Глава %1."/></w:lvl></w:abstractNum><w:num w:numId="3"><w:abstractNumId w:val="7"/></w:num></w:numbering>"#;
    let head = |s: &str, t: &str| format!(r#"<w:p><w:pPr><w:pStyle w:val="{s}"/><w:numPr><w:ilvl w:val="0"/><w:numId w:val="3"/></w:numPr></w:pPr><w:r><w:t>{t}</w:t></w:r></w:p>"#);
    let doc = format!(
        r#"<w:document><w:body><w:p><w:pPr><w:pStyle w:val="t"/></w:pPr><w:r><w:t>Оглавление</w:t></w:r></w:p>{}<w:p><w:pPr><w:pStyle w:val="q"/></w:pPr><w:r><w:t xml:space="preserve">цитата </w:t></w:r><w:r><w:rPr><w:i w:val="0"/></w:rPr><w:t>прямо</w:t></w:r><w:del><w:r><w:delText>стёрто</w:delText></w:r></w:del><w:ins><w:r><w:t xml:space="preserve"> новое</w:t></w:r></w:ins><w:r><w:footnoteReference w:id="2"/></w:r></w:p><w:p><w:r><w:t>H</w:t></w:r><w:r><w:rPr><w:vertAlign w:val="subscript"/></w:rPr><w:t>2</w:t></w:r><w:r><w:t>O</w:t><w:br/><w:t>строка</w:t><w:br w:type="page"/></w:r></w:p>{}<w:p><w:r><w:t>всё</w:t></w:r></w:p></w:body></w:document>"#,
        head("a1", "Море"),
        head("a2", "Берег"),
    );
    let notes = r#"<w:footnotes><w:footnote w:type="separator" w:id="0"><w:p><w:r><w:t>---</w:t></w:r></w:p></w:footnote><w:footnote w:id="2"><w:p><w:r><w:footnoteRef/></w:r><w:r><w:t xml:space="preserve"> Текст</w:t></w:r></w:p></w:footnote></w:footnotes>"#;
    let z = docx(&[("word/document.xml", &doc), ("word/styles.xml", styles), ("word/numbering.xml", num), ("word/footnotes.xml", notes)]);
    let (p, x) = fb2(&z);
    assert_eq!(p.rows.iter().map(|r| r.title.as_str()).collect::<Vec<_>>(), ["Глава I. Море", "Глава II. Берег"]);
    has(&x, &["<p><emphasis>цитата </emphasis>прямо<emphasis> новое</emphasis><a l:href=\"#fn2\" type=\"note\">[1]</a></p>", "<p>H<sub>2</sub>O</p>\n<p>строка</p>", "<section id=\"fn2\"><title><p>1</p></title><p>Текст</p></section>"]);
    for no in ["Оглавление", "стёрто", "---"] {
        assert!(!x.contains(no), "{no}");
    }
    let off = docs::open(&z, &HashMap::from([(1, false)]), true, "Т").unwrap();
    assert_eq!(off.rows.len(), 1);
}

#[test]
fn about_book() {
    let doc = |author: &str, top: &str, ann: &str| fb2(format!("{{\\rtf1{{\\stylesheet{{\\s0 Normal;}}{{\\s1\\outlinelevel0 heading 1;}}}}{{\\info{{\\title Solaris}}{{\\author {author}}}}}\\pard\\s1 {top}\\par Solaris\\par \\pard\\s0 \\par \\'abSolaris / {top}\\'bb: Pub; City; 2016\\par {ann}\\pard\\s1 One\\par\\pard\\s0 text 1999\\par}}").as_bytes());
    let ann = "\\pard\\s1 Annotation\\par\\pard\\s0 {\\i About} it\\par ";
    let (p, x) = doc("Stanislaw Lem", "Stanislaw Lem", ann);
    has(&x, &["<author><first-name>Stanislaw</first-name><last-name>Lem</last-name></author><book-title>Solaris</book-title><annotation><p>About it</p></annotation><date>2016</date><lang>"]);
    assert!(p.ann && x.matches("About").count() == 1);
    assert_eq!(p.rows.iter().map(|r| r.title.as_str()).collect::<Vec<_>>(), ["Stanislaw Lem. Solaris", "One"]);
    // В свойствах владелец компьютера: автора берём со строки над названием.
    let (p, x) = doc("PC Owner", "Stanislaw Lem", "");
    assert!(!p.ann && x.contains("<last-name>Lem</last-name>") && !x.contains("Owner"));
    // Ничего похожего на имя нет: поле остаётся пустым.
    let (p, _) = doc("PC Owner", "part 1", "");
    assert_eq!(p.book.unwrap().doc.book.authors[0].last, "");
}

#[test]
fn cover() {
    let png = |w: u32, h: u32| format!("{{\\pict\\pngblip 89504e470d0a1a0a0000000d49484452{w:08x}{h:08x}}}\\par ");
    let doc = |a: &str| fb2(format!("{{\\rtf1 Title\\par {a}text\\par}}").as_bytes());
    // Крупная вытянутая картинка в начале становится обложкой и в тексте не повторяется.
    let (p, x) = doc(&png(600, 900));
    assert!(p.cover && p.images == 0);
    assert_eq!(p.book.unwrap().doc.cover, "image1.png");
    assert_eq!(x.matches("#image1.png").count(), 1);
    // Значок, широкая картинка и картинка посреди текста остаются на месте.
    for a in [png(80, 100), png(900, 600), format!("{}\\par {}", "word ".repeat(80), png(600, 900))] {
        let (p, x) = doc(&a);
        assert!(!p.cover && p.images == 1 && !x.contains("coverpage"));
    }
}

#[test]
fn double_headings() {
    let h = |l: u8, t: &str| format!("\\pard\\s{l} {t}\\par ");
    let p = |t: &str| format!("\\pard\\s0 {t}\\par ");
    let rows = |body: String| {
        let r = format!("{{\\rtf1{{\\stylesheet{{\\s0 Normal;}}{{\\s1\\outlinelevel0 heading 1;}}{{\\s2\\outlinelevel1 heading 2;}}}}{body}}}");
        fb2(r.as_bytes()).0.rows.into_iter().map(|r| r.title).collect::<Vec<_>>()
    };
    assert_eq!(rows(h(1, "Ojai") + &p("") + &h(1, "USA 1945") + &h(2, "Talk") + &p("a") + &h(1, "Madras") + &h(1, "India") + &p("b")), ["Ojai. USA 1945", "Talk", "Madras. India"]);
    // Список пустых глав и обычные соседние главы остаются как были.
    assert_eq!(rows(h(1, "Aa") + &h(1, "Bb") + &h(1, "Cc") + &p("x") + &h(1, "Dd") + &p("y")), ["Aa", "Bb", "Cc", "Dd"]);
    // Строки вплотную, а вокруг пусто: это один заголовок. Звёздочки в стиле заголовка главой не становятся.
    let three = p("z") + &p("") + &h(1, "Part 4") + &h(1, "How it ended") + &h(1, "Eight stages") + &p("") + &p("x") + &p("") + &h(1, "* * *") + &p("") + &p("y");
    assert_eq!(rows(three), ["Beginning", "Part 4. How it ended. Eight stages"]);
}

#[test]
fn zipped() {
    let z = docx(&[("__MACOSX/a.rtf", "x"), ("Книга.RTF", "{\\rtf1 Hello\\par}")]);
    assert!(fb2core::import::has_document(&z));
    let (p, x) = fb2(&z);
    has(&x, &["<p>Hello</p>"]);
    assert!(p.book.unwrap().warnings.is_empty());
    let two = docx(&[("a.rtf", "{\\rtf1 A\\par}"), ("b.rtf", "{\\rtf1 B\\par}")]);
    assert!(fb2(&two).0.book.unwrap().warnings[0].contains("a.rtf"));
    // fb2 важнее документа рядом, а сам docx за архив с документом не считается.
    assert!(!fb2core::import::has_document(&docx(&[("a.rtf", ""), ("b.fb2", "")])));
    assert!(!fb2core::import::has_document(&docx(&[("word/document.xml", "")])));
    let e = docs::open(&docx(&[("a.txt", "")]), &HashMap::new(), true, "Т");
    assert!(e.is_err());
}

#[test]
fn wrong_files() {
    for b in [&b"\xd0\xcf\x11\xe0\xa1\xb1"[..], b"PK\x03\x04", b"hello", b"", b"{\\rtf1}"] {
        assert!(docs::open(b, &HashMap::new(), true, "Т").is_err());
    }
}
