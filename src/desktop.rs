//! Event-driven native window and lightweight software surface for Leanview.
//! This is a browser shell around Leanview's own HTML pipeline; it does not embed a WebView.
use fontdue::{Font, FontSettings};
use softbuffer::{Context, Surface};
use std::{
    collections::HashMap,
    num::NonZeroU32,
    path::Path,
    rc::Rc,
    sync::{Mutex, OnceLock, mpsc},
    thread,
};
use winit::{
    application::ApplicationHandler,
    dpi::{LogicalSize, PhysicalSize},
    event::{ElementState, MouseScrollDelta, WindowEvent},
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop, EventLoopProxy},
    keyboard::{Key, ModifiersState, NamedKey},
    window::{Window, WindowId},
};

const PAGE_BG: u32 = 0x00F7F8FA;
const TOOLBAR_BG: u32 = 0x00E9EDF2;
const TEXT: u32 = 0x001B2430;
const MUTED: u32 = 0x00697788;
const ACCENT: u32 = 0x003C73D9;
const WHITE: u32 = 0x00FFFFFF;

enum UserEvent {
    PageLoaded(u64, Result<String, String>),
}

pub fn run(initial: Option<String>) -> Result<(), Box<dyn std::error::Error>> {
    let event_loop = EventLoop::<UserEvent>::with_user_event().build()?;
    event_loop.set_control_flow(ControlFlow::Wait);
    let proxy = event_loop.create_proxy();
    let mut app = BrowserApp::new(proxy, initial);
    event_loop.run_app(&mut app)?;
    Ok(())
}

struct BrowserApp {
    proxy: EventLoopProxy<UserEvent>,
    window: Option<Rc<Window>>,
    context: Option<Context<Rc<Window>>>,
    surface: Option<Surface<Rc<Window>, Rc<Window>>>,
    surface_size: (u32, u32),
    font: Option<Font>,
    address: String,
    page: String,
    wrapped_page: Vec<String>,
    wrap_columns: usize,
    loading: bool,
    editing: bool,
    address_selected: bool,
    control: bool,
    alt: bool,
    cursor_position: (f64, f64),
    history: Vec<String>,
    history_index: Option<usize>,
    scroll: usize,
    request_id: u64,
}

impl BrowserApp {
    fn new(proxy: EventLoopProxy<UserEvent>, initial: Option<String>) -> Self {
        Self {
            proxy,
            window: None,
            context: None,
            surface: None,
            surface_size: (0, 0),
            font: system_font(),
            address: initial.unwrap_or_default(),
            page: "Leanview is an experimental browser engine.\n\nType a URL above and press Enter.\n\nThis native shell uses Leanview's own HTML parser, CSS subset, and JavaScript runtime.".into(),
            wrapped_page: Vec::new(),
            wrap_columns: 0,
            loading: false,
            editing: false,
            address_selected: false,
            control: false,
            alt: false,
            cursor_position: (0.0, 0.0),
            history: Vec::new(),
            history_index: None,
            scroll: 0,
            request_id: 0,
        }
    }

    fn load(&mut self) {
        self.navigate(self.address.clone(), true);
    }

    fn go_back(&mut self) {
        let Some(index) = self.history_index else { return; };
        if index == 0 { return; }
        let next = index - 1;
        self.history_index = Some(next);
        self.navigate(self.history[next].clone(), false);
    }

    fn go_forward(&mut self) {
        let Some(index) = self.history_index else { return; };
        if index + 1 >= self.history.len() { return; }
        let next = index + 1;
        self.history_index = Some(next);
        self.navigate(self.history[next].clone(), false);
    }

    fn navigate(&mut self, target: String, record_history: bool) {
        let target = normalize_target(target.trim());
        if target.is_empty() {
            return;
        }
        if record_history && self.history.get(self.history_index.unwrap_or(usize::MAX)) != Some(&target) {
            let keep = self.history_index.map_or(0, |index| index + 1);
            self.history.truncate(keep);
            self.history.push(target.clone());
            self.history_index = Some(self.history.len() - 1);
        }
        self.address = target.clone();
        self.page = format!("Loading {target} …");
        self.wrap_columns = 0;
        self.loading = true;
        self.scroll = 0;
        self.request_id += 1;
        let id = self.request_id;
        let proxy = self.proxy.clone();
        thread::spawn(move || {
            let result = super::load_page(&target);
            let _ = proxy.send_event(UserEvent::PageLoaded(id, result));
        });
        self.redraw();
    }

