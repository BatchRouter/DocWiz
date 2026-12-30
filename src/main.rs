mod catalog;
mod packages;

use catalog::{TASKS, TOOLS, Tool};
use pulldown_cmark::{CowStr, Event, HeadingLevel, Options, Parser, Tag, TagEnd, html};
use serde_json::{Value, json};
use std::collections::BTreeSet;
use std::error::Error;
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

const BASE: &str = "https://batchrouter.github.io/DocWiz/";
const ASSET_VERSION: &str = env!("CARGO_PKG_VERSION");
const SOURCE: &str = "https://github.com/BatchRouter/DocWiz";
const DESCRIPTION: &str = "Find files, monitor processes, check disk space, verify copies and archives, and connect an MCP client. Wiz guides for Windows, macOS and Linux.";
const PRIVACY_TITLE: &str = "Wiz website privacy and analytics | DocWiz";
const PRIVACY_DESCRIPTION: &str = "Learn which Wiz websites offer optional Google Analytics, what it measures and how to withdraw your consent.";

/// The footer lists the projects in DesignWiz's order. templates/projects.json
/// is a copy of its website/projects.json.
fn footer_projects() -> Result<String, serde_json::Error> {
    let projects: Vec<Value> = serde_json::from_str(include_str!("../templates/projects.json"))?;
    Ok(projects
        .iter()
        .filter(|project| project["live"] != false)
        .filter_map(|project| project["name"].as_str())
        .map(|name| {
            format!(r#"<li><a href="https://batchrouter.github.io/{name}/">{name}</a></li>"#)
        })
        .collect())
}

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
    let footer = footer_projects()?;
    let tasks = TASKS
        .iter()
        .map(|(slug, anchor, title)| {
            format!(
                r#"<li><a href="./{slug}/#{anchor}">{}</a></li>"#,
                escape(title)
            )
        })
        .collect::<String>();
    let cards = TOOLS.iter().map(card).collect::<String>();
    let home = fill(
        include_str!("../templates/home.html"),
        &[("tasks", &tasks), ("cards", &cards)],
    );
    output.write(
        "index.html",
        &page(
            "",
            None,
            "DocWiz | Wiz tools documentation",
            DESCRIPTION,
            &home,
            &footer,
        ),
    )?;

    let privacy = guide(include_str!("../guides/privacy.md"))?;
    let privacy_body = fill(
        include_str!("../templates/privacy.html"),
        &[("content", &privacy.html)],
    );
    output.write(
        "privacy/index.html",
        &page(
            "privacy/",
            None,
            PRIVACY_TITLE,
            PRIVACY_DESCRIPTION,
            &privacy_body,
            &footer,
        ),
    )?;

    let mut index = vec![json!({
        "tool": "DocWiz",
        "title": "Wiz website privacy and analytics",
        "url": "privacy/",
        "text": PRIVACY_DESCRIPTION,
    })];
    for heading in privacy.headings {
        index.push(json!({
            "tool": "DocWiz",
            "title": heading.title,
            "url": format!("privacy/#{}", heading.id),
            "text": heading.text,
        }));
    }
    let mut sitemap = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n",
    );
    writeln!(sitemap, "  <url><loc>{BASE}</loc></url>")?;
    writeln!(sitemap, "  <url><loc>{BASE}privacy/</loc></url>")?;
    for (slug, _, _) in TASKS {
        if !TOOLS.iter().any(|tool| tool.slug == *slug) {
            return Err(format!("Task links to unknown tool {slug}").into());
        }
    }
    for tool in TOOLS {
        let path = format!("guides/{}.md", tool.slug);
        let source = fs::read_to_string(path)?.replace("\r\n", "\n");
        let markdown = source
            .replace("{{online-installer}}", &packages::online_installer(tool))
            .replace("{{packages}}", &packages::released(tool));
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
        for (slug, anchor, _) in TASKS {
            if *slug == tool.slug && !ids.contains(anchor) {
                return Err(format!("Task links to unknown anchor {slug}/#{anchor}").into());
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
                ("status", &tool.status()),
                ("website_link", &website_link(tool)),
                ("tool_source", &tool.source()),
                ("side_tools", &nav),
                ("sections", &sections),
                ("content", &guide.html),
            ],
        );
        let title = format!("{} | {} | DocWiz", tool.name, tool.title);
        let route = format!("{}/", tool.slug);
        output.write(
            &format!("{route}index.html"),
            &page(&route, Some(tool), &title, tool.summary, &body, &footer),
        )?;
        index.push(json!({
            "tool": tool.name,
            "title": tool.title,
            "url": format!("{}/", tool.slug),
            "text": format!("{} {}", tool.summary, tool.command),
        }));
        for heading in guide.headings {
            let task = TASKS
                .iter()
                .find(|(slug, anchor, _)| *slug == tool.slug && *anchor == heading.id);
            let (title, text) = match task {
                Some((_, _, title)) => (*title, format!("{} {}", heading.title, heading.text)),
                None => (heading.title.as_str(), heading.text),
            };
            index.push(json!({
                "tool": tool.name,
                "title": title,
                "url": format!("{route}#{}", heading.id),
                "text": text,
            }));
        }
        writeln!(sitemap, "  <url><loc>{BASE}{}/</loc></url>", tool.slug)?;
    }
    sitemap.push_str("</urlset>\n");
    // Served at whatever address was asked for, so it cannot use relative
    // links, and it must not claim to be the canonical page of one.
    let missing = page(
        "404.html",
        None,
        "Page not found | DocWiz",
        "There is no page at this address in the Wiz manuals.",
        include_str!("../templates/404.html"),
        &footer,
    );
    output.write("404.html", &missing)?;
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

