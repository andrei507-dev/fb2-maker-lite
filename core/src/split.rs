//! Чистка вставленного текста и поиск заголовков.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Serialize, Deserialize, Default, Debug, Clone)]
pub struct Stats {
    pub page: usize,
    pub sp: usize,
    pub hyph: usize,
}

#[derive(Serialize, Debug, Clone)]
pub struct Cand {
    #[serde(skip)]
    pub(crate) line: usize,
    /// Вторая строка заголовка: «Глава 1» и под ней «Дорога к морю».
    #[serde(skip)]
    pub(crate) sub: Option<usize>,
    pub title: String,
    pub sure: bool,
    pub part: bool,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct Chunk {
    pub title: String,
    pub ps: Vec<String>,
    pub part: bool,
}

#[derive(Serialize, Debug)]
pub struct Split {
    pub cands: Vec<Cand>,
    pub stats: Stats,
    pub chunks: Vec<Chunk>,
}

struct Scan {
    lines: Vec<String>,
    cands: Vec<Cand>,
    stats: Stats,
    /// Строки разорваны по ширине страницы, как в PDF.
    hard: bool,
    max: usize,
}

const KEYS: &[&str] = &["часть", "книга", "том", "глава", "раздел", "part", "chapter", "book"];
const PARTS: &[&str] = &["часть", "книга", "том", "part", "book"];
const SOLO: &[&str] = &[
    "пролог", "эпилог", "предисловие", "послесловие", "введение", "заключение", "от автора",
    "вместо предисловия", "вместо эпилога", "prologue", "epilogue",
];
const NUMS: &[&str] = &[
    "перв", "втор", "трет", "четверт", "четвёрт", "пят", "шест", "седьм", "восьм", "девят", "десят",
    "одиннадцат", "двенадцат", "тринадцат", "четырнадцат", "пятнадцат", "шестнадцат", "семнадцат",
    "восемнадцат", "девятнадцат", "двадцат", "тридцат", "сороков", "пятидесят", "последн", "one",
    "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten",
];
const ENDS: &[&str] = &["", "ая", "ья", "ый", "ой", "ий", "ое", "ье", "яя"];

fn len(s: &str) -> usize {
    s.chars().count()
}

fn starts_word<'a>(low: &'a str, keys: &[&str]) -> Option<&'a str> {
    keys.iter().find_map(|k| {
        low.strip_prefix(k)
            .filter(|r| r.chars().next().is_none_or(|c| c.is_whitespace() || c == '.' || c == ':'))
    })
}

fn roman(s: &str) -> Option<u32> {
    // В русских текстах вместо латинских часто стоят похожие русские буквы.
    let v: Option<Vec<u32>> = s
        .to_uppercase()
        .chars()
        .map(|c| {
            Some(match c {
                'I' | 'І' => 1,
                'V' => 5,
                'X' | 'Х' => 10,
                'L' => 50,
                'C' | 'С' => 100,
                _ => return None,
            })
        })
        .collect();
    let v = v.filter(|v| !v.is_empty() && v.len() < 9)?;
    let n: i32 = (0..v.len())
        .map(|i| if i + 1 < v.len() && v[i] < v[i + 1] { -(v[i] as i32) } else { v[i] as i32 })
        .sum();
    (n > 0).then_some(n as u32)
}

fn numbered(rest: &str) -> bool {
    let w = rest.trim_start().split(|c: char| c.is_whitespace() || ".:,".contains(c)).next().unwrap_or("");
    let digits = w.trim_end_matches(|c: char| c == '-' || c.is_alphabetic());
    if !digits.is_empty() && digits.chars().all(|c| c.is_ascii_digit()) {
        return true;
    }
    roman(w).is_some() || NUMS.iter().any(|n| w.strip_prefix(n).is_some_and(|e| ENDS.contains(&e)))
}

