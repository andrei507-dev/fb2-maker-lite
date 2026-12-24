//! Данные о книге из самого документа: автор, год и аннотация. Берётся только то, что в нём написано.

use crate::docs::Source;
use crate::xml::Elem;

#[derive(Default, Debug)]
pub struct About {
    pub authors: Vec<Elem>,
    pub year: String,
    pub ann: Vec<String>,
}

fn norm(s: &str) -> String {
    let s: String = s.to_lowercase().replace('ё', "е").chars().map(|c| if c.is_alphanumeric() { c } else { ' ' }).collect();
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Похоже на имя человека: два или три слова с большой буквы, без цифр и лишних знаков.
fn name_like(s: &str) -> bool {
    let w: Vec<&str> = s.split_whitespace().collect();
    (2..=3).contains(&w.len())
        && s.chars().all(|c| c.is_alphabetic() || c.is_whitespace() || "-.'’".contains(c))
        && w.iter().all(|w| w.chars().next().is_some_and(char::is_uppercase))
        && !w.iter().any(|w| w.chars().count() > 2 && w.ends_with('.'))
}

/// «Лев Николаевич Толстой» и «Толстой Лев Николаевич» раскладываются по полям одинаково.
fn author(name: &str) -> Elem {
    let w: Vec<&str> = name.split_whitespace().collect();
    let patronymic = |s: &str| ["вич", "вна", "ична"].iter().any(|e| s.to_lowercase().ends_with(e)) && s.chars().count() > 5;
    let (first, middle, last) = match w[..] {
        [f, m, l] if patronymic(m) => (f, m.to_string(), l),
        [l, f, m] if patronymic(m) => (f, m.to_string(), l),
        [f, l] => (f, String::new(), l),
        [f, .., l] => (f, w[1..w.len() - 1].join(" "), l),
        _ => return Elem::new("author").kid(Elem::with_text("nickname", name)),
    };
    let mut a = Elem::new("author").kid(Elem::with_text("first-name", first));
    if !middle.is_empty() {
        a = a.kid(Elem::with_text("middle-name", &middle));
    }
    a.kid(Elem::with_text("last-name", last))
}

fn year_of(s: &str) -> Option<String> {
    let ok = |w: &&str| w.len() == 4 && w.parse::<u32>().is_ok_and(|y| (1700..=2100).contains(&y));
    s.split(|c: char| !c.is_alphanumeric()).filter(ok).next_back().map(|w| w.to_string())
}

/// Год издания: строка «Издательство; Город; 2016», потом «Москва, 2016», потом знак ©.
fn year(top: &[String]) -> String {
    let tail = |t: &str| t.trim_end_matches(['.', ' ']).chars().rev().take(4).all(|c| c.is_ascii_digit());
    let city = |t: &str| {
        let t = t.to_lowercase();
        ["москва", "санкт-петербург", "спб", "киев", "минск", "м."].iter().any(|c| t.starts_with(c)) && t.chars().count() < 60
    };
    let first = |f: &dyn Fn(&str) -> bool| top.iter().filter(|t| f(t)).find_map(|t| year_of(t));
    first(&|t| t.matches(';').count() >= 2 && tail(t))
        .or_else(|| first(&|t| city(t) && tail(t)))
        .or_else(|| top.iter().filter(|t| t.contains('©')).filter_map(|t| year_of(t)).max())
        .unwrap_or_default()
}

impl About {
    /// Аннотация переезжает в описание, чтобы не стоять в книге дважды.
    pub fn take(s: &mut Source) -> About {
        let top: Vec<String> = s.blocks.iter().filter(|b| b.e.name == "p").map(|b| b.e.text().trim().to_string()).filter(|t| !t.is_empty()).take(60).collect();
        let mut out = About { year: year(&top), ..Default::default() };

        // Автору из свойств верим, только если он есть и в тексте: Word пишет туда владельца компьютера.
        let first = norm(&top.iter().take(25).cloned().collect::<Vec<_>>().join(" "));
        let known = |n: &str| format!(" {first} ").contains(&format!(" {} ", norm(n)));
        let mut names: Vec<String> = s.author.split([',', ';']).map(|n| n.trim().to_string()).filter(|n| !norm(n).is_empty() && known(n)).collect();
        if names.is_empty() {
            let title = norm(&s.title);
            let at = top.windows(2).take(25).find(|w| name_like(&w[0]) && !title.is_empty() && norm(&w[0]) != title && {
                let next = norm(&w[1]);
                next == title || next.split(' ').count() > 1 && title.starts_with(&next)
            });
            names.extend(at.map(|w| w[0].clone()));
        }
        out.authors = names.iter().map(|n| author(n)).collect();

        let start = s.blocks.iter().take(80).position(|b| b.head.is_some() && matches!(norm(&b.e.text()).as_str(), "аннотация" | "annotation"));
        if let Some(i) = start {
            let end = (i + 1..s.blocks.len()).find(|j| s.blocks[*j].head.is_some()).unwrap_or(s.blocks.len());
            let part = &s.blocks[i + 1..end];
            let words: usize = part.iter().map(|b| b.e.text().split_whitespace().count()).sum();
            let plain = part.iter().all(|b| {
                let mut ok = b.e.name == "p";
                b.e.walk(&mut |x| ok &= !matches!(x.name.as_str(), "a" | "image"));
                ok
            });
            if plain && (1..800).contains(&words) && end < s.blocks.len() {
                out.ann = part.iter().map(|b| b.e.text().trim().to_string()).filter(|t| !t.is_empty()).collect();
                s.blocks.drain(i..end);
            }
        }
        out
    }
}
