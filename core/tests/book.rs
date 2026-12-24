use fb2core::{export, import, model::*, new_doc, xml};

const HARD: &str = r##"<?xml version="1.0" encoding="windows-1251"?>
<!DOCTYPE x>
<FictionBook xmlns="http://www.gribuser.ru/xml/fictionbook/2.0" xmlns:xlink="http://www.w3.org/1999/xlink">
<stylesheet type="text/css">.a { color: red }</stylesheet>
<description><title-info><genre>sf</genre><genre match="50">sf_space</genre>
<author><first-name>Анна</first-name><middle-name>Петровна</middle-name><last-name>Ли</last-name><home-page>http://a.b</home-page></author>
<author><nickname>Кот</nickname></author>
<book-title>Книга &amp; мир</book-title><annotation><p>Раз <emphasis>два</emphasis></p><p>Три</p></annotation>
<keywords>море</keywords><date value="1999-01-01">1999</date><coverpage><image xlink:href="#cover.jpg"/></coverpage><lang>ru</lang><src-lang>en</src-lang>
<translator><first-name>П</first-name><last-name>Р</last-name></translator><sequence name="Цикл" number="2"/></title-info>
<document-info><author><nickname>x</nickname></author><date>2001</date><id>ABC</id><version>1.1</version><history><p>история</p></history></document-info>
<publish-info><publisher>Изд</publisher><year>2000</year></publish-info><custom-info info-type="z">своё</custom-info></description>
<body><title><p>Анна Ли</p><p>Книга</p></title><epigraph><p>Эпиграф книги<a xlink:href="#n9" type="note">[9]</a></p></epigraph>
<section id="s1"><title><p>Часть 1</p><p>Берег<a xlink:href="#n2" type="note">2</a></p></title>
<epigraph><p>Эпи</p><text-author>Кто-то</text-author></epigraph>
<section><p>Вступление к части.</p></section>
<section><title><p>Глава 1</p></title>
<p id="p1">Текст <strong>жирный <emphasis>и косой</emphasis></strong><a xlink:href="#n1" type="note"><sup>1</sup></a>,&nbsp;дальше <image xlink:href="#i.png"/>.</p>
<poem><title><p>Стих</p></title><stanza><v>Строка раз<a xlink:href="#n3" type="note">[3]</a></v><v>Строка два</v></stanza><text-author>Поэт</text-author></poem>
<empty-line/><subtitle>* * *</subtitle>
<table><tr><th colspan="2">A</th></tr><tr><td>1</td><td>2</td></tr></table>
<cite><p>Цитата</p></cite><image xlink:href="#i.png"/>
<p>См. <a xlink:href="#p1">выше</a> и <style name="k">стиль</style>, <a xlink:href="#n1" type="note">слово</a> <code>x &lt; y</code> H<sub>2</sub>O</p>
</section>
<section><title><p>Глава 2</p></title><p>Конец</p></section>
</section>
<section><p>Без названия</p><section><title><p>Внутри</p></title><p>а</p></section><p>Хвост после раздела</p></section>
</body>
<body name="notes"><title><p>Сноски</p></title>
<section id="n1"><title><p>1</p></title><p>Первая <emphasis>курсив</emphasis></p></section>
<section id="n2"><title><p>2</p><p>Подзаголовок</p></title><p>Вторая, см. <a xlink:href="#n4" type="note">4</a></p></section>
<section id="n3"><title><p>3</p></title><p>Третья</p><p>Второй абзац</p></section>
<section id="n4"><title><p>4</p></title><p>Из сноски</p></section>
<section id="n5"><title><p>5</p></title><p>Забытая</p></section>
<section id="n9"><title><p>9</p></title>Без абзаца</section></body>
<body name="comments"><section id="k1"><p>Комментарий</p></section></body>
<binary id="cover.jpg" content-type="image/jpeg">AAAA
BBBB</binary><binary id="i.png" content-type="image/png">CCCC</binary><binary id="lost.png" content-type="image/png">DDDD</binary>
</FictionBook>"##;

fn hard() -> Opened {
    let (b, _, _) = encoding_rs::WINDOWS_1251.encode(HARD);
    import::open(&b, "Тест").unwrap()
}

fn has(s: &str, parts: &[&str]) {
    for p in parts {
        assert!(s.contains(p), "нет «{p}» в:\n{s}");
    }
}

