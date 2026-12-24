//! Открыть книгу, сохранить и сравнить: `cargo run -p fb2core --example again -- книга.fb2`.
fn main() {
    for f in std::env::args_os().skip(1) {
        let b = std::fs::read(&f).unwrap();
        let d = fb2core::import::open(&b, "FB2 Maker Lite").unwrap().doc;
        let x = fb2core::export::fb2(&d, "FB2 Maker Lite");
        fn all(l: &[fb2core::model::Chapter], k: usize) {
            l.iter().for_each(|c| {
                if c.title.is_empty() { println!("без названия: {} знаков", c.html.len()) }
                all(&c.kids, k + 1)
            })
        }
        all(&d.ch, 0);
        println!("{}: без изменений = {}", f.to_string_lossy(), x.as_bytes() == b);
    }
}
