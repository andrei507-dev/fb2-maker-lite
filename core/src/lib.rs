//! Ядро редактора: чтение и запись fb2, чистка текста, разбивка на главы.
//! От окна программы не зависит, поэтому проверяется обычным `cargo test -p fb2core`.

mod about;
pub mod docs;
mod docx;
pub mod export;
pub mod import;
mod info;
pub mod model;
mod rtf;
pub mod split;
pub mod xml;

use model::*;

/// Русский ли это текст. От этого зависят слова, которые программа сама дописывает в книгу: «Начало», «Примечания».
pub(crate) fn russian<'a>(lines: impl Iterator<Item = &'a str>) -> bool {
    let (mut cyr, mut lat) = (0, 0);
    for c in lines.flat_map(str::chars).filter(|c| c.is_alphabetic()).take(20_000) {
        if ('\u{400}'..'\u{530}').contains(&c) { cyr += 1 } else { lat += 1 }
    }
    cyr >= lat
}

/// Язык книги, для которого служебные слова пишутся по-русски.
pub(crate) fn russian_lang(lang: &str) -> bool {
    matches!(lang, "" | "ru" | "uk" | "be" | "kk")
}

pub fn new_doc(program: &str) -> Doc {
    let desc = xml::Elem::new("description").kid(xml::Elem::new("title-info")).kid(info::document_info(program));
    Doc {
        book: Info {
            authors: vec![Author::default()],
            lang: "ru".into(),
            genre: "prose_contemporary".into(),
            ..Default::default()
        },
        ch: vec![Chapter { id: "c1".into(), title: "Глава 1".into(), ..Default::default() }],
        x: Extra { desc: desc.to_xml(), ..Default::default() },
        ..Default::default()
    }
}
