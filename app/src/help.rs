//! Справка: отдельное окно, которое можно держать открытым рядом с программой. Текст лежит в ui/help.html.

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
    WebviewWindowBuilder::new(&app, "help", WebviewUrl::App("help.html".into()))
        .title(format!("Справка – {name}"))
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
}
