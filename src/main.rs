mod catalog;
mod packages;

use catalog::{TOOLS, Tool};
use pulldown_cmark::{CowStr, Event, HeadingLevel, Options, Parser, Tag, TagEnd, html};
use serde_json::json;
use std::collections::BTreeSet;
use std::error::Error;
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

const BASE: &str = "https://batchrouter.github.io/DocWiz/";
const SOURCE: &str = "https://github.com/BatchRouter/DocWiz";
const DESCRIPTION: &str = "Install and use the Wiz file tools. Find command references, tutorials, troubleshooting and local MCP setup for Windows, macOS and Linux.";

fn main() -> Result<(), Box<dyn Error>> {
    let check = match std::env::args().skip(1).collect::<Vec<_>>().as_slice() {
        [] => false,
        [option] if option == "--check" => true,
        _ => return Err("Usage: docwiz [--check]".into()),
    };
    let mut output = Output {
        check,
        stale: Vec::new(),
    };
    let footer = TOOLS
        .iter()
        .map(|tool| {
            format!(
                r#"<li><a href="$root{}/">{}</a></li>"#,
                tool.slug, tool.name
            )
        })
        .collect::<String>();
    let cards = TOOLS.iter().map(card).collect::<String>();
    let home = include_str!("../templates/home.html").replace("$cards", &cards);
    output.write(
        "index.html",
        &page(
            None,
            "DocWiz | Wiz tools documentation",
            DESCRIPTION,
            &home,
            &footer,
        ),
    )?;

    let mut index = Vec::new();
    let mut sitemap = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n",
    );
    writeln!(sitemap, "  <url><loc>{BASE}</loc></url>")?;
    for tool in TOOLS {
        let path = format!("guides/{}.md", tool.slug);
        let source = fs::read_to_string(path)?.replace("\r\n", "\n");
        let markdown = source.replace("{{packages}}", &packages::released(tool));
        let guide = guide(&markdown)?;
        let ids = guide
            .headings
            .iter()
            .map(|heading| heading.id.as_str())
            .collect::<BTreeSet<_>>();
        for required in [
            "install",
            "quick-start",
            "recipes",
            "reference",
            "troubleshooting",
        ] {
            if !ids.contains(required) {
                return Err(format!("{} is missing #{required}", tool.name).into());
            }
        }
        let sections = guide
            .headings
            .iter()
            .filter(|heading| heading.level == HeadingLevel::H2)
            .map(|heading| {
                format!(
                    r##"<li><a href="#{}">{}</a></li>"##,
                    heading.id,
                    escape(&heading.title),
                )
            })
            .collect::<String>();
        let nav = TOOLS
            .iter()
            .map(|item| tool_link(item, tool.slug))
            .collect::<String>();
        let body = fill(
            include_str!("../templates/tool.html"),
            &[
                ("name", tool.name),
                ("mark", &product_mark(tool, "../")),
                ("heading", &escape(tool.title)),
                ("summary", &escape(tool.summary)),
                ("status", tool.release),
                ("website", &tool.website()),
                ("side_tools", &nav),
                ("sections", &sections),
                ("content", &guide.html),
            ],
        );
        let title = format!("{} | {} | DocWiz", tool.name, tool.title);
        output.write(
            &format!("{}/index.html", tool.slug),
            &page(Some(tool), &title, tool.summary, &body, &footer),
        )?;
        index.push(json!({
            "tool": tool.name,
            "title": tool.title,
            "url": format!("{}/", tool.slug),
            "text": format!("{} {}", tool.summary, tool.command),
        }));
        for heading in guide.headings {
            index.push(json!({
                "tool": tool.name,
                "title": heading.title,
                "url": format!("{}/#{}", tool.slug, heading.id),
                "text": heading.text,
            }));
        }
        writeln!(sitemap, "  <url><loc>{BASE}{}/</loc></url>", tool.slug)?;
    }
    sitemap.push_str("</urlset>\n");
    output.write("sitemap.xml", &sitemap)?;
    output.write("robots.txt", &format!("Sitemap: {BASE}sitemap.xml\n"))?;
    output.write(
        "assets/search-index.js",
        &format!(
            "globalThis.docWizSearchIndex = {};\n",
            serde_json::to_string(&index)?
        ),
    )?;
    output.finish()
}

struct Output {
    check: bool,
    stale: Vec<String>,
}

impl Output {
    fn write(&mut self, relative: &str, content: &str) -> std::io::Result<()> {
        let path = Path::new("site").join(relative);
        if self.check {
            if fs::read_to_string(&path).map_or(true, |current| current != content) {
                self.stale.push(relative.to_owned());
            }
        } else {
            fs::create_dir_all(path.parent().expect("site output has a parent"))?;
            fs::write(path, content)?;
        }
        Ok(())
    }

    fn finish(self) -> Result<(), Box<dyn Error>> {
        if self.stale.is_empty() {
            Ok(())
        } else {
            Err(format!(
                "Regenerate site/ with cargo run --locked. Stale or missing: {}",
                self.stale.join(", ")
            )
            .into())
        }
    }
}

struct Heading {
    level: HeadingLevel,
    id: String,
    title: String,
    text: String,
}

struct Guide {
    html: String,
    headings: Vec<Heading>,
}