#[test]
fn foreign_book_survives() {
    let o = hard();
    assert_eq!(o.encoding, "windows-1251");
    assert_eq!(o.warnings.len(), 1, "{:?}", o.warnings);
    let d = &o.doc;
    assert_eq!(d.book.title, "Книга & мир");
    assert_eq!(d.book.ann, "Раз два\nТри");
    assert_eq!(d.ch[0].title, "Часть 1. Берег");
    assert!(d.ch[0].html.contains("Вступление"));
    assert_eq!(d.ch[0].kids.len(), 2);
    assert_eq!(d.ch[1].kids.len(), 2);

    let x = export::fb2(d, "Тест");
    has(&x, &[
        "encoding=\"utf-8\"", "<genre match=\"50\">sf_space</genre>", "<home-page>http://a.b</home-page>",
        "<p>Раз <emphasis>два</emphasis></p>", "<keywords>море</keywords>", "<src-lang>en</src-lang>", "<translator>",
        "<sequence name=\"Цикл\" number=\"2\"/>", "<history><p>история</p></history>", "<publisher>Изд</publisher>",
        "<custom-info info-type=\"z\">своё</custom-info>", ".a { color: red }", "<p>Эпиграф книги<a l:href=\"#n9\" type=\"note\">[1]</a></p>",
        "<p>Берег<a l:href=\"#n2\" type=\"note\">[2]</a></p>", "<text-author>Кто-то</text-author></epigraph>\n<section>\n<p>Вступление",
        "<strong>жирный <emphasis>и косой</emphasis></strong><a l:href=\"#n1\" type=\"note\">[3]</a>,\u{a0}дальше <image l:href=\"#i.png\"/>.",
        "<v>Строка раз<a l:href=\"#n3\" type=\"note\">[4]</a></v>", "<empty-line/>\n<subtitle>* * *</subtitle>", "<th colspan=\"2\">A</th>",
        "<cite><p>Цитата</p></cite>\n<image l:href=\"#i.png\"/>", "<p id=\"p1\">", "<a l:href=\"#p1\">выше</a>", "<style name=\"k\">стиль</style>",
        "слово<a l:href=\"#n1\" type=\"note\">[3]</a>", "<code>x &lt; y</code> H<sub>2</sub>O", "Хвост после раздела",
        "<section id=\"n2\"><title><p>2</p><p>Подзаголовок</p></title><p>Вторая, см. <a l:href=\"#n4\" type=\"note\">[5]</a></p></section>",
        "<title><p>Сноски</p></title>", "<p>Первая <emphasis>курсив</emphasis></p>", "Забытая", "<p>Без абзаца</p>",
        "<body name=\"comments\">", "AAAABBBB", "id=\"lost.png\"",
    ]);
    assert!(export::check(&x).is_empty(), "{:?}", export::check(&x));

    // Повторное открытие и сохранение больше ничего не меняет.
    let again = import::open(x.as_bytes(), "Тест").unwrap();
    assert_eq!(export::fb2(&again.doc, "Тест"), x);
}

#[test]
fn edits_touch_only_what_changed() {
    let mut d = hard().doc;
    d.book.title = "Новое".into();
    d.book.year = "2005".into();
    d.book.series.clear();
    d.book.ann = "Одна\n\nДве".into();
    d.book.authors.remove(0);
    d.book.authors[0].last = "Котов".into();
    d.cover.clear();
    d.ch[0].title = "Часть первая".into();
    d.notes.insert("f1".into(), "Новый текст <1>".into());
    let x = export::fb2(&d, "Тест");
    has(&x, &[
        "<author><first-name/><last-name>Котов</last-name><nickname>Кот</nickname></author>", "<date>2005</date>",
        "<annotation><p>Одна</p><p>Две</p></annotation>", "<keywords>море</keywords>",
        "<title><p>Часть первая<a l:href=\"#n2\" type=\"note\">[2]</a></p></title>", "<p>Новый текст &lt;1&gt;</p>",
    ]);
    for gone in ["sequence", "coverpage", "AAAA", "Анна</first", "курсив"] {
        assert!(!x.contains(gone), "{gone}");
    }
    // Убранная из текста картинка не остаётся в файле лишним грузом, а ничейная из чужой книги остаётся.
    let mut e = d.clone();
    e.x.raws.values_mut().filter(|r| r.xml.contains("i.png")).for_each(|r| r.xml = "<empty-line/>".into());
    let y = export::fb2(&e, "Тест");
    assert!(x.contains("CCCC") && !y.contains("CCCC") && y.contains("DDDD"));
    let order: Vec<_> = ["<genre", "<author", "<book-title", "<annotation", "<keywords", "<date>2005", "<lang", "<translator"]
        .iter().map(|t| x.find(t).unwrap()).collect();
    assert!(order.is_sorted());
    assert!(export::check(&x).is_empty(), "{:?}", export::check(&x));
}

