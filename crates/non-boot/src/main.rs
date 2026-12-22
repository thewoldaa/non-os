//! Layar startup non-OS di framebuffer Linux (32 bpp), memakai vibe-gfx.
use std::fs;
use std::io::Write;
use vibe_gfx::{draw_text, measure, Color, Font, GlyphCache, Point, Rect, Surface, TextStyle};

const LIGHT: &[u8] = include_bytes!("../../../assets/fonts/Lato-Light.ttf");
const REGULAR: &[u8] = include_bytes!("../../../assets/fonts/Lato-Regular.ttf");

fn render(w: i32, h: i32, status: &str) -> Surface<'static> {
    let light = Font::from_bytes(LIGHT).expect("font bawaan");
    let regular = Font::from_bytes(REGULAR).expect("font bawaan");
    let mut cache = GlyphCache::new(1 << 20);
    let mut s = Surface::new(w, h);
    let mut c = s.canvas();
    c.clear(Color::hex(0x0B1B24));
    let unit = (h as f32 / 100.0).max(4.0);
    let title = TextStyle::new(&light, unit * 11.0, Color::WHITE);
    let sub = TextStyle::new(&regular, unit * 2.6, Color::hex(0x8FB3C2));
    let x = |style: &TextStyle<'_>, t: &str| ((w as f32 - measure(style, t)) / 2.0) as i32;
    draw_text(&mut c, &mut cache, &title, Point::new(x(&title, "non-OS"), h / 2), "non-OS");
    let bar = w / 6;
    c.fill_rounded_rect(Rect::new((w - bar) / 2, h / 2 + (unit * 4.0) as i32, bar, 4), 2.0, Color::hex(0x2BB3A3));
    draw_text(&mut c, &mut cache, &sub, Point::new(x(&sub, status), h / 2 + (unit * 10.0) as i32), status);
    drop(c);
    s
}

fn sys(name: &str) -> Option<String> {
    fs::read_to_string(format!("/sys/class/graphics/fb0/{name}")).ok().map(|s| s.trim().to_string())
}

/// Tunggu (maks 5 detik) sampai fbcon benar-benar terpasang; baru aman menggambar.
fn wait_fbcon() {
    let bound = || {
        fs::read_dir("/sys/class/vtconsole").into_iter().flatten().flatten().any(|e| {
            let read = |f: &str| fs::read_to_string(e.path().join(f)).unwrap_or_default();
            read("name").contains("frame buffer") && read("bind").trim() == "1"
        })
    };
    let pause = |ms| std::thread::sleep(std::time::Duration::from_millis(ms));
    for _ in 0..50 {
        if bound() { break; }
        pause(100);
    }
    pause(500);
}

fn show(status: &str) -> Result<(), String> {
    let size = sys("virtual_size").ok_or("tidak ada framebuffer")?;
    let (w, h) = size.split_once(',').ok_or("virtual_size tidak terbaca")?;
    let (w, h): (i32, i32) = (w.parse().map_err(|_| "lebar")?, h.parse().map_err(|_| "tinggi")?);
    if sys("bits_per_pixel").as_deref() != Some("32") { return Err("hanya 32 bpp".into()); }
    if !(160..=8192).contains(&w) || !(120..=8192).contains(&h) { return Err("resolusi di luar batas".into()); }
    let stride: u64 = sys("stride").and_then(|s| s.parse().ok()).ok_or("stride")?;
    // fbcon bisa mengambil alih layar belakangan lalu menghapusnya (deferred takeover):
    // paksa pengambilalihan dulu, sembunyikan kursor, baru menggambar.
    if let Ok(mut tty) = fs::OpenOptions::new().write(true).open("/dev/tty1") {
        let _ = tty.write_all(b"\x1b[?25l\x1b[2J\x1b[H.");
        wait_fbcon();
    }
    let s = render(w, h, status);
    let mut fb = fs::OpenOptions::new().write(true).open("/dev/fb0").map_err(|e| e.to_string())?;
    // Satu kali tulis untuk seluruh frame: tulisan per baris tidak selalu disegarkan oleh DRM.
    let stride = stride as usize;
    if stride < w as usize * 4 || stride > 65536 { return Err("stride di luar batas".into()); }
    let mut frame = vec![0u8; stride * h as usize];
    for (line, row) in s.pixels().chunks(w as usize).zip(frame.chunks_mut(stride)) {
        for (p, out) in line.iter().zip(row.chunks_exact_mut(4)) {
            out.copy_from_slice(&p.to_le_bytes());
        }
    }
    fb.write_all(&frame).map_err(|e| e.to_string())?;
    Ok(())
}

fn main() {
    let status = std::env::args().nth(1).unwrap_or_else(|| "Menyiapkan sistem…".into());
    if let Err(e) = show(&status) {
        eprintln!("non-boot: {e}");
        std::process::exit(1);
    }
}