    fn redraw(&self) {
        if let Some(window) = &self.window {
            window.request_redraw();
        }
    }

    fn paint(&mut self) {
        let (Some(window), Some(surface)) = (&self.window, &mut self.surface) else {
            return;
        };
        let size = window.inner_size();
        let width = size.width.max(1);
        let height = size.height.max(1);
        if self.surface_size != (width, height) {
            if surface
                .resize(
                    NonZeroU32::new(width).unwrap(),
                    NonZeroU32::new(height).unwrap(),
                )
                .is_err()
            {
                return;
            }
            self.surface_size = (width, height);
        }
        let columns = (width.saturating_sub(64) / 9).max(16) as usize;
        if columns != self.wrap_columns {
            self.wrapped_page = wrap_text(&self.page, columns);
            self.wrap_columns = columns;
        }
        let Ok(mut frame) = surface.buffer_mut() else {
            return;
        };
        frame.fill(PAGE_BG);
        let w = width as usize;
        let h = height as usize;
        fill_rect(&mut frame, w, h, 0, 0, width as i32, 62, TOOLBAR_BG);
        fill_rect(&mut frame, w, h, 92, 16, width as i32 - 110, 32, WHITE);
        fill_rect(&mut frame, w, h, 92, 47, width as i32 - 110, 1, 0x00D5DAE0);
        if let Some(font) = &self.font {
            let back_color = if self.history_index.is_some_and(|index| index > 0) { TEXT } else { MUTED };
            let forward_color = if self.history_index.is_some_and(|index| index + 1 < self.history.len()) { TEXT } else { MUTED };
            draw_text(&mut frame, w, h, font, 22, 22, 18.0, "‹", back_color);
            draw_text(&mut frame, w, h, font, 56, 22, 18.0, "›", forward_color);
            if self.editing && self.address_selected {
                let selection_width = (self.address.chars().count() as i32 * 9).max(12);
                fill_rect(&mut frame, w, h, 102, 20, selection_width, 22, 0x00DCE9FF);
            }
            draw_text(&mut frame, w, h, font, 104, 22, 16.0, &self.address, TEXT);
            if self.loading {
                draw_text(
                    &mut frame,
                    w,
                    h,
                    font,
                    104,
                    45,
                    11.0,
                    "Loading page in background…",
                    MUTED,
                );
            } else {
                draw_text(
                    &mut frame,
                    w,
                    h,
                    font,
                    30,
                    45,
                    11.0,
                    "Leanview • Enter URL • Ctrl+L focuses address • Alt+←/→ history",
                    MUTED,
                );
            }
            let visible = (height.saturating_sub(100) / 23) as usize;
            for (row, line) in self.wrapped_page.iter().skip(self.scroll).take(visible).enumerate() {
                draw_text(
                    &mut frame,
                    w,
                    h,
                    font,
                    28,
                    88 + row as i32 * 23,
                    16.0,
                    line,
                    TEXT,
                );
            }
            if self.editing {
                let caret_x = 104 + (self.address.chars().count() as i32 * 9).min(width as i32 - 124);
                fill_rect(&mut frame, w, h, caret_x, 21, 2, 21, ACCENT);
            }
        }
        let _ = frame.present();
    }
}

