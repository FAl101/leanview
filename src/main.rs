mod desktop;

use boa_engine::{
    Context, JsString, Source, object::ObjectInitializer, property::Attribute, vm::RuntimeLimits,
};
use std::{
    env,
    error::Error,
    fs,
    io::{self, Read},
    sync::OnceLock,
    time::{Duration, Instant},
};

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().skip(1).collect();
    let width = args
        .iter()
        .find_map(|arg| arg.strip_prefix("--width=")?.parse::<usize>().ok())
        .unwrap_or(80);
    let svg_path = args.iter().find_map(|arg| arg.strip_prefix("--svg="));
    let target = args.iter().find(|arg| !arg.starts_with("--"));
    if args.iter().any(|arg| arg == "--desktop") {
        desktop::run(target.cloned())?;
        return Ok(());
    }
    let mut document = if let Some(target) = target {
        if is_http_url(target) {
            let load_started = Instant::now();
            let html = fetch_html(target)?;
            let mut document = leanview::parse(&html);
            let links = leanview::stylesheet_urls(&document);
            for href in links.into_iter().take(8) {
                if load_started.elapsed() > Duration::from_secs(45) {
                    break;
                }
                let url = resolve_url(target, &href);
                if is_http_url(&url)
                    && let Ok(css) = fetch_stylesheet(&url)
                {
                    if let leanview::Node::Element { children, .. } = &mut document {
                        children.push(leanview::Node::Element {
                            name: "style".into(),
                            attrs: Vec::new(),
                            children: vec![leanview::Node::Text(css)],
                        });
                    }
                }
            }
            for src in leanview::external_classic_script_urls(&document)
                .into_iter()
                .take(8)
            {
                if load_started.elapsed() > Duration::from_secs(45) {
                    break;
                }
                let url = resolve_url(target, &src);
                if !is_http_url(&url) {
                    continue;
                }
                if let Ok(script) = fetch_script(&url) {
                    leanview::fill_external_script(&mut document, &src, script);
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
    run_inline_scripts(&mut document);
    if let Some(path) = svg_path {
        fs::write(path, leanview::render_svg(&document, width))?;
    } else {
        println!("{}", leanview::render_text(&document, width));
    }
    Ok(())
}

fn load_page(target: &str) -> Result<String, String> {
    let mut document = if is_http_url(target) {
        let load_started = Instant::now();
        let html = fetch_html(target).map_err(|error| error.to_string())?;
        let mut document = leanview::parse(&html);
        for href in leanview::stylesheet_urls(&document).into_iter().take(8) {
            if load_started.elapsed() > Duration::from_secs(45) {
                break;
            }
            let url = resolve_url(target, &href);
            if is_http_url(&url) {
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
        }
        for src in leanview::external_classic_script_urls(&document)
            .into_iter()
            .take(8)
        {
            if load_started.elapsed() > Duration::from_secs(45) {
                break;
            }
            let url = resolve_url(target, &src);
            if is_http_url(&url) {
                if let Ok(script) = fetch_script(&url) {
                    leanview::fill_external_script(&mut document, &src, script);
                }
            }
        }
        document
    } else {
        let html = fs::read_to_string(target).map_err(|error| error.to_string())?;
        leanview::parse(&html)
    };
    run_inline_scripts(&mut document);
    Ok(leanview::render_text(&document, 512))
}

fn run_inline_scripts(document: &mut leanview::Node) {
    let scripts = leanview::inline_classic_scripts(document);
    if scripts.is_empty() {
        return;
    }
    let initial_text = leanview::render_text(document, 512);
    let mut context = Context::default();
    let body = ObjectInitializer::new(&mut context)
        .property(
            JsString::from("innerText"),
            JsString::from(initial_text.as_str()),
            Attribute::all(),
        )
        .property(
            JsString::from("textContent"),
            JsString::from(initial_text.as_str()),
            Attribute::all(),
        )
        .property(
            JsString::from("innerHTML"),
            JsString::from(initial_text.as_str()),
            Attribute::all(),
        )
        .build();
    let document_object = ObjectInitializer::new(&mut context)
        .property(JsString::from("body"), body, Attribute::all())
        .build();
    let window = context.global_object().clone();
    if context
        .register_global_property(
            JsString::from("document"),
            document_object,
            Attribute::all(),
        )
        .is_err()
        || context
            .register_global_property(JsString::from("window"), window, Attribute::all())
            .is_err()
    {
        return;
    }
    let mut limits = context.runtime_limits();
    limits.set_loop_iteration_limit(100_000);
    limits.set_recursion_limit(128);
    context.set_runtime_limits(limits);
    for script in scripts {
        if script.len() > 512 * 1024 {
            eprintln!("Leanview skipped an inline script over 512 KiB");
            continue;
        }
        if let Err(error) = context.eval(Source::from_bytes(&script)) {
            eprintln!("Leanview script error: {error}");
        }
    }
    if let Ok(value) = context.eval(Source::from_bytes("document.body.innerHTML")) {
        if let Ok(text) = value.to_string(&mut context) {
            let text = text.to_std_string_escaped();
            if text != initial_text {
                leanview::set_body_html(document, &text);
                return;
            }
        }
    }
    if let Ok(value) = context.eval(Source::from_bytes("document.body.innerText")) {
        if let Ok(text) = value.to_string(&mut context) {
            let text = text.to_std_string_escaped();
            if text != initial_text {
                leanview::set_body_text(document, text);
            }
        }
    }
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

fn fetch_script(url: &str) -> Result<String, Box<dyn Error>> {
    let text = fetch_text_resource(url)?;
    Ok(text.chars().take(512 * 1024).collect())
}

fn fetch_text_resource(url: &str) -> Result<String, Box<dyn Error>> {
    static AGENT: OnceLock<ureq::Agent> = OnceLock::new();
    let agent = AGENT.get_or_init(|| {
        ureq::Agent::config_builder()
            .timeout_global(Some(Duration::from_secs(10)))
            .build()
            .into()
    });
    let mut response = agent
        .get(url)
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
        && !content_type.contains("javascript")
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

    #[test]
    fn inline_script_can_update_body_text() {
        let mut document = leanview::parse(
            "<body><p>before</p><script>document.body.innerText = 'after';</script></body>",
        );
        super::run_inline_scripts(&mut document);
        assert_eq!(leanview::render_text(&document, 80), "after");
    }

    #[test]
    fn inline_script_can_replace_body_html() {
        let mut document = leanview::parse(
            "<body><p>before</p><script>document.body.innerHTML = '<h1>after</h1>';</script></body>",
        );
        super::run_inline_scripts(&mut document);
        assert_eq!(leanview::render_text(&document, 80), "###### after");
    }
}

