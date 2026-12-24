//! `pages.resize`, `pages.screenshot`, `pages.pdf` of an existing page: plausible answers for the contract — the
//! window takes the asked size, a screenshot is a 1 × 1 PNG, a PDF a 15-byte document — inline or written to the
//! asked file.

use lb_api::common::delivery::{BlobResult, Delivery, FilePath, ImageFormat, ImageResult};
use lb_api::methods::pages::pdf::PdfParams;
use lb_api::methods::pages::resize::{ResizeParams, WindowBounds};
use lb_api::methods::pages::screenshot::ScreenshotParams;
use lb_api::{ErrorKind, ErrorObject};
use lb_control::marked::MarkedParams;
use serde_json::Value;

use super::{parse, value};

/// A 1 × 1 PNG, base64.
const PNG: &str =
    "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNkYAAAAAYAAjCB0C8AAAAASUVORK5CYII=";
/// `%PDF-1.4\n%%EOF\n`, base64, and its size.
const PDF: (&str, u64) = ("JVBERi0xLjQKJSVFT0YK", 15);
/// Height of the window frame above the viewport (tab strip and toolbar of Chrome on Windows), CSS px.
const FRAME_HEIGHT: u32 = 87;

/// The answer of `method` for an existing page.
pub(crate) fn call(method: &str, params: Value) -> Result<Value, ErrorObject> {
    match method {
        "pages.resize" => parse::<ResizeParams>(params).map(|p| {
            value(WindowBounds {
                width: p.width,
                height: p.height,
                inner_width: p.width,
                inner_height: p.height.saturating_sub(FRAME_HEIGHT),
            })
        }),
        "pages.screenshot" => {
            let p: ScreenshotParams = parse(params)?;
            png(&p.to, p.format)
        }
        "pages.marked" => {
            let p: MarkedParams = parse(params)?;
            png(&p.to, p.format)
        }
        _ => {
            let p: PdfParams = parse(params)?;
            let (data, path) = deliver(&p.to, PDF.0)?;
            Ok(value(BlobResult {
                size_bytes: PDF.1,
                data,
                path,
            }))
        }
    }
}

/// The base64 `data` inline, or the decoded bytes written to the asked file.
/// A 1 × 1 PNG, inline or written to the asked file (pages and element screenshots).
pub(crate) fn png(to: &Delivery, format: ImageFormat) -> Result<Value, ErrorObject> {
    let (data, path) = deliver(to, PNG)?;
    Ok(value(ImageResult {
        format,
        width: 1,
        height: 1,
        data,
        path,
    }))
}

fn deliver(to: &Delivery, data: &str) -> Result<(Option<String>, Option<FilePath>), ErrorObject> {
    match to {
        Delivery::Inline => Ok((Some(data.to_string()), None)),
        Delivery::File(path) => {
            let bytes = if data == PNG { PNG_BYTES } else { PDF_BYTES };
            std::fs::write(&path.0, bytes)
                .map_err(|e| ErrorObject::new(ErrorKind::Resource, e.to_string()))?;
            Ok((None, Some(path.clone())))
        }
    }
}

const PNG_BYTES: &[u8] = &[
    0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0x00, 0x00, 0x00, 0x0d, 0x49, 0x48, 0x44, 0x52,
    0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x04, 0x00, 0x00, 0x00, 0xb5, 0x1c, 0x0c,
    0x02, 0x00, 0x00, 0x00, 0x0b, 0x49, 0x44, 0x41, 0x54, 0x78, 0xda, 0x63, 0x64, 0x60, 0x00, 0x00,
    0x00, 0x06, 0x00, 0x02, 0x30, 0x81, 0xd0, 0x2f, 0x00, 0x00, 0x00, 0x00, 0x49, 0x45, 0x4e, 0x44,
    0xae, 0x42, 0x60, 0x82,
];
const PDF_BYTES: &[u8] = b"%PDF-1.4\n%%EOF\n";