fn page(
    route: &str,
    tool: Option<&Tool>,
    title: &str,
    description: &str,
    body: &str,
    footer: &str,
) -> String {
    let root = match route {
        "" => "./",
        "404.html" => "/DocWiz/",
        _ => "../",
    };
    let canonical = format!("{BASE}{route}");
    let source = tool.map_or_else(|| SOURCE.to_owned(), Tool::source);
    let indexing = if route == "404.html" {
        r#"<meta name="robots" content="noindex">"#.to_owned()
    } else {
        format!(r#"<link rel="canonical" href="{canonical}">"#)
    };
    let schema = tool.map_or_else(
        || {
            if route.is_empty() {
                json!({"@context": "https://schema.org", "@type": "WebSite", "name": "DocWiz", "url": BASE, "description": description, "inLanguage": "en"})
            } else if route == "privacy/" {
                json!({"@context": "https://schema.org", "@type": "WebPage", "name": "Wiz website privacy and analytics", "url": canonical, "description": description, "inLanguage": "en", "isPartOf": {"@type": "WebSite", "name": "DocWiz", "url": BASE}})
            } else {
                Value::Null
            }
        },
        |tool| json!({
            "@context": "https://schema.org",
            "@type": "TechArticle",
            "headline": format!("{}: {}", tool.name, tool.title),
            "description": description,
            "url": canonical,
            "mainEntityOfPage": canonical,
            "inLanguage": "en",
            "isPartOf": {"@type": "WebSite", "name": "DocWiz", "url": BASE},
            "about": {"@type": match tool.slug {
                "corewiz" | "buildwiz" => "SoftwareSourceCode",
                "startwiz" | "docwiz" => "WebSite",
                _ => "SoftwareApplication"
            }, "name": tool.name, "url": tool.website()},
            "publisher": {"@type": "Organization", "name": "BatchRouter", "url": "https://batchrouter.com"}
        }),
    );
    let mut structured_data = String::new();
    if !schema.is_null() {
        structured_data.push_str("  ");
        structured_data.push_str(&json_ld(&schema));
    }
    if let Some(tool) = tool {
        // Match the visible "All tools / Product" trail, using public guide URLs offline too.
        let breadcrumb = json!({
            "@context": "https://schema.org",
            "@type": "BreadcrumbList",
            "itemListElement": [
                {"@type": "ListItem", "position": 1, "name": "All tools", "item": BASE},
                {"@type": "ListItem", "position": 2, "name": tool.name, "item": canonical}
            ]
        });
        structured_data.push_str("\n  ");
        structured_data.push_str(&json_ld(&breadcrumb));
    }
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
            ("indexing", &indexing),
            ("structured_data", &structured_data),
            (
                "image_alt",
                "DocWiz guides for Windows, macOS and Linux with a CopyWiz example that verifies a backup.",
            ),
            (
                "install_url",
                if tool.is_some() {
                    "#install"
                } else {
                    "$rootstorewiz/#install"
                },
            ),
            ("accent", tool.map_or("#82c9ff", |item| item.color)),
            ("source", &source),
            ("body", body),
            (
                "docs_current",
                if route.is_empty() { "page" } else { "true" },
            ),
            ("tools", footer),
            ("asset_version", ASSET_VERSION),
            (
                "header_search",
                if route.is_empty() {
                    ""
                } else {
                    concat!(
                        r#"        <button class="search-launch" type="button" data-search-open hidden>Search <kbd aria-hidden="true">/</kbd></button>"#,
                        "\n"
                    )
                },
            ),
            ("root", root),
        ],
    )
}

