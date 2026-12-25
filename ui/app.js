'use strict';
{
const $ = s => document.getElementById(s);
const inv = window.__TAURI__.core.invoke;
const esc = s => String(s ?? '').replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;');
const escA = s => esc(s).replace(/"/g, '&quot;');
const ic = n => `<svg aria-hidden="true" viewBox="0 0 24 24"><use href="#i-${n}"/></svg>`;
const uid = p => p + Math.random().toString(36).slice(2, 9);
/* Язык. Русская надпись служит ключом, английские лежат в en.js. */
const speak = navigator.languages || [navigator.language], older = 'viewSize' in localStorage;
// Кто пользовался программой до появления английского, остаётся на русском.
let LANG = localStorage.lang || (older || speak.some(l => /^(ru|uk|be|kk)/i.test(l)) ? 'ru' : 'en');
const L = s => LANG === 'en' ? EN[s] ?? s : s;
const F = (s, ...a) => L(s).replace(/\{(\d)\}/g, (_, n) => a[n]);
/** Сообщение из Rust: там текст всегда русский. */
const R = s => {
  s = String(s);
  if (LANG !== 'en') return s;
  if (EN[s]) return EN[s];
  for (const [re, to] of EN_MSG) if (re.test(s)) return s.replace(re, to);
  return s;
};
const plural = (n, a, b, c) => LANG === 'en' ? n + ' ' + L(a).split('|')[n === 1 ? 0 : 1] : n + ' ' + (n % 10 == 1 && n % 100 != 11 ? a : n % 10 > 1 && n % 10 < 5 && (n % 100 < 11 || n % 100 > 14) ? b : c);
const copy = v => Array.isArray(v) ? v.map(copy) : v && typeof v === 'object' ? Object.fromEntries(Object.entries(v).map(([k, w]) => [k, copy(w)])) : v;
const same = (a, b) => {
  if (a === b) return true;
  if (!a || !b || typeof a !== 'object' || typeof b !== 'object') return false;
  const k = Object.keys(a);
  return k.length === Object.keys(b).length && k.every(x => same(a[x], b[x]));
};

/* S: то, что правит человек, с историей отмены: { cur, shut, cover, book, ch, notes }.
   X: части исходного файла, которых нет в окне. imgs: картинки. B: сведения о файле. */
let S, X, imgs = {}, B = {}, APP = '';
let hist = [], hi = 0, rev = 0, saved = 0, timer = 0, nums = {};

/* ---------- история и черновик ---------- */
const dirty = () => !!timer || hist[hi]?.r !== saved;
let draftT = 0, chain = Promise.resolve();
const queue = f => chain = chain.then(f).catch(e => { $('saved').textContent = L('Черновик не сохраняется: ') + R(e) });
const saveBase = () => queue(() => inv('save_draft', { part: 'base', data: JSON.stringify({ X, imgs, B }) }));
function writeDraft() {
  clearTimeout(draftT); draftT = 0;
  const data = JSON.stringify({ id: B.id, dirty: dirty(), S });
  return queue(() => inv('save_draft', { part: 'draft', data }));
}
function store() { status(); if (!draftT) draftT = setTimeout(writeDraft, 1200) }
function status() {
  $('saved').textContent = !dirty() ? (B.path ? L('Файл сохранён') : '') : B.path ? L('Есть изменения, не записанные в файл. Черновик хранится') : L('Книга ещё не сохранена в файл. Черновик хранится');
  $('where').textContent = B.path ? B.path.split(/[\\/]/).pop() : L('Новая книга');
  $('where').title = B.path || '';
  const t = (dirty() ? '• ' : '') + (S.book.title || L('Новая книга')) + ' – ' + APP;
  if (document.title !== t) { document.title = t; window.__TAURI__.window.getCurrentWindow().setTitle(t).catch(() => {}) }
}
function snap() {
  clearTimeout(timer); timer = 0;
  if (!same(S, hist[hi]?.s)) {
    hist = hist.slice(Math.max(0, hi - 150), hi + 1);
    hist.push({ s: copy(S), r: ++rev });
    hi = hist.length - 1;
    // «Вернуть» в подсказке относилось к прошлому шагу, теперь оно отменило бы другой.
    if ($('toast').querySelector('button')) $('toast').hidden = true;
    store();
  }
  btns();
}
const later = () => { clearTimeout(timer); timer = setTimeout(snap, 500); $('undo').disabled = false; status() };
/** Записать положение (открытая глава, свёрнутые ветки) без шага отмены. */
const keep = () => { if (hist[hi]) hist[hi].s = copy(S); store() };
function go(d) {
  if (timer) snap();
  if (!hist[hi + d]) return;
  if ($('toast').querySelector('button')) $('toast').hidden = true;
  hi += d; S = copy(hist[hi].s);
  store(); all(true);
}
const btns = () => { $('undo').disabled = hi < 1; $('redo').disabled = hi >= hist.length - 1 };

/** Где пользователь работал последним: сноски, текст или вкладка слева. Нужно справке. */
let place = '';

/* ---------- дерево глав ---------- */
const walk = (f, l = S.ch, d = 0, par = null) => { for (const [i, c] of l.entries()) { f(c, d, l, i, par); walk(f, c.kids, d + 1, c) } };
const find = id => { let r; walk((c, d, l, i, par) => { if (c.id === id) r = { c, d, l, i, par } }); return r };
const wordsIn = h => (h.replace(/<\/(p|h3|div|td|th)>/g, ' ').replace(/<[^>]+>/g, '').match(/[\p{L}\p{N}]+/gu) || []).length;
const memo = new WeakMap();
/** Слова и сноски главы. Пересчитываются, только когда её текст изменился. */
function facts(c) {
  let m = memo.get(c);
  if (m && m.h === c.html) return m;
  m = { h: c.html, w: wordsIn(c.html), ids: [] };
  for (const [, id, raw] of c.html.matchAll(/<sup data-id="(\w+)"|data-raw="(\w+)"/g)) {
    if (id) m.ids.push(id);
    else if (X.raws[raw]) { m.ids.push(...X.raws[raw].notes); m.w += wordsIn(X.raws[raw].html) }
  }
  memo.set(c, m);
  return m;
}
const noteIds = c => [...new Set([...(c.src?.notes || []), ...facts(c).ids])];
function count() {
  nums = {};
  let n = 0, w = 0, k = 0;
  const num = i => nums[i] ??= ++n;
  X.pre.forEach(num);
  walk(c => { k++; w += facts(c).w; c.src?.notes.forEach(num); facts(c).ids.forEach(num) });
  $('cnt').textContent = [plural(k, 'глава', 'главы', 'глав'), plural(w, 'слово', 'слова', 'слов'), plural(n, 'сноска', 'сноски', 'сносок')].join(', ');
}
function label(c) {
  const n = noteIds(c).length;
  if (c.kids.length) return S.shut[c.id] ? plural(c.kids.length, 'глава', 'главы', 'глав') : '';
  return !c.html ? L('пусто') : n ? plural(n, 'сноска', 'сноски', 'сносок') : '';
}
function tree() {
  let h = '';
  const row = (l, d) => l.forEach(c => {
    const k = c.kids.length, s = S.shut[c.id], on = c.id === S.cur;
    h += `<li data-id="${c.id}" style="--d:${d}" class="${on ? 'on ' : ''}${k ? 'part' : ''}" tabindex="0" ${on ? 'aria-current="true"' : ''}><span class="grip">${ic('grip')}</span>${k ? `<button class="fold${s ? ' shut' : ''}" aria-label="${s ? L('Развернуть') : L('Свернуть')}" aria-expanded="${!s}">${ic('down')}</button>` : ''}<span class="t">${esc(c.title) || L('Без названия')}</span><span class="c">${label(c)}</span><button class="dots" aria-label="${L('Действия с главой')}">${ic('more')}</button></li>`;
    if (!s) row(c.kids, d + 1);
  });
  row(S.ch, 0);
  $('tree').innerHTML = h;
}
/** Обновить строку открытой главы, не перерисовывая всё дерево при каждой букве. */
function rowNow() {
  const c = find(S.cur)?.c, li = c && $('tree').querySelector(`[data-id="${c.id}"]`);
  if (!li) return;
  li.querySelector('.t').textContent = c.title || L('Без названия');
  li.querySelector('.c').textContent = label(c);
}
function move(id, to, pos) {
  const a = find(id), t = find(to);
  if (!a || !t || id === to) return;
  let inside = false;
  walk(c => { if (c.id === to) inside = true }, [a.c]);
  if (inside) return toast(L('Главу нельзя вложить в саму себя'));
  a.l.splice(a.i, 1);
  const b = find(to);
  if (pos === 'inside') { b.c.kids.push(a.c); delete S.shut[to] } else b.l.splice(b.i + (pos === 'after'), 0, a.c);
  snap(); all(true);
}
const chap = (title, html = '', kids = []) => ({ id: uid('c'), title, html, kids, src: null });
function add(sub) {
  if (timer) snap();
  const f = find(S.cur), c = chap(L('Новая глава'));
  if (!f) S.ch.push(c);
  else if (sub) { f.c.kids.push(c); delete S.shut[f.c.id] } else f.l.splice(f.i + 1, 0, c);
  S.cur = c.id;
  snap(); all(); $('ct').focus(); $('ct').select();
}
function del(id) {
  if (timer) snap();
  const f = find(id);
  f.l.splice(f.i, 1);
  if (!find(S.cur)) S.cur = (f.l[f.i] || f.l[f.i - 1] || f.par || S.ch[0] || {}).id || '';
  snap(); all(); toast(L('Глава удалена'), L('Вернуть'), () => go(-1));
}
const glue = (a, b) => a && b ? a + (/[.!?…:]$/.test(a) ? ' ' : '. ') + b : a || b;
/** Лишний заголовок после разбивки: глава вливается в предыдущую, заголовок становится подзаголовком. */
function join(id) {
  if (timer) snap();
  const f = find(id), p = f.l[f.i - 1], t = f.c.title.trim(), sups = (f.c.src?.notes || []).map(i => `<sup data-id="${i}"></sup>`).join('');
  // Предыдущая глава пустая: это заголовок в две строки, а не текст с подзаголовком.
  if (!p.html && !sups && p.title.trim()) { p.title = glue(p.title.trim(), t); p.html = f.c.html }
  else p.html += (t || sups ? `<h3>${esc(t)}${sups}</h3>` : '') + f.c.html;
  p.kids.push(...f.c.kids);
  f.l.splice(f.i, 1);
  S.cur = p.id;
  snap(); all(); toast(L('Главы объединены'), L('Вернуть'), () => go(-1));
}
function openC(id) { if (timer) snap(); S.cur = id; keep(); tree(); chapter() }

/* ---------- текст главы ---------- */
const trim = s => s.replace(/^ +| +$/g, '');
/** Разметка внутри абзаца. own: текст из самого редактора, иначе вставка из чужой программы. */
const inl = (n, own) => [...n.childNodes].map(c => {
  if (c.nodeType === 3) return esc(c.data.replace(/[\u200b\u00ad\ufeff]/g, own ? '$&' : '').replace(/[ \t\r\n]+/g, ' '));
  if (c.nodeType !== 1) return '';
  const t = c.tagName, d = c.dataset || {};
  if (/^(STYLE|SCRIPT|META|TITLE|XML|O:P|HEAD|BUTTON|SELECT)$/i.test(t)) return '';
  if (t === 'SUP' && d.id) return /^\w+$/.test(d.id) && (own || d.id in S.notes) ? `<sup data-id="${d.id}"></sup>` : '';
  if (d.raw) return X.raws[d.raw]?.kind === 'image' ? `<span data-raw="${d.raw}"></span>` : '';
  if (t === 'BR') return ' ';
  const s = inl(c, own);
  if (!s.trim()) return s;
  const at = d.at ? ` data-at="${escA(d.at)}"` : '';
  if (t === 'A' && at) return `<a${at}>${s}</a>`;
  if (t === 'SPAN' && d.tag) return `<span data-tag="${escA(d.tag)}"${at}>${s}</span>`;
  const plain = { SUB: 'sub', SUP: 'sup', CODE: 'code', S: 's', STRIKE: 's', DEL: 's' }[t];
  if (plain) return `<${plain}>${s}</${plain}>`;
  const w = own ? '' : c.style?.fontWeight;
  const b = (t === 'B' || t === 'STRONG') && w !== 'normal' && w !== '400' || w === 'bold' || w >= 600;
  const i = t === 'I' || t === 'EM' || !own && c.style?.fontStyle === 'italic';
  return (b ? '<strong>' : '') + (i ? '<em>' : '') + s + (i ? '</em>' : '') + (b ? '</strong>' : '');
}).join('');
const BLOCK = /^(P|DIV|H[1-6]|LI|UL|OL|TABLE|TBODY|THEAD|TR|TD|TH|SECTION|ARTICLE|BLOCKQUOTE|PRE)$/;
function blocks(root, own) {
  const out = [];
  let buf = document.createElement('p');
  const put = (e, t) => {
    const s = trim(inl(e, own)), at = own && e.dataset.at ? ` data-at="${escA(e.dataset.at)}"` : '';
    if (s.trim()) out.push(`<${t}${at}>${s}</${t}>`);
    // Пустой абзац в своём тексте означает пустую строку, во вставке из Word это мусор.
    else if (own && e !== buf) out.push('<p></p>');
  };
  const flush = () => { const b = buf; if (trim(inl(b, own)).trim()) out.push(`<p>${trim(inl(b, own))}</p>`); buf = document.createElement('p') };
  const run = n => {
    for (const c of [...n.childNodes]) {
      if (c.nodeType === 1 && c.dataset?.raw && c.tagName === 'DIV') {
        flush();
        if (X.raws[c.dataset.raw]) out.push(`<div data-raw="${c.dataset.raw}"></div>`);
      } else if (c.nodeType === 1 && BLOCK.test(c.tagName)) {
        flush();
        if (c.querySelector('p,div,h1,h2,h3,h4,h5,h6,li,td,th')) { run(c); flush() } else put(c, /^H/.test(c.tagName) ? 'h3' : 'p');
      } else if (c.nodeType === 1 && c.querySelector?.('p,div,h1,h2,h3,li')) { flush(); run(c); flush() }
      else if (c.nodeName === 'BR') flush();
      else buf.append(c.cloneNode(true));
    }
  };
  run(root); flush();
  return out;
}
const ed = $('ed');
const LABEL = { poem: 'Стихи', epigraph: 'Эпиграф', cite: 'Цитата', table: 'Таблица', image: 'Картинка', annotation: 'Аннотация' };
const src = i => imgs[i] ? `data:${imgs[i].t};base64,${imgs[i].d}` : '';
function paint() {
  count();
  ed.querySelectorAll('[data-raw]').forEach(e => {
    if (e.dataset.done) return;
    const r = X.raws[e.dataset.raw];
    e.dataset.done = 1; e.contentEditable = 'false';
    e.dataset.label = L(LABEL[r?.kind] || 'Особый блок') + L('. Сохранится без изменений');
    e.innerHTML = r?.html || '';
    e.querySelectorAll('img[data-bin]').forEach(m => { const u = src(m.dataset.bin); if (u) m.src = u; else m.replaceWith(L('[картинки нет в файле]')) });
  });
  ed.querySelectorAll('sup[data-id]').forEach(s => {
    const n = String(nums[s.dataset.id] ?? '?');
    s.contentEditable = 'false';
    if (s.textContent !== n) s.textContent = n;
    s.title = S.notes[s.dataset.id] || L('Текст сноски пока пустой');
  });
}
function chapter(stay) {
  const c = find(S.cur)?.c, y = $('scroll').scrollTop;
  $('ct').value = c?.title || ''; $('ct').disabled = !c;
  ed.contentEditable = !!c;
  ed.innerHTML = c ? (c.html || '<p></p>').replace(/<(p|h3)([^>]*)><\/\1>/g, '<$1$2><br></$1>') : '';
  ed.classList.toggle('empty', !!c && !c.html);
  $('hint').hidden = !c?.kids.length;
  fit(); paint(); notes(true);
  $('scroll').scrollTop = stay ? y : 0;
}
const fit = () => { const t = $('ct'); t.style.height = 'auto'; t.style.height = t.scrollHeight + 'px' };
/** Одинокий пустой абзац означает пустую главу. */
const htmlOf = root => { const h = blocks(root, true).join(''); return h === '<p></p>' ? '' : h };
function sync() {
  const c = find(S.cur)?.c;
  if (!c) return;
  if (!ed.firstElementChild) ed.innerHTML = '<p><br></p>';
  c.html = htmlOf(ed);
  ed.classList.toggle('empty', !c.html && ed.children.length < 2);
  paint(); notes(); rowNow(); later();
}

/* ---------- сноски ---------- */
let shown = '';
const rich = i => X.notes[i]?.rich && S.notes[i] === X.notes[i].orig;
function notes(force) {
  const c = find(S.cur)?.c, l = c ? noteIds(c) : [], k = l.join();
  $('notes').hidden = $('split').hidden = !l.length;
  if (force || k !== shown) {
    shown = k;
    $('nl').innerHTML = l.map(i => `<div class="note" data-id="${i}"><button class="num" title="${L('Показать в тексте')}"></button><textarea rows="1" id="t-${i}" placeholder="${L('Текст сноски')}" aria-label="${L('Текст сноски')}">${esc(S.notes[i] || '')}</textarea><button class="rm" aria-label="${L('Удалить сноску')}" title="${L('Удалить сноску')}">${ic('x')}</button>${rich(i) ? L('<small>В этой сноске есть оформление. Если изменить текст, оно пропадёт</small>') : ''}</div>`).join('');
  }
  document.querySelectorAll('.note').forEach(n => n.querySelector('.num').textContent = nums[n.dataset.id]);
}
const inEd = () => { const s = getSelection(); return s.rangeCount && ed.contains(s.getRangeAt(0).commonAncestorContainer) ? s.getRangeAt(0) : null };
const lit = (i, sc) => ed.querySelectorAll('sup[data-id]').forEach(s => { const y = s.dataset.id === i; s.classList.toggle('lit', y); if (y && sc) s.scrollIntoView({ block: 'center' }) });
const topOf = n => { while (n && n.parentNode !== ed) n = n.parentNode; return n };
const inRaw = n => (n?.nodeType === 1 ? n : n?.parentElement)?.closest('[data-raw]');
function addNote(r) {
  r ??= inEd();
  if (!r) return toast(L('Сначала выделите слово или фразу в тексте'));
  r = r.cloneRange();
  const a = topOf(r.startContainer);
  // Тройной щелчок захватывает начало следующего абзаца: сноска нужна в выделенном.
  if (!r.collapsed && r.endOffset === 0 && a && topOf(r.endContainer) !== a) r.selectNodeContents(topOf(r.endContainer)?.previousElementSibling || a);
  if (r.collapsed && r.endContainer.nodeType === 3) {
    let o = r.endOffset;
    const t = r.endContainer.data;
    while (o < t.length && /[\p{L}\p{N}-]/u.test(t[o])) o++;
    r.setEnd(r.endContainer, o);
  }
  r.collapse(false);
  while (r.endContainer.nodeType === 3 && r.endOffset > 0 && /\s/.test(r.endContainer.data[r.endOffset - 1])) { r.setStart(r.endContainer, r.endOffset - 1); r.collapse(true) }
  if (!topOf(r.endContainer)) return toast(L('Поставьте курсор на слово в тексте'));
  if (inRaw(r.endContainer)) return toast(L('В этот блок сноску пока не вставить'));
  if (timer) snap();
  const i = uid('n'), s = document.createElement('sup');
  s.dataset.id = i; S.notes[i] = '';
  r.insertNode(s);
  sync(); snap(); lit(i);
  const t = $('t-' + i);
  t.scrollIntoView({ block: 'nearest' }); t.focus();
}
function rmNote(i) {
  if (timer) snap();
  const tag = `<sup data-id="${i}"></sup>`;
  let hit = false;
  walk(c => { if (c.html.includes(tag)) { hit = true; c.html = c.html.replaceAll(tag, '') } });
  if (!hit) return toast(L('Эта сноска стоит в заголовке или внутри готового блока, отдельно её не убрать'));
  snap(); tree(); chapter(true);
  toast(L('Сноска удалена, номера пересчитаны'), L('Вернуть'), () => go(-1));
}
$('nl').addEventListener('input', e => { const n = e.target.closest('.note'); S.notes[n.dataset.id] = e.target.value; n.querySelector('small')?.remove(); later() });
$('nl').addEventListener('focusin', e => e.target.tagName === 'TEXTAREA' && lit(e.target.closest('.note').dataset.id));
$('nl').addEventListener('focusout', () => lit(''));
$('nl').addEventListener('click', e => { const b = e.target.closest('button'); if (!b) return; const i = b.closest('.note').dataset.id; b.className === 'num' ? lit(i, 1) : rmNote(i) });

/* ---------- вставка ---------- */
const allHtml = () => { let h = ''; walk(c => h += c.html); return h };
ed.addEventListener('paste', e => {
  e.preventDefault();
  paste(e.clipboardData.getData('text/plain'), e.clipboardData.getData('text/html'));
});
/** То же самое из меню по правому клику. */
async function pasteMenu() {
  try {
    const [it] = await navigator.clipboard.read(), get = async t => it?.types.includes(t) ? (await it.getType(t)).text() : '';
    const T = await get('text/plain'), H = await get('text/html');
    ed.focus();
    await paste(T, H);
  } catch { toast(L('Не получилось вставить из меню. Нажмите Ctrl+V')) }
}
async function paste(T, H) {
  let r = await inv('split_text', { text: T, on: {} }), b;
  if (r.cands.filter(c => c.sure).length > 1) { docPath = ''; $('raw').value = T; step(1); $('dImp').showModal(); return step2() }
  if (H) {
    b = blocks(new DOMParser().parseFromString(H, 'text/html').body);
    // Сноска или блок живут в книге в одном экземпляре: перенести можно, размножить нельзя.
    const here = allHtml();
    b = b.map(x => x.replace(/<sup data-id="(\w+)"><\/sup>|<(div|span) data-raw="(\w+)"><\/\2>/g, (m, i, t, w) => here.includes(i ? `data-id="${i}"` : `data-raw="${w}"`) ? '' : m)).filter(Boolean);
  } else {
    if (r.cands.some(c => c.sure)) r = await inv('split_text', { text: T, on: Object.fromEntries(r.cands.map((c, n) => [n, false])) });
    b = r.chunks.flatMap(c => c.ps).map(x => `<p>${esc(x)}</p>`);
  }
  if (!b.length) return;
  document.execCommand('insertHTML', false, b.length === 1 && !b[0].startsWith('<div') ? b[0].replace(/^<\w+>|<\/\w+>$/g, '') : b.join(''));
  sync();
  if (b.length > 1) toast(F('Вставлено: {0}. Чужие стили убраны', plural(b.length, 'абзац', 'абзаца', 'абзацев')));
}
let Q, on = {}, docPath = '';
function step(n) {
  $('s1').hidden = n !== 1; $('s2').hidden = n !== 2; $('next').hidden = n !== 1;
  for (const i of ['back', 'look', 'append', 'replace']) $(i).hidden = n !== 2 || !!docPath && i === 'back';
  $('dIT').textContent = docPath ? L('Главы из документа') : L('Вставить книгу целиком');
  if (n === 2) { const bare = docPath || S.ch.every(c => !c.html && !c.kids.length); $('append').hidden = bare; $('replace').textContent = bare ? L('Создать главы') : L('Заменить главы') }
}
async function step2() {
  if (!$('raw').value.trim()) return $('raw').focus();
  on = {};
  await preview();
  step(2);
}
let turn = 0;
async function preview() {
  const my = ++turn;
  const r = await (docPath ? inv('open_doc', { path: docPath, on, full: false }) : inv('split_text', { text: $('raw').value, on }));
  if (my !== turn) return;
  Q = r;
  const s = r.stats || {}, a = [];
  if (s.hyph) a.push(L('склеено переносов: ') + s.hyph);
  if (s.page) a.push(L('убрано номеров страниц: ') + s.page);
  if (s.sp) a.push(L('лишних пробелов: ') + s.sp);
  if (docPath) {
    if (r.cover) a.push(L('обложка'));
    if (r.ann) a.push(L('описание'));
    if (r.notes) a.push(plural(r.notes, 'сноска', 'сноски', 'сносок'));
    if (r.images) a.push(plural(r.images, 'картинка', 'картинки', 'картинок'));
    if (r.tables) a.push(plural(r.tables, 'таблица', 'таблицы', 'таблиц'));
  }
  $('stats').textContent = (docPath ? (a.length ? L('Вместе с текстом перенесутся: ') + a.join(', ') + '. ' : '') : a.length ? L('Текст почищен, ') + a.join(', ') + '. ' : L('Чистить ничего не пришлось. ')) + (r.cands.length ? L('Снимите галочку, если строка не заголовок.') : '');
  const y = [$('cands').scrollTop, $('res').scrollTop];
  $('cands').innerHTML = r.cands.map((c, n) => `<label class="cand"><input type="checkbox" id="k${n}" data-n="${n}" ${on[n] ?? c.sure ? 'checked' : ''}><span>${esc(c.title)}${c.sure ? '' : L('<small>Скорее всего, обычный текст</small>')}</span></label>`).join('') || L('<p>Заголовков не нашлось. Весь текст станет одной главой, её можно разделить позже правым кликом.</p>');
  let inP = 0;
  const rows = r.rows || r.chunks.map(c => { const d = c.part ? 0 : inP; if (c.part) inP = 1; return { title: c.title, d, w: wordsIn(c.ps.join(' ')) } });
  $('res').innerHTML = rows.map(({ title, d, w }, n) => { const b = rows[n + 1]?.d > d; return `<div class="res" style="padding-left:${d * 20}px"><span>${b ? '<b>' + esc(title) + '</b>' : esc(title)}</span><span>${w ? plural(w, 'слово', 'слова', 'слов') : ''}</span></div>` }).join('');
  [$('cands').scrollTop, $('res').scrollTop] = y;
}
/* Размер окна вставки. Оно стоит по центру, поэтому край идёт за мышью, когда размер равен двум расстояниям до центра. */
function impSize(w, h) {
  const d = $('dImp');
  if (w) d.style.setProperty('--w', Math.round(w) + 'px');
  if (h) d.style.setProperty('--h', Math.round(h) + 'px');
  d.classList.toggle('sized', !!d.style.getPropertyValue('--h'));
}
try { impSize(...JSON.parse(localStorage.impSize)) } catch { }
const keepSize = () => { const d = $('dImp'); localStorage.impSize = JSON.stringify(['--w', '--h'].map(k => parseInt(d.style.getPropertyValue(k)) || 0)) };
document.querySelectorAll('#dImp>[data-e]').forEach(g => {
  g.onpointerdown = e => {
    g.setPointerCapture(e.pointerId);
    g.onpointermove = m => impSize(g.dataset.e !== 'y' && Math.min(2 * Math.abs(m.clientX - innerWidth / 2), innerWidth * .98), g.dataset.e !== 'x' && Math.min(2 * Math.abs(m.clientY - innerHeight / 2), innerHeight * .97));
  };
  g.onpointerup = g.onpointercancel = () => { g.onpointermove = null; keepSize() };
});
// Двойной щелчок по заголовку: во весь экран и обратно.
$('dIT').parentNode.ondblclick = e => {
  if (e.target.closest('button')) return;
  const d = $('dImp'), big = d.offsetWidth > innerWidth * .95;
  if (big) { d.style.removeProperty('--w'); d.style.removeProperty('--h'); impSize() } else impSize(innerWidth * .98, innerHeight * .97);
  keepSize();
};
function chunks() {
  const out = [];
  let part = null;
  for (const b of Q.chunks) {
    const c = chap(b.title, b.ps.map(x => `<p>${esc(x)}</p>`).join(''));
    if (b.part) { part = c; out.push(c) } else (part ? part.kids : out).push(c);
  }
  return out;
}
function apply(rep) {
  const out = chunks();
  if (!out.length) return;
  if (timer) snap();
  S.ch = rep ? out : [...S.ch, ...out];
  const f = out[0];
  S.cur = (f.html || !f.kids[0] ? f : f.kids[0]).id;
  snap(); $('dImp').close(); $('raw').value = ''; setTab('C'); all();
  let n = 0;
  walk(() => n++, out);
  toast(F('Готово: {0} в дереве', plural(n, 'раздел', 'раздела', 'разделов')), L('Отменить'), () => go(-1));
}
$('cands').onchange = async e => { on[e.target.dataset.n] = e.target.checked; const f = e.target.id; await preview(); $(f)?.focus() };
const pasteBook = () => { docPath = ''; step(1); $('dImp').showModal(); $('raw').focus() };
$('next').onclick = step2;
$('back').onclick = () => step(1);
$('append').onclick = () => apply(false);
$('replace').onclick = () => docPath ? applyDoc() : apply(true);

/* ---------- данные о книге ---------- */
const genres = () => {
  $('f-genre').innerHTML = Object.entries(GENRES).map(([g, l]) => `<optgroup label="${escA(L(g))}">${Object.entries(l).map(([k, v]) => `<option value="${k}">${esc(L(v))}`).join('')}</optgroup>`).join('');
};
function book() {
  document.querySelectorAll('[data-k]').forEach(e => {
    const v = S.book[e.dataset.k] || '';
    if (e.tagName === 'SELECT' && v && ![...e.options].some(o => o.value === v)) e.add(new Option(v, v));
    if (e.value !== v) e.value = v;
  });
  authors(); head();
}
function authors() {
  const f = (n, k, t, v) => `<label>${t}<input id="a-${k}${n}" data-n="${n}" data-a="${k}" value="${escA(v)}"></label>`;
  $('authors').innerHTML = S.book.authors.map((a, n) => `<div class="two">${f(n, 'first', n ? L('Имя соавтора') : L('Имя автора'), a.first)}${f(n, 'middle', L('Отчество'), a.middle)}</div>${f(n, 'last', L('Фамилия'), a.last)}${a.nick ? f(n, 'nick', L('Псевдоним'), a.nick) : ''}${n ? `<button class="link" data-rm="${n}" style="margin:-8px 0 8px">${L('Убрать соавтора')}</button>` : ''}`).join('');
}
const nameOf = a => [a.first, a.middle, a.last].map(s => (s || '').trim()).filter(Boolean).join(' ') || (a.nick || '').trim();
const names = () => S.book.authors.map(nameOf).filter(Boolean).join(', ');
function head() {
  $('hT').textContent = S.book.title || L('Без названия');
  $('hA').textContent = [names() || L('Автор не указан'), S.book.year].filter(Boolean).join(', ');
  const u = src(S.cover);
  document.querySelectorAll('.cov').forEach(c => { const v = u ? `url("${u}")` : ''; if (c.dataset.u !== S.cover) { c.style.backgroundImage = v; c.dataset.u = S.cover } });
  $('dropI').style.display = u ? 'none' : '';
  $('dropT').textContent = u ? L('Заменить обложку') : L('Вставить обложку');
  $('noCov').hidden = !u;
}
$('pB').addEventListener('input', e => {
  const t = e.target;
  if (t.dataset.k) S.book[t.dataset.k] = t.value;
  else if (t.dataset.a) S.book.authors[t.dataset.n][t.dataset.a] = t.value;
  else return;
  head(); later();
});
$('addA').onclick = () => { S.book.authors.push({ first: '', middle: '', last: '', nick: '', src: null }); snap(); authors(); $('a-first' + (S.book.authors.length - 1)).focus() };
$('authors').onclick = e => { const n = e.target.dataset.rm; if (n) { S.book.authors.splice(n, 1); snap(); authors(); head() } };
/* Поиск книги в браузере, как в Сортировщике. Поисковик запоминается. */
const ENG = { yandex: 'Яндекс', google: 'Google', bing: 'Bing', duckduckgo: 'DuckDuckGo' };
const eng = k => { if (ENG[k]) localStorage.engine = k; const e = ENG[localStorage.engine] ? localStorage.engine : LANG === 'en' ? 'google' : 'yandex'; $('webN').textContent = L(ENG[e]); return e };;
$('web').onclick = () => {
  const q = [names(), S.book.title.trim()].filter(Boolean).join(' ');
  if (!q) { $('f-title').focus(); return toast(L('Сначала впишите автора или название')) }
  inv('search_web', { engine: eng(), query: q }).catch(e => fail(L('Браузер не открылся'), e));
};
$('webE').onclick = () => { const r = $('webE').getBoundingClientRect(); menu(r.left, r.bottom + 4, Object.entries(ENG).map(([k, v]) => [L(v), () => eng(k), k === eng() ? '✓' : ''])) };
/** Обычную картинку берём как есть, слишком большую или непонятную читалкам пережимаем в JPEG. */
function pic(f) {
  if (!f || !/^image\//.test(f.type)) return toast(L('Для обложки нужна картинка'));
  const rd = new FileReader();
  rd.onload = () => {
    const im = new Image();
    im.onerror = () => toast(L('Эту картинку не удалось открыть'));
    im.onload = () => {
      let u = rd.result;
      if (!/^image\/(jpeg|png)$/.test(f.type) || im.height > 2400 || f.size > 3e6) {
        const k = Math.min(1, 1800 / im.height), c = document.createElement('canvas'), g = c.getContext('2d');
        c.width = Math.round(im.width * k); c.height = Math.round(im.height * k);
        g.fillStyle = '#fff'; g.fillRect(0, 0, c.width, c.height); g.drawImage(im, 0, 0, c.width, c.height);
        u = c.toDataURL('image/jpeg', .88);
      }
      const t = u.slice(5, u.indexOf(';')), i = uid('cover_') + (t === 'image/png' ? '.png' : '.jpg');
      imgs[i] = { t, d: u.slice(u.indexOf(',') + 1) };
      S.cover = i;
      saveBase(); snap(); head();
    };
    im.src = rd.result;
  };
  rd.readAsDataURL(f);
}
$('drop').onclick = () => $('file').click();
$('file').onchange = e => { pic(e.target.files[0]); e.target.value = '' };
$('noCov').onclick = () => { S.cover = ''; snap(); head() };
const dropRaw = raw => walk(c => c.html = c.html.replaceAll(`<div data-raw="${raw}"></div>`, '').replaceAll(`<span data-raw="${raw}"></span>`, ''));
/** Картинка обложки, которая стоит ещё и в тексте. */
const coverRaws = () => {
  const l = [];
  if (S.cover) walk(c => { for (const [, r] of c.html.matchAll(/data-raw="(\w+)"/g)) if (X.raws[r]?.kind === 'image' && X.raws[r].xml.includes(`"#${S.cover}"`)) l.push(r) });
  return l;
};
/** Картинка из текста переезжает в обложку. */
function coverFrom(bin, raw) {
  if (!imgs[bin]) return;
  if (timer) snap();
  S.cover = bin;
  snap(); head(); setTab('B');
  // Отдельный шаг истории: отмена вернёт картинку в текст, а обложка останется.
  dropRaw(raw); snap(); tree(); chapter(true);
  toast(L('Картинка перенесена в обложку'), L('Оставить и в тексте'), () => go(-1));
}
let pull = null;
ed.addEventListener('dragstart', e => {
  pull = null;
  const raw = inRaw(e.target), m = raw && (e.target.tagName === 'IMG' ? e.target : raw.querySelector('img[data-bin]'));
  if (!m) {
    const r = inEd();
    if (!raw && r && r.toString().trim()) pull = { r: r.cloneRange(), text: r.toString(), tab: $('pB').hidden ? 'C' : 'B' };
    return;
  }
  pull = { bin: m.dataset.bin, raw: raw.dataset.raw, tab: $('pB').hidden ? 'C' : 'B' };
  e.dataTransfer.clearData();
  e.dataTransfer.setData('text/x-fb2-cover', pull.bin);
  e.dataTransfer.effectAllowed = 'copy';
  // Окошко обложки на вкладке «Книга», показываем его сразу. Менять страницу внутри dragstart нельзя, перетаскивание сорвётся.
  setTimeout(() => { if (pull) { setTab('B'); $('drop').scrollIntoView({ block: 'nearest' }) } });
});
addEventListener('dragend', () => { if (pull) setTab(pull.tab); pull = null; clr(); unmark() });
for (const t of ['dragover', 'drop']) ed.addEventListener(t, e => { if (pull?.bin) { e.preventDefault(); e.dataTransfer.dropEffect = 'none' } });
for (const box of [$('drop'), $('head')]) for (const t of ['dragover', 'dragleave', 'drop']) box.addEventListener(t, e => {
  if (pull?.r) return;
  e.preventDefault();
  if (t === 'dragover') e.dataTransfer.dropEffect = 'copy';
  box.querySelector('.cov').classList.toggle('over', t === 'dragover');
  $('drop').classList.toggle('over', t === 'dragover' && box === $('drop'));
  if (t !== 'drop') return;
  const p = pull;
  pull = null;
  p ? coverFrom(p.bin, p.raw) : pic(e.dataTransfer.files[0]);
});
for (const t of ['dragover', 'drop']) addEventListener(t, e => { if (e.dataTransfer?.types.includes('Files')) e.preventDefault() });
/* Выделенный текст тоже перетаскивается налево: в дереве он становится главой, на вкладке «Книга» заполняет поле. */
for (const [b, t] of [['tabB', 'B'], ['head', 'B'], ['tabC', 'C']]) $(b).addEventListener('dragover', () => { if (pull?.r && $('p' + t).hidden) setTab(t) });
const unmark = () => document.querySelectorAll('#pB .into').forEach(x => x.classList.remove('into'));
const field = e => pull?.r && e.target.closest?.('input[data-k],input[data-a],textarea[data-k]');
$('pB').addEventListener('dragover', e => { const f = field(e); unmark(); if (f) { e.preventDefault(); e.dataTransfer.dropEffect = 'copy'; f.classList.add('into') } });
$('pB').addEventListener('dragleave', unmark);
$('pB').addEventListener('drop', e => { const f = field(e); if (!f) return; e.preventDefault(); const p = pull; pull = null; unmark(); fill(f, p) });
$('pC').addEventListener('dragover', e => { if (!pull?.r) return; e.preventDefault(); e.dataTransfer.dropEffect = 'copy'; Object.assign(pull, { to: '', pos: '' }, aim(e.clientX, e.clientY)) });
$('pC').addEventListener('dragleave', () => clr());
$('pC').addEventListener('drop', e => { if (!pull?.r) return; e.preventDefault(); const p = pull; pull = null; clr(); chapterFrom(p.r, p.to, p.pos) });
const bare = x => { const c = x.cloneNode(true); c.querySelectorAll('sup[data-id],[data-raw]').forEach(y => y.remove()); return c.textContent.replace(/[\s\u200b\ufeff]+/g, ' ').trim() };
const linesOf = d => { const l = [...d.children].filter(x => BLOCK.test(x.tagName)); return (l.length ? l.filter(x => !x.dataset.raw) : [d]).map(bare).filter(Boolean) };
const boxOf = f => { const d = document.createElement('div'); d.append(f); return d };
/** Поле на вкладке «Книга» из выделенного текста. */
function fill(f, p) {
  if (timer) snap();
  const l = linesOf(boxOf(p.r.cloneContents())), t = l.join(' '), k = f.dataset.k;
  if (!t) return;
  let done = L('Поле заполнено');
  if (k === 'ann') { S.book.ann = [S.book.ann.trim(), ...l].filter(Boolean).join('\n'); done = L('Текст добавлен в описание') }
  else if (k === 'year' || k === 'num') {
    const n = k === 'year' ? t.match(/(?<!\d)(1[5-9]|20)\d\d(?!\d)/g)?.pop() : t.match(/\d+/)?.[0];
    if (!n) return toast(k === 'year' ? L('В выделенном тексте нет года') : L('В выделенном тексте нет номера'));
    S.book[k] = n;
  } else if (k) S.book[k] = k === 'title' ? l.reduce(glue) : t;
  else {
    const a = S.book.authors[f.dataset.n], w = t.replace(/[,;.]+$/, '').split(' '), pat = s => s.length > 5 && /(вич|вна|ична)$/i.test(s);
    if (w.length === 1 || f.dataset.a === 'nick') a[f.dataset.a] = w.join(' ');
    else if (w.length > 4) return toast(L('Это не похоже на имя. Выделите только автора'));
    else if (w.length === 3 && pat(w[2])) [a.last, a.first, a.middle] = w;
    else { a.first = w[0]; a.last = w[w.length - 1]; a.middle = w.slice(1, -1).join(' ') }
    done = L('Автор заполнен');
  }
  snap(); book(); setTab('B');
  toast(done, L('Отменить'), () => go(-1));
}
/** Выделенный заголовок становится главой, и текст под ним до конца открытой главы уходит в неё.
    Без to глава встаёт сразу за открытой, чтобы порядок текста не изменился. */
function chapterFrom(r, to, pos) {
  if (inRaw(r.startContainer) || inRaw(r.endContainer)) return toast(L('Выделите строку обычного текста'));
  const title = linesOf(boxOf(r.cloneContents())).reduce(glue, '');
  if (!title) return;
  if (title.length > 300) return toast(L('Это длинно для заголовка. Выделите только его строку'));
  if (timer) snap();
  const f = find(S.cur), tail = document.createRange();
  tail.setStart(r.endContainer, r.endOffset); tail.setEnd(ed, ed.childNodes.length);
  const d = boxOf(tail.extractContents()), h = boxOf(r.extractContents());
  const none = x => x && !bare(x) && !x.dataset?.raw && !x.querySelector?.('sup[data-id],[data-raw]');
  while (none(ed.lastChild)) ed.lastChild.remove();
  while (none(d.firstChild)) d.firstChild.remove();
  const a = ed.lastElementChild, b = d.firstElementChild;
  if (b?.dataset.at && a?.dataset.at === b.dataset.at) delete b.dataset.at;
  // Сноска или картинка из самого заголовка остаются в тексте главы.
  const kept = [...h.querySelectorAll('[data-raw]')].filter(x => !x.parentElement.closest('[data-raw]')).map(x => `<div data-raw="${x.dataset.raw}"></div>`).join('');
  const sups = [...h.querySelectorAll('sup[data-id]')].map(x => `<sup data-id="${x.dataset.id}"></sup>`).join('');
  let html = htmlOf(d);
  if (sups) html = /^<p[^>]*>/.test(html) ? html.replace(/^<p[^>]*>/, m => m + sups) : `<p>${sups}</p>` + html;
  f.c.html = htmlOf(ed);
  const c = chap(title, kept + html), t = to && find(to);
  if (!t) f.c.kids.length ? f.c.kids.unshift(c) : f.l.splice(f.i + 1, 0, c);
  else if (pos === 'inside') { to === S.cur ? t.c.kids.unshift(c) : t.c.kids.push(c); delete S.shut[to] }
  else t.l.splice(t.i + (pos === 'after'), 0, c);
  S.cur = c.id;
  snap(); setTab('C'); all();
  T.querySelector('li.on')?.scrollIntoView({ block: 'nearest' });
  // Бросить можно и мимо, поэтому говорим, где глава оказалась.
  const w = find(c.id), pr = w.l[w.i - 1], by = pr || w.par, n = by && (by.title.length > 40 ? by.title.slice(0, 40).trim() + '…' : by.title);
  toast((by ? F(pr ? 'Глава создана после «{0}»' : 'Глава создана внутри «{0}»', n) : L('Глава создана в начале')) + (c.html ? L(', текст под заголовком перешёл в неё') : ''), L('Отменить'), () => go(-1));
}
function setTab(t) { place = '';  for (const x of 'BC') { $('tab' + x).setAttribute('aria-selected', x === t); $('p' + x).hidden = x !== t } }
$('tabB').onclick = $('head').onclick = () => setTab('B');
$('tabC').onclick = () => setTab('C');

/* ---------- меню, подсказки, вопросы ---------- */
function menu(x, y, items) {
  const m = $('menu');
  m.innerHTML = items.map((i, n) => `<button role="menuitem" data-n="${n}" class="${i[3] || ''}" ${i[1] ? '' : 'disabled'}>${i[0]}<small>${i[2] || ''}</small></button>`).join('');
  m.hidden = false;
  m.style.left = Math.max(6, Math.min(x, innerWidth - m.offsetWidth - 6)) + 'px';
  m.style.top = Math.max(6, Math.min(y, innerHeight - m.offsetHeight - 6)) + 'px';
  m.onclick = e => { const b = e.target.closest('button'); if (b) { m.hidden = true; items[b.dataset.n][1]() } };
  m.onmousedown = e => e.preventDefault();
}
addEventListener('pointerdown', e => { if (!$('menu').contains(e.target)) $('menu').hidden = true }, true);
let tt;
function toast(t, b, f) {
  const o = $('toast');
  o.textContent = t; o.style.paddingRight = b ? '' : '16px';
  if (b) { const x = document.createElement('button'); x.textContent = b; x.onclick = () => { o.hidden = true; f() }; o.append(x) }
  o.hidden = false;
  clearTimeout(tt); tt = setTimeout(() => o.hidden = true, b ? 7000 : 4000);
}
/** Вопрос с кнопками. Возвращает номер кнопки, Esc считается последней. */
const ask = (title, text, ...btn) => new Promise(done => {
  const d = $('dAsk');
  $('dAT').textContent = title; $('askText').textContent = text;
  $('askBtns').innerHTML = btn.map((_, n) => btn.length - 1 - n).map(n => `<button data-n="${n}" class="${n ? '' : 'go'}">${btn[n]}</button>`).join('');
  let r = btn.length - 1;
  $('askBtns').onclick = e => { if (e.target.dataset.n) { r = +e.target.dataset.n; d.close() } };
  d.onclose = () => done(r);
  d.showModal(); $('askBtns').querySelector('.go').focus();
});
const fail = (t, e) => ask(t, R(e), L('Понятно'));
const fmt = c => {
  ed.focus();
  if (c === 'note') return addNote();
  if (c === 'sub') document.execCommand('formatBlock', false, document.queryCommandValue('formatBlock') === 'h3' ? 'p' : 'h3');
  else document.execCommand(c);
  sync();
};
ed.addEventListener('contextmenu', e => {
  e.preventDefault();
  const fn = e.target.closest('sup[data-id]');
  if (fn) { const i = fn.dataset.id; return menu(e.clientX, e.clientY, [[L('Изменить текст сноски'), () => $('t-' + i).focus()], [L('Удалить сноску'), () => rmNote(i)]]) }
  const raw = inRaw(e.target);
  const bin = raw && (e.target.dataset.bin || raw.querySelector('img[data-bin]')?.dataset.bin);
  if (raw) return menu(e.clientX, e.clientY, [...(bin && imgs[bin] ? [[L('Сделать обложкой'), () => coverFrom(bin, raw.dataset.raw)]] : []), [L('Удалить блок'), () => { if (timer) snap(); raw.remove(); sync(); snap(); toast(L('Блок удалён'), L('Вернуть'), () => go(-1)) }, '', 'hotm']]);
  let r = inEd();
  const own = r && !r.collapsed;
  if (!own) {
    const c = document.caretRangeFromPoint?.(e.clientX, e.clientY);
    if (c && ed.contains(c.startContainer) && c.startContainer.nodeType === 3) {
      const t = c.startContainer, w = /[\p{L}\p{N}-]/u;
      let a = c.startOffset, b = a;
      while (a && w.test(t.data[a - 1])) a--;
      while (b < t.length && w.test(t.data[b])) b++;
      r = document.createRange(); r.setStart(t, a); r.setEnd(t, b);
      const s = getSelection(); s.removeAllRanges(); s.addRange(r);
    }
  }
  const k = r && r.toString().trim(), q = r?.cloneRange();
  menu(e.clientX, e.clientY, [
    [L('Создать сноску'), k && (() => addNote(q)), 'Ctrl+Alt+F', 'hotm'],
    [L('Вырезать'), k && (() => { document.execCommand('cut'); sync() }), 'Ctrl+X'],
    [L('Копировать'), k && (() => document.execCommand('copy')), 'Ctrl+C'],
    [L('Вставить'), pasteMenu, 'Ctrl+V'],
    [L('Жирный'), k && (() => fmt('bold')), 'Ctrl+B'],
    [L('Курсив'), k && (() => fmt('italic')), 'Ctrl+I'],
    [L('Подзаголовок'), () => fmt('sub')],
    [L('Начать отсюда новую главу'), () => splitAt(q)],
    ...(own && k ? [[L('Сделать заголовком новой главы'), () => chapterFrom(q)]] : []),
  ]);
});
function splitAt(r) {
  const n = topOf(r?.startContainer), k = [...ed.children].indexOf(n);
  if (k < 1) return toast(L('Выше этого места в главе нет текста'));
  if (timer) snap();
  const d = document.createElement('div');
  [...ed.children].slice(k).forEach(x => d.append(x));
  const f = find(S.cur);
  f.c.html = htmlOf(ed);
  const c = chap(L('Новая глава'), htmlOf(d));
  f.c.kids.length ? f.c.kids.unshift(c) : f.l.splice(f.i + 1, 0, c);
  S.cur = c.id;
  snap(); all(); $('ct').focus(); $('ct').select();
}
ed.addEventListener('click', e => { const s = e.target.closest('sup[data-id]'); if (s) $('t-' + s.dataset.id)?.focus() });
ed.addEventListener('input', sync);
$('ct').addEventListener('input', () => { const c = find(S.cur)?.c; if (!c) return; c.title = $('ct').value.replace(/\s*\n\s*/g, ' '); fit(); rowNow(); later() });
$('ct').addEventListener('keydown', e => { if (e.key === 'Enter') { e.preventDefault(); ed.focus() } });
document.querySelectorAll('[data-cmd]').forEach(b => { b.onmousedown = e => e.preventDefault(); b.onclick = () => fmt(b.dataset.cmd) });

/* ---------- перетаскивание глав ---------- */
const T = $('tree');
let D = null, moved = false;
const rowMenu = (id, x, y) => {
  const f = find(id), p = f.l[f.i - 1];
  menu(x, y, [
    [L('Добавить подглаву'), () => { S.cur = id; add(true) }],
    [L('Выше'), p && (() => move(id, p.id, 'before')), 'Alt+↑'],
    [L('Ниже'), f.l[f.i + 1] && (() => move(id, f.l[f.i + 1].id, 'after')), 'Alt+↓'],
    [L('Вложить в предыдущую'), p && (() => move(id, p.id, 'inside')), 'Alt+→'],
    [L('Вынести на уровень выше'), f.par && (() => move(id, f.par.id, 'after')), 'Alt+←'],
    [L('Объединить с предыдущей'), p && !p.kids.length && (() => join(id))],
    [L('Удалить'), () => del(id), 'Delete', 'hotm'],
  ]);
};
T.addEventListener('click', e => {
  const li = e.target.closest('li');
  if (!li || moved) return;
  const id = li.dataset.id;
  if (e.target.closest('.fold')) { if (S.shut[id]) delete S.shut[id]; else S.shut[id] = 1; keep(); return tree() }
  const dots = e.target.closest('.dots');
  if (dots) { const r = dots.getBoundingClientRect(); return rowMenu(id, r.left, r.bottom) }
  openC(id);
});
T.addEventListener('contextmenu', e => { const li = e.target.closest('li'); if (li) { e.preventDefault(); rowMenu(li.dataset.id, e.clientX, e.clientY) } });
T.addEventListener('keydown', e => {
  const li = e.target.closest('li');
  if (!li || e.target !== li) return;
  const id = li.dataset.id, f = find(id), k = e.key, p = f.l[f.i - 1], n = f.l[f.i + 1];
  if (k === 'Enter') openC(id);
  else if (k === 'Delete') del(id);
  else if (e.altKey && /^Arrow/.test(k)) {
    if (k === 'ArrowUp' && p) move(id, p.id, 'before');
    if (k === 'ArrowDown' && n) move(id, n.id, 'after');
    if (k === 'ArrowRight' && p) move(id, p.id, 'inside');
    if (k === 'ArrowLeft' && f.par) move(id, f.par.id, 'after');
  } else if (k === 'ArrowDown') li.nextElementSibling?.focus();
  else if (k === 'ArrowUp') li.previousElementSibling?.focus();
  else return;
  e.preventDefault();
  if (!T.contains(document.activeElement)) T.querySelector(`[data-id="${id}"]`)?.focus();
});
T.addEventListener('pointerdown', e => {
  moved = false;
  const li = e.target.closest('li');
  if (!li || e.button || e.target.closest('button') || e.pointerType === 'touch' && !e.target.closest('.grip')) return;
  D = { id: li.dataset.id, x: e.clientX, y: e.clientY };
});
const clr = () => T.querySelectorAll('li').forEach(l => l.classList.remove('before', 'after', 'inside'));
/** Куда в дереве показывает мышь: над строкой, под ней или внутрь. Место сразу подсвечивается. */
function aim(x, y, self) {
  clr();
  const li = document.elementFromPoint(x, y)?.closest?.('#tree li');
  if (!li || li.dataset.id === self) return;
  const r = li.getBoundingClientRect(), q = (y - r.top) / r.height;
  let to = li.dataset.id, pos = q < .28 ? 'before' : q > .72 ? 'after' : 'inside';
  const f = find(to).c;
  if (pos === 'after' && f.kids.length && !S.shut[f.id]) {
    to = f.kids[0].id; pos = 'before';
    T.querySelector(`[data-id="${to}"]`)?.classList.add('before');
  } else li.classList.add(pos);
  return { to, pos };
}
const end = ok => {
  if (!D) return;
  const d = D;
  D = null; d.g?.remove(); clr();
  T.querySelector('.drag')?.classList.remove('drag');
  document.body.style.cursor = '';
  if (ok && d.to) { if (timer) snap(); move(d.id, d.to, d.pos) }
};
addEventListener('pointermove', e => {
  if (!D) return;
  if (!D.g) {
    if (Math.hypot(e.clientX - D.x, e.clientY - D.y) < 6) return;
    moved = true;
    D.g = document.createElement('div'); D.g.id = 'ghost';
    D.g.textContent = find(D.id).c.title || L('Без названия');
    document.body.append(D.g);
    T.querySelector(`[data-id="${D.id}"]`)?.classList.add('drag');
    document.body.style.cursor = 'grabbing';
  }
  getSelection().removeAllRanges();
  D.g.style.left = e.clientX + 14 + 'px'; D.g.style.top = e.clientY + 10 + 'px';
  D.to = '';
  const pane = $('pC').getBoundingClientRect();
  if (e.clientY < pane.top + 40) $('pC').scrollTop -= 12;
  if (e.clientY > pane.bottom - 40) $('pC').scrollTop += 12;
  Object.assign(D, aim(e.clientX, e.clientY, D.id));
});
addEventListener('pointerup', () => end(true));
addEventListener('pointercancel', () => end(false));

/* ---------- высота окна сносок ---------- */
let nh = 190;
const setH = h => { nh = Math.max(80, Math.min(h, $('split').parentNode.clientHeight * .65)); $('notes').style.height = nh + 'px' };
$('split').onpointerdown = e => { const y = e.clientY, h = nh; $('split').setPointerCapture(e.pointerId); $('split').onpointermove = m => setH(h + y - m.clientY) };
$('split').onpointerup = $('split').onpointercancel = () => $('split').onpointermove = null;
$('split').onkeydown = e => { if (e.key === 'ArrowUp') setH(nh + 20); if (e.key === 'ArrowDown') setH(nh - 20) };

/* Ширина левой части. Пределы стоят и в style.css, чтобы запомненная ширина не съела маленькое окно. */
const setSide = w => {
  if (w) localStorage.sideWidth = Math.round(Math.max(260, Math.min(w, innerWidth / 2))); else localStorage.removeItem('sideWidth');
  const s = +localStorage.sideWidth;
  if (s) $('app').style.setProperty('--sw', s + 'px'); else $('app').style.removeProperty('--sw');
  fit();
};
const sideW = () => $('side').parentNode.offsetWidth;
$('side').onpointerdown = e => { const x = e.clientX, w = sideW(); $('side').setPointerCapture(e.pointerId); $('side').onpointermove = m => { if (m.clientX !== x || localStorage.sideWidth) setSide(w + m.clientX - x) } };
$('side').onpointerup = $('side').onpointercancel = () => $('side').onpointermove = null;
$('side').ondblclick = () => setSide(0);
$('side').onkeydown = e => { const d = { ArrowLeft: -20, ArrowRight: 20 }[e.key]; if (d) { e.preventDefault(); setSide(sideW() + d) } };
if (localStorage.sideWidth) $('app').style.setProperty('--sw', +localStorage.sideWidth + 'px');

/* ---------- файлы ---------- */
/** Показать книгу в окне и начать историю заново. */
function load(doc, info, draft) {
  X = doc.x; imgs = doc.imgs;
  B = { id: uid('b'), path: '', foreign: false, title0: doc.book.title, ...info };
  S = draft || { cur: '', shut: {}, cover: doc.cover, book: doc.book, ch: doc.ch, notes: doc.notes };
  if (!find(S.cur)) { const f = S.ch[0]; S.cur = (f && !f.html && f.kids[0] || f || {}).id || '' }
  clearTimeout(timer); timer = 0;
  hist = [{ s: copy(S), r: ++rev }]; hi = 0; saved = rev;
  all();
}
const docNow = () => ({ book: S.book, cover: S.cover, ch: S.ch, notes: S.notes, x: X, imgs });
/** Можно ли закрыть текущую книгу. */
async function leave() {
  if (timer) snap();
  if (!dirty()) return true;
  const r = await ask(L('Сохранить изменения?'), F('В книге «{0}» есть изменения, не записанные в файл.', S.book.title || L('Без названия')), L('Сохранить'), L('Не сохранять'), L('Отмена'));
  return r === 1 || r === 0 && await save();
}
/** Книга убирается из окна и из черновика, файл на диске остаётся как был. */
async function closeBook() {
  if (!await leave()) return;
  const t = S.book.title.trim();
  load(await fresh(), {});
  await saveBase(); await writeDraft();
  setTab('B');
  toast(t ? F('Книга «{0}» закрыта', t) : L('Книга закрыта'));
}
async function fresh() {
  const d = await inv('new_book');
  if (LANG === 'en') { d.book.lang = 'en'; d.ch.forEach(c => c.title = L(c.title)) }
  return d;
}
async function newBook() {
  if (!await leave()) return;
  load(await fresh(), {});
  await saveBase(); await writeDraft();
  setTab('B'); $('f-title').focus();
}
async function openBook(path) {
  if (!await leave()) return;
  path ||= await inv('pick_open');
  if (!path) return;
  if (/\.(docx|docm|rtf|doc)$/i.test(path) || /\.zip$/i.test(path) && await inv('zip_has_doc', { path })) return openDoc(path);
  let o;
  try { o = await inv('open_book', { path }) } catch (e) { return fail(L('Книга не открылась'), e) }
  // Архив не перезаписываем: книга из него сохраняется отдельным файлом fb2.
  const zip = /\.zip$/i.test(path);
  load(o.doc, { path: zip ? '' : path, foreign: !zip });
  setTab('C');
  await saveBase(); await writeDraft();
  if (o.warnings.length) await ask(L('Книга открыта с замечаниями'), o.warnings.map(w => '• ' + R(w)).join('\n'), L('Понятно'));
  else toast(L('Книга открыта') + (o.encoding === 'UTF-8' ? '' : F('. Кодировка была {0}, при сохранении станет UTF-8', o.encoding)));
}
/** Документ открывается как новая книга, сам файл docx или rtf не меняется. */
async function openDoc(path) {
  docPath = path; on = {};
  try { await preview() } catch (e) { docPath = ''; return fail(L('Документ не открылся'), e) }
  step(2);
  $('dImp').showModal(); $('replace').focus();
}
async function applyDoc() {
  let r;
  try { r = (await inv('open_doc', { path: docPath, on, full: true })).book } catch (e) { return fail(L('Документ не открылся'), e) }
  $('dImp').close();
  load(r.doc, {});
  saved = -1; status();
  setTab('B'); $('pB').scrollTop = 0;
  await saveBase(); await writeDraft();
  if (r.warnings.length) await ask(L('Документ открыт с замечаниями'), r.warnings.map(w => '• ' + R(w)).join('\n'), L('Понятно'));
  else {
    const k = S.book, got = [k.title && L('название'), names() && L('автор'), k.year && L('год'), k.ann && L('описание'), S.cover && L('обложка')].filter(Boolean);
    toast((got.length ? F('Слева заполнено: {0}. ', got.join(', ')) : '') + (k.title && names() ? L('Осталось выбрать жанр') : L('Впишите ') + [!k.title && L('название'), !names() && L('автора')].filter(Boolean).join(L(' и '))));
  }
}
let acts = [];
async function problems() {
  const c = [], to = k => () => { setTab('B'); $(k).focus() };
  if (!S.book.title.trim()) c.push([L('Нет названия книги'), to('f-title')]);
  if (!names()) c.push([L('Не указан автор'), to('a-first0')]);
  if (!S.cover) c.push([L('Нет обложки. Книга откроется и без неё'), to('drop')]);
  const twice = coverRaws();
  if (twice.length) c.push([L('Обложка стоит ещё и картинкой в тексте'), () => { twice.forEach(dropRaw); snap(); tree(); chapter(true); toast(L('Картинка убрана из текста, обложка осталась'), L('Вернуть'), () => go(-1)) }]);
  const T0 = (B.title0 || '').toLowerCase(), H0 = (X.head_title || '').toLowerCase();
  if (T0 && H0.includes(T0) && S.book.title.trim() && !H0.includes(S.book.title.trim().toLowerCase())) c.push([F('На первой странице книги осталось старое название: «{0}»', X.head_title), headTitle]);
  walk(x => {
    if (!x.html && !x.kids.length) c.push([F('Пустая глава: {0}', x.title || L('без названия')), () => { setTab('C'); openC(x.id); ed.focus() }]);
    noteIds(x).forEach(i => { if (!(S.notes[i] || '').trim()) c.push([F('У сноски {0} нет текста', nums[i]), () => { openC(x.id); $('t-' + i)?.focus() }]) });
  });
  for (const t of await inv('check_book', { doc: docNow() })) { const m = R(t); c.push([m[0].toUpperCase() + m.slice(1), null]) };
  return c;
}
function headTitle() {
  X.head = X.head.map(h => h.startsWith('<title') ? `<title>${names() ? `<p>${esc(names())}</p>` : ''}<p>${esc(S.book.title.trim())}${(h.match(/<fn id="\w+"\/>/g) || []).join('')}</p></title>` : h);
  X.head_title = B.title0 = S.book.title.trim();
  saved = -1; saveBase(); store();
  toast(L('Название на первой странице обновлено'));
}
async function report(saving) {
  if (timer) snap();
  acts = await problems();
  $('checks').innerHTML = acts.map((x, n) => `<div class="chk bad">${ic('warn')}<span>${esc(x[0])}</span>${x[1] ? `<button data-n="${n}">${L('Исправить')}</button>` : ''}</div>`).join('') || `<div class="chk">${ic('ok')}<span>${L('Замечаний нет, книга готова')}</span></div>`;
  $('dST').textContent = saving ? L('Проверка перед сохранением') : L('Проверка книги');
  $('doSave').hidden = !saving;
  return new Promise(done => {
    const d = $('dSave');
    let r = false;
    $('doSave').onclick = () => { r = true; d.close() };
    d.onclose = () => done(r);
    d.showModal();
    if (saving) $('doSave').focus();
  });
}
$('checks').onclick = e => { const n = e.target.dataset.n; if (n) { $('dSave').close(); acts[n][1]() } };
const fileName = () => {
  const a = S.book.authors[0] || {}, who = (a.last || a.nick || a.first || '').trim();
  return ([who, S.book.title.trim() || L('Книга')].filter(Boolean).join(' - ').replace(/[<>:"/\\|?*\x00-\x1f]/g, ' ').replace(/\s+/g, ' ').slice(0, 120).replace(/[. ]+$/, '') || L('Книга')) + '.fb2';
};
let busy = false;
async function save(as) {
  if (busy) return false;
  busy = true;
  try {
    if (timer) snap();
    let path = B.path, first = false;
    if (!path || as) {
      first = true;
      if (!await report(true)) return false;
      path = await inv('pick_save', { file: B.path ? B.path.split(/[\\/]/).pop() : fileName() });
      if (!path) return false;
      if (!/\.fb2$/i.test(path)) path += '.fb2';
    }
    if (timer) snap();
    const mark = hist[hi].r;
    await inv('save_book', { doc: docNow(), path, backup: B.foreign && path === B.path });
    saved = mark; B.path = path; B.foreign = false;
    saveBase(); writeDraft(); status();
    toast(first ? L('Книга сохранена: ') + path : L('Сохранено'));
    return true;
  } catch (e) {
    await fail(L('Книга не сохранилась'), e);
    return false;
  } finally { busy = false }
}

/* ---------- просмотр готовой книги ---------- */
/** Рисуем не то, что в редакторе, а сам будущий файл: его собирает та же функция, что и при сохранении. */
let vNotes = {}, vHeads = [];
async function view(doc, own) {
  let xml;
  // Картинки окно берёт у себя, гонять их туда и обратно незачем.
  const bare = Object.fromEntries(Object.entries(doc.imgs).map(([k, v]) => [k, { t: v.t, d: '' }]));
  try { xml = new DOMParser().parseFromString(await inv('view_book', { doc: { ...doc, imgs: bare } }), 'text/xml') } catch (e) { return fail(L('Книгу не удалось показать'), e) }
  if (xml.querySelector('parsererror')) return fail(L('Книгу не удалось показать'), L('В разметке книги есть ошибка'));
  const el = (t, c, ...k) => { const e = document.createElement(t); if (c) e.className = c; e.append(...k); return e };
  const kid = (e, n) => [...(e?.children || [])].filter(x => x.localName === n);
  const href = e => ([...e.attributes].find(a => a.localName === 'href')?.value || '').replace(/^#/, '');
  const txt = e => (e?.textContent || '').replace(/\s+/g, ' ').trim();
  /** Заголовок одной строкой, без номеров сносок. */
  const line1 = e => kid(e, 'p').map(p => { const c = p.cloneNode(true); [...c.getElementsByTagName('*')].forEach(x => x.localName === 'a' && x.getAttribute('type') === 'note' && x.remove()); return txt(c) }).filter(Boolean).reduce((s, x) => s ? s + (/[.!?…:]$/.test(s) ? ' ' : '. ') + x : x, '');
  const TAG = { p: 'p', v: 'p', 'text-author': 'p', subtitle: 'p', date: 'p', emphasis: 'em', strong: 'strong', strikethrough: 's', sub: 'sub', sup: 'sup', code: 'code', style: 'span', table: 'table', tr: 'tr', td: 'td', th: 'th' };
  const draw = n => {
    if (n.nodeType === 3 || n.nodeType === 4) return n.data;
    if (n.nodeType !== 1) return '';
    const t = n.localName;
    if (t === 'image') {
      const b = doc.imgs[href(n)], m = el('img');
      if (!b) return L('[картинки нет в файле]');
      m.src = `data:${b.t};base64,${b.d}`; m.alt = n.getAttribute('alt') || '';
      return m;
    }
    if (t === 'a') {
      const to = href(n), ref = n.getAttribute('type') === 'note', e = el(ref ? 'button' : 'span', ref ? 'ref' : 'in-link', ...[...n.childNodes].map(draw));
      e.dataset.to = to;
      return e;
    }
    const e = el(TAG[t] || 'div', 'v-' + t);
    // Переводы строк между блоками нужны файлу, а не странице.
    for (const k of n.childNodes) if (k.nodeType === 1 || TAG[t] || k.data?.trim()) e.append(draw(k));
    if (n.id) e.dataset.id = n.id;
    for (const a of ['colspan', 'rowspan']) if (n.getAttribute(a)) e.setAttribute(a, n.getAttribute(a));
    return e;
  };
  const vb = $('vb'), fix = f => { const b = el('button', 'fix', L('Править')); b.onclick = () => { $('dView').close(); f() }; return b };
  vNotes = {}; vHeads = [];
  const mark = (e, t, d) => vHeads.push({ e, t, d });
  const root = xml.documentElement, ti = kid(kid(root, 'description')[0], 'title-info')[0], out = [];

  const front = el('div', 'v-front'), cov = kid(ti, 'coverpage')[0]?.firstElementChild;
  if (cov) front.append(draw(cov));
  const who = kid(ti, 'author').map(a => ['first-name', 'middle-name', 'last-name'].map(k => txt(kid(a, k)[0])).filter(Boolean).join(' ') || txt(kid(a, 'nickname')[0])).filter(Boolean).join(', ');
  front.append(el('p', '', who), el('h1', '', txt(kid(ti, 'book-title')[0]) || L('Без названия')));
  const sq = kid(ti, 'sequence')[0], line = [sq && [sq.getAttribute('name'), sq.getAttribute('number')].filter(Boolean).join(', '), txt(kid(ti, 'date')[0])].filter(Boolean).join(' · ');
  if (line) front.append(el('p', '', line));
  const ann = kid(ti, 'annotation')[0];
  if (ann) { const a = draw(ann); a.className = 'v-ann'; front.append(a) }
  if (own) front.append(fix(() => setTab('B')));
  mark(front, L('Обложка и описание'), 0);
  out.push(front);

  /** Раздел файла и глава из дерева идут парой, чтобы из просмотра можно было попасть в правку. */
  const section = (s, c, d) => {
    const e = el('section', `v-ch d${d}`), sub = kid(s, 'section'), kids = c?.kids || [], t = kid(s, 'title')[0];
    if (s.id) e.dataset.id = s.id;
    if (c) e.dataset.ch = c.id;
    if (t) mark(e, line1(t), d);
    if (own && c) e.append(fix(() => {
      for (let p = find(c.id)?.par; p; p = find(p.id).par) delete S.shut[p.id];
      setTab('C'); openC(c.id);
      $('tree').querySelector('.on')?.scrollIntoView({ block: 'nearest' });
    }));
    let i = kids.length - sub.length;
    for (const x of s.children) {
      if (x.localName !== 'section') { e.append(draw(x)); continue }
      // Первым может идти раздел без главы: в нём лежит текст перед вложенными главами.
      if (c && i < 0) { for (const y of x.children) e.append(draw(y)) } else e.append(section(x, kids[i], d + 1));
      i++;
    }
    return e;
  };
  kid(root, 'body').forEach((b, n) => {
    const w = el('div');
    if (n && b.getAttribute('name') === 'notes') {
      w.className = 'v-ch';
      const h = el('section', 'v-ch d0');
      for (const x of b.children) {
        if (x.localName !== 'section') { h.append(draw(x)); continue }
        const body = el('div'), ps = kid(kid(x, 'title')[0], 'p');
        for (const y of x.children) if (y.localName !== 'title') body.append(draw(y));
        vNotes[x.id] = body;
        const r = el('div', 'v-note', el('span', '', ps.map(txt).join(' ')), body);
        r.dataset.id = x.id;
        h.append(r);
      }
      mark(h, line1(kid(b, 'title')[0]) || L('Примечания'), 0);
      w.append(h);
    } else {
      let i = 0;
      for (const x of b.children) w.append(x.localName === 'section' ? section(x, n ? null : doc.ch[i++], 0) : draw(x));
    }
    out.push(w);
  });
  vb.replaceChildren(...out);
  $('toc').innerHTML = vHeads.map((h, n) => `<button data-n="${n}" style="--d:${h.d}">${esc(h.t) || L('Без названия')}</button>`).join('');
  $('vn').hidden = true;
  $('dView').showModal();
  const at = own && doc.ch[0]?.id !== S.cur && find(S.cur)?.par !== doc.ch[0] && vb.querySelector(`[data-ch="${S.cur}"]`);
  $('vs').scrollTop = 0;
  if (at) at.scrollIntoView();
  $('vs').focus();
  here();
}
/** Подсветить в оглавлении то место, которое сейчас на экране. */
function here() {
  if (!vHeads.length) return;
  const y = $('vs').getBoundingClientRect().top + 90;
  let a = 0, b = vHeads.length - 1;
  while (a < b) { const m = (a + b + 1) >> 1; if (vHeads[m].e.getBoundingClientRect().top <= y) a = m; else b = m - 1 }
  const t = $('toc').children[a];
  if (t.className === 'on') return;
  $('toc').querySelector('.on')?.classList.remove('on');
  t.className = 'on';
  t.scrollIntoView({ block: 'nearest' });
}
$('vs').onscroll = () => { $('vn').hidden = true; here() };
$('toc').onclick = e => { const n = e.target.dataset.n; if (n) vHeads[n].e.scrollIntoView() };
$('dView').addEventListener('click', e => {
  const a = e.target.closest('#vb [data-to]'), v = $('vn');
  if (!a) { if (!v.contains(e.target)) v.hidden = true; return }
  const n = vNotes[a.dataset.to];
  if (!n || !a.classList.contains('ref')) return $('vb').querySelector(`[data-id="${CSS.escape(a.dataset.to)}"]`)?.scrollIntoView();
  v.replaceChildren(n.cloneNode(true)); v.hidden = false; v.scrollTop = 0;
  const r = a.getBoundingClientRect(), o = $('dView').getBoundingClientRect();
  v.style.left = Math.max(8, Math.min(r.left - o.left - 40, o.width - v.offsetWidth - 14)) + 'px';
  const under = r.bottom - o.top + 6;
  v.style.top = (under + v.offsetHeight < o.height - 8 ? under : Math.max(8, r.top - o.top - v.offsetHeight - 6)) + 'px';
});
// Большая книга не должна занимать память, когда просмотр закрыт.
$('dView').addEventListener('close', () => { $('vb').replaceChildren(); vHeads = []; vNotes = {} });

/* ---------- вид ---------- */
// Меняет только показ в редакторе и просмотре, в книгу не попадает.
const FONTS = { 'Georgia': 'Georgia,"Times New Roman",serif', 'Cambria': 'Cambria,Georgia,serif', 'Times New Roman': '"Times New Roman",Times,serif', 'Segoe UI': '"Segoe UI",system-ui,sans-serif', 'Verdana': 'Verdana,Geneva,sans-serif' };
const root = document.documentElement, clamp = (v, a, b) => Math.max(a, Math.min(v, b));
$('fonts').innerHTML = Object.entries(FONTS).map(([n, f]) => `<button data-font="${n}" style='font-family:${f}'>${n}</button>`).join('');
let fs = 18;
// Пока тему не выбрали, она такая же, как в Windows.
const dark = matchMedia('(prefers-color-scheme: dark)');
dark.onchange = () => look();
function look() {
  const th = localStorage.theme || '', f = FONTS[localStorage.font] ? localStorage.font : 'Georgia', lw = clamp(+localStorage.lineWidth || 36, 24, 60);
  fs = clamp(+localStorage.viewSize || 18, 13, 32);
  if (th) root.dataset.theme = th; else delete root.dataset.theme;
  root.style.setProperty('--font', FONTS[f]);
  root.style.setProperty('--fs', fs + 'px');
  root.style.setProperty('--lw', lw);
  document.querySelectorAll('[data-theme-set]').forEach(b => b.setAttribute('aria-pressed', b.dataset.themeSet === (th || (dark.matches ? 'dark' : 'light'))));
  document.querySelectorAll('[data-font]').forEach(b => b.setAttribute('aria-pressed', b.dataset.font === f));
  $('app').classList.toggle('plain', localStorage.topColor === 'off');
  $('topOn').checked = localStorage.topColor !== 'off';
  $('fs').textContent = fs; $('lw').value = lw;
  fit();
}
const setLook = (k, v) => { localStorage[k] = v; look() };
const size = d => setLook('viewSize', clamp(fs + d, 13, 32));
setLook('viewSize', localStorage.viewSize || 18);
$('fsm').onclick = () => size(-1);
$('fsp').onclick = () => size(1);
$('topOn').onchange = () => setLook('topColor', $('topOn').checked ? 'on' : 'off');
$('lw').oninput = () => setLook('lineWidth', $('lw').value);
$('fonts').onclick = e => { const f = e.target.dataset.font; if (f) setLook('font', f) };
document.querySelectorAll('[data-theme-set]').forEach(b => b.onclick = () => setLook('theme', b.dataset.themeSet));
const lookBtns = document.querySelectorAll('[data-look]');
/** Полоса справа, как в читалке. В просмотре она переезжает внутрь его окна, иначе осталась бы под ним. */
function lookPanel(b) {
  const p = $('pLook');
  p.hidden = !b;
  lookBtns.forEach(x => x.setAttribute('aria-expanded', x === b));
  if (b) { (b.closest('dialog')?.querySelector('.read') || document.querySelector('.body')).append(p); place = 'pLook' }
  fit();
}
lookBtns.forEach(b => b.onclick = () => lookPanel(b.getAttribute('aria-expanded') === 'true' ? null : b));
$('lookX').onclick = () => lookPanel();
$('dView').addEventListener('close', () => { if ($('dView').contains($('pLook'))) lookPanel() });

let full = false;
async function fullScreen(on = !full) {
  try { await window.__TAURI__.window.getCurrentWindow().setFullscreen(on) } catch (e) { return fail(L('Не получилось раскрыть на весь экран'), e) }
  full = on;
  $('full').setAttribute('aria-pressed', on);
  if (on) toast(L('Выйти из полного экрана: F11 или Esc'));
}
$('full').onclick = () => fullScreen();
const viewNow = () => { if (timer) snap(); return view(docNow(), true) };
$('view').onclick = viewNow;
/** Из окна с галочками: какой получится книга, если создать главы прямо сейчас. */
$('look').onclick = async () => {
  if (!docPath) return view({ ...docNow(), ch: chunks() });
  try { await view((await inv('open_doc', { path: docPath, on, full: true })).book.doc) } catch (e) { fail(L('Документ не открылся'), e) }
};
$('new').onclick = newBook;
$('open').onclick = () => openBook();
$('openAs').onclick = () => { const r = $('openAs').getBoundingClientRect(); menu(r.right - 240, r.bottom + 4, [[L('Открыть файл'), () => openBook(), 'Ctrl+O'], [L('Вставить книгу целиком'), pasteBook]]) };
$('close').onclick = closeBook;
$('save').onclick = () => save();
$('saveAs').onclick = () => { const r = $('saveAs').getBoundingClientRect(); menu(r.right - 240, r.bottom + 4, [[L('Сохранить'), () => save(), 'Ctrl+S'], [L('Сохранить как…'), () => save(true), 'Ctrl+Shift+S'], [L('Проверить книгу'), () => report(false)]]) };

/* ---------- язык ---------- */
// Надписи из index.html запоминаются один раз, пока окно ещё пустое.
const marks = [], RU = /[А-Яа-яЁё]/;
for (const w = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT); w.nextNode();) {
  const n = w.currentNode, s = n.data.trim();
  if (RU.test(s) && n.parentNode.tagName !== 'SCRIPT') marks.push([v => n.data = n.data.replace(n.data.trim(), () => v), s]);
}
for (const a of ['title', 'aria-label', 'placeholder', 'data-empty'])
  document.querySelectorAll(`[${a}]`).forEach(e => { const s = e.getAttribute(a); if (RU.test(s)) marks.push([v => e.setAttribute(a, v), s]) });
function words() {
  document.documentElement.lang = LANG;
  marks.forEach(([put, s]) => put(L(s)));
  genres(); eng();
  $('lang').textContent = LANG === 'en' ? 'Русский' : 'English';
  $('lang').title = LANG === 'en' ? 'Переключить на русский' : 'Switch to English';
  return inv('set_lang', { en: LANG === 'en' });
}
$('lang').onclick = async () => {
  if (timer) snap();
  localStorage.lang = LANG = LANG === 'en' ? 'ru' : 'en';
  words();
  // В нетронутой новой книге язык и название первой главы тоже меняются.
  const c = S.ch[0];
  if (!B.path && !dirty() && !S.book.title && !names() && !S.cover && S.ch.length === 1 && !c.html && !c.kids.length) { load(await fresh(), {}); return saveBase() }
  all(true);
};

/* ---------- справка ---------- */
// Какой раздел справки относится к месту, где сейчас пользователь: окно поверх программы, поле, текст или вкладка.
const TOPICS = { dImp: 'split', dView: 'view', dSave: 'save', dAsk: 'save', notes: 'notes', sheet: 'text', pB: 'book', pC: 'chapters', pLook: 'look' };
const placed = e => { const p = e.target.closest?.('#notes,#sheet,#pB,#pC,#pLook'); if (p) place = p.id; else if (place === 'pLook') place = '' };
addEventListener('focusin', placed);
addEventListener('pointerdown', placed, true);
const showHelp = () => {
  const d = [...document.querySelectorAll('dialog[open]')].pop();
  const p = place === 'pLook' && !$('pLook').hidden && (!d || d.contains($('pLook'))) ? 'pLook' : d ? d.id : place && !$(place).hidden ? place : $('pB').hidden ? 'pC' : 'pB';
  inv('open_help', { topic: TOPICS[p] }).catch(e => fail(L('Справка не открылась'), e));
};
$('help').onclick = showHelp;
document.querySelectorAll('[data-help]').forEach(b => b.onclick = showHelp);

/* ---------- общее ---------- */
document.querySelectorAll('[data-close]').forEach(b => b.onclick = () => b.closest('dialog').close());
$('undo').onclick = () => go(-1);
$('redo').onclick = () => go(1);
$('addC').onclick = () => add(false);
$('addS').onclick = () => add(true);
addEventListener('keydown', e => {
  // Esc закрывает по одному: меню, полосу «Вид», окно поверх книги, полный экран.
  if (e.key === 'Escape') {
    const over = !$('menu').hidden || pull;
    $('menu').hidden = true; end(false);
    const d = [...document.querySelectorAll('dialog[open]')].pop();
    if (over) return;
    if (!$('pLook').hidden && (!d || d.contains($('pLook')))) { e.preventDefault(); return lookPanel() }
    if (full && !d) { e.preventDefault(); fullScreen(false) }
    return;
  }
  if (e.key === 'F11') { e.preventDefault(); return e.repeat || fullScreen() }
  if (e.key === 'F1') { e.preventDefault(); return e.repeat || showHelp() }
  // Обновление страницы для программы бессмысленно.
  if (e.key === 'F5' || e.ctrlKey && e.code === 'KeyR') return e.preventDefault();
  if (!e.ctrlKey) return;
  const step = { Equal: 1, NumpadAdd: 1, Minus: -1, NumpadSubtract: -1 }[e.code];
  if (step) { e.preventDefault(); return size(step) }
  const k = e.code, own = { KeyS: 1, KeyO: 1, KeyN: 1, KeyP: 1, KeyW: 1 }[k];
  if (own) e.preventDefault();
  if (document.querySelector('dialog[open]')) return;
  if (k === 'KeyZ') { e.preventDefault(); go(e.shiftKey ? 1 : -1) }
  else if (k === 'KeyY') { e.preventDefault(); go(1) }
  else if (k === 'KeyF' && e.altKey) { e.preventDefault(); addNote() }
  else if (k === 'KeyS') save(e.shiftKey);
  else if (k === 'KeyO') openBook();
  else if (k === 'KeyN') newBook();
  else if (k === 'KeyW') closeBook();
  else if (k === 'KeyP') viewNow();
});
// Меню браузера нужно только в полях ввода, там в нём «Вставить».
addEventListener('contextmenu', e => { if (!e.target.closest('input,textarea')) e.preventDefault() });
addEventListener('resize', fit);
function all(stay) { book(); tree(); chapter(stay); btns(); status() }

(async () => {
  document.execCommand('defaultParagraphSeparator', false, 'p');
  setH(190); setTab('C');
  localStorage.lang = LANG;
  await words();
  const s = await inv('start');
  APP = s.name;
  let d, b;
  try { d = JSON.parse(s.draft); b = JSON.parse(s.base) } catch { }
  if (d && b && d.id === b.B.id && d.S?.ch) {
    load({ x: b.X, imgs: b.imgs, book: d.S.book }, b.B, d.S);
    if (d.dirty) { saved = -1; status(); toast(L('Открыт черновик с прошлого раза')) }
  } else {
    load(await fresh(), {});
    await saveBase();
    setTab('B');
  }
  window.__TAURI__.window.getCurrentWindow().onCloseRequested(async ev => {
    // Сначала Rust выходит из полного экрана и закрывает окно ещё раз, чтобы запомнился обычный размер.
    if (full) { full = false; return ev.preventDefault() }
    if (timer) snap();
    await Promise.race([writeDraft(), new Promise(r => setTimeout(r, 4000))]);
  });
  if (s.file) openBook(s.file);
})().catch(e => fail(L('Программа не запустилась'), e));
}
