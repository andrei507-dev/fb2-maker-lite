//! Небольшой терпимый к ошибкам разбор XML и обратная запись.
//! Чужие fb2 нередко повреждены, поэтому разбор не останавливается на ошибке,
//! а исправляет её и запоминает предупреждение.

#[derive(Clone, Debug, PartialEq)]
pub enum Node {
    El(Elem),
    Text(String),
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Elem {
    pub name: String,
    pub attrs: Vec<(String, String)>,
    pub kids: Vec<Node>,
}

impl Elem {
    pub fn new(name: &str) -> Self {
        Elem { name: name.into(), ..Default::default() }
    }
    pub fn with_text(name: &str, text: &str) -> Self {
        Elem::new(name).text_kid(text)
    }
    pub fn attr(mut self, k: &str, v: &str) -> Self {
        self.set(k, v);
        self
    }
    pub fn text_kid(mut self, t: &str) -> Self {
        if !t.is_empty() {
            self.kids.push(Node::Text(t.into()));
        }
        self
    }
    pub fn kid(mut self, e: Elem) -> Self {
        self.kids.push(Node::El(e));
        self
    }
    pub fn get(&self, k: &str) -> Option<&str> {
        self.attrs.iter().find(|a| a.0 == k).map(|a| a.1.as_str())
    }
    pub fn set(&mut self, k: &str, v: &str) {
        match self.attrs.iter_mut().find(|a| a.0 == k) {
            Some(a) => a.1 = v.into(),
            None => self.attrs.push((k.into(), v.into())),
        }
    }
    pub fn els(&self) -> impl Iterator<Item = &Elem> {
        self.kids.iter().filter_map(|n| match n {
            Node::El(e) => Some(e),
            _ => None,
        })
    }
    pub fn child(&self, name: &str) -> Option<&Elem> {
        self.els().find(|e| e.name == name)
    }
    pub fn child_mut(&mut self, name: &str) -> Option<&mut Elem> {
        self.kids.iter_mut().find_map(|n| match n {
            Node::El(e) if e.name == name => Some(e),
            _ => None,
        })
    }
    /// Весь текст внутри, пробелы схлопнуты.
    pub fn text(&self) -> String {
        let mut s = String::new();
        self.collect(&mut s);
        squash(&s).trim_matches(' ').to_string()
    }
    fn collect(&self, out: &mut String) {
        for k in &self.kids {
            match k {
                Node::Text(t) => out.push_str(t),
                Node::El(e) => e.collect(out),
            }
        }
    }
    pub fn walk<'a>(&'a self, f: &mut dyn FnMut(&'a Elem)) {
        f(self);
        for e in self.els() {
            e.walk(f);
        }
    }
    pub fn walk_mut(&mut self, f: &mut dyn FnMut(&mut Elem)) {
        f(self);
        for k in &mut self.kids {
            if let Node::El(e) = k {
                e.walk_mut(f);
            }
        }
    }
    pub fn write(&self, out: &mut String) {
        out.push('<');
        out.push_str(&self.name);
        for (k, v) in &self.attrs {
            out.push(' ');
            out.push_str(k);
            out.push_str("=\"");
            esc(v, true, out);
            out.push('"');
        }
        if self.kids.is_empty() {
            out.push_str("/>");
            return;
        }
        out.push('>');
        for k in &self.kids {
            match k {
                Node::Text(t) => esc(t, false, out),
                Node::El(e) => e.write(out),
            }
        }
        out.push_str("</");
        out.push_str(&self.name);
        out.push('>');
    }
    pub fn to_xml(&self) -> String {
        let mut s = String::new();
        self.write(&mut s);
        s
    }
}

/// Схлопывает обычные пробелы и переводы строк, неразрывный пробел не трогает.
pub fn squash(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut sp = false;
    for c in s.chars() {
        if matches!(c, ' ' | '\t' | '\r' | '\n') {
            if !sp {
                out.push(' ');
            }
            sp = true;
        } else {
            sp = false;
            out.push(c);
        }
    }
    out
}

/// Символы, запрещённые в XML 1.0, выбрасываются: из PDF и Word они приходят регулярно.
pub fn legal(c: char) -> bool {
    !matches!(c, '\0'..='\u{8}' | '\u{b}' | '\u{c}' | '\u{e}'..='\u{1f}' | '\u{fffe}' | '\u{ffff}')
}

pub fn esc(s: &str, attr: bool, out: &mut String) {
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' if attr => out.push_str("&quot;"),
            '\n' | '\t' if attr => out.push(' '),
            c if legal(c) => out.push(c),
            _ => {}
        }
    }
}