#[test]
fn intro_with_picture() {
    let book = |intro: &str| format!("<FictionBook xmlns:l=\"x\"><description><title-info><genre>a</genre><author><nickname>a</nickname></author><book-title>a</book-title><lang>ru</lang></title-info></description><body><section><title><p>T</p></title><section>{intro}</section><section><title><p>A</p></title><p>a</p></section></section></body><binary id=\"i\" content-type=\"image/png\">AA</binary></FictionBook>");
    // Текст с картинкой возвращается главе, а картинка в начале не должна уйти из своего раздела.
    for (intro, kids) in [("<p>x</p><image l:href=\"#i\"/><p>y</p>", 1), ("<image l:href=\"#i\"/><p>y</p>", 2)] {
        let d = import::open(book(intro).as_bytes(), "Т").unwrap().doc;
        assert_eq!(d.ch[0].kids.len(), kids);
        let x = export::fb2(&d, "Т").replace('\n', "");
        assert!(x.contains(&format!("<section>{intro}</section>")), "{x}");
    }
}

#[test]
fn new_book_and_note_numbers() {
    let mut d = new_doc("Тест");
    d.book.title = "Моя".into();
    d.book.authors[0].last = "Я".into();
    let ch = |t: &str, h: &str, kids| Chapter { id: t.into(), title: t.into(), html: h.into(), kids, ..Default::default() };
    d.ch = vec![
        ch("Часть", "<p>До <em>глав</em><sup data-id=\"nb\"></sup></p>", vec![
            ch("Один", "<p>а<sup data-id=\"na\"></sup></p><p></p><h3>П</h3><p>б &amp; в\u{b}<sup data-id=\"nc\"></sup></p>", vec![]),
        ]),
        ch("", "", vec![]),
    ];
    for (k, v) in [("na", "А"), ("nb", "Б"), ("nc", ""), ("удалённая", "Нет")] {
        d.notes.insert(k.into(), v.into());
    }
    let x = export::fb2(&d, "Тест");
    has(&x, &[
        "<p>До <emphasis>глав</emphasis><a l:href=\"#nb\" type=\"note\">[1]</a></p>", "<empty-line/>\n<subtitle>П</subtitle>",
        "б &amp; в<a l:href=\"#nc\" type=\"note\">[3]</a>", "<section id=\"nb\"><title><p>1</p></title><p>Б</p></section>",
        "<section id=\"nc\"><title><p>3</p></title><empty-line/></section>",
    ]);
    assert!(!x.contains("Нет"));
    assert!(export::check(&x).is_empty(), "{:?}", export::check(&x));
    let o = import::open(x.as_bytes(), "Тест").unwrap();
    assert!(o.warnings.is_empty(), "{:?}", o.warnings);
    assert_eq!(o.doc.ch[0].kids.len(), 1, "вступление возвращается части, а не становится безымянной главой");
    assert_eq!(export::fb2(&o.doc, "Тест"), x);
}

#[test]
fn broken_files() {
    let o = import::open("<FictionBook><body><section><p>Раз <strong>два</p><p>Том & Ко</section><p>три".as_bytes(), "Т").unwrap();
    assert!(!o.warnings.is_empty());
    let x = export::fb2(&o.doc, "Т");
    has(&x, &["<strong>два</strong>", "Том &amp; Ко", "три"]);
    assert!(export::check(&x).is_empty(), "{:?}", export::check(&x));
    assert!(import::open(b"", "Т").is_err());
    assert!(import::open("<html/>".as_bytes(), "Т").is_err());
    assert!(import::open(b"PK\x03\x04zzz", "Т").is_err());
    for s in ["<", "<a", "</", "<a b", "<a b='", "&", "&#xFFFFFFFF;", "<![CDATA[", "<!--", "<?", "<a b=>", "<ё ж='я'>"] {
        xml::parse(s);
    }
}

#[test]
fn encodings() {
    assert_eq!(import::decode("<?xml encoding=\"utf-8\"?>я".as_bytes()).1, "UTF-8");
    let (cp, _, _) = encoding_rs::WINDOWS_1251.encode("<a>Привет, это книга без объявления</a>");
    let r = import::decode(&cp);
    assert_eq!((r.1.as_str(), r.0.contains("Привет")), ("windows-1251", true));
    let u16: Vec<u8> = [0xff, 0xfe].into_iter().chain("<a>Да</a>".encode_utf16().flat_map(u16::to_le_bytes)).collect();
    assert_eq!(import::decode(&u16).0, "<a>Да</a>");
}
