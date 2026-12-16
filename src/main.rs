use std::{
    env,
    error::Error,
    fs,
    io::{self, Read},
};

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().skip(1).collect();
    let width = args
        .iter()
        .find_map(|arg| arg.strip_prefix("--width=")?.parse::<usize>().ok())
        .unwrap_or(80);
    let svg_path = args.iter().find_map(|arg| arg.strip_prefix("--svg="));
    let target = args.iter().find(|arg| !arg.starts_with("--"));
    let document = if let Some(target) = target {
        if is_http_url(target) {
            let html = fetch_html(target)?;
            let mut document = leanview::parse(&html);
            let links = leanview::stylesheet_urls(&document);
            for href in links.into_iter().take(16) {
                let url = resolve_url(target, &href);
                if let Ok(css) = fetch_stylesheet(&url) {
                    if let leanview::Node::Element { children, .. } = &mut document {
                        children.push(leanview::Node::Element {
                            name: "style".into(),
                            attrs: Vec::new(),
                            children: vec![leanview::Node::Text(css)],
                        });
                    }
                }
            }
            document
        } else {
            leanview::parse(&fs::read_to_string(target)?)
        }
    } else {
        let mut html = String::new();
        io::stdin().read_to_string(&mut html)?;
        leanview::parse(&html)
    };
    if let Some(path) = svg_path {
        fs::write(path, leanview::render_svg(&document, width))?;
    } else {
        println!("{}", leanview::render_text(&document, width));
    }
    Ok(())
}

fn is_http_url(value: &str) -> bool {
    value.starts_with("https://") || value.starts_with("http://")
}

fn fetch_html(url: &str) -> Result<String, Box<dyn Error>> {
    fetch_text_resource(url)
}

fn fetch_stylesheet(url: &str) -> Result<String, Box<dyn Error>> {
    let text = fetch_text_resource(url)?;
    Ok(text.chars().take(512_000).collect())
}

fn fetch_text_resource(url: &str) -> Result<String, Box<dyn Error>> {
    let mut response = ureq::get(url)
        .header(
            "User-Agent",
            "Leanview/0.1 (experimental Rust browser engine)",
        )
        .header("Accept", "text/html,application/xhtml+xml;q=0.9,*/*;q=0.1")
        .header("Accept-Language", "en-US,en;q=0.8")
        .call()?;
    let content_type = response
        .headers()
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    if !content_type.is_empty()
        && !content_type.contains("html")
        && !content_type.starts_with("text/")
    {
        return Err(format!("unsupported document content type: {content_type}").into());
    }
    Ok(response.body_mut().read_to_string()?)
}

fn resolve_url(base: &str, reference: &str) -> String {
    if reference.starts_with("https://") || reference.starts_with("http://") {
        return reference.to_owned();
    }
    let Some((scheme, rest)) = base.split_once("://") else {
        return reference.to_owned();
    };
    let authority_end = rest.find('/').unwrap_or(rest.len());
    let origin = format!("{scheme}://{}", &rest[..authority_end]);
    if reference.starts_with("//") {
        return format!("{scheme}:{reference}");
    }
    let path = if authority_end == rest.len() {
        "/"
    } else {
        &rest[authority_end..]
    };
    if reference.starts_with('/') {
        return format!("{origin}{reference}");
    }
    if reference.starts_with('#') {
        return format!("{}{reference}", base.split('#').next().unwrap_or(base));
    }
    let clean_path = path.split(['?', '#']).next().unwrap_or(path);
    let directory = clean_path
        .rsplit_once('/')
        .map(|(dir, _)| dir)
        .unwrap_or("");
    let combined = if reference.starts_with('?') {
        format!("{clean_path}{reference}")
    } else {
        format!("{directory}/{reference}")
    };
    let mut segments = Vec::new();
    for segment in combined.split('/') {
        match segment {
            "" | "." => {}
            ".." => {
                segments.pop();
            }
            other => segments.push(other),
        }
    }
    format!("{origin}/{}", segments.join("/"))
}

#[cfg(test)]
mod tests {
    use super::resolve_url;

    #[test]
    fn resolves_common_stylesheet_url_forms() {
        let base = "https://example.test/docs/page.html";
        assert_eq!(
            resolve_url(base, "site.css"),
            "https://example.test/docs/site.css"
        );
        assert_eq!(
            resolve_url(base, "/assets/site.css"),
            "https://example.test/assets/site.css"
        );
        assert_eq!(
            resolve_url(base, "../shared/site.css"),
            "https://example.test/shared/site.css"
        );
        assert_eq!(
            resolve_url(base, "//cdn.example.test/site.css"),
            "https://cdn.example.test/site.css"
        );
    }
}

