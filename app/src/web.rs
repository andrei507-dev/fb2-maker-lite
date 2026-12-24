//! «Найти в интернете»: открывает браузер, выбранный в Windows, с автором и названием книги в поиске.
//! Устроено так же, как в Сортировщике. Сама программа в интернет не ходит.

const ENGINES: &[(&str, &str)] = &[
    ("yandex", "https://yandex.ru/search/?text="),
    ("google", "https://www.google.com/search?q="),
    ("bing", "https://www.bing.com/search?q="),
    ("duckduckgo", "https://duckduckgo.com/?q="),
];

/// Буквы и знаки, которые нельзя писать в адресе как есть, записываются кодами: «%D0%9B».
fn encode(text: &str) -> String {
    text.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => (b as char).to_string(),
            b' ' => "+".to_string(),
            _ => format!("%{b:02X}"),
        })
        .collect()
}

fn address(engine: &str, query: &str) -> String {
    let query = query.split_whitespace().collect::<Vec<_>>().join(" ");
    let base = ENGINES.iter().find(|e| e.0 == engine).unwrap_or(&ENGINES[0]).1;
    format!("{base}{}", encode(&query))
}

#[tauri::command(async)]
pub fn search_web(engine: String, query: String) -> Result<(), String> {
    use std::os::windows::process::CommandExt;
    // В адресе нет пробелов и кавычек, поэтому его можно отдать проводнику как есть.
    let r = std::process::Command::new("explorer").raw_arg(format!("\"{}\"", address(&engine, &query))).spawn();
    r.map(|_| ()).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::address;

    #[test]
    fn addresses() {
        assert_eq!(address("google", " Лем  \"A\" & Б"), "https://www.google.com/search?q=%D0%9B%D0%B5%D0%BC+%22A%22+%26+%D0%91");
        assert_eq!(address("нет такого", "a"), "https://yandex.ru/search/?text=a");
    }
}
