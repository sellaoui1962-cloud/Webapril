//! cargo run -p awv_render --example render -- [input.html] [output.png]

use awv_layout::{layout_with, Viewport};
use awv_render::{build_display_list, render, Canvas, Fonts};
use std::io::{BufWriter, Write};

const PAGE: &str = r#"<!DOCTYPE html>
<title>April Web View</title>
<style>
  body { margin: 0; background: #f4f4f8; color: #222 }
  .bar { background: #5b3fd1; color: white; padding: 20px }
  .bar h1 { margin: 0; font-size: 26px }
  .card { background: white; border: 2px solid #ddd; margin: 16px; padding: 16px }
  .card h2 { margin: 0; color: #5b3fd1 }
  .tag { color: #d1495b }
</style>
<div class="bar"><h1>Hello April</h1></div>
<div class="card" dir="rtl">
  <h2>مرحبًا بالعربية</h2>
  <p>هذا النص رسمه <b>April Web View</b> بحروف متصلة ومن اليمين إلى اليسار
  (الإصدار 0.5.0). <span class="tag">لا يستعمل Chromium ولا WebKit.</span></p>
</div>
<div class="card">
  <h2>Independent Rust Web Engine</h2>
  <p>This image was produced by <b>April Web View</b>: its own HTML parser,
  CSS cascade, layout and painter. <span class="tag">No Chromium, no WebKit,
  no Gecko.</span></p>
</div>
<div class="card">
  <h2>Version 0.5.0</h2>
  <p>Text wraps to the width of the screen, boxes have borders and padding,
  and colors come from CSS.</p>
</div>"#;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let html = match args.next() {
        Some(path) => std::fs::read_to_string(path)?,
        None => PAGE.to_string(),
    };
    let output = args.next().unwrap_or_else(|| "awv-page.png".to_string());

    let (viewport, scale) = (
        Viewport {
            width: 390.0,
            height: 780.0,
        },
        2.0,
    );
    let fonts = Fonts::load()?;
    let doc = awv_html::parse(&html)?;
    let styles = awv_css::style_document(&doc);
    let layout = layout_with(&doc, &styles, viewport, &fonts);
    let list = build_display_list(&doc, &styles, &layout);

    let height = layout.content_height.max(viewport.height);
    let mut canvas = Canvas::new((viewport.width * scale) as u32, (height * scale) as u32);
    render(&mut canvas, &fonts, &list, 0.0, scale);

    let mut file = BufWriter::new(std::fs::File::create(&output)?);
    canvas.write_png(&mut file)?;
    file.flush()?;
    println!("wrote {output}");
    Ok(())
}