fn unescape(s: &str) -> String {
    if !s.contains('&') {
        return s.to_string();
    }
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(p) = rest.find('&') {
        out.push_str(&rest[..p]);
        rest = &rest[p..];
        let end = rest.bytes().take(12).position(|b| b == b';');
        let ch = end.and_then(|e| {
            let n = &rest[1..e];
            if let Some(num) = n.strip_prefix('#') {
                let v = match num.strip_prefix(['x', 'X']) {
                    Some(h) => u32::from_str_radix(h, 16).ok(),
                    None => num.parse().ok(),
                };
                return v.and_then(char::from_u32);
            }
            Some(match n {
                "amp" => '&',
                "lt" => '<',
                "gt" => '>',
                "quot" => '"',
                "apos" => '\'',
                "nbsp" => '\u{a0}',
                "shy" => '\u{ad}',
                "mdash" => '—',
                "ndash" => '–',
                "laquo" => '«',
                "raquo" => '»',
                "hellip" => '…',
                "ldquo" => '“',
                "rdquo" => '”',
                "bdquo" => '„',
                "lsquo" => '‘',
                "rsquo" => '’',
                "copy" => '©',
                "deg" => '°',
                _ => return None,
            })
        });
        match (ch, end) {
            (Some(c), Some(e)) => {
                out.push(c);
                rest = &rest[e + 1..];
            }
            _ => {
                out.push('&');
                rest = &rest[1..];
            }
        }
    }
    out.push_str(rest);
    out
}

pub struct Parsed {
    pub root: Elem,
    pub warnings: Vec<String>,
}

fn local(n: &str) -> &str {
    n.rsplit(':').next().unwrap_or(n)
}

/// Имена элементов остаются без префикса, ссылка xlink с любым префиксом становится `l:href`.
fn attr_name(k: &str) -> Option<String> {
    if k == "xmlns" || k.starts_with("xmlns:") {
        return None;
    }
    if k.starts_with("xml:") {
        return Some(k.into());
    }
    if k.contains(':') {
        return Some(format!("l:{}", local(k)));
    }
    Some(if k == "href" { "l:href".into() } else { k.into() })
}

fn parse_tag(s: &str) -> (String, Vec<(String, String)>) {
    let s = s.trim();
    let ne = s.find(|c: char| c.is_whitespace()).unwrap_or(s.len());
    let name = local(&s[..ne]).to_string();
    let mut attrs: Vec<(String, String)> = vec![];
    let mut r = s[ne..].trim_start();
    while let Some(eq) = r.find('=') {
        let key = r[..eq].trim().rsplit(char::is_whitespace).next().unwrap_or("").to_string();
        r = r[eq + 1..].trim_start();
        let (val, next) = match r.chars().next() {
            Some(q @ ('"' | '\'')) => match r[1..].find(q) {
                Some(e) => (&r[1..1 + e], &r[e + 2..]),
                None => (&r[1..], ""),
            },
            _ => {
                let e = r.find(char::is_whitespace).unwrap_or(r.len());
                (&r[..e], &r[e..])
            }
        };
        if let Some(k) = attr_name(&key).filter(|k| !k.is_empty()) {
            if !attrs.iter().any(|a| a.0 == k) {
                attrs.push((k, unescape(val)));
            }
        }
        r = next.trim_start();
    }
    (name, attrs)
}

