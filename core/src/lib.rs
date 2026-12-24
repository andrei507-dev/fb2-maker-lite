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
