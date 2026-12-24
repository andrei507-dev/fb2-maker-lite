//! Справка: отдельное окно, которое можно держать открытым рядом с программой. Текст лежит в ui/help.html и ui/help_en.html, разделы в них одни и те же.

use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindowBuilder};

/// Открывает справку на разделе, который назвало главное окно. Если она уже открыта, переходит к нему.
#[tauri::command(async)]
pub fn open_help(app: AppHandle, topic: String) -> Result<(), String> {
    if let Some(w) = app.get_webview_window("help") {
        let topic = serde_json::json!(topic);
        w.eval(format!("showTopic({topic})")).and_then(|_| w.unminimize()).and_then(|_| w.set_focus()).map_err(|e| e.to_string())?;
        return Ok(());
    }
    let name = crate::name(&app);
    let info = serde_json::json!({ "topic": topic, "name": name, "version": app.package_info().version.to_string() });
    WebviewWindowBuilder::new(&app, "help", WebviewUrl::App(crate::t("help.html", "help_en.html").into()))
        .title(format!("{} – {name}", crate::t("Справка", "Help")))
        .initialization_script(format!("window.HELP = {info}"))
        .inner_size(960.0, 700.0)
        .min_inner_size(560.0, 400.0)
        .build()
        .map(|_| ())
        .map_err(|e| e.to_string())
}

#[tauri::command(async)]
pub fn close_help(app: AppHandle) {
    if let Some(w) = app.get_webview_window("help") {
        let _ = w.close();
    }
}

#[cfg(test)]
mod tests {
    /// Каждый раздел, который называет главное окно, должен быть в справке.
    #[test]
    fn every_place_has_a_topic() {
        let (html, js) = (include_str!("../../ui/help.html"), include_str!("../../ui/app.js"));
        let line = js.lines().find(|l| l.starts_with("const TOPICS")).expect("нет TOPICS");
        let ids: Vec<_> = line.split('\'').skip(1).step_by(2).collect();
        assert!(ids.len() > 6);
        for id in ids {
            assert!(html.contains(&format!("<section id=\"h-{id}\">")), "нет раздела {id}");
        }
    }

    #[test]
    fn english_is_complete() {
        let (ru, en) = (include_str!("../../ui/help.html"), include_str!("../../ui/help_en.html"));
        let tags = |s: &str| {
            let mut v = vec![];
            for l in s.lines() {
                for t in ["<section id=\"", "<h2>", "<li>", "<tr>"] {
                    if let Some(i) = l.find(t) {
                        v.push(if t.ends_with('"') { l[i..].split('"').nth(1).unwrap().to_string() } else { t.to_string() });
                    }
                }
            }
            v
        };
        assert_eq!(tags(ru), tags(en));
        assert!(!en.chars().any(|c| ('А'..='я').contains(&c)));
        // У каждой надписи из app.js есть перевод.
        let (js, dict) = (include_str!("../../ui/app.js"), include_str!("../../ui/en.js"));
        let mut n = 0;
        for mark in ["L('", "F('"] {
            for s in js.split(mark).skip(1).filter_map(|s| s.split('\'').next()).filter(|s| s.chars().any(|c| ('А'..='я').contains(&c))) {
                assert!(dict.contains(&format!("'{s}': '")), "нет перевода: {s}");
                n += 1;
            }
        }
        assert!(n > 150);
    }
}