fn page_number(t: &str) -> bool {
    let d = t.trim_matches(|c: char| "-–— ".contains(c));
    !d.is_empty() && d.len() <= 4 && d.chars().all(|c| c.is_ascii_digit())
}

/// Голый номер главы отдельной строкой: «7», «7.» или «VII».
fn bare(t: &str) -> Option<u32> {
    let d = t.trim_end_matches('.');
    if d.is_empty() || len(d) > 7 {
        return None;
    }
    if d.chars().all(|c| c.is_ascii_digit()) {
        return d.parse().ok().filter(|n| *n < 400);
    }
    if d == d.to_uppercase() { roman(d) } else { None }
}

fn last(s: &str) -> char {
    s.chars().last().unwrap_or(' ')
}

fn scan(raw: &str, whole: bool) -> Scan {
    let mut st = Stats::default();
    let mut lines: Vec<String> = vec![];
    let text = raw.replace("\r\n", "\n").replace(['\r', '\u{b}', '\u{2028}', '\u{2029}', '\u{c}'], "\n");
    for l in text.split('\n') {
        let mut t = String::new();
        let mut run = 0;
        for c in l.trim().chars() {
            if matches!(c, '\u{ad}' | '\u{200b}' | '\u{feff}') || !crate::xml::legal(c) {
                continue;
            }
            if c.is_whitespace() {
                run += 1;
                if run == 2 {
                    st.sp += 1;
                }
                continue;
            }
            if run > 0 && !t.is_empty() {
                t.push(' ');
            }
            run = 0;
            t.push(c);
        }
        lines.push(t);
    }

    let long: Vec<&String> = lines.iter().filter(|l| len(l) > 30).collect();
    let max = long.iter().map(|l| len(l)).max().unwrap_or(0);
    let open = long.iter().filter(|l| !".!?…»\":;".contains(last(l))).count();
    let hard = !whole && long.len() > 3 && max < 130 && open * 100 > long.len() * 35;
    if hard {
        let n = lines.len();
        lines.retain(|l| !page_number(l));
        st.page = n - lines.len();
    }

    let ends = |s: &str| ".,;:!?…—-".contains(last(s));
    let next = |from: usize| (from..lines.len()).find(|j| !lines[*j].is_empty());
    let is_key = |l: &str| {
        let low = l.to_lowercase();
        starts_word(&low, KEYS).is_some() || starts_word(&low, SOLO).is_some()
    };
    let mut cands: Vec<Cand> = vec![];
    let mut seq = 0;
    for (i, l) in lines.iter().enumerate() {
        if l.is_empty() || len(l) > 90 {
            continue;
        }
        let low = l.to_lowercase();
        let key = starts_word(&low, KEYS);
        let solo = starts_word(&low, SOLO);
        let num = bare(l);
        let sure = if let Some(rest) = key {
            numbered(rest) && !",;—".contains(last(l)) && !(len(l) > 40 && last(l) == '.')
        } else if let Some(rest) = solo {
            len(rest) < 2 || (rest.starts_with(['.', ':']) && len(rest) < 50)
        } else if let Some(n) = num {
            let ok = n == seq + 1 || n == 1;
            if ok {
                seq = n;
            }
            ok
        } else {
            continue;
        };
        let mut title = l.trim_end_matches(['.', ':']).to_string();
        let mut sub = None;
        let short = key.is_some() && l.split(' ').count() < 3;
        if sure && (short || num.is_some()) {
            if let Some(j) = next(i + 1) {
                let n = &lines[j];
                let first = n.chars().next().unwrap_or(' ');
                // После второй строки заголовка должна идти пустая строка или, в тексте
                // без разрывов по ширине, заметно более длинный абзац.
                let gap = lines.get(j + 1).is_none_or(|x| x.is_empty())
                    || (!hard && len(&lines[j + 1]) > len(n) * 2);
                if len(n) < 60 && !ends(n) && !"—–-«".contains(first) && !first.is_lowercase()
                    && !is_key(n) && bare(n).is_none() && gap
                {
                    sub = Some(j);
                    title = format!("{title}. {n}");
                }
            }
        }
        let part = starts_word(&low, PARTS).is_some();
        cands.push(Cand { line: i, sub, title, sure, part });
    }
    Scan { lines, cands, stats: st, hard, max }
}

