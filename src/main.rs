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
    let html = if let Some(target) = target {
        if is_http_url(target) {
            fetch_html(target)?
        } else {
            fs::read_to_string(target)?
        }
    } else {
        let mut html = String::new();
        io::stdin().read_to_string(&mut html)?;
        html
    };
    let document = leanview::parse(&html);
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

