//! The tar of a transfer file as a reader: the manifest first, then the entries in manifest order, each read from
//! where it lies when its turn comes. The archive itself is never on the disk, and its size is known from the start.

use std::fs::File;
use std::io::{self, Cursor, Read, Write};
use std::path::Path;

use lb_formats::transfer_manifest::ContentEntry;
use sha2::{Digest, Sha256};

use super::collect::{Planned, Source, hex};

/// Name of the manifest entry.
pub const MANIFEST_ENTRY: &str = "manifest.json";

const BLOCK: u64 = 512;
/// Two empty blocks end a tar.
const END: u64 = 2 * BLOCK;

/// Appends one entry; a path longer than ustar allows goes into a pax `path` record.
pub fn append(
    builder: &mut tar::Builder<impl Write>,
    path: &str,
    size: u64,
    data: impl Read,
) -> io::Result<()> {
    let mut head = tar::Header::new_ustar();
    head.set_size(size);
    head.set_mode(0o644);
    head.set_mtime(0);
    head.set_entry_type(tar::EntryType::Regular);
    if head.set_path(path).is_err() {
        builder.append_pax_extensions([("path", path.as_bytes())])?;
        head.set_path("long-path")?;
    }
    head.set_cksum();
    builder.append(&head, data)
}

/// What stands before the bytes of an entry.
fn head(path: &str, size: u64) -> io::Result<Vec<u8>> {
    let mut builder = tar::Builder::new(Vec::new());
    append(&mut builder, path, size, io::empty())?;
    Ok(builder.get_ref().clone())
}

/// The empty bytes that fill the last block of an entry.
fn filling(size: u64) -> u64 {
    size.next_multiple_of(BLOCK) - size
}

enum Body<'a> {
    Bytes(&'a [u8]),
    File(&'a Path, &'a ContentEntry),
}

struct Piece<'a> {
    head: Vec<u8>,
    size: u64,
    body: Body<'a>,
}

impl<'a> Piece<'a> {
    fn new(path: &str, size: u64, body: Body<'a>) -> io::Result<Piece<'a>> {
        let head = head(path, size)?;
        Ok(Piece { head, size, body })
    }

    fn length(&self) -> u64 {
        self.head.len() as u64 + self.size + filling(self.size)
    }

    fn open(self) -> io::Result<Box<dyn Read + 'a>> {
        let body: Box<dyn Read + 'a> = match self.body {
            Body::Bytes(bytes) => Box::new(bytes),
            Body::File(path, content) => Box::new(Unchanged {
                file: File::open(path)?,
                content,
                hasher: Sha256::new(),
                size: 0,
            }),
        };
        let filling = io::repeat(0).take(filling(self.size));
        Ok(Box::new(Cursor::new(self.head).chain(body).chain(filling)))
    }
}

/// A file that must still be what the manifest says of it.
struct Unchanged<'a> {
    file: File,
    content: &'a ContentEntry,
    hasher: Sha256,
    size: u64,
}

impl Read for Unchanged<'_> {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        let read = self.file.read(buffer)?;
        self.size += read as u64;
        self.hasher.update(&buffer[..read]);
        let whole = read == 0 && !buffer.is_empty();
        let same = self.size <= self.content.size
            && (!whole
                || self.size == self.content.size
                    && hex(&self.hasher.clone().finalize()) == self.content.sha256.0);
        if same {
            Ok(read)
        } else {
            let path = &self.content.path;
            Err(io::Error::other(format!(
                "{path} changed while it was read"
            )))
        }
    }
}

/// The archive, read from its first byte to its last.
pub(super) struct Archive<'a> {
    pieces: std::vec::IntoIter<Piece<'a>>,
    now: Box<dyn Read + 'a>,
    ended: bool,
    size: u64,
}

impl<'a> Archive<'a> {
    /// The archive of `manifest` and `entries`.
    pub(super) fn new(manifest: &'a [u8], entries: &'a [Planned]) -> io::Result<Archive<'a>> {
        let first = Body::Bytes(manifest);
        let mut pieces = vec![Piece::new(MANIFEST_ENTRY, manifest.len() as u64, first)?];
        for planned in entries {
            let content = &planned.content;
            let body = match &planned.source {
                Source::Bytes(bytes) => Body::Bytes(bytes),
                Source::File(path) => Body::File(path, content),
            };
            pieces.push(Piece::new(&content.path, content.size, body)?);
        }
        Ok(Archive {
            size: pieces.iter().map(Piece::length).sum::<u64>() + END,
            pieces: pieces.into_iter(),
            now: Box::new(io::empty()),
            ended: false,
        })
    }

    /// Its bytes in all.
    pub(super) fn size(&self) -> u64 {
        self.size
    }
}

impl Read for Archive<'_> {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        loop {
            let read = self.now.read(buffer)?;
            if read > 0 || buffer.is_empty() {
                return Ok(read);
            }
            self.now = match self.pieces.next() {
                Some(piece) => piece.open()?,
                None if self.ended => return Ok(0),
                None => {
                    self.ended = true;
                    Box::new(io::repeat(0).take(END))
                }
            };
        }
    }
}

#[cfg(test)]
mod tests {
    use lb_control::digest::Sha256Hex;
    use lb_formats::file_map::{FileClass, TransferPart};

    use super::*;

    fn planned(path: &str, bytes: &[u8], file: Option<&Path>) -> Planned {
        let source = file.map_or(Source::Bytes(bytes.to_vec()), |file| {
            std::fs::write(file, bytes).expect("write");
            Source::File(file.to_path_buf())
        });
        Planned {
            content: ContentEntry {
                path: path.into(),
                size: bytes.len() as u64,
                sha256: Sha256Hex(hex(&Sha256::digest(bytes))),
                class: FileClass::Data,
                part: TransferPart::State,
                site: None,
            },
            source,
        }
    }

    #[test]
    fn the_reader_gives_what_a_builder_writes() {
        let folder = std::env::temp_dir();
        let file = folder.join(format!("lb-archive-{}", std::process::id()));
        let long = format!("profiles/{}/data/file", "deep/".repeat(60));
        let entries = [
            planned("profiles/a/state.json", b"{}", None),
            planned(&long, &[7; 1300], Some(&file)),
            planned("profiles/a/data/empty", b"", None),
            planned("profiles/a/data/block", &[1; 512], None),
        ];
        let mut builder = tar::Builder::new(Vec::new());
        append(&mut builder, MANIFEST_ENTRY, 3, b"{ }".as_slice()).expect("manifest");
        for (entry, bytes) in entries.iter().zip([&b"{}"[..], &[7; 1300], b"", &[1; 512]]) {
            append(&mut builder, &entry.content.path, entry.content.size, bytes).expect("entry");
        }
        let expected = builder.into_inner().expect("tar");
        let mut archive = Archive::new(b"{ }", &entries).expect("archive");
        assert_eq!(archive.size(), expected.len() as u64);
        let mut read = Vec::new();
        archive.read_to_end(&mut read).expect("read");
        assert!(read == expected);
        for other in [&[7; 1299][..], &[7; 1301], &[8; 1300]] {
            std::fs::write(&file, other).expect("write");
            let mut archive = Archive::new(b"{ }", &entries).expect("archive");
            let refused = archive.read_to_end(&mut Vec::new()).expect_err("changed");
            assert!(refused.to_string().contains("changed while it was read"));
        }
        let _ = std::fs::remove_file(&file);
    }
}
