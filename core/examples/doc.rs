//! Показать, как программа прочитает документ: `cargo run -p fb2core --example doc -- файл.docx`
fn main() {
    let path = std::env::args().nth(1).expect("укажите файл");
    match fb2core::docs::open(&std::fs::read(path).unwrap(), &Default::default(), true, "Проверка") {
        Ok(p) => {
            for c in &p.cands {
                println!("{} {}", if c.sure { "[x]" } else { "[ ]" }, c.title);
            }
            println!("{:?} {} {} {}", p.rows, p.notes, p.images, p.tables);
            let b = p.book.unwrap();
            let x = fb2core::export::fb2(&b.doc, "Проверка");
            println!("{:?} {:?}", b.warnings, fb2core::export::check(&x));
            println!("{}", x.split("<binary").next().unwrap());
        }
        Err(e) => println!("{e}"),
    }
}
