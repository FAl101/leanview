use std::{
    env, fs,
    io::{self, Read},
};

fn main() -> io::Result<()> {
    let args: Vec<String> = env::args().skip(1).collect();
    let width = args
        .iter()
        .find_map(|arg| arg.strip_prefix("--width=")?.parse::<usize>().ok())
        .unwrap_or(80);
    let path = args.iter().find(|arg| !arg.starts_with("--"));
    let mut html = String::new();
    if let Some(path) = path {
        html = fs::read_to_string(path)?;
    } else {
        io::stdin().read_to_string(&mut html)?;
    }
    let document = leanview::parse(&html);
    println!("{}", leanview::render_text(&document, width));
    Ok(())
}