fn guide(markdown: &str) -> Result<Guide, Box<dyn Error>> {
    let options = Options::ENABLE_HEADING_ATTRIBUTES | Options::ENABLE_TABLES;
    let mut html = String::new();
    let mut headings: Vec<Heading> = Vec::new();
    let mut events = Vec::new();
    let mut ids = BTreeSet::new();
    let mut reading_heading = false;
    for event in Parser::new_ext(markdown, options) {
        match &event {
            Event::Start(Tag::Heading { level, id, .. }) => {
                let id = id
                    .as_ref()
                    .ok_or("Every guide heading needs an explicit {#id}")?;
                if !ids.insert(id.to_string())
                    || !id.chars().all(|character| {
                        character.is_ascii_lowercase()
                            || character.is_ascii_digit()
                            || character == '-'
                    })
                {
                    return Err(format!("Invalid or duplicate heading id: {id}").into());
                }
                headings.push(Heading {
                    level: *level,
                    id: id.to_string(),
                    title: String::new(),
                    text: String::new(),
                });
                reading_heading = true;
            }
            Event::End(TagEnd::Heading(_)) => {
                let heading = headings.last_mut().expect("heading is open");
                heading.title = collapse_whitespace(&heading.title);
                events.push(Event::Html(CowStr::from(format!(
                    r##" <a class="permalink" href="#{}" aria-label="Link to {}">#</a>"##,
                    heading.id,
                    escape(&heading.title)
                ))));
                reading_heading = false;
            }
            Event::Text(text) | Event::Code(text) => {
                if let Some(heading) = headings.last_mut() {
                    let target = if reading_heading {
                        &mut heading.title
                    } else {
                        &mut heading.text
                    };
                    target.push_str(text);
                    if !reading_heading {
                        target.push(' ');
                    }
                }
            }
            _ => {}
        }
        events.push(event);
    }
    for heading in &mut headings {
        heading.text = collapse_whitespace(&heading.text);
    }
    html::push_html(&mut html, events.into_iter());
    Ok(Guide { html, headings })
}

fn collapse_whitespace(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn page(tool: Option<&Tool>, title: &str, description: &str, body: &str, footer: &str) -> String {
    let root = if tool.is_some() { "../" } else { "./" };
    let canonical = tool.map_or_else(|| BASE.to_owned(), |tool| format!("{BASE}{}/", tool.slug));
    let source = tool.map_or_else(|| SOURCE.to_owned(), Tool::source);
    let schema = tool.map_or_else(
        || json!({"@context": "https://schema.org", "@type": "WebSite", "name": "DocWiz", "url": BASE, "description": description}),
        |tool| json!({
            "@context": "https://schema.org",
            "@type": "TechArticle",
            "headline": format!("{}: {}", tool.name, tool.title),
            "description": description,
            "url": canonical,
            "isPartOf": {"@type": "WebSite", "name": "DocWiz", "url": BASE},
            "about": {"@type": "SoftwareApplication", "name": tool.name},
            "publisher": {"@type": "Organization", "name": "BatchRouter", "url": "https://batchrouter.com"}
        }),
    );
    let schema = schema.to_string().replace('<', "\\u003c");
    fill(
        include_str!("../templates/page.html"),
        &[
            ("title", &escape(title)),
            ("description", &escape(description)),
            ("canonical", &canonical),
            (
                "og_type",
                if tool.is_some() { "article" } else { "website" },
            ),
            ("schema", &schema),
            ("accent", tool.map_or("#82c9ff", |item| item.color)),
            ("source", &source),
            ("body", body),
            ("tools", footer),
            ("root", root),
        ],
    )
}

fn card(tool: &Tool) -> String {
    format!(
        r#"<a class="tool-card" href="./{slug}/" style="--tool: {color}"><div class="card-top"><span class="product-mark" aria-hidden="true">{mark}</span><span class="card-arrow" aria-hidden="true">↗</span></div><h3>{name}</h3><p>{summary}</p><div class="card-detail"><code>{command}</code></div></a>"#,
        slug = tool.slug,
        color = tool.color,
        mark = product_mark(tool, "./"),
        name = tool.name,
        summary = escape(tool.title),
        command = tool.command,
    )
}

fn product_mark(tool: &Tool, root: &str) -> String {
    match tool.slug {
        "grepwiz" | "hashwiz" | "watchwiz" | "benchwiz" | "diskwiz" | "apiwiz" => {
            format!(
                r#"<img src="{root}assets/{}.svg" width="28" height="28" alt="">"#,
                tool.slug
            )
        }
        _ => tool.mark.to_owned(),
    }
}

fn tool_link(tool: &Tool, current: &str) -> String {
    let active = if current == tool.slug {
        r#" aria-current="page""#
    } else {
        ""
    };
    format!(
        r#"<li style="--tool: {}"><a href="../{}/"{}><span class="tool-dot" aria-hidden="true"></span>{}</a></li>"#,
        tool.color, tool.slug, active, tool.name
    )
}

fn fill(template: &str, fields: &[(&str, &str)]) -> String {
    fields
        .iter()
        .fold(template.to_owned(), |result, (name, value)| {
            result.replace(&format!("{}{}", '$', name), value)
        })
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}
