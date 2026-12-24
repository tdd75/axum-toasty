use std::io::{Cursor, Write};

use axum_toasty::util::media::thumbnail;
use zip::{ZipWriter, write::SimpleFileOptions};

fn png(width: u32, height: u32) -> Vec<u8> {
    let mut bytes = Cursor::new(Vec::new());
    image::RgbImage::new(width, height)
        .write_to(&mut bytes, image::ImageFormat::Png)
        .unwrap();
    bytes.into_inner()
}

#[test]
fn test_render_uses_epub_cover() {
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    let files: [(&str, Vec<u8>); 3] = [
        (
            "META-INF/container.xml",
            br#"<container><rootfiles><rootfile full-path="OEBPS/content.opf" media-type="application/oebps-package+xml"/></rootfiles></container>"#.to_vec(),
        ),
        (
            "OEBPS/content.opf",
            br#"<package><metadata><meta name="cover" content="cover-img"/></metadata><manifest><item id="other" href="images/other.png" media-type="image/png"/><item id="cover-img" href="images/my%20cover.png" media-type="image/png"/></manifest></package>"#.to_vec(),
        ),
        ("OEBPS/images/my cover.png", png(600, 900)),
    ];
    for (name, bytes) in files {
        zip.start_file(name, SimpleFileOptions::default()).unwrap();
        zip.write_all(&bytes).unwrap();
    }
    let epub = zip.finish().unwrap().into_inner();

    assert!(thumbnail::supports(
        "application/octet-stream",
        Some("Book.EPUB")
    ));
    let rendered = thumbnail::render("application/epub+zip", Some("book.epub"), &epub)
        .unwrap()
        .unwrap();
    let image = image::load_from_memory(&rendered.bytes).unwrap();
    assert_eq!((image.width(), image.height()), (213, 320));
    assert_eq!(rendered.content_type, "image/jpeg");
}

#[test]
fn test_render_uses_pdf_first_page() {
    let pdf = b"%PDF-1.4\n1 0 obj<</Type/Catalog/Pages 2 0 R>>endobj\n2 0 obj<</Type/Pages/Kids[3 0 R]/Count 1>>endobj\n3 0 obj<</Type/Page/Parent 2 0 R/MediaBox[0 0 200 300]>>endobj\ntrailer<</Root 1 0 R>>\n%%EOF\n";

    assert!(thumbnail::supports("application/pdf", Some("book.pdf")));
    let rendered = thumbnail::render("application/pdf", Some("book.pdf"), pdf)
        .unwrap()
        .unwrap();
    let image = image::load_from_memory(&rendered.bytes).unwrap();
    assert_eq!(image.height(), 320);
    assert_eq!(rendered.content_type, "image/jpeg");
}

#[test]
fn test_render_skips_unsupported_files() {
    assert!(!thumbnail::supports("text/plain", Some("notes.txt")));
    assert!(
        thumbnail::render("text/plain", Some("notes.txt"), b"hi")
            .unwrap()
            .is_none()
    );
}
