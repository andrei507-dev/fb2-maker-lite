# FB2 Maker Lite

Простой редактор для создания и правки книг fb2 в Windows. Работает без интернета.

*English summary below.*

![Главное окно: слева дерево глав, справа текст и сноски](docs/main.png)

## Что умеет

- **Данные о книге и обложка** слева, текст главы и её сноски справа.
- **Дерево глав** с перетаскиванием. Книгу можно вставить целиком, программа найдёт главы и покажет их до разбивки.
- **Сноски** по правой кнопке мыши, со сквозной нумерацией, которая считается сама.
- **Открывает fb2, docx и rtf**, в том числе из архива zip. Автор, год, описание и обложка из документа заполняются сами.
- **Перетаскивание из текста налево:** заголовок становится главой, картинка обложкой, строка заполняет поле.
- **Вид:** светлая, бумажная и тёмная тема, шрифт, размер букв, ширина строки, полный экран по F11. Ширина левой части меняется мышкой.
- **Два языка:** русский и английский, переключаются в «Вид».
- **Просмотр** готовой книги, проверка перед сохранением, черновик и отмена действий.

Подробная справка встроена в программу: кнопка «Справка» или F1.

![Просмотр готовой книги](docs/view.png)

## Как установить

1. Скачайте `FB2-Maker-Lite-….zip` в разделе [Releases](../../releases).
2. Распакуйте `FB2 Maker Lite.exe` в любую папку и запустите. Установка не нужна.

Нужна Windows 10 или 11. Программа не подписана сертификатом, поэтому при первом запуске Windows может показать синее окно «Система Windows защитила ваш компьютер». Нажмите «Подробнее» и «Выполнить в любом случае».

В Windows 10 иногда не хватает компонента [WebView2](https://developer.microsoft.com/microsoft-edge/webview2/), его можно бесплатно поставить с сайта Microsoft.

## Чего пока нет

- Стихи, эпиграфы, цитаты, таблицы и картинки в тексте сохраняются без изменений, но править их нельзя.
- Файлы epub, txt и pdf не открываются, текст из них можно вставить через буфер обмена.
- Версии для Mac и Linux нет.

## Что где лежит

- `core` – ядро на Rust: чтение и запись fb2, чистка текста, разбивка на главы. От окна не зависит.
- `app` – программа Windows на Tauri: файлы, диалоги, черновик.
- `ui` – окно: `index.html`, `style.css`, `app.js`. Сборщик не нужен, это обычные файлы.

## Сборка

Нужны [Rust](https://rustup.rs) и Visual Studio Build Tools.

```powershell
cargo test
cargo build --release -p fb2-maker
```

Готовая программа: `target\release\fb2-maker.exe`. Установка не нужна, но в Windows 10 может понадобиться компонент WebView2.

При отправке метки версии вида `v1.0.0` GitHub сам проверяет и собирает программу и кладёт её в Releases (`.github/workflows/build.yml`).

## Как сменить название

Поменяйте `productName` в `app/tauri.conf.json` и пересоберите. Название попадёт в заголовок окна и в новые книги.
`identifier` там же лучше не трогать: по нему программа находит черновик.

## Как устроено

- Русская надпись в коде служит ключом, переводы лежат в `ui/en.js`. Сообщения из Rust переводит `R` в `ui/app.js`.
- Текст справки лежит в `ui/help.html` и `ui/help_en.html`. Какой раздел открыть, решает `TOPICS` в `ui/app.js`, окно создаёт `app/src/help.rs`.
- Сноски хранятся с постоянными id. Номер вычисляется по месту в тексте, в файл он пишется при сохранении.
- Стихи, эпиграфы, таблицы, цитаты и картинки из чужих книг показываются, но пока не правятся и сохраняются без изменений.
- В описании книги меняются только те поля, которые правили. Переводчик, издательство и история остаются.
- Файл всегда пишется в UTF-8. Открываются и другие кодировки, а также fb2, docx и rtf внутри архива zip.
- Документы `docx` и `rtf` открываются как новая книга, с предпросмотром глав. Сам документ не меняется. Посмотреть разбор: `cargo run -p fb2core --example doc -- файл.docx`.
- Крупная вытянутая картинка в начале docx или rtf становится обложкой (`take_cover` в `core/src/docs.rs`) и из текста убирается.
- Автор, год и аннотация из docx и rtf сами попадают на вкладку «Книга» (`core/src/about.rs`). Автору из свойств документа программа верит, только если он есть и в тексте.
- Выделенный в тексте заголовок перетаскивается в дерево и становится главой вместе с текстом под ним (`chapterFrom`). Выделенный текст можно бросить и в поля вкладки «Книга» (`fill`).
- «Просмотр» показывает будущий файл, а не содержимое редактора: его собирает та же функция `export::fb2`, что и при сохранении.
- «Найти в интернете» (`app/src/web.rs`) открывает браузер с автором и названием, сама программа в сеть не ходит.
- При первой перезаписи чужой книги рядом остаётся копия `.bak`.
- Черновик лежит в `%APPDATA%\ru.fb2lite.editor`.

## Авторы

Идея, проверка и все решения: andrei507-dev. Код написан вместе с Claude (Anthropic).

Лицензия [MIT](LICENSE): программу можно использовать, менять и передавать дальше, сохраняя имя автора.

---

## English summary

FB2 Maker Lite is a small Windows editor for creating and editing fb2 e-books. Paste a whole book and it cleans the text, finds the chapters and builds a chapter tree you can rearrange by dragging. Footnotes are added with a right click and numbered automatically. It opens fb2, docx and rtf files (also inside zip) and fills in the author, year, description and cover when the document has them. There is a full preview, a check before saving and built-in help. Files are always saved in UTF-8. The interface and the help are available in English and Russian, switch the language under “View”.

Download the zip from [Releases](../../releases), unpack and run, no installation needed. The app is not code-signed, so Windows may show a SmartScreen warning on first start. To build it yourself: install [Rust](https://rustup.rs) and Visual Studio Build Tools, then run `cargo build --release -p fb2-maker`. License: [MIT](LICENSE).
