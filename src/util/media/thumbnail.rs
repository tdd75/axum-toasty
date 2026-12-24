use std::{
    io::{Cursor, Read, Write},
    process::{Command, Stdio},
    thread,
};

use image::{DynamicImage, ImageDecoder, ImageFormat, ImageReader};
use zip::ZipArchive;

use crate::constant::{COVER_SIZE, THUMBNAIL_SIZE};

pub struct Thumbnail {
    pub bytes: Vec<u8>,
    pub extension: &'static str,
    pub content_type: &'static str,
}

/// Whether a thumbnail can be made: images, EPUB books through their cover, and PDFs through their first page.
pub fn supports(content_type: &str, file_name: Option<&str>) -> bool {
    content_type.starts_with("image/")
        || is_epub(content_type, file_name)
        || is_pdf(content_type, file_name)
}

/// Renders a small preview, or `None` when the file has nothing to show.
pub fn render(
    content_type: &str,
    file_name: Option<&str>,
    bytes: &[u8],
) -> eyre::Result<Option<Thumbnail>> {
    if content_type.starts_with("image/") {
        return render_image(bytes, THUMBNAIL_SIZE).map(Some);
    }
    if is_epub(content_type, file_name) {
        return match epub_cover(bytes)? {
            Some(cover) => render_image(&cover, THUMBNAIL_SIZE).map(Some),
            None => Ok(None),
        };
    }
    if is_pdf(content_type, file_name) {
        return render_image(&pdf_first_page(bytes)?, THUMBNAIL_SIZE).map(Some);
    }
    Ok(None)
}

fn is_epub(content_type: &str, file_name: Option<&str>) -> bool {
    content_type == "application/epub+zip"
        || file_name.is_some_and(|name| name.to_lowercase().ends_with(".epub"))
}

fn is_pdf(content_type: &str, file_name: Option<&str>) -> bool {
    content_type == "application/pdf"
        || file_name.is_some_and(|name| name.to_lowercase().ends_with(".pdf"))
}

