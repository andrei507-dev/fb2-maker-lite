// Английские надписи. Ключ: русская надпись из index.html, app.js или genres.js.
// {0} встаёт на место данных, у слов со счётом через черту стоят единственное и множественное число.
window.EN = {
  // счёт
  'глава': 'chapter|chapters', 'слово': 'word|words', 'сноска': 'footnote|footnotes', 'абзац': 'paragraph|paragraphs', 'картинка': 'picture|pictures', 'таблица': 'table|tables', 'раздел': 'section|sections',
  // состояние внизу
  'Черновик не сохраняется: ': 'The draft cannot be saved: ', 'Файл сохранён': 'File saved',
  'Есть изменения, не записанные в файл. Черновик хранится': 'Some changes are not in the file yet. A draft is kept',
  'Книга ещё не сохранена в файл. Черновик хранится': 'The book is not saved to a file yet. A draft is kept', 'Новая книга': 'New book',
  // дерево
  'пусто': 'empty', 'Развернуть': 'Expand', 'Свернуть': 'Collapse', 'Без названия': 'Untitled', 'без названия': 'untitled', 'Действия с главой': 'Chapter actions',
  'Главу нельзя вложить в саму себя': 'A chapter cannot be placed inside itself', 'Новая глава': 'New chapter', 'Глава 1': 'Chapter 1', 'Подглава': 'Subchapter',
  'Глава удалена': 'Chapter deleted', 'Вернуть': 'Undo', 'Отменить': 'Undo', 'Главы объединены': 'Chapters joined',
  'Добавить подглаву': 'Add a subchapter', 'Выше': 'Move up', 'Ниже': 'Move down', 'Вложить в предыдущую': 'Move into the previous one', 'Вынести на уровень выше': 'Move one level up', 'Объединить с предыдущей': 'Join with the previous one', 'Удалить': 'Delete',
  'Глава создана после «{0}»': 'Chapter created after “{0}”', 'Глава создана внутри «{0}»': 'Chapter created inside “{0}”', 'Глава создана в начале': 'Chapter created at the beginning', ', текст под заголовком перешёл в неё': ', the text below the heading moved into it',
  'Программа не увидела главу? Выделите её заголовок в тексте и перетащите сюда.': 'Missed a chapter? Select its heading in the text and drag it here.',
  // блоки и сноски
  'Стихи': 'Poem', 'Эпиграф': 'Epigraph', 'Цитата': 'Quote', 'Таблица': 'Table', 'Картинка': 'Picture', 'Аннотация': 'Annotation', 'Особый блок': 'Special block', '. Сохранится без изменений': '. Will be kept as is', '[картинки нет в файле]': '[picture missing from the file]',
  'Текст сноски пока пустой': 'This footnote has no text yet', 'Показать в тексте': 'Show in the text', 'Текст сноски': 'Footnote text', 'Удалить сноску': 'Delete footnote', 'Изменить текст сноски': 'Edit footnote text', 'Создать сноску': 'Add a footnote',
  '<small>В этой сноске есть оформление. Если изменить текст, оно пропадёт</small>': '<small>This footnote has formatting. It will be lost if you edit the text</small>',
  'Сначала выделите слово или фразу в тексте': 'First select a word or phrase in the text', 'Поставьте курсор на слово в тексте': 'Place the cursor on a word in the text', 'В этот блок сноску пока не вставить': 'Footnotes cannot be added to this block yet',
  'Эта сноска стоит в заголовке или внутри готового блока, отдельно её не убрать': 'This footnote belongs to a heading or a ready-made block and cannot be removed on its own', 'Сноска удалена, номера пересчитаны': 'Footnote deleted, the rest renumbered',
  'Сделать обложкой': 'Use as the cover', 'Удалить блок': 'Delete block', 'Блок удалён': 'Block deleted',
  // текст
  'Вырезать': 'Cut', 'Копировать': 'Copy', 'Вставить': 'Paste', 'Жирный': 'Bold', 'Курсив': 'Italic', 'Подзаголовок': 'Subheading', 'Начать отсюда новую главу': 'Start a new chapter here', 'Сделать заголовком новой главы': 'Make this a new chapter heading',
  'Выше этого места в главе нет текста': 'There is no text above this place in the chapter', 'Выделите строку обычного текста': 'Select a line of ordinary text', 'Это длинно для заголовка. Выделите только его строку': 'This is too long for a heading. Select only the heading line',
  'Не получилось вставить из меню. Нажмите Ctrl+V': 'Pasting from the menu did not work. Press Ctrl+V', 'Вставлено: {0}. Чужие стили убраны': 'Pasted: {0}. Outside styles removed',
  // вставка и документы
  'Главы из документа': 'Chapters found in the document', 'Вставить книгу целиком': 'Paste a whole book', 'Создать главы': 'Create chapters', 'Заменить главы': 'Replace chapters', 'Добавить в конец': 'Add to the end', 'Найти главы': 'Find chapters', 'Назад к тексту': 'Back to the text', 'Посмотреть книгу': 'Preview the book',
  'склеено переносов: ': 'hyphens joined: ', 'убрано номеров страниц: ': 'page numbers removed: ', 'лишних пробелов: ': 'extra spaces removed: ', 'обложка': 'cover', 'описание': 'description',
  'Вместе с текстом перенесутся: ': 'Also imported: ', 'Текст почищен, ': 'Text cleaned, ', 'Чистить ничего не пришлось. ': 'The text was already clean. ', 'Снимите галочку, если строка не заголовок.': 'Untick a line if it is not a heading.',
  '<small>Скорее всего, обычный текст</small>': '<small>Probably ordinary text</small>', '<p>Заголовков не нашлось. Весь текст станет одной главой, её можно разделить позже правым кликом.</p>': '<p>No headings found. All the text will become one chapter. You can split it later with a right click.</p>',
  'Готово: {0} в дереве': 'Done: {0} in the tree', 'Похоже на заголовки': 'Possible headings', 'Получится такое дерево': 'Resulting tree', 'Текст книги': 'Book text', 'Вставьте текст сюда': 'Paste the text here',
  'Скопируйте весь текст из Word, PDF или другой программы. Переносы, номера страниц и лишние пробелы уберутся сами.': 'Copy the whole text from Word, a PDF or another program. Hyphenation, page numbers and extra spaces are removed automatically.',
  // данные о книге
  'Имя автора': 'First name', 'Имя соавтора': 'Co-author’s first name', 'Отчество': 'Middle name', 'Фамилия': 'Last name', 'Псевдоним': 'Pen name', 'Убрать соавтора': 'Remove co-author', 'Добавить автора': 'Add an author', 'Автор не указан': 'No author yet',
  'Заменить обложку': 'Replace the cover', 'Вставить обложку': 'Add a cover', 'Убрать обложку': 'Remove the cover', 'Перетащите сюда файл или картинку из текста. Или нажмите, чтобы выбрать файл': 'Drag a file or a picture from the text here. Or click to choose a file',
  'Название': 'Title', 'Год': 'Year', 'Язык': 'Language', 'Жанр': 'Genre', 'Серия': 'Series', 'Номер': 'Number', 'Описание': 'Description',
  'Русский': 'Russian', 'Украинский': 'Ukrainian', 'Белорусский': 'Belarusian', 'Английский': 'English', 'Немецкий': 'German', 'Французский': 'French', 'Испанский': 'Spanish', 'Итальянский': 'Italian', 'Польский': 'Polish', 'Казахский': 'Kazakh',
  'Яндекс': 'Yandex', 'Найти в интернете': 'Search the web', 'Выбрать поисковик': 'Choose a search engine', 'Откроется браузер, в поиске будут автор и название. Нужное можно скопировать и вставить сюда': 'Opens your browser with a search for the author and title. Copy what you need and paste it here',
  'Сначала впишите автора или название': 'First fill in the author or the title', 'Браузер не открылся': 'The browser did not open',
  'Для обложки нужна картинка': 'The cover must be a picture', 'Эту картинку не удалось открыть': 'This picture could not be opened', 'Картинка перенесена в обложку': 'The picture is now the cover', 'Оставить и в тексте': 'Keep it in the text too',
  'Поле заполнено': 'Field filled in', 'Текст добавлен в описание': 'Text added to the description', 'Автор заполнен': 'Author filled in', 'В выделенном тексте нет года': 'No year in the selected text', 'В выделенном тексте нет номера': 'No number in the selected text', 'Это не похоже на имя. Выделите только автора': 'This does not look like a name. Select only the author',
  // файлы
  'Понятно': 'OK', 'Отмена': 'Cancel', 'Сохранить': 'Save', 'Не сохранять': 'Don’t save', 'Сохранить изменения?': 'Save changes?', 'В книге «{0}» есть изменения, не записанные в файл.': 'The book “{0}” has changes that are not saved to the file.',
  'Книга «{0}» закрыта': '“{0}” closed', 'Книга закрыта': 'Book closed', 'Книга не открылась': 'The book did not open', 'Книга открыта с замечаниями': 'The book opened with notes', 'Книга открыта': 'Book opened', '. Кодировка была {0}, при сохранении станет UTF-8': '. Its encoding was {0}, it will be saved as UTF-8',
  'Документ не открылся': 'The document did not open', 'Документ открыт с замечаниями': 'The document opened with notes', 'название': 'title', 'автор': 'author', 'автора': 'author', 'год': 'year', ' и ': ' and ',
  'Слева заполнено: {0}. ': 'Filled in on the left: {0}. ', 'Осталось выбрать жанр': 'Now choose a genre', 'Впишите ': 'Please add: ',
  'Книга сохранена: ': 'Book saved: ', 'Сохранено': 'Saved', 'Книга не сохранилась': 'The book was not saved', 'Книга': 'Book', 'Открыт черновик с прошлого раза': 'Opened the draft from last time', 'Программа не запустилась': 'The program did not start',
  // проверка
  'Нет названия книги': 'The book has no title', 'Не указан автор': 'No author given', 'Нет обложки. Книга откроется и без неё': 'No cover. The book will open without it', 'Обложка стоит ещё и картинкой в тексте': 'The cover is also a picture in the text', 'Картинка убрана из текста, обложка осталась': 'Picture removed from the text, the cover stays',
  'На первой странице книги осталось старое название: «{0}»': 'The first page still has the old title: “{0}”', 'Название на первой странице обновлено': 'Title on the first page updated', 'Пустая глава: {0}': 'Empty chapter: {0}', 'У сноски {0} нет текста': 'Footnote {0} has no text',
  'Исправить': 'Fix', 'Замечаний нет, книга готова': 'No problems, the book is ready', 'Проверка перед сохранением': 'Check before saving', 'Проверка книги': 'Book check', 'Проверить книгу': 'Check the book', 'Сохранить как…': 'Save as…', 'Выбрать место и сохранить': 'Choose a place and save',
  // просмотр
  'Книгу не удалось показать': 'The book cannot be shown', 'В разметке книги есть ошибка': 'The book markup has an error', 'Править': 'Edit', 'Обложка и описание': 'Cover and description', 'Примечания': 'Notes', 'Просмотр книги': 'Book preview', 'Закрыть просмотр': 'Close preview', 'Оглавление': 'Contents', 'Мельче': 'Smaller', 'Крупнее': 'Larger', 'А−': 'A−', 'А+': 'A+',
  // панель и окно
  'Книга и главы': 'Book and chapters', 'Открыть данные о книге': 'Open book details', 'Главы': 'Chapters', 'Инструменты': 'Tools', 'Отменить (Ctrl+Z)': 'Undo (Ctrl+Z)', 'Вернуть (Ctrl+Y)': 'Redo (Ctrl+Y)', 'Жирный (Ctrl+B)': 'Bold (Ctrl+B)', 'Ж': 'B', 'Курсив (Ctrl+I)': 'Italic (Ctrl+I)', 'К': 'I', 'Подзаголовок внутри главы': 'Subheading inside the chapter',
  'Сноска к выделенному (Ctrl+Alt+F)': 'Footnote for the selection (Ctrl+Alt+F)', 'Сноска': 'Footnote', 'Новая книга (Ctrl+N)': 'New book (Ctrl+N)', 'Новая': 'New', 'Открыть fb2, docx или rtf, можно в zip (Ctrl+O)': 'Open fb2, docx or rtf, zipped or not (Ctrl+O)', 'Открыть': 'Open', 'Закрыть книгу (Ctrl+W)': 'Close the book (Ctrl+W)', 'Закрыть книгу': 'Close the book', 'Закрыть': 'Close',
  'Посмотреть готовую книгу (Ctrl+P)': 'See the finished book (Ctrl+P)', 'Просмотр': 'Preview', 'Сохранить (Ctrl+S)': 'Save (Ctrl+S)', 'Сохранить под другим именем (Ctrl+Shift+S)': 'Save under another name (Ctrl+Shift+S)', 'Другие способы сохранения': 'Other ways to save', 'Справка (F1)': 'Help (F1)', 'Справка': 'Help', 'Справка не открылась': 'Help did not open',
  'Ширина левой части': 'Width of the left side', 'Потяните, чтобы изменить ширину. Двойной щелчок вернёт обычную': 'Drag to change the width. Double-click to restore the usual one',
  'Название главы': 'Chapter title', 'Текст главы': 'Chapter text', 'Этот текст встанет перед первой вложенной главой. Его можно оставить пустым.': 'This text goes before the first subchapter. You can leave it empty.', 'Вставьте или напишите текст главы. Если вставить всю книгу, программа предложит разбить её на главы.': 'Paste or type the chapter text. If you paste a whole book, the program will offer to split it into chapters.', 'Высота окна сносок': 'Height of the footnote area', 'Сноски': 'Footnotes', 'Сноски этой главы': 'Footnotes in this chapter',
  // вид
  'Аа': 'Aa', 'Вид': 'View', 'Тема, шрифт, размер, ширина строки': 'Theme, font, size, line width', 'Тема': 'Theme', 'Светлая': 'Light', 'Бумага': 'Paper', 'Тёмная': 'Dark',
  'Бирюзовый верх слева': 'Teal top on the left', 'Размер букв': 'Text size', 'Мельче (Ctrl+−)': 'Smaller (Ctrl+−)', 'Крупнее (Ctrl++)': 'Larger (Ctrl++)', 'Ширина строки': 'Line width', 'Уже': 'Narrower', 'Шире': 'Wider', 'Шрифт': 'Font',
  'На весь экран': 'Full screen', 'На весь экран (F11)': 'Full screen (F11)', 'Выйти из полного экрана: F11 или Esc': 'To leave full screen: F11 or Esc', 'Не получилось раскрыть на весь экран': 'Full screen did not work',
  'Это меняет только то, что видите вы. В файл книги шрифт и цвета не записываются.': 'This changes only what you see. The font and colors are not written to the book file.',
  'Открыть файл': 'Open a file', 'Другие способы начать книгу': 'Other ways to start a book',
  // жанры
  'Проза': 'Fiction', 'Современная проза': 'Contemporary fiction', 'Классическая проза': 'Classic fiction', 'Историческая проза': 'Historical fiction', 'Русская классика': 'Russian classics', 'Советская классика': 'Soviet classics', 'Проза о войне': 'War fiction', 'Контркультура': 'Counterculture',
  'Фантастика': 'Science fiction and fantasy', 'Научная фантастика': 'Science fiction', 'Фэнтези': 'Fantasy', 'Альтернативная история': 'Alternate history', 'Боевая фантастика': 'Military science fiction', 'Космическая фантастика': 'Space fiction', 'Социальная фантастика': 'Social science fiction', 'Героическая фантастика': 'Heroic fantasy', 'Киберпанк': 'Cyberpunk', 'Ужасы и мистика': 'Horror and supernatural', 'Юмористическая фантастика': 'Humorous science fiction', 'Детективная фантастика': 'Science fiction mystery',
  'Детективы': 'Mystery and crime', 'Детектив': 'Mystery', 'Классический детектив': 'Classic mystery', 'Полицейский детектив': 'Police procedural', 'Боевик': 'Action', 'Исторический детектив': 'Historical mystery', 'Иронический детектив': 'Comic mystery', 'Шпионский детектив': 'Spy fiction', 'Триллер': 'Thriller',
  'Любовные романы': 'Romance', 'Современный роман': 'Contemporary romance', 'Исторический роман о любви': 'Historical romance', 'Остросюжетный роман': 'Romantic suspense', 'Короткий роман': 'Short romance',
  'Приключения': 'Adventure', 'Исторические приключения': 'Historical adventure', 'Морские приключения': 'Sea adventure', 'Путешествия и география': 'Travel and geography', 'Природа и животные': 'Nature and animals', 'Вестерн': 'Western', 'Приключения про индейцев': 'Native American adventure',
  'Детям': 'Children', 'Детская литература': 'Children’s books', 'Детская проза': 'Children’s fiction', 'Сказки': 'Fairy tales', 'Детские стихи': 'Children’s poetry', 'Детские приключения': 'Children’s adventure', 'Детская фантастика': 'Children’s science fiction', 'Обучение': 'Education',
  'Поэзия и драма': 'Poetry and drama', 'Поэзия': 'Poetry', 'Драматургия': 'Drama', 'Документальное': 'Nonfiction', 'Документальная литература': 'General nonfiction', 'Биографии и мемуары': 'Biographies and memoirs', 'Публицистика': 'Essays and journalism', 'Критика': 'Criticism', 'Искусство и дизайн': 'Art and design',
  'Наука и учёба': 'Science and study', 'Научная литература': 'Science', 'История': 'History', 'Психология': 'Psychology', 'Философия': 'Philosophy', 'Культурология': 'Cultural studies', 'Политика': 'Politics', 'Деловая литература': 'Business', 'Право': 'Law', 'Языкознание': 'Linguistics', 'Медицина': 'Medicine', 'Физика': 'Physics', 'Математика': 'Mathematics', 'Химия': 'Chemistry', 'Биология': 'Biology', 'Технические науки': 'Engineering', 'Компьютеры': 'Computers', 'Справочники': 'Reference',
  'Прочее': 'Other', 'Религия': 'Religion', 'Эзотерика': 'Esoterica', 'Самосовершенствование': 'Self-improvement', 'Юмор': 'Humor', 'Юмористическая проза': 'Humorous fiction', 'Старинная литература': 'Ancient literature', 'Мифы, легенды, эпос': 'Myths, legends, epics', 'Дом и семья': 'Home and family', 'Кулинария': 'Cooking', 'Здоровье': 'Health', 'Сад и огород': 'Gardening', 'Хобби и ремёсла': 'Hobbies and crafts', 'Спорт': 'Sports',
  // сообщения из Rust целиком
  'Это старый формат doc или файл под паролем. Откройте его в Word и сохраните как docx': 'This is the old doc format or a password-protected file. Open it in Word and save it as docx',
  'Это не документ docx или rtf': 'This is not a docx or rtf document', 'В архиве лежит ещё один архив. Распакуйте его вручную': 'There is another archive inside this one. Unpack it yourself', 'В документе нет текста': 'The document has no text',
  'Документ повреждён': 'The document is damaged', 'Это не документ Word: внутри нет текста': 'This is not a Word document: there is no text inside', 'нет корневого раздела FictionBook': 'the FictionBook root section is missing', 'раздел устроен не по схеме fb2': 'a section does not follow the fb2 schema',
  'Архив повреждён': 'The archive is damaged', 'В архиве нет ни книги fb2, ни документа docx или rtf': 'The archive has no fb2 book and no docx or rtf document', 'Архив не удалось распаковать': 'The archive could not be unpacked', 'Книга в архиве слишком большая': 'The book in the archive is too large',
  'часть символов не соответствует кодировке файла и показана знаком \ufffd': 'some characters do not match the file encoding and are shown as \ufffd', 'Это не книга fb2: внутри нет раздела FictionBook': 'This is not an fb2 book: there is no FictionBook section inside', 'В файле нет текста книги': 'The file has no book text',
  'файл обрывается: не все теги закрыты': 'the file is cut short: some tags are not closed', 'Нет доступа. Возможно, файл открыт в другой программе или папка защищена': 'Access denied. The file may be open in another program or the folder may be protected',
};
// Сообщения из Rust с данными внутри.
window.EN_MSG = [
  [/^не перенесены картинки, которых не понимает fb2 \(не JPEG и не PNG\): (\d+)$/, 'pictures not imported because fb2 does not support them (not JPEG or PNG): $1'],
  [/^повторяется id «(.*)»$/, 'duplicate id “$1”'],
  [/^ссылка «(.*)» никуда не ведёт$/, 'the link “$1” leads nowhere'],
  [/^нет обязательного поля (.*)$/, 'the required field $1 is missing'],
  [/^в архиве несколько книг: (\d+)\. Открыта «(.*)»$/, 'the archive has several books: $1. Opened “$2”'],
  [/^дополнительный раздел «без имени» сохранится как есть, но в редакторе не показан$/, 'an unnamed extra section will be kept as is but is not shown in the editor'],
  [/^дополнительный раздел «(.*)» сохранится как есть, но в редакторе не показан$/, 'the extra section “$1” will be kept as is but is not shown in the editor'],
  [/^редактор не смог удержать часть текста \((\d+) букв из (\d+)\)\. Сохраняйте книгу под другим именем$/, 'the editor could not keep part of the text ($1 letters out of $2). Save the book under another name'],
  [/^строка (\d+): незакрытый тег$/, 'line $1: unclosed tag'],
  [/^строка (\d+): теги закрыты не по порядку \((.*)\)$/, 'line $1: tags closed in the wrong order ($2)'],
  [/^строка (\d+): лишний закрывающий тег (.*)$/, 'line $1: extra closing tag $2'],
  [/^Файл не читается: /, 'The file cannot be read: '],
  [/^Не удалось сделать копию исходной книги: /, 'Could not make a copy of the original book: '],
];