fn build(q: &Scan, on: &HashMap<usize, bool>) -> (Vec<Chunk>, usize) {
    let start = if crate::russian(q.lines.iter().map(|l| l.as_ref())) { "Начало" } else { "Beginning" };
    let mut out: Vec<Chunk> = vec![];
    let mut p = String::new();
    let mut hyph = 0;
    fn flush(out: &mut Vec<Chunk>, p: &mut String, start: &str) {
        if p.is_empty() {
            return;
        }
        if out.is_empty() {
            out.push(Chunk { title: start.into(), ps: vec![], part: false });
        }
        out.last_mut().unwrap().ps.push(std::mem::take(p));
    }
    let mut heads: HashMap<usize, &Cand> = HashMap::new();
    let mut skip = vec![];
    for (n, c) in q.cands.iter().enumerate() {
        if *on.get(&n).unwrap_or(&c.sure) {
            heads.insert(c.line, c);
            skip.extend(c.sub);
        }
    }
    for (i, l) in q.lines.iter().enumerate() {
        if let Some(c) = heads.get(&i) {
            flush(&mut out, &mut p, start);
            out.push(Chunk { title: c.title.clone(), ps: vec![], part: c.part });
            continue;
        }
        if skip.contains(&i) {
            continue;
        }
        if l.is_empty() {
            // Пустая строка на стыке страниц не разрывает слово или фразу.
            if !(q.hard && glued(&p, q, i)) {
                flush(&mut out, &mut p, start);
            }
            continue;
        }
        if !q.hard {
            p = l.clone();
            flush(&mut out, &mut p, start);
            continue;
        }
        if !p.is_empty() && (l.starts_with("— ") || l.starts_with("– ")) && ".!?…:,".contains(last(&p)) {
            flush(&mut out, &mut p, start);
        }
        let mut tail = p.chars().rev();
        let word_break = tail.next() == Some('-') && tail.next().is_some_and(char::is_alphabetic);
        if word_break && l.chars().next().is_some_and(char::is_lowercase) {
            let keep = ["то", "либо", "нибудь", "таки"].iter().any(|s| {
                l.strip_prefix(s).is_some_and(|r| !r.chars().next().is_some_and(char::is_alphabetic))
            }) || p.ends_with("Кое-") || p.ends_with("кое-");
            if !keep {
                p.pop();
                hyph += 1;
            }
            p.push_str(l);
        } else {
            if !p.is_empty() {
                p.push(' ');
            }
            p.push_str(l);
        }
        if ".!?…»".contains(last(l)) && len(l) * 4 < q.max * 3 {
            flush(&mut out, &mut p, start);
        }
    }
    flush(&mut out, &mut p, start);
    (out, hyph)
}

fn glued(p: &str, q: &Scan, i: usize) -> bool {
    if p.is_empty() || ".!?…:»".contains(last(p)) {
        return false;
    }
    q.lines[i..]
        .iter()
        .find(|l| !l.is_empty())
        .and_then(|l| l.chars().next())
        .is_some_and(char::is_lowercase)
}

/// Строки, похожие на заголовки, среди готовых абзацев документа.
pub(crate) fn heads(paras: &[String]) -> Vec<Cand> {
    let one: Vec<String> = paras.iter().map(|p| p.replace(['\n', '\r', '\u{b}', '\u{c}', '\u{2028}', '\u{2029}'], " ")).collect();
    scan(&one.join("\n"), true).cands
}