/// Draws the first page as a PNG with poppler's `pdftoppm`.
fn pdf_first_page(bytes: &[u8]) -> eyre::Result<Vec<u8>> {
    let size = THUMBNAIL_SIZE.to_string();
    let mut child = Command::new("pdftoppm")
        .args(["-q", "-f", "1", "-l", "1", "-singlefile", "-png"])
        .args(["-scale-to", &size, "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()?;
    let mut stdin = child.stdin.take().expect("stdin is piped");
    // Feed the PDF while reading the image so neither pipe fills up and blocks.
    let output = thread::scope(|scope| {
        scope.spawn(move || stdin.write_all(bytes));
        child.wait_with_output()
    })?;
    eyre::ensure!(
        output.status.success(),
        "pdftoppm failed: {}",
        output.status
    );
    Ok(output.stdout)
}

/// A larger render of a picture, for track covers shown full width.
pub fn render_cover(bytes: &[u8]) -> eyre::Result<Thumbnail> {
    render_image(bytes, COVER_SIZE)
}

fn render_image(bytes: &[u8], size: u32) -> eyre::Result<Thumbnail> {
    let mut decoder = ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()?
        .into_decoder()?;
    let orientation = decoder.orientation()?;
    let mut image = DynamicImage::from_decoder(decoder)?;
    image.apply_orientation(orientation);
    let image = image.thumbnail(size, size);

    // Keep transparency as PNG, everything else as JPEG.
    let (image, format, extension, content_type) = if image.color().has_alpha() {
        (image, ImageFormat::Png, "png", "image/png")
    } else {
        let rgb = DynamicImage::ImageRgb8(image.to_rgb8());
        (rgb, ImageFormat::Jpeg, "jpg", "image/jpeg")
    };
    let mut output = Cursor::new(Vec::new());
    image.write_to(&mut output, format)?;
    Ok(Thumbnail {
        bytes: output.into_inner(),
        extension,
        content_type,
    })
}

/// Finds the cover image declared in the EPUB package (EPUB 3 `cover-image` or EPUB 2 `meta name="cover"`).
fn epub_cover(bytes: &[u8]) -> eyre::Result<Option<Vec<u8>>> {
    let mut archive = ZipArchive::new(Cursor::new(bytes))?;
    let container = read_entry(&mut archive, "META-INF/container.xml")?;
    let Some(opf_path) = tags(&container, "rootfile").find_map(|tag| attr(tag, "full-path")) else {
        return Ok(None);
    };
    let opf = read_entry(&mut archive, &opf_path)?;

    let cover_id = tags(&opf, "meta")
        .find(|tag| attr(tag, "name").as_deref() == Some("cover"))
        .and_then(|tag| attr(tag, "content"));
    let images: Vec<(String, String, String)> = tags(&opf, "item")
        .filter(|tag| attr(tag, "media-type").is_some_and(|kind| kind.starts_with("image/")))
        .filter_map(|tag| {
            Some((
                attr(tag, "id")?,
                attr(tag, "href")?,
                attr(tag, "properties").unwrap_or_default(),
            ))
        })
        .collect();
    let href = images
        .iter()
        .find(|(_, _, properties)| properties.split_whitespace().any(|p| p == "cover-image"))
        .or_else(|| {
            images
                .iter()
                .find(|(id, _, _)| Some(id) == cover_id.as_ref())
        })
        .or_else(|| {
            images
                .iter()
                .find(|(id, href, _)| (id.clone() + href).to_lowercase().contains("cover"))
        })
        .map(|(_, href, _)| href);
    let Some(href) = href else {
        return Ok(None);
    };

    let path = resolve(&opf_path, href);
    Ok(Some(read_bytes(&mut archive, &path)?))
}

fn read_bytes(archive: &mut ZipArchive<Cursor<&[u8]>>, path: &str) -> eyre::Result<Vec<u8>> {
    let mut buffer = Vec::new();
    archive.by_name(path)?.read_to_end(&mut buffer)?;
    Ok(buffer)
}

fn read_entry(archive: &mut ZipArchive<Cursor<&[u8]>>, path: &str) -> eyre::Result<String> {
    Ok(String::from_utf8_lossy(&read_bytes(archive, path)?).into_owned())
}

/// Opening tags named `name`, ignoring any namespace prefix.
fn tags<'a>(xml: &'a str, name: &'a str) -> impl Iterator<Item = &'a str> {
    xml.split('<').filter_map(move |chunk| {
        let tag = chunk.split('>').next()?;
        let tag_name = tag.split(|c: char| c.is_whitespace() || c == '/').next()?;
        (tag_name.rsplit(':').next() == Some(name)).then_some(tag)
    })
}

fn attr(tag: &str, name: &str) -> Option<String> {
    let mut rest = tag;
    while let Some(index) = rest.find(&format!("{name}=")) {
        let preceded = rest[..index].ends_with(char::is_whitespace);
        rest = &rest[index + name.len() + 1..];
        let quote = rest.chars().next()?;
        if preceded && (quote == '"' || quote == '\'') {
            let value = &rest[1..];
            return value.find(quote).map(|end| value[..end].to_string());
        }
    }
    None
}

/// Joins an href relative to the package file and decodes `%XX` escapes.
fn resolve(opf_path: &str, href: &str) -> String {
    let mut parts: Vec<&str> = opf_path.split('/').collect();
    parts.pop();
    for segment in href.split('#').next().unwrap_or(href).split('/') {
        match segment {
            ".." => {
                parts.pop();
            }
            "." | "" => {}
            _ => parts.push(segment),
        }
    }
    percent_decode(&parts.join("/"))
}

fn percent_decode(value: &str) -> String {
    let bytes = value.as_bytes();
    let mut output = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%'
            && let Some(byte) = value
                .get(index + 1..index + 3)
                .and_then(|hex| u8::from_str_radix(hex, 16).ok())
        {
            output.push(byte);
            index += 3;
            continue;
        }
        output.push(bytes[index]);
        index += 1;
    }
    String::from_utf8_lossy(&output).into_owned()
}
