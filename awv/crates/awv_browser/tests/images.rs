#[test]
fn decodes_a_png_and_rejects_junk() {
    let mut png = Vec::new();
    awv_render::Canvas::new(3, 2).write_png(&mut png).unwrap();
    let bitmap = awv_browser::images::decode(&png).unwrap();
    assert_eq!((bitmap.width, bitmap.height, bitmap.rgba.len()), (3, 2, 24));
    assert!(awv_browser::images::decode(b"not an image").is_none());
}