/// `on` хранит галочки, которые человек поменял: номер строки-кандидата и её состояние.
pub fn split(raw: &str, on: &HashMap<usize, bool>) -> Split {
    let q = scan(raw, false);
    let (chunks, hyph) = build(&q, on);
    let mut stats = q.stats.clone();
    stats.hyph = hyph;
    Split { cands: q.cands, stats, chunks }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PDF: &str = "Часть I\n\nГлава 1\nДорога к морю\n\nПоезд пришёл на рассвете, когда посёлок ещё спал. Пас-\nсажиров было двое: почтальон и высокий человек в сером\nпальто, который долго стоял у вагона и не решался сойти.\nЧасть пути он прошёл молча, потому что говорить было не\nс кем, да и не хотелось.\n— Далеко ли до пристани? — спросил он наконец.\n— Версты   две, — ответил почтальон. — Идите на запах\nрыбы, не ошибётесь.\n\n12\n\nГлава 2\nДом с флюгером\n\nДом стоял на самом краю обрыва. Флюгер скри-\nпел при каждом порыве ветра, и хозяйка давно пере-\n\n13\n\nстала его замечать.\nУтром туман поднялся, и стало видно всё до горизон-\nта. Кто-\nто махал с берега платком, но разобрать лица было уже\nнельзя.\n\nЭпилог\n\nПисьмо пришло через год, без обратного адреса.";

    #[test]
    fn pdf() {
        let r = split(PDF, &HashMap::new());
        let t: Vec<_> = r.chunks.iter().map(|c| c.title.as_str()).collect();
        assert_eq!(t, ["Часть I", "Глава 1. Дорога к морю", "Глава 2. Дом с флюгером", "Эпилог"]);
        assert_eq!(r.stats.page, 2);
        assert_eq!(r.stats.sp, 1);
        let c1 = &r.chunks[1].ps;
        assert!(c1[0].contains("Пассажиров было двое"));
        assert_eq!(c1.len(), 3, "{c1:#?}");
        assert!(c1[0].contains("Часть пути он прошёл молча"));
        let c2 = &r.chunks[2].ps;
        assert!(c2[0].contains("скрипел при") && c2[0].contains("перестала его"), "{c2:#?}");
        assert!(c2.iter().any(|p| p.contains("Кто-то махал")));
        assert_eq!(r.cands.iter().filter(|c| !c.sure).count(), 1);
    }

    #[test]
    fn word() {
        let long = "Поезд пришёл на рассвете, когда посёлок ещё спал, и на перроне не было никого, кроме почтальона и собаки, которая ждала неизвестно кого и давно к этому привыкла.";
        let src = format!("Глава первая\r\nДорога к морю\r\n{long}\r\nВ 1998 году.\r\n1998\r\nГЛАВА ВТОРАЯ\r\n— Да.\r\n{long}");
        let r = split(&src, &HashMap::new());
        assert_eq!(r.chunks.len(), 2, "{:#?}", r.chunks);
        assert_eq!(r.chunks[0].title, "Глава первая. Дорога к морю");
        assert_eq!(r.chunks[0].ps, [long, "В 1998 году.", "1998"]);
        assert_eq!(r.chunks[1].ps[0], "— Да.");
    }

    #[test]
    fn bare_numbers_and_toggle() {
        let p = "Обычный абзац текста, который заканчивается точкой и нигде не разорван.";
        let src = format!("1\n{p}\n2\n{p}\nIII\n{p}\n1945\n{p}");
        let r = split(&src, &HashMap::new());
        assert_eq!(r.chunks.iter().map(|c| c.title.as_str()).collect::<Vec<_>>(), ["1", "2", "III"]);
        let r = split(&src, &HashMap::from([(1, false)]));
        assert_eq!(r.chunks[0].ps, [p, "2", p]);
        assert!(split("", &HashMap::new()).chunks.is_empty());
        assert_eq!(split("просто слово", &HashMap::new()).chunks[0].title, "Начало");
        assert_eq!(split("just words", &HashMap::new()).chunks[0].title, "Beginning");
    }
}