impl ApplicationHandler<UserEvent> for BrowserApp {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }
        let attrs = Window::default_attributes()
            .with_title("Leanview")
            .with_inner_size(LogicalSize::new(1100.0, 760.0));
        let Ok(window) = event_loop.create_window(attrs) else {
            event_loop.exit();
            return;
        };
        let window = Rc::new(window);
        let Ok(context) = Context::new(window.clone()) else {
            event_loop.exit();
            return;
        };
        let Ok(surface) = Surface::new(&context, window.clone()) else {
            event_loop.exit();
            return;
        };
        self.surface = Some(surface);
        self.context = Some(context);
        self.window = Some(window);
        if !self.address.is_empty() {
            self.load();
        }
        self.redraw();
    }

    fn user_event(&mut self, _event_loop: &ActiveEventLoop, event: UserEvent) {
        match event {
            UserEvent::PageLoaded(id, result) if id == self.request_id => {
                self.loading = false;
                self.page =
                    result.unwrap_or_else(|error| format!("Could not load page:\n\n{error}"));
                self.wrap_columns = 0;
                self.scroll = 0;
                self.redraw();
            }
            UserEvent::PageLoaded(_, _) => {}
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(PhysicalSize { .. }) => self.redraw(),
            WindowEvent::ModifiersChanged(modifiers) => {
                self.control = modifiers.state().contains(ModifiersState::CONTROL);
                self.alt = modifiers.state().contains(ModifiersState::ALT);
            }
            WindowEvent::CursorMoved { position, .. } => {
                self.cursor_position = (position.x, position.y);
            }
            WindowEvent::MouseInput {
                state: ElementState::Released,
                button: winit::event::MouseButton::Left,
                ..
            } => {
                let (x, y) = self.cursor_position;
                if y < 62.0 && x < 48.0 {
                    self.go_back();
                } else if y < 62.0 && x < 88.0 {
                    self.go_forward();
                } else if y < 62.0 && x >= 88.0 {
                    self.editing = true;
                    self.address_selected = true;
                    self.redraw();
                }
            }
            WindowEvent::MouseWheel { delta, .. } => {
                match delta {
                    MouseScrollDelta::LineDelta(_, y) if y < 0.0 => {
                        self.scroll = self.scroll.saturating_add(3)
                    }
                    MouseScrollDelta::LineDelta(_, y) if y > 0.0 => {
                        self.scroll = self.scroll.saturating_sub(3)
                    }
                    MouseScrollDelta::PixelDelta(pos) if pos.y < 0.0 => {
                        self.scroll = self.scroll.saturating_add(3)
                    }
                    MouseScrollDelta::PixelDelta(pos) if pos.y > 0.0 => {
                        self.scroll = self.scroll.saturating_sub(3)
                    }
                    _ => {}
                }
                self.redraw();
            }
            WindowEvent::KeyboardInput { event, .. } if event.state == ElementState::Pressed => {
                if self.alt && matches!(&event.logical_key, Key::Named(NamedKey::ArrowLeft)) {
                    self.go_back();
                    return;
                }
                if self.alt && matches!(&event.logical_key, Key::Named(NamedKey::ArrowRight)) {
                    self.go_forward();
                    return;
                }
                if self.control
                    && matches!(&event.logical_key, Key::Character(c) if c.eq_ignore_ascii_case("l"))
                {
                    self.editing = true;
                    self.address_selected = true;
                    self.redraw();
                    return;
                }
                match event.logical_key.clone() {
                    Key::Named(NamedKey::Enter) => {
                        if self.editing {
                            self.editing = false;
                            self.load();
                        }
                    }
                    Key::Named(NamedKey::Escape) => {
                        self.editing = false;
                        self.address_selected = false;
                        self.redraw();
                    }
                    Key::Named(NamedKey::Backspace) if self.editing => {
                        if self.address_selected {
                            self.address.clear();
                            self.address_selected = false;
                        } else {
                            self.address.pop();
                        }
                        self.redraw();
                    }
                    _ => {
                        if self.editing {
                            if let Some(text) = event.text {
                                if !text.chars().any(char::is_control) {
                                    if self.address_selected {
                                        self.address.clear();
                                        self.address_selected = false;
                                    }
                                    self.address.push_str(&text);
                                    self.redraw();
                                }
                            }
                        } else if matches!(&event.logical_key, Key::Named(NamedKey::PageDown)) {
                            self.scroll = self.scroll.saturating_add(15);
                            self.redraw();
                        } else if matches!(&event.logical_key, Key::Named(NamedKey::PageUp)) {
                            self.scroll = self.scroll.saturating_sub(15);
                            self.redraw();
                        }
                    }
                }
            }
            WindowEvent::RedrawRequested => self.paint(),
            _ => {}
        }
    }
}


fn normalize_target(target: &str) -> String {
    let target = target.trim();
    if target.is_empty() || target.contains("://") {
        return target.to_owned();
    }
    if Path::new(target).is_file()
        || target.starts_with('/')
        || target.starts_with("./")
        || target.starts_with("../")
        || target.contains('\\')
    {
        return target.to_owned();
    }
    if target.starts_with("localhost:")
        || target.starts_with("127.0.0.1:")
        || target.starts_with("[::1]")
    {
        format!("http://{target}")
    } else {
        format!("https://{target}")
    }
}