/// Конец тега с учётом кавычек в атрибутах.
fn tag_end(s: &str) -> Option<usize> {
    let mut q = 0u8;
    for (i, b) in s.bytes().enumerate() {
        match b {
            b'"' | b'\'' if q == 0 => q = b,
            b if b == q => q = 0,
            b'>' if q == 0 => return Some(i),
            _ => {}
        }
    }
    s.find('>')
}

pub fn parse(src: &str) -> Parsed {
    let mut warnings: Vec<String> = vec![];
    let mut stack = vec![Elem::new("#root")];
    let mut i = 0;
    let line = |i: usize| src[..i].bytes().filter(|b| *b == b'\n').count() + 1;
    let mut warn = |w: String| {
        if warnings.len() < 20 {
            warnings.push(w)
        }
    };
    fn text(stack: &mut [Elem], t: String) {
        if t.is_empty() {
            return;
        }
        let top = stack.last_mut().unwrap();
        if let Some(Node::Text(p)) = top.kids.last_mut() {
            p.push_str(&t);
        } else {
            top.kids.push(Node::Text(t));
        }
    }
    fn close(stack: &mut Vec<Elem>) {
        let e = stack.pop().unwrap();
        stack.last_mut().unwrap().kids.push(Node::El(e));
    }
    while i < src.len() {
        let r = &src[i..];
        let Some(p) = r.find('<') else {
            text(&mut stack, unescape(r));
            break;
        };
        if p > 0 {
            text(&mut stack, unescape(&r[..p]));
            i += p;
            continue;
        }
        if r.starts_with("<!--") {
            i += r.find("-->").map_or(r.len(), |e| e + 3);
        } else if r.starts_with("<![CDATA[") {
            let e = r.find("]]>").unwrap_or(r.len());
            text(&mut stack, r[9..e.max(9)].to_string());
            i += (e + 3).min(r.len());
        } else if r.starts_with("<?") {
            i += r.find("?>").map_or(r.len(), |e| e + 2);
        } else if r.starts_with("<!") {
            i += r.find('>').map_or(r.len(), |e| e + 1);
        } else if let Some(c) = r[1..].chars().next().filter(|c| *c == '/' || c.is_alphabetic() || *c == '_') {
            let Some(e) = tag_end(r) else {
                warn(format!("строка {}: незакрытый тег", line(i)));
                text(&mut stack, r.to_string());
                break;
            };
            if c == '/' {
                let name = local(r[2..e].trim()).to_string();
                match stack.iter().skip(1).rposition(|x| x.name == name) {
                    Some(at) => {
                        let at = at + 1;
                        if at + 1 != stack.len() {
                            warn(format!("строка {}: теги закрыты не по порядку ({name})", line(i)));
                        }
                        while stack.len() > at {
                            close(&mut stack);
                        }
                    }
                    None => warn(format!("строка {}: лишний закрывающий тег {name}", line(i))),
                }
            } else {
                let body = &r[1..e];
                let (body, empty) = match body.strip_suffix('/') {
                    Some(b) => (b, true),
                    None => (body, false),
                };
                let (name, attrs) = parse_tag(body);
                stack.push(Elem { name, attrs, kids: vec![] });
                if empty {
                    close(&mut stack);
                }
            }
            i += e + 1;
        } else {
            text(&mut stack, "<".into());
            i += 1;
        }
    }
    if stack.len() > 1 {
        warn("файл обрывается: не все теги закрыты".into());
        while stack.len() > 1 {
            close(&mut stack);
        }
    }
    Parsed { root: stack.pop().unwrap(), warnings }
}

/// Разбор фрагмента, который программа записала сама.
pub fn fragment(src: &str) -> Vec<Node> {
    parse(src).root.kids
}
