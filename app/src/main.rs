#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod help;
mod web;

use fb2core::{docs, export, import, model::Doc, model::Opened, split};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindowBuilder};
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_window_state::StateFlags;

/// Язык окна. Выбирает его ui/app.js, здесь он нужен системным окнам и справке.
static ENGLISH: AtomicBool = AtomicBool::new(false);

fn t(ru: &'static str, en: &'static str) -> &'static str {
    if ENGLISH.load(Ordering::Relaxed) { en } else { ru }
}

#[tauri::command(async)]
fn set_lang(app: AppHandle, en: bool) {
    // Открытая справка осталась бы на прежнем языке.
    if ENGLISH.swap(en, Ordering::Relaxed) != en {
        help::close_help(app);
    }
}

/// Имя программы задано в одном месте: productName в tauri.conf.json.
fn name(app: &AppHandle) -> String {
    app.config().product_name.clone().unwrap_or_default()
}

fn draft_file(app: &AppHandle, part: &str) -> Result<PathBuf, String> {
    let dir = app.path().app_data_dir().map_err(|e| e.to_string())?;
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let part = if part == "base" { "draft-base.json" } else { "draft.json" };
    Ok(dir.join(part))
}

/// Сначала пишем рядом, потом подменяем: при сбое старый файл остаётся целым.
fn write(path: &Path, data: &[u8]) -> Result<(), String> {
    use std::io::Write;
    let mut tmp = path.as_os_str().to_owned();
    tmp.push(".tmp");
    let done = std::fs::File::create(&tmp)
        .and_then(|mut f| f.write_all(data).and_then(|_| f.sync_all()))
        .and_then(|_| std::fs::rename(&tmp, path));
    done.map_err(|e| {
        let _ = std::fs::remove_file(&tmp);
        match e.kind() {
            std::io::ErrorKind::PermissionDenied => {
                "Нет доступа. Возможно, файл открыт в другой программе или папка защищена".to_string()
            }
            _ => e.to_string(),
        }
    })
}

#[tauri::command(async)]
fn start(app: AppHandle) -> Value {
    let read = |p| draft_file(&app, p).ok().and_then(|f| std::fs::read_to_string(f).ok());
    let file = std::env::args_os().nth(1).map(PathBuf::from).filter(|p| p.is_file());
    json!({ "name": name(&app), "draft": read("draft"), "base": read("base"), "file": file })
}

#[tauri::command(async)]
fn save_draft(app: AppHandle, part: String, data: String) -> Result<(), String> {
    write(&draft_file(&app, &part)?, data.as_bytes())
}

#[tauri::command(async)]
fn new_book(app: AppHandle) -> Doc {
    fb2core::new_doc(&name(&app))
}

#[tauri::command(async)]
fn split_text(text: String, on: HashMap<usize, bool>) -> split::Split {
    split::split(&text, &on)
}

#[tauri::command(async)]
fn pick_open(app: AppHandle, window: tauri::WebviewWindow) -> Option<PathBuf> {
    let f = app.dialog().file().set_parent(&window).add_filter(t("Книги и документы", "Books and documents"), &["fb2", "zip", "docx", "docm", "rtf", "doc"]).blocking_pick_file()?;
    f.into_path().ok()
}

#[tauri::command(async)]
fn pick_save(app: AppHandle, window: tauri::WebviewWindow, file: String) -> Option<PathBuf> {
    let f = app.dialog().file().set_parent(&window).add_filter(t("Книга fb2", "fb2 book"), &["fb2"]).set_file_name(file).blocking_save_file()?;
    f.into_path().ok()
}

#[tauri::command(async)]
fn open_book(app: AppHandle, path: PathBuf) -> Result<Opened, String> {
    let bytes = std::fs::read(&path).map_err(|e| format!("Файл не читается: {e}"))?;
    import::open(&bytes, &name(&app))
}

/// Архив, в котором вместо fb2 лежит docx или rtf.
#[tauri::command(async)]
fn zip_has_doc(path: PathBuf) -> bool {
    std::fs::read(path).is_ok_and(|b| import::has_document(&b))
}

/// Документ docx или rtf. Пока `full` не задан, возвращается только найденное дерево глав.
#[tauri::command(async)]
fn open_doc(app: AppHandle, path: PathBuf, on: HashMap<usize, bool>, full: bool) -> Result<docs::Preview, String> {
    let bytes = std::fs::read(&path).map_err(|e| format!("Файл не читается: {e}"))?;
    docs::open(&bytes, &on, full, &name(&app))
}

/// Текст будущего файла для просмотра: ровно то, что запишется при сохранении.
#[tauri::command(async)]
fn view_book(app: AppHandle, doc: Doc) -> String {
    export::fb2(&doc, &name(&app))
}

#[tauri::command(async)]
fn check_book(app: AppHandle, doc: Doc) -> Vec<String> {
    export::check(&export::fb2(&doc, &name(&app)))
}

#[tauri::command(async)]
fn save_book(app: AppHandle, doc: Doc, path: PathBuf, backup: bool) -> Result<Vec<String>, String> {
    let xml = export::fb2(&doc, &name(&app));
    if backup && path.is_file() {
        let mut bak = path.as_os_str().to_owned();
        bak.push(".bak");
        if !Path::new(&bak).exists() {
            std::fs::copy(&path, &bak).map_err(|e| format!("Не удалось сделать копию исходной книги: {e}"))?;
        }
    }
    write(&path, xml.as_bytes())?;
    Ok(export::check(&xml))
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        // Размер, место и развёрнутость окна с прошлого раза.
        .plugin(
            tauri_plugin_window_state::Builder::default()
                .with_state_flags(StateFlags::SIZE | StateFlags::POSITION | StateFlags::MAXIMIZED)
                .build(),
        )
        .invoke_handler(tauri::generate_handler![
            start, set_lang, save_draft, new_book, split_text, pick_open, pick_save, open_book, zip_has_doc, open_doc, view_book, check_book, save_book, web::search_web, help::open_help, help::close_help
        ])
        .setup(|app| {
            let main = WebviewWindowBuilder::new(app, "main", WebviewUrl::default())
                .title(name(app.handle()))
                .inner_size(1280.0, 820.0)
                .min_inner_size(820.0, 560.0)
                .center()
                // Иначе Tauri перехватывает файлы и обложку нельзя перетащить.
                .disable_drag_drop_handler()
                // «Вставить» в меню по правому клику.
                .enable_clipboard_access()
                .build()?;
            // Справка закрывается вместе с программой.
            let app = app.handle().clone();
            main.on_window_event(move |e| {
                // Из полного экрана сначала выходим, иначе размер экрана запомнится как размер окна.
                if let (tauri::WindowEvent::CloseRequested { api, .. }, Some(w)) = (e, app.get_webview_window("main")) {
                    if w.is_fullscreen().unwrap_or(false) && w.set_fullscreen(false).is_ok() {
                        api.prevent_close();
                        let _ = w.close();
                    }
                }
                if let (tauri::WindowEvent::Destroyed, Some(w)) = (e, app.get_webview_window("help")) {
                    let _ = w.destroy();
                }
            });
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("не удалось запустить окно программы");
}
