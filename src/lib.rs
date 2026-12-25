use scraper::{ElementRef, Html, Selector};
use std::collections::{BTreeMap, HashSet};
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Link {
    pub path: Vec<String>,
    pub title: String,
    pub href: String,
}
pub fn parse(input: &str) -> Result<(Vec<Link>, usize), String> {
    let doc = Html::parse_document(input);
    let select = |s| Selector::parse(s).unwrap();
    if doc.select(&select("dl")).next().is_none() {
        return Err("Expected a Netscape bookmark HTML export".into());
    }
    let mut links = vec![];
    let mut skipped = 0;
    for a in doc.select(&select("dl a[href]")) {
        let href = a.attr("href").unwrap().trim();
        if href.chars().any(char::is_control)
            || !Url::parse(href)
                .is_ok_and(|u| matches!(u.scheme(), "http" | "https") && u.has_host())
        {
            skipped += 1;
            continue;
        }
        let mut path = vec![];
        for dl in a
            .ancestors()
            .filter_map(ElementRef::wrap)
            .filter(|e| e.value().name() == "dl")
        {
            if let Some(prev) = dl.prev_siblings().filter_map(ElementRef::wrap).next() {
                if prev.value().name() == "h3" {
                    path.push(prev.text().collect::<String>().trim().to_owned());
                }
            }
        }
        path.reverse();
        let title = a.text().collect::<String>();
        links.push(Link {
            path,
            title: if title.trim().is_empty() {
                href
            } else {
                title.trim()
            }
            .into(),
            href: href.into(),
        });
    }
    Ok((links, skipped))
}
#[derive(Default)]
struct Folder {
    children: BTreeMap<String, Folder>,
    links: Vec<Link>,
}
fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}
impl Folder {
    fn add(&mut self, link: Link) {
        let mut f = self;
        for name in &link.path {
            f = f.children.entry(name.clone()).or_default();
        }
        f.links.push(link)
    }
    fn write(&self, out: &mut String) {
        out.push_str("<DL><p>\n");
        for l in &self.links {
            out.push_str(&format!(
                "<DT><A HREF=\"{}\">{}</A>\n",
                esc(&l.href),
                esc(&l.title)
            ))
        }
        for (name, f) in &self.children {
            out.push_str(&format!("<DT><H3>{}</H3>\n", esc(name)));
            f.write(out)
        }
        out.push_str("</DL><p>\n")
    }
}
pub fn combine(current: Option<Vec<Link>>, input: Vec<Link>) -> (String, usize, usize) {
    let known: HashSet<_> = current.into_iter().flatten().map(|l| l.href).collect();
    let mut seen = HashSet::new();
    let mut tree = Folder::default();
    let mut existing = 0;
    for link in input {
        if known.contains(&link.href) {
            existing += 1;
            continue;
        }
        if seen.insert((link.path.clone(), link.href.clone())) {
            tree.add(link)
        }
    }
    let mut out=String::from("<!DOCTYPE NETSCAPE-Bookmark-file-1>\n<META HTTP-EQUIV=\"Content-Type\" CONTENT=\"text/html; charset=UTF-8\">\n<TITLE>Bookmarks</TITLE>\n<H1>Bookmarks</H1>\n");
    tree.write(&mut out);
    (out, seen.len(), existing)
}
#[cfg(test)]
mod tests {
    use super::*;
    const SAMPLE: &str = r#"<DL><p><DT><H3>Tools &amp; Docs</H3><DL><p><DT><H3>日本</H3><DL><p><DT><A HREF="https://example.org/?x=1&amp;y=2">A &lt; B</A><DT><A HREF="javascript:void(0)">skip</A></DL></DL></DL>"#;
    #[test]
    fn roundtrip() {
        let (links, n) = parse(SAMPLE).unwrap();
        assert_eq!(n, 1);
        assert_eq!(links[0].path, ["Tools & Docs", "日本"]);
        let (out, _, _) = combine(None, links);
        assert_eq!(parse(&out).unwrap(), (parse(SAMPLE).unwrap().0, 0))
    }
    #[test]
    fn moved() {
        let (a, _) = parse(SAMPLE).unwrap();
        let (b, _) = parse(&SAMPLE.replace("日本", "new")).unwrap();
        assert_eq!(combine(Some(a), b).1, 0)
    }
    #[test]
    fn distinct() {
        let (a, _) = parse(SAMPLE).unwrap();
        let (b, _) = parse(&SAMPLE.replace("x=1", "x=2")).unwrap();
        assert_eq!(combine(Some(a), b).1, 1)
    }
    #[test]
    fn merge() {
        let mut a = parse(SAMPLE).unwrap().0;
        a.extend(parse(SAMPLE).unwrap().0);
        a.extend(parse(&SAMPLE.replace("日本", "new")).unwrap().0);
        assert_eq!(combine(None, a).1, 2)
    }
    #[test]
    fn reject() {
        assert!(parse("<p>no</p>").is_err())
    }
}
use url::Url;