fn json_ld(value: &Value) -> String {
    let escaped = value.to_string().replace('<', "\\u003c");
    format!(r#"<script type="application/ld+json">{escaped}</script>"#)
}

fn card(tool: &Tool) -> String {
    format!(
        r#"<li><a class="tool-card" href="./{slug}/" style="--tool: {color}">{mark}<span class="card-text"><span class="card-name">{name}</span><span class="card-summary">{summary}</span><span class="card-detail">{command}</span></span><span class="card-arrow" aria-hidden="true">→</span></a></li>"#,
        slug = tool.slug,
        color = tool.color,
        mark = product_mark(tool, "./"),
        name = tool.name,
        summary = escape(tool.sentence()),
        command = tool.command,
    )
}

fn website_link(tool: &Tool) -> String {
    if tool.website() == tool.source() {
        return format!(
            r#"<a class="quiet-action" href="{}/releases/tag/{}">Release notes <span aria-hidden="true">↗</span></a>"#,
            tool.source(),
            tool.release
        );
    }
    format!(
        r#"<a class="quiet-action" href="{}">{} website <span aria-hidden="true">↗</span></a>"#,
        tool.website(),
        tool.name
    )
}

fn product_mark(tool: &Tool, root: &str) -> String {
    format!(
        r#"<img class="tool-mark" src="{root}assets/{}.svg?v={ASSET_VERSION}" width="48" height="48" alt="">"#,
        tool.slug
    )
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn guide_links_and_breadcrumbs_follow_the_visible_product() {
        for tool in TOOLS {
            let route = format!("{}/", tool.slug);
            let html = page(&route, Some(tool), tool.title, tool.summary, "", "");
            let url = format!("{BASE}{route}");
            assert!(html.contains(r##"class="wiz-action" href="#install""##));
            assert!(html.contains(&format!(r#"<link rel="canonical" href="{url}">"#)));
            let data: Vec<Value> = html
                .split(r#"<script type="application/ld+json">"#)
                .skip(1)
                .map(|part| serde_json::from_str(part.split_once("</script>").unwrap().0).unwrap())
                .collect();
            assert_eq!(data.len(), 2);
            assert_eq!(data[0]["mainEntityOfPage"], url);
            assert_eq!(data[0]["about"]["url"], tool.website());
            assert_eq!(data[1]["@type"], "BreadcrumbList");
            assert_eq!(data[1]["itemListElement"][0]["item"], BASE);
            assert_eq!(data[1]["itemListElement"][1]["item"], url);
            assert_eq!(data[1]["itemListElement"][1]["name"], tool.name);
            assert!(html.contains(r#"name="twitter:image:alt""#));
        }
    }

    #[test]
    fn release_feed_and_restore_sample_are_searchable_in_the_offline_guides() {
        for (markdown, anchor, term, url) in [
            (
                include_str!("../guides/startwiz.md"),
                "release-feed",
                "Atom",
                "https://batchrouter.github.io/StartWiz/releases.atom",
            ),
            (
                include_str!("../guides/zipwiz.md"),
                "extract-members",
                "Workshop-demo.zwz",
                "https://batchrouter.github.io/ZipWiz/restore-one-file/",
            ),
        ] {
            let guide = guide(markdown).unwrap();
            let section = guide.headings.iter().find(|h| h.id == anchor).unwrap();
            assert!(section.text.contains(term));
            assert!(guide.html.contains(&format!(r#"href="{url}""#)));
        }
    }

    #[test]
    fn missing_pages_have_no_privacy_schema_or_canonical() {
        let html = page("404.html", None, "Missing", "", "", "");
        assert!(html.contains(r#"name="robots" content="noindex""#));
        assert!(html.contains(r#"href="/DocWiz/storewiz/#install""#));
        assert!(!html.contains("application/ld+json"));
        assert!(!html.contains(r#"rel="canonical""#));
        let privacy = page("privacy/", None, PRIVACY_TITLE, PRIVACY_DESCRIPTION, "", "");
        assert!(privacy.contains(r#""@type":"WebPage""#));
        assert!(privacy.contains(r#"href="../storewiz/#install""#));
        assert!(page("", None, "", "", "", "").contains(r#"href="./storewiz/#install""#));
    }

    #[test]
    fn analytics_covers_the_projects_the_privacy_notice_names() {
        let notice = include_str!("../guides/privacy.md");
        let script = include_str!("../.github/analytics/wiz-analytics.js");
        for tool in TOOLS {
            assert_eq!(
                script.contains(&format!("\"{}\"", tool.name)),
                notice.contains(tool.name),
                "{}",
                tool.name
            );
        }
    }
}