#[cfg(test)]
mod tests {
    use super::normalize_target;

    #[test]
    fn normalizes_hosts_and_local_server_urls() {
        assert_eq!(normalize_target("example.com"), "https://example.com");
        assert_eq!(normalize_target("localhost:3000"), "http://localhost:3000");
        assert_eq!(normalize_target("https://example.com"), "https://example.com");
        assert_eq!(normalize_target("../page.html"), "../page.html");
    }
}

fn system_font() -> Option<Font> {
    let mut db = fontdb::Database::new();
    db.load_system_fonts();
    let id = db.faces().next()?.id;
    db.with_face_data(id, |bytes, index| {
        Font::from_bytes(
            bytes,
            FontSettings {
                collection_index: index,
                ..FontSettings::default()
            },
        )
        .ok()
    })?
}

fn wrap_text(text: &str, columns: usize) -> Vec<String> {
    let mut output = Vec::new();
    for paragraph in text.lines() {
        if paragraph.is_empty() {
            output.push(String::new());
            continue;
        }
        let mut line = String::new();
        for word in paragraph.split_whitespace() {
            if !line.is_empty() && line.chars().count() + 1 + word.chars().count() > columns {
                output.push(std::mem::take(&mut line));
            }
            if !line.is_empty() {
                line.push(' ');
            }
            line.push_str(word);
            while line.chars().count() > columns {
                let tail = line.chars().skip(columns).collect::<String>();
                line = line.chars().take(columns).collect();
                output.push(std::mem::take(&mut line));
                line = tail;
            }
        }
        output.push(line);
    }
    output
}

fn fill_rect(
    frame: &mut [u32],
    width: usize,
    height: usize,
    x: i32,
    y: i32,
    rw: i32,
    rh: i32,
    color: u32,
) {
    let left = x.max(0) as usize;
    let top = y.max(0) as usize;
    let right = (x + rw).max(0).min(width as i32) as usize;
    let bottom = (y + rh).max(0).min(height as i32) as usize;
    if left >= right || top >= bottom {
        return;
    }
    for row in top..bottom {
        frame[row * width + left..row * width + right].fill(color);
    }
}

fn draw_text(
    frame: &mut [u32],
    width: usize,
    height: usize,
    font: &Font,
    mut x: i32,
    y: i32,
    px: f32,
    text: &str,
    color: u32,
) {
    static GLYPHS: OnceLock<Mutex<HashMap<(char, u32), (fontdue::Metrics, Vec<u8>)>>> =
        OnceLock::new();
    let mut glyphs = GLYPHS
        .get_or_init(|| Mutex::new(HashMap::new()))
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    for ch in text.chars() {
        if ch == '\t' {
            x += (px as i32) * 2;
            continue;
        }
        let key = (ch, (px * 64.0).round() as u32);
        if glyphs.contains_key(&key) || glyphs.len() < 4096 {
            let (metrics, bitmap) = glyphs.entry(key).or_insert_with(|| font.rasterize(ch, px));
            blit_glyph(frame, width, height, x, y, px, color, metrics, bitmap);
            x += metrics.advance_width.round() as i32;
        } else {
            let (metrics, bitmap) = font.rasterize(ch, px);
            blit_glyph(frame, width, height, x, y, px, color, &metrics, &bitmap);
            x += metrics.advance_width.round() as i32;
        }
    }
}



fn blit_glyph(
    frame: &mut [u32],
    width: usize,
    height: usize,
    x: i32,
    y: i32,
    px: f32,
    color: u32,
    metrics: &fontdue::Metrics,
    bitmap: &[u8],
) {
    let top = y + (px as i32 - metrics.height as i32) / 2 - metrics.ymin;
    for gy in 0..metrics.height {
        for gx in 0..metrics.width {
            if bitmap[gy * metrics.width + gx] > 90 {
                let dx = x + metrics.xmin + gx as i32;
                let dy = top + gy as i32;
                if dx >= 0 && dy >= 0 && (dx as usize) < width && (dy as usize) < height {
                    frame[dy as usize * width + dx as usize] = color;
                }
            }
        }
    }
}
